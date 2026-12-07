//! File: src/config.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Date: 2026-05-06
//! Description: Configuration loading, saving and validation (INI).
//! License: MIT

use configparser::ini::Ini;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorConfig {
    // [Settings]
    pub threshold: f64,
    pub check_interval: u64,
    pub cleanmem_path: String,
    pub icon_path: String,
    /// Minimum seconds between two automatic cleanups.
    pub cooldown: u64,

    // [Growl]
    pub growl_host: String,
    pub growl_port: u16,
    pub growl_password: String,
    pub growl_app_name: String,

    // [Display]
    pub show_title: bool,
    pub show_header: bool,
    /// Clean mode hides title, header and the activity log: only the live gauge remains.
    pub clean_mode: bool,
    pub show_graph: bool,
    pub alt_screen: bool,
    /// Terminal / live refresh rate in milliseconds.
    pub refresh_interval_ms: u64,

    // [Web]
    pub web_enabled: bool,
    pub web_host: String,
    pub web_port: u16,
    pub web_username: String,
    pub web_password_hash: String,
    pub web_session_ttl: u64,
    pub web_history_interval: u64,
    pub web_retention_days: u64,
    pub web_db_path: String,
    pub web_metrics_token: String,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        MonitorConfig {
            threshold: 98.0,
            check_interval: 60,
            cleanmem_path: "cleanmem.exe".to_string(),
            icon_path: "memory-monitor.png".to_string(),
            cooldown: 30,
            growl_host: "localhost".to_string(),
            growl_port: 23053,
            growl_password: String::new(),
            growl_app_name: "Memory Monitor".to_string(),
            show_title: true,
            show_header: true,
            clean_mode: false,
            show_graph: true,
            alt_screen: true,
            refresh_interval_ms: 1000,
            web_enabled: true,
            web_host: "127.0.0.1".to_string(),
            web_port: 8787,
            web_username: "admin".to_string(),
            web_password_hash: String::new(),
            web_session_ttl: 86_400,
            web_history_interval: 5,
            web_retention_days: 30,
            web_db_path: "memory-monitor.db".to_string(),
            web_metrics_token: String::new(),
        }
    }
}

/// Editable subset of the configuration exposed through the web API.
/// Secrets are write-only: `growl_password` / `web_password_hash` are never returned.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigDto {
    pub threshold: f64,
    pub check_interval: u64,
    pub cleanmem_path: String,
    pub icon_path: String,
    pub cooldown: u64,
    pub growl_host: String,
    pub growl_port: u16,
    #[serde(default)]
    pub growl_password: Option<String>,
    pub growl_app_name: String,
    pub show_title: bool,
    pub show_header: bool,
    pub clean_mode: bool,
    pub show_graph: bool,
    pub alt_screen: bool,
    pub refresh_interval_ms: u64,
    pub web_enabled: bool,
    pub web_host: String,
    pub web_port: u16,
    pub web_username: String,
    pub web_session_ttl: u64,
    pub web_history_interval: u64,
    pub web_retention_days: u64,
    pub web_db_path: String,
    #[serde(default)]
    pub web_metrics_token: Option<String>,
}

impl MonitorConfig {
    pub fn to_dto(&self) -> ConfigDto {
        ConfigDto {
            threshold: self.threshold,
            check_interval: self.check_interval,
            cleanmem_path: self.cleanmem_path.clone(),
            icon_path: self.icon_path.clone(),
            cooldown: self.cooldown,
            growl_host: self.growl_host.clone(),
            growl_port: self.growl_port,
            growl_password: None,
            growl_app_name: self.growl_app_name.clone(),
            show_title: self.show_title,
            show_header: self.show_header,
            clean_mode: self.clean_mode,
            show_graph: self.show_graph,
            alt_screen: self.alt_screen,
            refresh_interval_ms: self.refresh_interval_ms,
            web_enabled: self.web_enabled,
            web_host: self.web_host.clone(),
            web_port: self.web_port,
            web_username: self.web_username.clone(),
            web_session_ttl: self.web_session_ttl,
            web_history_interval: self.web_history_interval,
            web_retention_days: self.web_retention_days,
            web_db_path: self.web_db_path.clone(),
            web_metrics_token: None,
        }
    }

