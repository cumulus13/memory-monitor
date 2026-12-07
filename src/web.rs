//! File: src/web.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Description: Web management server — login, live view (SSE), history, statistics,
//!              events, processes, hot-reloadable configuration and Prometheus metrics.
//! License: MIT

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    extract::{ConnectInfo, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{
        sse::{Event, KeepAlive, Sse},
        Html, IntoResponse, Response,
    },
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use sysinfo::{PidExt, ProcessExt, System, SystemExt};
use tokio_stream::{wrappers::IntervalStream, StreamExt};

use crate::auth;
use crate::config::{ConfigDto, MonitorConfig};
use crate::state::{now_ts, Cmd, Session, Shared};

const INDEX_HTML: &str = include_str!("../web/index.html");
const COOKIE: &str = "mm_session";
const MAX_FAILS: u32 = 5;
const FAIL_WINDOW: i64 = 300;

struct ProcCache {
    at: Instant,
    sys: System,
}

#[derive(Clone)]
pub struct AppState {
    shared: Arc<Shared>,
    procs: Arc<Mutex<ProcCache>>,
}

type ApiResult<T> = Result<T, (StatusCode, Json<serde_json::Value>)>;

fn err(code: StatusCode, msg: impl Into<String>) -> (StatusCode, Json<serde_json::Value>) {
    (code, Json(json!({ "error": msg.into() })))
}

/// Start the web server on its own thread. Returns an error when the port cannot be bound.
pub fn spawn(shared: Arc<Shared>) -> Result<(), String> {
    let cfg = shared.config();
    let addr = format!("{}:{}", cfg.web_host, cfg.web_port);
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();

    let state = AppState {
        shared,
        procs: Arc::new(Mutex::new(ProcCache {
            at: Instant::now() - Duration::from_secs(60),
            sys: System::new(),
        })),
    };

    std::thread::Builder::new()
        .name("web".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    let _ = tx.send(Err(format!("tokio runtime: {}", e)));
                    return;
                }
            };
            rt.block_on(async move {
                let listener = match tokio::net::TcpListener::bind(&addr).await {
                    Ok(l) => l,
                    Err(e) => {
                        let _ = tx.send(Err(format!("cannot bind {}: {}", addr, e)));
                        return;
                    }
                };
                let _ = tx.send(Ok(()));
                let app = router(state);
                if let Err(e) = axum::serve(
                    listener,
                    app.into_make_service_with_connect_info::<SocketAddr>(),
                )
                .await
                {
                    eprintln!("web server stopped: {}", e);
                }
            });
        })
        .map_err(|e| e.to_string())?;

    rx.recv_timeout(Duration::from_secs(5))
        .map_err(|_| "web server did not start".to_string())?
}

pub fn router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/api/me", get(me))
        .route("/api/logout", post(logout))
        .route("/api/status", get(status))
        .route("/api/live", get(live_stream))
        .route("/api/history", get(history))
        .route("/api/history.csv", get(history_csv))
        .route("/api/history/clear", post(history_clear))
        .route("/api/stats", get(stats))
        .route("/api/events", get(events))
        .route("/api/processes", get(processes))
        .route("/api/config", get(get_config).put(put_config))
        .route("/api/config/reload", post(reload_config))
        .route("/api/clean", post(clean_now))
        .route("/api/notify/test", post(notify_test))
        .route("/api/password", post(change_password))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .route("/", get(index))
        .route("/favicon.ico", get(|| async { StatusCode::NO_CONTENT }))
        .route("/api/login", post(login))
        .route("/metrics", get(metrics))
        .merge(protected)
        .layer(middleware::from_fn(security))
        .with_state(state)
}

// ───────────────────────────── middleware ─────────────────────────────

/// Security headers + same-origin check for state-changing requests.
async fn security(req: Request, next: Next) -> Response {
    if !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        let host = req
            .headers()
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        if let Some(origin) = req
            .headers()
            .get(header::ORIGIN)
            .and_then(|v| v.to_str().ok())
        {
            let origin_host = origin.split("://").nth(1).unwrap_or(origin);
            if host.as_deref() != Some(origin_host) {
                return err(StatusCode::FORBIDDEN, "cross-origin request rejected").into_response();
            }
        }
    }
    let is_api = req.uri().path().starts_with("/api") || req.uri().path() == "/metrics";
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        ),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if is_api && !h.contains_key(header::CACHE_CONTROL) {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    res
}

