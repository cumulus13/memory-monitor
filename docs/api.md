# HTTP API

The dashboard is a client of this API; you can script it too. All bodies are JSON (`Content-Type: application/json`) and all errors look like `{"error": "message"}`.

## Authentication

```bash
curl -c jar -H 'Content-Type: application/json' \
     -d '{"username":"admin","password":"…"}' http://127.0.0.1:8787/api/login
curl -b jar http://127.0.0.1:8787/api/status
```

`POST /api/login` sets the `mm_session` cookie (`HttpOnly; SameSite=Strict`). Send it with every other request. There are no API keys; `/metrics` additionally accepts a bearer token.

| Status | Meaning |
|--------|---------|
| 400 | Invalid input (e.g. threshold out of range) |
| 401 | Not signed in / wrong credentials |
| 403 | Cross-origin write rejected, or wrong current password |
| 429 | Too many failed logins; see `Retry-After` |
| 503 | No password configured |

State-changing requests that carry an `Origin` header must match the `Host` header.

## Endpoints

| Method & path | Description |
|---------------|-------------|
| `POST /api/login` | `{username, password}` → sets the session cookie |
| `POST /api/logout` | Ends the session |
| `GET /api/me` | `{user, version}` |
| `GET /api/status` | Live snapshot, Growl target, cleaner name, database counts |
| `GET /api/live` | Server-sent events; one `Live` JSON object per refresh interval |
| `GET /api/history` | Down-sampled series (see below) |
| `GET /api/history.csv` | Raw samples as CSV (max 500 000 rows) |
| `POST /api/history/clear` | Delete all samples and events |
| `GET /api/stats` | Aggregated statistics |
| `GET /api/events` | Paged events |
| `GET /api/processes` | Top processes by memory |
| `GET /api/config` | Current config (secrets omitted) |
| `PUT /api/config` | Validate, save and hot-apply a config |
| `POST /api/config/reload` | Re-read the file from disk |
| `POST /api/clean` | Start a cleanup (`202`) |
| `POST /api/notify/test` | Send a Growl test (`202`) |
| `POST /api/password` | `{current, new}` — change the password |
| `GET /metrics` | Prometheus text format |

### Time ranges
`/api/history`, `/api/history.csv` and `/api/stats` accept either `range=` (`5m 15m 1h 6h 24h 1d 7d 30d 90d`, default `1h`) or explicit `from=`/`to=` Unix seconds. Extra parameters: `points=` (20–1500, default 300, history only) and `tz=` (client UTC offset in minutes, east positive, stats only — used for the hour-of-day chart).

### `GET /api/history`
```json
{ "from": 1796581473, "to": 1796582373, "threshold": 98.0,
  "points": [ { "t": 1796582346, "avg": 17.15, "min": 17.14, "max": 17.16, "cpu": 4.2, "swap": 0.0 } ] }
```

### `GET /api/stats`
```json
{ "from": 1796578773, "to": 1796582373, "threshold": 98.0,
  "stats": { "samples": 720, "min": 17.1, "avg": 17.3, "max": 17.7, "p50": 17.2, "p95": 17.7, "p99": 17.7,
             "peak_ts": 1796582373, "avg_cpu": 12.9, "above_threshold_pct": 0.0,
             "cleanups": 0, "cleanups_ok": 0, "avg_freed": 0.0, "best_freed": 0.0,
             "alerts": 1, "hourly": [0, 0, …24 values…] } }
```

### `GET /api/events?limit=50&offset=0&kind=clean`
`limit` 1–500, `kind` ∈ `clean alert notify config auth start` (omit or `all` for everything).
```json
{ "total": 12, "events": [ { "id": 10, "ts": 1796582390, "kind": "clean", "level": "info",
    "before_pct": 17.7, "after_pct": 9.1, "success": true,
    "method": "Linux native (sync + drop_caches=3)", "message": "Cleanup succeeded (web): …" } ] }
```
`level` is `info`, `warn` or `error`. `after_pct` is `null` until the post-cleanup check ~30 s later.

### `GET /api/processes?limit=15`
```json
{ "count": 58, "processes": [ { "pid": 74, "name": "rclone", "memory": 30724096, "percent": 0.73, "cpu": 0.0 } ] }
```

### `GET /api/config` / `PUT /api/config`
`GET` returns
```json
{ "config": { "threshold": 98.0, "check_interval": 60, "…": "…" },
  "growl_password_set": false, "metrics_token_set": false,
  "path": "/etc/memory-monitor/config.ini",
  "overrides": { "show_title": null, "show_header": null, "clean_mode": true } }
```
`PUT` takes the same `config` object. `growl_password` and `web_metrics_token` are optional: omit or `null` keeps the stored value, `""` clears it, anything else replaces it. `web_password_hash` is not part of this object — use `/api/password`. The response is the new `GET` payload plus `"restart_required": true|false`.

### `GET /api/live` (SSE)
```
data: {"ts":1796582373,"used_pct":17.69,"used":740438016,"total":4185923584,"swap_used":0,"swap_total":0,
       "cpu_pct":0.0,"status":"ok","threshold":99.0,"check_interval":5,"next_check_in":2,
       "last_clean_ts":null,"last_clean_ok":null,"cleaning":false,"notifier":false,"notifier_error":"…",
       "uptime":7,"started_ts":1796582366,"hostname":"vm","os":"Linux 24.04 Ubuntu","refresh_ms":500,"version":"0.2.0"}
```
`status` is `ok`, `warning` or `critical`. Byte values are bytes. The interval is the refresh interval, clamped to 250 ms – 5 s.

## Prometheus

`GET /metrics` needs a session cookie **or** `Authorization: Bearer <metrics_token>`.

```yaml
scrape_configs:
  - job_name: memory-monitor
    authorization: { credentials: "<metrics_token>" }
    static_configs: [ { targets: ["127.0.0.1:8787"] } ]
```

| Metric | Type |
|--------|------|
| `memory_monitor_used_percent` | gauge |
| `memory_monitor_used_bytes`, `memory_monitor_total_bytes` | gauge |
| `memory_monitor_swap_used_bytes`, `memory_monitor_swap_total_bytes` | gauge |
| `memory_monitor_cpu_percent` | gauge |
| `memory_monitor_threshold_percent` | gauge |
| `memory_monitor_uptime_seconds` | counter |
| `memory_monitor_history_samples`, `memory_monitor_events` | gauge |

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)