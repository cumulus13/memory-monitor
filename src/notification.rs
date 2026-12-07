// File: src/notification.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-05-06
// Description:
// License: MIT

use gntp::{GntpClient, NotificationType, Resource};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

pub struct GntpNotifier {
    client: GntpClient,
    host: String,
    port: u16,
}

unsafe impl Send for GntpNotifier {}
unsafe impl Sync for GntpNotifier {}

impl GntpNotifier {
    /// Create and register a notifier. Returns `Err(reason)` when Growl is unreachable.
    /// Never prints: callers decide how to report the outcome (important for the TUI).
    pub fn connect(
        host: &str,
        port: u16,
        password: &str,
        app_name: &str,
        icon_path: &str,
    ) -> Result<Self, String> {
        // Step 1: TCP reachability probe with a hard 1 second timeout.
        // GntpClient has no timeout of its own, so never hand it an unreachable host.
        let addr_str = format!("{}:{}", host, port);
        let addr = addr_str
            .to_socket_addrs()
            .map_err(|e| format!("DNS error for {} ({})", addr_str, e))?
            .next()
            .ok_or_else(|| format!("could not resolve {}", addr_str))?;

        TcpStream::connect_timeout(&addr, Duration::from_secs(1))
            .map_err(|e| format!("Growl not reachable at {} ({})", addr_str, e))?;

        // Step 2: build the client (no network I/O yet).
        let icon = Self::find_icon(icon_path);

        let mut client = if password.is_empty() {
            GntpClient::new(app_name).with_host(host).with_port(port)
        } else {
            GntpClient::new(app_name)
                .with_host(host)
                .with_port(port)
                .with_password(password)
        };

        let icon_found = icon.is_some();
        if let Some(ref icon_res) = icon {
            client = client.with_icon(icon_res.clone());
        }

        // Step 3: register (the port is known to be open).
        let mut notification =
            NotificationType::new("Memory Alert").with_display_name("Memory Alert");
        if let Some(icon_res) = icon {
            notification = notification.with_icon(icon_res);
        }

        match client.register(vec![notification]) {
            Ok(_) => {
                let _ = icon_found;
                Ok(GntpNotifier {
                    client,
                    host: host.to_string(),
                    port,
                })
            }
            Err(e) => Err(format!("GNTP registration failed: {:?}", e)),
        }
    }

    /// Verbose constructor kept for backwards compatibility with the 0.1.x API.
    pub fn new(
        host: &str,
        port: u16,
        password: &str,
        app_name: &str,
        icon_path: &str,
    ) -> Option<Self> {
        let mut stdout = StandardStream::stdout(ColorChoice::Always);
        match Self::connect(host, port, password, app_name, icon_path) {
            Ok(n) => {
                stdout
                    .set_color(ColorSpec::new().set_fg(Some(Color::Green)))
                    .ok();
                println!("  ✅ GNTP found — Growl notifications enabled");
                stdout.reset().ok();
                Some(n)
            }
            Err(e) => {
                stdout
                    .set_color(ColorSpec::new().set_fg(Some(Color::Yellow)))
                    .ok();
                println!("  ⚠️  {} — notifications disabled", e);
                stdout.reset().ok();
                None
            }
        }
    }

    fn find_icon(icon_path: &str) -> Option<Resource> {
        if icon_path.is_empty() {
            return None;
        }
        if let Ok(icon) = Resource::from_file(icon_path) {
            return Some(icon);
        }
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                if let Ok(icon) = Resource::from_file(exe_dir.join(icon_path)) {
                    return Some(icon);
                }
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            if let Ok(icon) = Resource::from_file(cwd.join(icon_path)) {
                return Some(icon);
            }
        }
        None
    }

    /// Send a notification. Never prints: the caller decides how to report the result.
    pub fn notify(&self, title: &str, message: &str, _priority: i8) -> Result<(), String> {
        self.client
            .notify("Memory Alert", title, message)
            .map(|_| ())
            .map_err(|e| {
                format!(
                    "Growl notification to {}:{} failed: {:?}",
                    self.host, self.port, e
                )
            })
    }
}
