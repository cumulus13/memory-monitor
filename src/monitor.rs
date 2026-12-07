// File: src/monitor.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-05-06
// Description: Monitor loop — sampling, threshold checks, async cleanup, hot reload,
//              history recording and flicker-free terminal rendering.
// License: MIT

use std::collections::VecDeque;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use sysinfo::{CpuExt, System, SystemExt};

use crate::cleaner::MemoryCleaner;
use crate::config::MonitorConfig;
use crate::db::{Db, Sample};
use crate::notification::GntpNotifier;
use crate::state::{now_ts, Cmd, Live, Overrides, Shared};
use crate::ui;

const HISTORY_POINTS: usize = 400;
const VERIFY_DELAY: Duration = Duration::from_secs(30);

type NotifierSlot = Arc<Mutex<Option<Arc<GntpNotifier>>>>;

pub struct MemoryMonitor {
    pub config: MonitorConfig,
    shared: Arc<Shared>,
    rx: Receiver<Cmd>,
    cleaner: MemoryCleaner,
    system: System,
    notifier: NotifierSlot,
    notifier_err: Arc<Mutex<String>>,
    history: VecDeque<f64>,
    last_mtime: Option<SystemTime>,
    next_check: Instant,
    last_db_sample: i64,
    last_prune: i64,
    cooldown_until: Option<Instant>,
    pending_verify: Option<(i64, Instant)>,
    cleaning: bool,
    last_clean_ts: Option<i64>,
    last_clean_ok: Option<bool>,
    prev_status: &'static str,
    hostname: String,
    os: String,
}

fn status_for(pct: f64, threshold: f64) -> &'static str {
    if pct >= threshold {
        "critical"
    } else if pct >= threshold - 5.0 {
        "warning"
    } else {
        "ok"
    }
}

fn resolve_db_path(db_path: &str, config_path: &Path) -> String {
    if db_path == ":memory:" || Path::new(db_path).is_absolute() {
        return db_path.to_string();
    }
    match config_path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join(db_path).to_string_lossy().to_string(),
        _ => db_path.to_string(),
    }
}

impl MemoryMonitor {
    /// Load `config.ini` (searching the usual locations) and build a monitor.
    pub fn new() -> Self {
        let (config, path) = MonitorConfig::load_with_path("config.ini");
        Self::build(config, path, Overrides::default(), true)
    }

    #[allow(dead_code)]
    pub fn with_config(config: MonitorConfig) -> Self {
        Self::build(
            config,
            PathBuf::from("config.ini"),
            Overrides::default(),
            true,
        )
    }

    /// Full constructor. `verbose` prints the Growl probe result (call before the TUI starts).
    pub fn build(
        config: MonitorConfig,
        config_path: PathBuf,
        overrides: Overrides,
        verbose: bool,
    ) -> Self {
        let config = config.sanitized();
        let db_path = resolve_db_path(&config.web_db_path, &config_path);
        let db = match Db::open(&db_path) {
            Ok(d) => d,
            Err(e) => {
                eprintln!(
                    "⚠️  Cannot open history database {} ({}) — using memory only",
                    db_path, e
                );
                Db::open(":memory:").expect("in-memory sqlite")
            }
        };
        let (tx, rx) = mpsc::channel();
        let shared = Shared::new(
            config.clone(),
            config_path.clone(),
            overrides,
            Arc::new(db),
            tx,
        );

        let mut system = System::new();
        system.refresh_memory();
        system.refresh_cpu();

        let notifier: NotifierSlot = Arc::new(Mutex::new(None));
        let notifier_err = Arc::new(Mutex::new(String::new()));

        if verbose {
            println!("\n📬 Checking notification libraries...");
        }
        match GntpNotifier::connect(
            &config.growl_host,
            config.growl_port,
            &config.growl_password,
            &config.growl_app_name,
            &config.icon_path,
        ) {
            Ok(n) => {
                if verbose {
                    println!("  ✅ GNTP found — Growl notifications enabled");
                }
                *notifier.lock().unwrap() = Some(Arc::new(n));
            }
            Err(e) => {
                if verbose {
                    println!("  ⚠️  {} — notifications disabled", e);
                }
                *notifier_err.lock().unwrap() = e;
            }
        }

        let last_mtime = std::fs::metadata(&config_path)
            .and_then(|m| m.modified())
            .ok();
        let probe = System::new();

        MemoryMonitor {
            cleaner: MemoryCleaner::new(&config.cleanmem_path),
            config,
            shared,
            rx,
            system,
            notifier,
            notifier_err,
            history: VecDeque::with_capacity(HISTORY_POINTS),
            last_mtime,
            next_check: Instant::now(),
            last_db_sample: 0,
            last_prune: 0,
            cooldown_until: None,
            pending_verify: None,
            cleaning: false,
            last_clean_ts: None,
            last_clean_ok: None,
            prev_status: "ok",
            hostname: probe.host_name().unwrap_or_default(),
            os: probe.long_os_version().unwrap_or_default(),
        }
    }