    /// Apply a DTO on top of `self`. Secrets are only replaced when provided.
    pub fn apply_dto(&self, d: &ConfigDto) -> Result<MonitorConfig, String> {
        let mut c = self.clone();
        c.threshold = d.threshold;
        c.check_interval = d.check_interval;
        c.cleanmem_path = d.cleanmem_path.trim().to_string();
        c.icon_path = d.icon_path.trim().to_string();
        c.cooldown = d.cooldown;
        c.growl_host = d.growl_host.trim().to_string();
        c.growl_port = d.growl_port;
        if let Some(p) = &d.growl_password {
            c.growl_password = p.clone();
        }
        c.growl_app_name = d.growl_app_name.trim().to_string();
        c.show_title = d.show_title;
        c.show_header = d.show_header;
        c.clean_mode = d.clean_mode;
        c.show_graph = d.show_graph;
        c.alt_screen = d.alt_screen;
        c.refresh_interval_ms = d.refresh_interval_ms;
        c.web_enabled = d.web_enabled;
        c.web_host = d.web_host.trim().to_string();
        c.web_port = d.web_port;
        c.web_username = d.web_username.trim().to_string();
        c.web_session_ttl = d.web_session_ttl;
        c.web_history_interval = d.web_history_interval;
        c.web_retention_days = d.web_retention_days;
        c.web_db_path = d.web_db_path.trim().to_string();
        if let Some(t) = &d.web_metrics_token {
            c.web_metrics_token = t.trim().to_string();
        }
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(1.0..=100.0).contains(&self.threshold) {
            return Err("threshold must be between 1 and 100".into());
        }
        if self.check_interval == 0 || self.check_interval > 86_400 {
            return Err("check_interval must be between 1 and 86400 seconds".into());
        }
        if self.cooldown > 86_400 {
            return Err("cooldown must be at most 86400 seconds".into());
        }
        if !(100..=60_000).contains(&self.refresh_interval_ms) {
            return Err("refresh_interval_ms must be between 100 and 60000".into());
        }
        if self.growl_port == 0 {
            return Err("growl port must be 1-65535".into());
        }
        if self.web_port == 0 {
            return Err("web port must be 1-65535".into());
        }
        if self.web_host.is_empty() {
            return Err("web host must not be empty".into());
        }
        if self.web_username.is_empty() || self.web_username.len() > 64 {
            return Err("web username must be 1-64 characters".into());
        }
        if self
            .web_username
            .chars()
            .any(|c| c.is_control() || c == '#' || c == ';')
        {
            return Err("web username contains invalid characters".into());
        }
        if self.web_session_ttl < 60 {
            return Err("web session_ttl must be at least 60 seconds".into());
        }
        if self.web_history_interval == 0 || self.web_history_interval > 3600 {
            return Err("history_interval must be between 1 and 3600 seconds".into());
        }
        if self.web_retention_days == 0 || self.web_retention_days > 3650 {
            return Err("retention_days must be between 1 and 3650".into());
        }
        for (name, v) in [
            ("cleanmem_path", &self.cleanmem_path),
            ("growl_password", &self.growl_password),
            ("growl_host", &self.growl_host),
            ("growl_app_name", &self.growl_app_name),
            ("web_db_path", &self.web_db_path),
            ("web_metrics_token", &self.web_metrics_token),
        ] {
            if v.chars().any(|c| c == '\n' || c == '\r') {
                return Err(format!("{} must not contain line breaks", name));
            }
        }
        Ok(())
    }

    /// Whether anything the web server binds to / logs in with changed.
    pub fn web_bind_changed(&self, other: &MonitorConfig) -> bool {
        self.web_enabled != other.web_enabled
            || self.web_host != other.web_host
            || self.web_port != other.web_port
            || self.web_db_path != other.web_db_path
    }

    pub fn growl_changed(&self, other: &MonitorConfig) -> bool {
        self.growl_host != other.growl_host
            || self.growl_port != other.growl_port
            || self.growl_password != other.growl_password
            || self.growl_app_name != other.growl_app_name
            || self.icon_path != other.icon_path
    }

