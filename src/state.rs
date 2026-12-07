//! File: src/state.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Description: State shared between the monitor loop, the terminal UI and the web server.
//! License: MIT

use crate::config::MonitorConfig;
use crate::db::Db;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

pub fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Commands sent to the monitor thread.
#[derive(Debug, Clone)]
pub enum Cmd {
    /// Run a cleanup now; the string says who asked for it ("web", "manual", ...).
    CleanNow(String),
    Reload,
    TestNotify,
    /// Internal: a cleanup finished on its worker thread.
    CleanDone {
        before: f64,
        success: bool,
        method: String,
        detail: String,
        source: String,
    },
}

/// Command-line overrides (take precedence over the config file for display flags).
#[derive(Debug, Clone, Default)]
pub struct Overrides {
    pub show_title: Option<bool>,
    pub show_header: Option<bool>,
    pub clean_mode: Option<bool>,
}

impl Overrides {
    pub fn apply(&self, mut c: MonitorConfig) -> MonitorConfig {
        if let Some(v) = self.show_title {
            c.show_title = v;
        }
        if let Some(v) = self.show_header {
            c.show_header = v;
        }
        if let Some(v) = self.clean_mode {
            c.clean_mode = v;
        }
        c
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Live {
    pub ts: i64,
    pub used_pct: f64,
    pub used: u64,
    pub total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub cpu_pct: f64,
    pub status: &'static str,
    pub threshold: f64,
    pub check_interval: u64,
    pub next_check_in: u64,
    pub last_clean_ts: Option<i64>,
    pub last_clean_ok: Option<bool>,
    pub cleaning: bool,
    pub notifier: bool,
    pub notifier_error: String,
    pub uptime: u64,
    pub started_ts: i64,
    pub hostname: String,
    pub os: String,
    pub refresh_ms: u64,
    pub version: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogLine {
    pub ts: i64,
    pub level: String,
    pub message: String,
}

pub struct Session {
    pub user: String,
    pub expires: i64,
    pub ip: String,
}

pub struct Shared {
    pub config: RwLock<MonitorConfig>,
    pub config_path: PathBuf,
    pub overrides: Overrides,
    pub live: RwLock<Live>,
    pub db: Arc<Db>,
    pub cmd_tx: Mutex<Sender<Cmd>>,
    pub logs: Mutex<VecDeque<LogLine>>,
    pub started: Instant,
    pub sessions: Mutex<HashMap<String, Session>>,
    /// ip -> (failed attempts, window start ts)
    pub login_fails: Mutex<HashMap<String, (u32, i64)>>,
    /// When stdout is not a terminal, log lines are printed as plain text.
    pub plain_log: AtomicBool,
}

impl Shared {
    pub fn new(
        config: MonitorConfig,
        config_path: PathBuf,
        overrides: Overrides,
        db: Arc<Db>,
        cmd_tx: Sender<Cmd>,
    ) -> Arc<Shared> {
        let live = Live {
            ts: now_ts(),
            used_pct: 0.0,
            used: 0,
            total: 0,
            swap_used: 0,
            swap_total: 0,
            cpu_pct: 0.0,
            status: "ok",
            threshold: config.threshold,
            check_interval: config.check_interval,
            next_check_in: config.check_interval,
            last_clean_ts: None,
            last_clean_ok: None,
            cleaning: false,
            notifier: false,
            notifier_error: String::new(),
            uptime: 0,
            started_ts: now_ts(),
            hostname: String::new(),
            os: String::new(),
            refresh_ms: config.refresh_interval_ms,
            version: env!("CARGO_PKG_VERSION"),
        };
        Arc::new(Shared {
            config: RwLock::new(config),
            config_path,
            overrides,
            live: RwLock::new(live),
            db,
            cmd_tx: Mutex::new(cmd_tx),
            logs: Mutex::new(VecDeque::with_capacity(256)),
            started: Instant::now(),
            sessions: Mutex::new(HashMap::new()),
            login_fails: Mutex::new(HashMap::new()),
            plain_log: AtomicBool::new(false),
        })
    }

    pub fn config(&self) -> MonitorConfig {
        self.config
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn live(&self) -> Live {
        self.live.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn send(&self, cmd: Cmd) {
        if let Ok(tx) = self.cmd_tx.lock() {
            let _ = tx.send(cmd);
        }
    }

    /// Push a line to the in-memory ring buffer shown in the terminal UI.
    pub fn log(&self, level: &str, message: impl Into<String>) {
        let message: String = message.into();
        if self.plain_log.load(Ordering::Relaxed) {
            println!(
                "[{}] {:<5} {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                level.to_uppercase(),
                message
            );
        }
        let mut l = self.logs.lock().unwrap_or_else(|e| e.into_inner());
        if l.len() >= 200 {
            l.pop_front();
        }
        l.push_back(LogLine {
            ts: now_ts(),
            level: level.to_string(),
            message,
        });
    }

    pub fn recent_logs(&self, n: usize) -> Vec<LogLine> {
        let l = self.logs.lock().unwrap_or_else(|e| e.into_inner());
        l.iter()
            .rev()
            .take(n)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    /// Record an event in the database and the terminal log. Returns the DB id when stored.
    #[allow(clippy::too_many_arguments)]
    pub fn event(
        &self,
        kind: &str,
        level: &str,
        before: Option<f64>,
        after: Option<f64>,
        success: Option<bool>,
        method: &str,
        message: &str,
    ) -> Option<i64> {
        self.log(level, message.to_string());
        self.db
            .insert_event(
                now_ts(),
                kind,
                level,
                before,
                after,
                success,
                method,
                message,
            )
            .ok()
    }

    /// Persist a new configuration to disk, publish it and wake the monitor.
    pub fn save_config(&self, new_cfg: MonitorConfig) -> Result<(), String> {
        new_cfg.validate()?;
        new_cfg
            .save_to_path(&self.config_path)
            .map_err(|e| format!("cannot write {}: {}", self.config_path.display(), e))?;
        *self.config.write().unwrap_or_else(|e| e.into_inner()) = new_cfg;
        self.send(Cmd::Reload);
        Ok(())
    }
}