    pub fn shared(&self) -> Arc<Shared> {
        self.shared.clone()
    }

    pub fn get_memory_usage(&mut self) -> f64 {
        self.system.refresh_memory();
        let total = self.system.total_memory() as f64;
        if total <= 0.0 {
            return 0.0;
        }
        (self.system.used_memory() as f64 / total) * 100.0
    }

    pub fn threshold(&self) -> f64 {
        self.config.threshold
    }
    pub fn check_interval(&self) -> u64 {
        self.config.check_interval
    }
    pub fn cleanmem_path(&self) -> &str {
        &self.config.cleanmem_path
    }
    pub fn growl_host(&self) -> &str {
        &self.config.growl_host
    }
    pub fn growl_port(&self) -> u16 {
        self.config.growl_port
    }
    pub fn growl_app_name(&self) -> &str {
        &self.config.growl_app_name
    }
    pub fn has_notifier(&self) -> bool {
        self.notifier.lock().map(|n| n.is_some()).unwrap_or(false)
    }

    // ── configuration hot reload ──────────────────────────────────────────

    fn effective(&self) -> MonitorConfig {
        self.shared.overrides.apply(self.config.clone())
    }

    /// Poll the config file's mtime; reload when it changed on disk.
    fn poll_config_file(&mut self) {
        let mtime = std::fs::metadata(&self.shared.config_path)
            .and_then(|m| m.modified())
            .ok();
        if mtime.is_none() || mtime == self.last_mtime {
            return;
        }
        self.last_mtime = mtime;
        let new_cfg = MonitorConfig::load_from_path(&self.shared.config_path);
        if new_cfg != self.shared.config() {
            *self
                .shared
                .config
                .write()
                .unwrap_or_else(|e| e.into_inner()) = new_cfg;
            self.apply_shared_config("file changed");
        }
    }

    fn apply_shared_config(&mut self, why: &str) {
        let new_cfg = self.shared.config();
        if new_cfg == self.config {
            return;
        }
        let old = std::mem::replace(&mut self.config, new_cfg.clone());

        if old.growl_changed(&new_cfg) {
            self.reconnect_notifier();
        }
        if old.cleanmem_path != new_cfg.cleanmem_path {
            self.cleaner = MemoryCleaner::new(&new_cfg.cleanmem_path);
        }
        if old.check_interval != new_cfg.check_interval {
            self.next_check = Instant::now() + Duration::from_secs(new_cfg.check_interval);
        }
        self.shared.event(
            "config",
            "info",
            None,
            None,
            None,
            "",
            &format!("Configuration reloaded ({})", why),
        );
        if old.web_bind_changed(&new_cfg) {
            self.shared.log(
                "warn",
                "Web server settings changed — restart required to apply host/port/db",
            );
        }
    }