fn cookie_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    raw.split(';')
        .filter_map(|p| {
            p.trim()
                .strip_prefix(&format!("{}=", COOKIE))
                .map(str::to_string)
        })
        .next()
}

fn session_user(shared: &Shared, headers: &HeaderMap) -> Option<(String, String)> {
    let token = cookie_token(headers)?;
    let mut sessions = shared.sessions.lock().unwrap_or_else(|e| e.into_inner());
    let now = now_ts();
    match sessions.get(&token) {
        Some(s) if s.expires > now => Some((s.user.clone(), token)),
        Some(_) => {
            sessions.remove(&token);
            None
        }
        None => None,
    }
}

async fn require_auth(State(st): State<AppState>, req: Request, next: Next) -> Response {
    if session_user(&st.shared, req.headers()).is_none() {
        return err(StatusCode::UNAUTHORIZED, "authentication required").into_response();
    }
    next.run(req).await
}

// ───────────────────────────── auth endpoints ─────────────────────────────

async fn index() -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "no-cache")], Html(INDEX_HTML))
}

#[derive(Deserialize)]
struct LoginReq {
    username: String,
    password: String,
}

fn set_cookie(token: &str, ttl: u64) -> String {
    format!(
        "{}={}; HttpOnly; SameSite=Strict; Path=/; Max-Age={}",
        COOKIE, token, ttl
    )
}

async fn login(
    State(st): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(req): Json<LoginReq>,
) -> Response {
    let ip = addr.ip().to_string();
    let now = now_ts();

    // brute-force protection
    {
        let mut fails = st
            .shared
            .login_fails
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some((n, since)) = fails.get(&ip).copied() {
            if now - since > FAIL_WINDOW {
                fails.remove(&ip);
            } else if n >= MAX_FAILS {
                let wait = FAIL_WINDOW - (now - since);
                let mut r = err(
                    StatusCode::TOO_MANY_REQUESTS,
                    format!("too many attempts, retry in {}s", wait),
                )
                .into_response();
                if let Ok(v) = HeaderValue::from_str(&wait.to_string()) {
                    r.headers_mut().insert(header::RETRY_AFTER, v);
                }
                return r;
            }
        }
    }

    let cfg = st.shared.config();
    if cfg.web_password_hash.is_empty() {
        return err(
            StatusCode::SERVICE_UNAVAILABLE,
            "no password configured — run `memory-monitor --set-password`",
        )
        .into_response();
    }
    let hash = cfg.web_password_hash.clone();
    let pw = req.password.clone();
    let pw_ok = tokio::task::spawn_blocking(move || auth::verify_password(&hash, &pw))
        .await
        .unwrap_or(false);
    let user_ok = auth::ct_eq(req.username.as_bytes(), cfg.web_username.as_bytes());

    if !(pw_ok && user_ok) {
        {
            let mut fails = st
                .shared
                .login_fails
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let e = fails.entry(ip.clone()).or_insert((0, now));
            e.0 += 1;
        }
        let shared = st.shared.clone();
        let msg = format!("Failed web login from {}", ip);
        tokio::task::spawn_blocking(move || {
            shared.event("auth", "warn", None, None, Some(false), "web", &msg)
        });
        return err(StatusCode::UNAUTHORIZED, "invalid username or password").into_response();
    }

    st.shared
        .login_fails
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&ip);
    let token = auth::new_token();
    {
        let mut sessions = st.shared.sessions.lock().unwrap_or_else(|e| e.into_inner());
        sessions.retain(|_, s| s.expires > now);
        sessions.insert(
            token.clone(),
            Session {
                user: cfg.web_username.clone(),
                expires: now + cfg.web_session_ttl as i64,
                ip: ip.clone(),
            },
        );
    }
    let shared = st.shared.clone();
    let msg = format!("Web login: {} from {}", cfg.web_username, ip);
    tokio::task::spawn_blocking(move || {
        shared.event("auth", "info", None, None, Some(true), "web", &msg)
    });

    let mut res = Json(json!({ "ok": true, "user": cfg.web_username })).into_response();
    if let Ok(v) = HeaderValue::from_str(&set_cookie(&token, cfg.web_session_ttl)) {
        res.headers_mut().insert(header::SET_COOKIE, v);
    }
    res
}