    /// Serialize to INI text (with explanatory comments).
    pub fn to_ini_string(&self) -> String {
        let b = |v: bool| if v { "true" } else { "false" };
        let mut s = String::new();
        s.push_str("[Settings]\n");
        s.push_str("# Memory usage percentage that triggers cleanup\n");
        s.push_str(&format!("threshold = {}\n", self.threshold));
        s.push_str("# Seconds between threshold checks\n");
        s.push_str(&format!("check_interval = {}\n", self.check_interval));
        s.push_str("# Minimum seconds between two automatic cleanups\n");
        s.push_str(&format!("cooldown = {}\n", self.cooldown));
        s.push_str("# Optional external cleaner; leave empty for the built-in native engine\n");
        s.push_str(&format!("cleanmem_path = {}\n", self.cleanmem_path));
        s.push_str(&format!("icon_path = {}\n\n", self.icon_path));

        s.push_str("[Growl]\n");
        s.push_str(&format!("host = {}\n", self.growl_host));
        s.push_str(&format!("port = {}\n", self.growl_port));
        s.push_str(&format!("password = {}\n", self.growl_password));
        s.push_str(&format!("app_name = {}\n\n", self.growl_app_name));

        s.push_str("[Display]\n");
        s.push_str("# Show the application title banner\n");
        s.push_str(&format!("show_title = {}\n", b(self.show_title)));
        s.push_str("# Show the header block (separators + configuration summary)\n");
        s.push_str(&format!("show_header = {}\n", b(self.show_header)));
        s.push_str("# Clean mode: hide title, header and activity log - gauge only\n");
        s.push_str(&format!("clean_mode = {}\n", b(self.clean_mode)));
        s.push_str(&format!("show_graph = {}\n", b(self.show_graph)));
        s.push_str("# Render in the terminal alternate screen (restores your terminal on exit)\n");
        s.push_str(&format!("alt_screen = {}\n", b(self.alt_screen)));
        s.push_str("# Terminal / live refresh interval in milliseconds\n");
        s.push_str(&format!(
            "refresh_interval_ms = {}\n\n",
            self.refresh_interval_ms
        ));

        s.push_str("[Web]\n");
        s.push_str(&format!("enabled = {}\n", b(self.web_enabled)));
        s.push_str(
            "# Bind 127.0.0.1 for local only; 0.0.0.0 exposes the dashboard to the network\n",
        );
        s.push_str(&format!("host = {}\n", self.web_host));
        s.push_str(&format!("port = {}\n", self.web_port));
        s.push_str(&format!("username = {}\n", self.web_username));
        s.push_str("# Argon2 hash. Set it with: memory-monitor --set-password\n");
        s.push_str(&format!("password_hash = {}\n", self.web_password_hash));
        s.push_str(&format!("session_ttl = {}\n", self.web_session_ttl));
        s.push_str("# Seconds between samples stored in the history database\n");
        s.push_str(&format!(
            "history_interval = {}\n",
            self.web_history_interval
        ));
        s.push_str(&format!("retention_days = {}\n", self.web_retention_days));
        s.push_str(&format!("db_path = {}\n", self.web_db_path));
        s.push_str(
            "# Optional bearer token that allows GET /metrics (Prometheus) without a login\n",
        );
        s.push_str(&format!("metrics_token = {}\n", self.web_metrics_token));
        s
    }