    fn reconnect_notifier(&self) {
        let cfg = self.config.clone();
        let slot = self.notifier.clone();
        let err = self.notifier_err.clone();
        thread::spawn(move || {
            match GntpNotifier::connect(
                &cfg.growl_host,
                cfg.growl_port,
                &cfg.growl_password,
                &cfg.growl_app_name,
                &cfg.icon_path,
            ) {
                Ok(n) => {
                    *slot.lock().unwrap() = Some(Arc::new(n));
                    err.lock().unwrap().clear();
                }
                Err(e) => {
                    *slot.lock().unwrap() = None;
                    *err.lock().unwrap() = e;
                }
            }
        });
    }

    // ── notifications (never block the loop) ──────────────────────────────

    fn notify_async(&self, title: &str, message: &str, priority: i8) {
        let n = self.notifier.lock().ok().and_then(|g| g.clone());
        if let Some(n) = n {
            let (title, message) = (title.to_string(), message.to_string());
            let shared = self.shared.clone();
            thread::spawn(move || match n.notify(&title, &message, priority) {
                Ok(_) => shared.log("info", format!("Growl notification sent: {}", title)),
                Err(e) => {
                    shared.event("notify", "warn", None, None, Some(false), "growl", &e);
                }
            });
        }
    }

    fn test_notify(&self) {
        let cfg = self.config.clone();
        let slot = self.notifier.clone();
        let err = self.notifier_err.clone();
        let shared = self.shared.clone();
        thread::spawn(move || {
            let existing = slot.lock().ok().and_then(|g| g.clone());
            let n = match existing {
                Some(n) => Ok(n),
                None => GntpNotifier::connect(
                    &cfg.growl_host,
                    cfg.growl_port,
                    &cfg.growl_password,
                    &cfg.growl_app_name,
                    &cfg.icon_path,
                )
                .map(Arc::new),
            };
            match n {
                Ok(n) => {
                    *slot.lock().unwrap() = Some(n.clone());
                    err.lock().unwrap().clear();
                    match n.notify("🔔 Test notification", "Memory Monitor can reach Growl.", 0) {
                        Ok(_) => {
                            shared.event(
                                "notify",
                                "info",
                                None,
                                None,
                                Some(true),
                                "growl",
                                "Test notification sent",
                            );
                        }
                        Err(e) => {
                            shared.event("notify", "warn", None, None, Some(false), "growl", &e);
                        }
                    }
                }
                Err(e) => {
                    *err.lock().unwrap() = e.clone();
                    shared.event(
                        "notify",
                        "warn",
                        None,
                        None,
                        Some(false),
                        "growl",
                        &format!("Test failed: {}", e),
                    );
                }
            }
        });
    }

    // ── cleanup ───────────────────────────────────────────────────────────

    fn start_clean(&mut self, source: &str, pct: f64) {
        if self.cleaning {
            self.shared.log("warn", "Cleanup already running");
            return;
        }
        self.cleaning = true;
        self.shared.log(
            "warn",
            format!("Memory at {:.2}% — running cleanup ({})", pct, source),
        );
        let path = self.config.cleanmem_path.clone();
        let shared = self.shared.clone();
        let source = source.to_string();
        thread::spawn(move || {
            let out = MemoryCleaner::new(&path).clean();
            shared.send(Cmd::CleanDone {
                before: pct,
                success: out.success,
                method: out.method,
                detail: out.detail,
                source,
            });
        });
    }