async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(t) = cookie_token(&headers) {
        st.shared
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&t);
    }
    let mut res = Json(json!({ "ok": true })).into_response();
    res.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static("mm_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0"),
    );
    res
}

async fn me(State(st): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let user = session_user(&st.shared, &headers)
        .map(|(u, _)| u)
        .unwrap_or_default();
    Json(json!({ "user": user, "version": env!("CARGO_PKG_VERSION") }))
}

#[derive(Deserialize)]
struct PwReq {
    current: String,
    new: String,
}

async fn change_password(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<PwReq>,
) -> ApiResult<Json<serde_json::Value>> {
    if req.new.chars().count() < auth::MIN_PASSWORD_LEN {
        return Err(err(
            StatusCode::BAD_REQUEST,
            format!(
                "new password must be at least {} characters",
                auth::MIN_PASSWORD_LEN
            ),
        ));
    }
    let cfg = st.shared.config();
    let (cur_hash, cur_pw) = (cfg.web_password_hash.clone(), req.current.clone());
    let ok = tokio::task::spawn_blocking(move || auth::verify_password(&cur_hash, &cur_pw))
        .await
        .unwrap_or(false);
    if !ok {
        return Err(err(StatusCode::FORBIDDEN, "current password is incorrect"));
    }
    let new_pw = req.new.clone();
    let hash = tokio::task::spawn_blocking(move || auth::hash_password(&new_pw))
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let mut c = cfg;
    c.web_password_hash = hash;
    st.shared
        .save_config(c)
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    // keep only the current session
    let keep = cookie_token(&headers);
    st.shared
        .sessions
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|t, _| Some(t) == keep.as_ref());
    st.shared.event(
        "auth",
        "info",
        None,
        None,
        Some(true),
        "web",
        "Web password changed",
    );
    Ok(Json(json!({ "ok": true })))
}

// ───────────────────────────── data endpoints ─────────────────────────────

async fn status(State(st): State<AppState>) -> impl IntoResponse {
    let cfg = st.shared.config();
    let counts = st.shared.db.counts().unwrap_or((0, 0));
    Json(json!({
        "live": st.shared.live(),
        "growl": { "host": cfg.growl_host, "port": cfg.growl_port },
        "cleaner": if cfg.cleanmem_path.is_empty() { "native".to_string() } else { cfg.cleanmem_path.clone() },
        "db": { "samples": counts.0, "events": counts.1 },
    }))
}

async fn live_stream(
    State(st): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let period = Duration::from_millis(st.shared.config().refresh_interval_ms.clamp(250, 5000));
    let shared = st.shared.clone();
    let stream = IntervalStream::new(tokio::time::interval(period)).map(move |_| {
        let ev = Event::default()
            .json_data(shared.live())
            .unwrap_or_else(|_| Event::default().data("{}"));
        Ok::<Event, Infallible>(ev)
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

#[derive(Deserialize)]
struct RangeQ {
    range: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
    tz: Option<i64>,
    points: Option<i64>,
}

fn range_secs(r: &str) -> Option<i64> {
    Some(match r {
        "5m" => 300,
        "15m" => 900,
        "1h" => 3600,
        "6h" => 6 * 3600,
        "24h" | "1d" => 86_400,
        "7d" => 7 * 86_400,
        "30d" => 30 * 86_400,
        "90d" => 90 * 86_400,
        _ => return None,
    })
}

fn resolve_range(q: &RangeQ) -> (i64, i64) {
    let to = q.to.unwrap_or_else(now_ts);
    let from = match q.from {
        Some(f) => f,
        None => to - range_secs(q.range.as_deref().unwrap_or("1h")).unwrap_or(3600),
    };
    (from.min(to), to)
}

async fn history(
    State(st): State<AppState>,
    Query(q): Query<RangeQ>,
) -> ApiResult<Json<serde_json::Value>> {
    let (from, to) = resolve_range(&q);
    let points = q.points.unwrap_or(300).clamp(20, 1500);
    let threshold = st.shared.config().threshold;
    let db = st.shared.db.clone();
    let rows = tokio::task::spawn_blocking(move || db.history(from, to, points))
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(
        json!({ "from": from, "to": to, "threshold": threshold, "points": rows }),
    ))
}

async fn history_csv(State(st): State<AppState>, Query(q): Query<RangeQ>) -> ApiResult<Response> {
    let (from, to) = resolve_range(&q);
    let db = st.shared.db.clone();
    let rows = tokio::task::spawn_blocking(move || db.raw_samples(from, to, 500_000))
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let mut out = String::from("timestamp,iso_time,used_percent,used_bytes,total_bytes,swap_used_bytes,swap_total_bytes,cpu_percent\n");
    for s in rows {
        let iso = chrono::DateTime::from_timestamp(s.ts, 0)
            .map(|d| d.to_rfc3339())
            .unwrap_or_default();
        out.push_str(&format!(
            "{},{},{:.3},{},{},{},{},{:.1}\n",
            s.ts, iso, s.used_pct, s.used, s.total, s.swap_used, s.swap_total, s.cpu_pct
        ));
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"memory-history.csv\"",
            ),
        ],
        out,
    )
        .into_response())
}