    /// Atomically write the configuration to `path`.
    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let tmp = path.with_extension("ini.tmp");
        std::fs::write(&tmp, self.to_ini_string())?;
        std::fs::rename(&tmp, path)
    }

    /// Get candidate config filenames to search for
    fn get_candidate_filenames() -> Vec<String> {
        let mut candidates = vec![
            "config.ini".to_string(),
            "memory-monitor.ini".to_string(),
            "memory_monitor.ini".to_string(),
        ];

        // Add exe name based candidates
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_name) = exe_path.file_stem().and_then(|n| n.to_str()) {
                candidates.push(format!("{}.ini", exe_name));
                candidates.push(format!("{}.conf", exe_name));
                candidates.push(format!("{}_config.ini", exe_name));
            }
        }

        candidates
    }

    /// Get candidate search directories in priority order
    fn get_search_dirs() -> Vec<PathBuf> {
        let mut dirs = Vec::new();

        // 1. Executable directory (highest priority)
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                dirs.push(exe_dir.to_path_buf());
            }
        }

        // 2. Current working directory
        if let Ok(cwd) = std::env::current_dir() {
            dirs.push(cwd);
        }

        // 3. Platform-specific config directories
        #[cfg(target_os = "windows")]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                dirs.push(Path::new(&appdata).join("memory-monitor"));
            }
            if let Ok(programdata) = std::env::var("PROGRAMDATA") {
                dirs.push(Path::new(&programdata).join("memory-monitor"));
            }
        }

        #[cfg(target_os = "linux")]
        {
            let xdg_config = std::env::var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|_| {
                    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/user".to_string());
                    Path::new(&home).join(".config")
                });
            dirs.push(xdg_config.join("memory-monitor"));
            dirs.push(PathBuf::from("/etc/memory-monitor"));
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(home) = std::env::var("HOME") {
                dirs.push(
                    Path::new(&home)
                        .join("Library")
                        .join("Application Support")
                        .join("memory-monitor"),
                );
            }
            dirs.push(PathBuf::from("/Library/Application Support/memory-monitor"));
        }

        dirs
    }

    /// Find config file by searching through directories and candidate filenames
    fn find_config_file() -> Option<PathBuf> {
        let dirs = Self::get_search_dirs();
        let filenames = Self::get_candidate_filenames();

        for dir in &dirs {
            for filename in &filenames {
                let config_path = dir.join(filename);
                if config_path.exists() {
                    return Some(config_path);
                }
            }
        }

        None
    }

    /// Get the path where default config should be created
    #[allow(unreachable_code)]
    fn get_default_config_path() -> PathBuf {
        let exe_name = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_stem().and_then(|n| n.to_str()).map(String::from))
            .unwrap_or_else(|| "memory-monitor".to_string());

        // Prefer exe directory
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                if let Ok(metadata) = std::fs::metadata(exe_dir) {
                    if !metadata.permissions().readonly() {
                        return exe_dir.join("config.ini");
                    }
                }
            }
        }

        // Fallback to platform-specific
        #[cfg(target_os = "windows")]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                let dir = Path::new(&appdata).join(&exe_name);
                std::fs::create_dir_all(&dir).ok();
                return dir.join("config.ini");
            }
        }

        #[cfg(target_os = "linux")]
        {
            let xdg_config = std::env::var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|_| {
                    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/user".to_string());
                    Path::new(&home).join(".config")
                });

            let dir = xdg_config.join(&exe_name);
            std::fs::create_dir_all(&dir).ok();
            return dir.join("config.ini");
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(home) = std::env::var("HOME") {
                let dir = Path::new(&home)
                    .join("Library")
                    .join("Application Support")
                    .join(&exe_name);
                std::fs::create_dir_all(&dir).ok();
                return dir.join("config.ini");
            }
        }

        // Last fallback
        PathBuf::from("config.ini")
    }

    /// Load configuration; kept for backwards compatibility.
    pub fn load(config_file: &str) -> Self {
        Self::load_with_path(config_file).0
    }

    /// Load configuration and return the path it was read from.
    pub fn load_with_path(config_file: &str) -> (Self, PathBuf) {
        // If user specified an explicit file, use that (creating it when missing)
        if config_file != "config.ini" || Path::new(config_file).is_absolute() {
            let explicit_path = PathBuf::from(config_file);
            if !explicit_path.exists() {
                Self::create_default_at_path(&explicit_path);
            }
            return (Self::load_from_path(&explicit_path), explicit_path);
        }

        let config_path = Self::find_config_file().unwrap_or_else(Self::get_default_config_path);
        if !config_path.exists() {
            Self::create_default_at_path(&config_path);
        }
        (Self::load_from_path(&config_path), config_path)
    }

    pub fn load_from_path(path: &Path) -> Self {
        let mut ini = Ini::new();
        ini.load(path).unwrap_or_default();
        let d = MonitorConfig::default();

        let s = |sec: &str, key: &str, def: &str| -> String {
            ini.get(sec, key)
                .map(|v| v.trim().to_string())
                .unwrap_or_else(|| def.to_string())
        };
        let boolean = |sec: &str, key: &str, def: bool| -> bool {
            match ini.get(sec, key).map(|v| v.trim().to_ascii_lowercase()) {
                Some(v) if ["1", "true", "yes", "on"].contains(&v.as_str()) => true,
                Some(v) if ["0", "false", "no", "off"].contains(&v.as_str()) => false,
                _ => def,
            }
        };
        fn num<T: std::str::FromStr>(ini: &Ini, sec: &str, key: &str, def: T) -> T {
            ini.get(sec, key)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(def)
        }

        let cfg = MonitorConfig {
            threshold: num(&ini, "Settings", "threshold", d.threshold),
            check_interval: num(&ini, "Settings", "check_interval", d.check_interval),
            cleanmem_path: s("Settings", "cleanmem_path", &d.cleanmem_path),
            icon_path: s("Settings", "icon_path", &d.icon_path),
            cooldown: num(&ini, "Settings", "cooldown", d.cooldown),
            growl_host: s("Growl", "host", &d.growl_host),
            growl_port: num(&ini, "Growl", "port", d.growl_port),
            growl_password: s("Growl", "password", ""),
            growl_app_name: s("Growl", "app_name", &d.growl_app_name),
            show_title: boolean("Display", "show_title", d.show_title),
            show_header: boolean("Display", "show_header", d.show_header),
            clean_mode: boolean("Display", "clean_mode", d.clean_mode),
            show_graph: boolean("Display", "show_graph", d.show_graph),
            alt_screen: boolean("Display", "alt_screen", d.alt_screen),
            refresh_interval_ms: num(
                &ini,
                "Display",
                "refresh_interval_ms",
                d.refresh_interval_ms,
            ),
            web_enabled: boolean("Web", "enabled", d.web_enabled),
            web_host: s("Web", "host", &d.web_host),
            web_port: num(&ini, "Web", "port", d.web_port),
            web_username: s("Web", "username", &d.web_username),
            web_password_hash: s("Web", "password_hash", ""),
            web_session_ttl: num(&ini, "Web", "session_ttl", d.web_session_ttl),
            web_history_interval: num(&ini, "Web", "history_interval", d.web_history_interval),
            web_retention_days: num(&ini, "Web", "retention_days", d.web_retention_days),
            web_db_path: s("Web", "db_path", &d.web_db_path),
            web_metrics_token: s("Web", "metrics_token", ""),
        };
        cfg.sanitized()
    }

    /// Clamp out-of-range values from a hand-edited file instead of refusing to run.
    pub fn sanitized(mut self) -> Self {
        let d = MonitorConfig::default();
        if !(1.0..=100.0).contains(&self.threshold) {
            self.threshold = d.threshold;
        }
        self.check_interval = self.check_interval.clamp(1, 86_400);
        self.cooldown = self.cooldown.min(86_400);
        self.refresh_interval_ms = self.refresh_interval_ms.clamp(100, 60_000);
        if self.growl_port == 0 {
            self.growl_port = d.growl_port;
        }
        if self.web_port == 0 {
            self.web_port = d.web_port;
        }
        self.web_session_ttl = self.web_session_ttl.max(60);
        self.web_history_interval = self.web_history_interval.clamp(1, 3600);
        self.web_retention_days = self.web_retention_days.clamp(1, 3650);
        if self.web_username.is_empty() {
            self.web_username = d.web_username;
        }
        if self.web_host.is_empty() {
            self.web_host = d.web_host;
        }
        self
    }

    fn create_default_at_path(path: &Path) {
        match MonitorConfig::default().save_to_path(path) {
            Ok(_) => println!("✅ Created default config file: {}", path.display()),
            Err(e) => eprintln!("⚠️  Could not create config file {}: {}", path.display(), e),
        }
    }
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_default_config() {
        let config = MonitorConfig::default();
        assert_eq!(config.threshold, 98.0);
        assert_eq!(config.check_interval, 60);
        assert_eq!(config.icon_path, "memory-monitor.png");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_candidate_filenames() {
        let candidates = MonitorConfig::get_candidate_filenames();
        assert!(candidates.contains(&"config.ini".to_string()));
        assert!(candidates.contains(&"memory-monitor.ini".to_string()));
        assert!(candidates.contains(&"memory_monitor.ini".to_string()));
    }

    #[test]
    fn test_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("c.ini");
        let mut c = MonitorConfig::default();
        c.threshold = 77.5;
        c.clean_mode = true;
        c.show_title = false;
        c.web_port = 9999;
        c.web_password_hash = "$argon2id$v=19$m=19456,t=2,p=1$abc$def".into();
        c.growl_password = "secret".into();
        c.save_to_path(&path).unwrap();
        let loaded = MonitorConfig::load_from_path(&path);
        assert_eq!(loaded, c);
    }

    #[test]
    fn test_missing_sections_use_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("old.ini");
        std::fs::write(
            &path,
            "[Settings]\nthreshold = 85.0\ncheck_interval = 10\n[Growl]\nport = 23053\n",
        )
        .unwrap();
        let c = MonitorConfig::load_from_path(&path);
        assert_eq!(c.threshold, 85.0);
        assert_eq!(c.check_interval, 10);
        assert!(c.show_title && c.show_header && !c.clean_mode);
        assert_eq!(c.web_port, 8787);
    }

    #[test]
    fn test_validate_rejects_bad_values() {
        let mut c = MonitorConfig::default();
        c.threshold = 0.0;
        assert!(c.validate().is_err());
        let mut c = MonitorConfig::default();
        c.refresh_interval_ms = 10;
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_dto_keeps_secrets() {
        let mut c = MonitorConfig::default();
        c.growl_password = "keep".into();
        let mut d = c.to_dto();
        assert!(d.growl_password.is_none());
        d.threshold = 50.0;
        let n = c.apply_dto(&d).unwrap();
        assert_eq!(n.growl_password, "keep");
        assert_eq!(n.threshold, 50.0);
    }
}