    fn finish_clean(
        &mut self,
        before: f64,
        success: bool,
        method: String,
        detail: String,
        source: String,
    ) {
        self.cleaning = false;
        self.last_clean_ts = Some(now_ts());
        self.last_clean_ok = Some(success);
        self.cooldown_until = Some(Instant::now() + Duration::from_secs(self.config.cooldown));
        let msg = format!(
            "Cleanup {} ({}): {} — {}",
            if success {
                "succeeded"
            } else {
                "partial/failed"
            },
            source,
            method,
            detail
        );
        let id = self.shared.event(
            "clean",
            if success { "info" } else { "warn" },
            Some(before),
            None,
            Some(success),
            &method,
            &msg,
        );
        if let Some(id) = id {
            self.pending_verify = Some((id, Instant::now() + VERIFY_DELAY));
        }
        if success {
            self.notify_async(
                "🧹 Memory Cleaned",
                &format!(
                    "Memory was at {:.2}%. Cleanup executed successfully.",
                    before
                ),
                0,
            );
        } else {
            self.notify_async(
                "🔴 Memory Critical",
                &format!("Memory at {:.2}%. Cleanup failed!", before),
                2,
            );
        }
    }

    fn handle_cmd(&mut self, cmd: Cmd, pct: f64) {
        match cmd {
            Cmd::CleanNow(src) => self.start_clean(&src, pct),
            Cmd::Reload => self.apply_shared_config("applied"),
            Cmd::TestNotify => self.test_notify(),
            Cmd::CleanDone {
                before,
                success,
                method,
                detail,
                source,
            } => self.finish_clean(before, success, method, detail, source),
        }
    }

    // ── sampling ──────────────────────────────────────────────────────────

    fn sample(&mut self) -> Sample {
        self.system.refresh_memory();
        self.system.refresh_cpu();
        let total = self.system.total_memory();
        let used = self.system.used_memory();
        let pct = if total > 0 {
            used as f64 / total as f64 * 100.0
        } else {
            0.0
        };
        Sample {
            ts: now_ts(),
            used_pct: pct,
            used,
            total,
            swap_used: self.system.used_swap(),
            swap_total: self.system.total_swap(),
            cpu_pct: self.system.global_cpu_info().cpu_usage() as f64,
        }
    }

    fn publish_live(&self, s: &Sample, status: &'static str) -> Live {
        let live = Live {
            ts: s.ts,
            used_pct: s.used_pct,
            used: s.used,
            total: s.total,
            swap_used: s.swap_used,
            swap_total: s.swap_total,
            cpu_pct: s.cpu_pct,
            status,
            threshold: self.config.threshold,
            check_interval: self.config.check_interval,
            next_check_in: self
                .next_check
                .saturating_duration_since(Instant::now())
                .as_secs(),
            last_clean_ts: self.last_clean_ts,
            last_clean_ok: self.last_clean_ok,
            cleaning: self.cleaning,
            notifier: self.has_notifier(),
            notifier_error: self
                .notifier_err
                .lock()
                .map(|e| e.clone())
                .unwrap_or_default(),
            uptime: self.shared.started.elapsed().as_secs(),
            started_ts: self.shared.live().started_ts,
            hostname: self.hostname.clone(),
            os: self.os.clone(),
            refresh_ms: self.config.refresh_interval_ms,
            version: env!("CARGO_PKG_VERSION"),
        };
        *self.shared.live.write().unwrap_or_else(|e| e.into_inner()) = live.clone();
        live
    }

    // ── main loop ─────────────────────────────────────────────────────────