async fn history_clear(State(st): State<AppState>) -> ApiResult<Json<serde_json::Value>> {
    let db = st.shared.db.clone();
    tokio::task::spawn_blocking(move || db.clear_history())
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    st.shared.event(
        "config",
        "warn",
        None,
        None,
        None,
        "web",
        "History and events cleared from the web UI",
    );
    Ok(Json(json!({ "ok": true })))
}

async fn stats(
    State(st): State<AppState>,
    Query(q): Query<RangeQ>,
) -> ApiResult<Json<serde_json::Value>> {
    let (from, to) = resolve_range(&q);
    let tz = q.tz.unwrap_or(0).clamp(-840, 840);
    let threshold = st.shared.config().threshold;
    let db = st.shared.db.clone();
    let s = tokio::task::spawn_blocking(move || db.stats(from, to, threshold, tz))
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(
        json!({ "from": from, "to": to, "threshold": threshold, "stats": s }),
    ))
}

#[derive(Deserialize)]
struct EventsQ {
    limit: Option<i64>,
    offset: Option<i64>,
    kind: Option<String>,
}

async fn events(
    State(st): State<AppState>,
    Query(q): Query<EventsQ>,
) -> ApiResult<Json<serde_json::Value>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let offset = q.offset.unwrap_or(0).max(0);
    let kind = q.kind.filter(|k| !k.is_empty() && k != "all");
    let db = st.shared.db.clone();
    let (rows, total) =
        tokio::task::spawn_blocking(move || db.events(limit, offset, kind.as_deref()))
            .await
            .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(json!({ "events": rows, "total": total })))
}

#[derive(Deserialize)]
struct ProcQ {
    limit: Option<usize>,
}

async fn processes(
    State(st): State<AppState>,
    Query(q): Query<ProcQ>,
) -> ApiResult<Json<serde_json::Value>> {
    let limit = q.limit.unwrap_or(15).clamp(1, 100);
    let procs = st.procs.clone();
    let list = tokio::task::spawn_blocking(move || {
        let mut c = procs.lock().unwrap_or_else(|e| e.into_inner());
        if c.at.elapsed() >= Duration::from_secs(2) {
            c.sys.refresh_memory();
            c.sys.refresh_processes();
            c.at = Instant::now();
        }
        let total = c.sys.total_memory().max(1);
        let mut v: Vec<_> = c
            .sys
            .processes()
            .iter()
            .map(|(pid, p)| {
                json!({
                    "pid": pid.as_u32(),
                    "name": p.name(),
                    "memory": p.memory(),
                    "percent": p.memory() as f64 * 100.0 / total as f64,
                    "cpu": p.cpu_usage(),
                })
            })
            .collect();
        v.sort_by(|a, b| b["memory"].as_u64().cmp(&a["memory"].as_u64()));
        v.truncate(limit);
        (v, c.sys.processes().len())
    })
    .await
    .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(json!({ "processes": list.0, "count": list.1 })))
}

// ───────────────────────────── config & actions ─────────────────────────────

fn config_json(st: &AppState) -> serde_json::Value {
    let cfg = st.shared.config();
    let o = &st.shared.overrides;
    json!({
        "config": cfg.to_dto(),
        "growl_password_set": !cfg.growl_password.is_empty(),
        "metrics_token_set": !cfg.web_metrics_token.is_empty(),
        "path": st.shared.config_path.display().to_string(),
        "overrides": { "show_title": o.show_title, "show_header": o.show_header, "clean_mode": o.clean_mode },
    })
}