    pub fn monitor(&mut self) {
        let tty = std::io::stdout().is_terminal();
        let eff = self.effective();
        if tty {
            ui::init_terminal(eff.alt_screen);
        } else {
            self.shared.plain_log.store(true, Ordering::SeqCst);
        }

        self.shared.event(
            "start",
            "info",
            None,
            None,
            None,
            "",
            &format!(
                "Monitor started — threshold {}%, check every {}s, refresh {}ms",
                self.config.threshold, self.config.check_interval, self.config.refresh_interval_ms
            ),
        );

        let mut last_size = (0u16, 0u16);
        let mut last_frame = String::new();

        loop {
            let tick = Instant::now();
            self.poll_config_file();

            let s = self.sample();
            let status = status_for(s.used_pct, self.config.threshold);

            // status transitions → events
            if status == "critical" && self.prev_status != "critical" {
                self.shared.event(
                    "alert",
                    "warn",
                    Some(s.used_pct),
                    None,
                    None,
                    "",
                    &format!(
                        "Memory usage {:.2}% reached the {}% threshold",
                        s.used_pct, self.config.threshold
                    ),
                );
            } else if status == "ok" && self.prev_status == "critical" {
                self.shared.event(
                    "alert",
                    "info",
                    Some(s.used_pct),
                    None,
                    None,
                    "",
                    &format!("Memory usage back to normal ({:.2}%)", s.used_pct),
                );
            }
            self.prev_status = status;

            if self.history.len() >= HISTORY_POINTS {
                self.history.pop_front();
            }
            self.history.push_back(s.used_pct);

            // persistent history
            if s.ts - self.last_db_sample >= self.config.web_history_interval as i64 {
                self.last_db_sample = s.ts;
                let _ = self.shared.db.insert_sample(&s);
            }
            if s.ts - self.last_prune >= 3600 {
                self.last_prune = s.ts;
                let cutoff = s.ts - (self.config.web_retention_days as i64) * 86_400;
                let _ = self.shared.db.prune(cutoff);
            }

            // threshold check
            if Instant::now() >= self.next_check {
                self.next_check = Instant::now() + Duration::from_secs(self.config.check_interval);
                let cooled = self
                    .cooldown_until
                    .map(|t| Instant::now() >= t)
                    .unwrap_or(true);
                if s.used_pct >= self.config.threshold && !self.cleaning && cooled {
                    self.start_clean("auto", s.used_pct);
                }
            }

            // post-cleanup verification (non-blocking replacement of the old 30s sleep)
            if let Some((id, at)) = self.pending_verify {
                if Instant::now() >= at {
                    self.pending_verify = None;
                    let _ = self.shared.db.set_event_after(id, s.used_pct);
                    self.shared.log(
                        "info",
                        format!("📉 Memory after cleanup: {:.2}%", s.used_pct),
                    );
                }
            }

            let live = self.publish_live(&s, status);

            if tty {
                let eff = self.effective();
                let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
                let logs = self.shared.recent_logs(40);
                let hist: Vec<f64> = self.history.iter().copied().collect();
                let frame = ui::render(&ui::FrameInput {
                    live: &live,
                    history: &hist,
                    logs: &logs,
                    show_title: eff.show_title,
                    show_header: eff.show_header,
                    clean_mode: eff.clean_mode,
                    show_graph: eff.show_graph,
                    cleaner_name: if self.cleaner.uses_external() {
                        self.config.cleanmem_path.clone()
                    } else {
                        "native".to_string()
                    },
                    growl: if live.notifier {
                        format!("{}:{}", self.config.growl_host, self.config.growl_port)
                    } else {
                        "off".to_string()
                    },
                    web: if self.config.web_enabled {
                        format!("http://{}:{}", self.config.web_host, self.config.web_port)
                    } else {
                        "off".to_string()
                    },
                    width: w as usize,
                    height: h as usize,
                });
                let resized = (w, h) != last_size;
                if resized || frame != last_frame {
                    let mut out = std::io::stdout().lock();
                    if resized {
                        let _ = out.write_all(b"\x1b[2J");
                        last_size = (w, h);
                    }
                    let _ = out.write_all(frame.as_bytes());
                    let _ = out.flush();
                    last_frame = frame;
                }
            }

            // Sleep until the next tick, waking immediately for commands.
            let deadline = tick + Duration::from_millis(self.config.refresh_interval_ms);
            let now = Instant::now();
            if now < deadline {
                match self.rx.recv_timeout(deadline - now) {
                    Ok(cmd) => self.handle_cmd(cmd, s.used_pct),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => {
                        thread::sleep(deadline.saturating_duration_since(Instant::now()));
                    }
                }
            }
        }
    }
}

impl Default for MemoryMonitor {
    fn default() -> Self {
        Self::new()
    }
}