async fn get_config(State(st): State<AppState>) -> impl IntoResponse {
    Json(config_json(&st))
}

async fn put_config(
    State(st): State<AppState>,
    Json(dto): Json<ConfigDto>,
) -> ApiResult<Json<serde_json::Value>> {
    let old = st.shared.config();
    let new_cfg = old
        .apply_dto(&dto)
        .map_err(|e| err(StatusCode::BAD_REQUEST, e))?;
    let restart = old.web_bind_changed(&new_cfg);
    st.shared
        .save_config(new_cfg)
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let mut v = config_json(&st);
    v["restart_required"] = json!(restart);
    Ok(Json(v))
}

async fn reload_config(State(st): State<AppState>) -> ApiResult<Json<serde_json::Value>> {
    let path = st.shared.config_path.clone();
    let cfg = tokio::task::spawn_blocking(move || MonitorConfig::load_from_path(&path))
        .await
        .map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    *st.shared.config.write().unwrap_or_else(|e| e.into_inner()) = cfg;
    st.shared.send(Cmd::Reload);
    Ok(Json(config_json(&st)))
}

async fn clean_now(State(st): State<AppState>) -> impl IntoResponse {
    st.shared.send(Cmd::CleanNow("web".to_string()));
    (
        StatusCode::ACCEPTED,
        Json(json!({ "ok": true, "message": "cleanup started" })),
    )
}

async fn notify_test(State(st): State<AppState>) -> impl IntoResponse {
    st.shared.send(Cmd::TestNotify);
    (StatusCode::ACCEPTED, Json(json!({ "ok": true })))
}

// ───────────────────────────── metrics ─────────────────────────────

async fn metrics(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let cfg = st.shared.config();
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    let token_ok = !cfg.web_metrics_token.is_empty()
        && auth::ct_eq(bearer.as_bytes(), cfg.web_metrics_token.as_bytes());
    if !token_ok && session_user(&st.shared, &headers).is_none() {
        return err(StatusCode::UNAUTHORIZED, "authentication required").into_response();
    }
    let l = st.shared.live();
    let (samples, events) = st.shared.db.counts().unwrap_or((0, 0));
    let body = format!(
        "# HELP memory_monitor_used_percent Memory usage in percent.\n# TYPE memory_monitor_used_percent gauge\nmemory_monitor_used_percent {:.3}\n\
         # TYPE memory_monitor_used_bytes gauge\nmemory_monitor_used_bytes {}\n\
         # TYPE memory_monitor_total_bytes gauge\nmemory_monitor_total_bytes {}\n\
         # TYPE memory_monitor_swap_used_bytes gauge\nmemory_monitor_swap_used_bytes {}\n\
         # TYPE memory_monitor_swap_total_bytes gauge\nmemory_monitor_swap_total_bytes {}\n\
         # TYPE memory_monitor_cpu_percent gauge\nmemory_monitor_cpu_percent {:.1}\n\
         # TYPE memory_monitor_threshold_percent gauge\nmemory_monitor_threshold_percent {}\n\
         # TYPE memory_monitor_uptime_seconds counter\nmemory_monitor_uptime_seconds {}\n\
         # TYPE memory_monitor_history_samples gauge\nmemory_monitor_history_samples {}\n\
         # TYPE memory_monitor_events gauge\nmemory_monitor_events {}\n",
        l.used_pct, l.used, l.total, l.swap_used, l.swap_total, l.cpu_pct, l.threshold, l.uptime, samples, events
    );
    ([(header::CONTENT_TYPE, "text/plain; version=0.0.4")], body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_parsing() {
        assert_eq!(range_secs("1h"), Some(3600));
        assert_eq!(range_secs("7d"), Some(604_800));
        assert_eq!(range_secs("bogus"), None);
    }

    #[test]
    fn cookie_parsing() {
        let mut h = HeaderMap::new();
        h.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; mm_session=abc123; b=2"),
        );
        assert_eq!(cookie_token(&h).as_deref(), Some("abc123"));
        assert_eq!(cookie_token(&HeaderMap::new()), None);
    }
}
