# 🚀 Memory Monitor & Auto-Cleaner

[![Crates.io](https://img.shields.io/crates/v/memory-monitor.svg)](https://crates.io/crates/memory-monitor)
[![Documentation](https://docs.rs/memory-monitor/badge.svg)](https://docs.rs/memory-monitor)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-blue.svg)](https://www.rust-lang.org/)
[![CI](https://github.com/cumulus13/memory-monitor/actions/workflows/ci.yml/badge.svg)](https://github.com/cumulus13/memory-monitor/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/cumulus13/memory-monitor?logo=github&logoColor=white)](https://github.com/cumulus13/memory-monitor/releases)
[![Release Workflow](https://img.shields.io/github/actions/workflow/status/cumulus13/memory-monitor/release.yml?logo=github&label=release)](https://github.com/cumulus13/memory-monitor/actions/workflows/release.yml)

A high-performance memory monitoring daemon with automatic cleanup and Growl/GNTP notification support. Written in Rust for maximum reliability and minimal resource usage.

## ✨ Features

- 🔍 **Real-time Memory Monitoring** — Track system memory usage with configurable thresholds
- 🧹 **Automatic Memory Cleanup** — Built-in native OS cleanup engine; no external tools required
- 🌍 **Multi-Platform** — Native cleanup strategies for Windows, Linux, and macOS
- 🔔 **Growl Notifications** — Desktop alerts via GNTP protocol
- 🎨 **Smooth Terminal UI** — flicker-free in-place refresh, smooth gauge, live graph, activity log
- 🧼 **Display modes** — show/hide title, show/hide header, or **clean mode** (gauge only)
- 🌐 **Web management dashboard** — login, live view, history, statistics, events, top processes, hot-reload config, light/dark theme
- 📈 **History in SQLite** — retention, CSV export, Prometheus `/metrics`
- ⚙️ **Highly Configurable** — All settings adjustable via `config.ini`
- 🚀 **Minimal Footprint** — Written in Rust for optimal performance
- 🔒 **Production Ready** — Error handling, graceful shutdown, and comprehensive logging


<table align="center">
  <tr>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/000.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/000.png" width="250" alt="Screenshot 0"></a></td>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/007.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/007.png" width="250" alt="Screenshot 7"></a></td>
  </tr>
  <tr>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/001.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/001.png" width="250" alt="Screenshot 1"></a></td>
  </tr>
  <tr>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/003.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/003.png" width="250" alt="Screenshot 3"></a></td>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/004.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/004.png" width="250" alt="Screenshot 4"></a></td>
  </tr>
  <tr>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/005.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/005.png" width="500" alt="Screenshot 5"></a></td>
    <td><a href="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/006.png" target="_blank"><img src="https://raw.githubusercontent.com/licface15/images/refs/heads/main/memory-monitor/006.png" width="500" alt="Screenshot 6"></a></td>
  </tr>
</table>

## 📚 Documentation

Full documentation lives in [`docs/`](docs/README.md): [installation](docs/installation.md), [getting started](docs/getting-started.md), [configuration reference](docs/configuration.md), [CLI](docs/cli.md), [terminal UI](docs/terminal-ui.md), [web dashboard](docs/web-dashboard.md), [HTTP API](docs/api.md), [cleanup engine](docs/cleanup-engine.md), [notifications](docs/notifications.md), [deployment](docs/deployment.md), [security](docs/security.md), [architecture](docs/architecture.md), [troubleshooting](docs/troubleshooting.md) and [development](docs/development.md).

## 📦 Installation

### Prebuilt binaries

Download the archive for your platform (Linux x64/arm64 glibc or static musl — use musl on Alpine —, Windows x64, macOS Apple Silicon/Intel) from the [Releases](https://github.com/cumulus13/memory-monitor/releases) page and verify it with `SHA256SUMS`.

### From Crates.io

```bash
cargo install memory-monitor
```

### From Source

```bash
git clone https://github.com/cumulus13/memory-monitor
cd memory-monitor
cargo build --release
# Binary at target/release/memory-monitor
```

## 🏃 Quick Start

1. **Run the monitor:**
```bash
memory-monitor
```

2. **On first run**, a `config.ini` is created with default settings:
```ini
[Settings]
threshold = 98.0
check_interval = 60
cleanmem_path =

[Growl]
host = localhost
port = 23053
password =
app_name = Memory Monitor
```

3. **That's it.** No external tools needed — the built-in cleanup engine activates automatically.

## ⚙️ Configuration

### Command line

```
memory-monitor [OPTIONS]
  -c, --config <FILE>     Use this config file (created if missing)
      --clean / --no-clean        Clean mode: gauge only (no title, header, activity log)
      --title / --no-title        Show / hide the title banner
      --header / --no-header      Show / hide the header block
      --no-web                    Do not start the web dashboard
      --host <HOST> --port <N>    Web bind address / port for this run
      --set-password [PW]         Set the web password and exit
  -V, --version | -h, --help
```
Flags override the `[Display]` section for that run.

### config.ini

```ini
[Settings]
threshold = 98.0          # % that triggers cleanup
check_interval = 60       # seconds between threshold checks
cooldown = 30             # min seconds between automatic cleanups
cleanmem_path =           # optional external cleaner (empty = native engine)
icon_path = memory-monitor.png

[Growl]
host = localhost
port = 23053
password =
app_name = Memory Monitor

[Display]
show_title = true
show_header = true
clean_mode = false
show_graph = true
alt_screen = true         # use the terminal alternate screen
refresh_interval_ms = 1000   # lower = smoother (250 recommended)

[Web]
enabled = true
host = 127.0.0.1          # 0.0.0.0 exposes it to the network - use HTTPS in front
port = 8787
username = admin
password_hash =           # Argon2id; generated on first run
session_ttl = 86400
history_interval = 5      # seconds between stored samples
retention_days = 30
db_path = memory-monitor.db
metrics_token =           # optional bearer token for GET /metrics
```

**Hot reload:** edit the file (or use the web UI) and changes apply within about a second — threshold, intervals, display flags, Growl and cleaner settings. Only web host/port/database need a restart.

## 🌐 Web Dashboard

Open `http://127.0.0.1:8787`. On first run a random password is generated, printed once and stored hashed (Argon2id). Change it from the **Account** page or with `memory-monitor --set-password`.

| Page | What it does |
|------|--------------|
| Dashboard | Animated gauge, 15-minute live chart (SSE), CPU/swap/uptime, clean-now and Growl test buttons, recent events, top processes |
| History | 15m – 30d range chart with min/max band, optional CPU overlay, auto scale, CSV export |
| Statistics | avg / min / peak / p95 / p99, time above threshold, cleanup success rate, average memory freed, usage by hour of day |
| Processes | Top memory consumers, sortable, auto-refresh |
| Events | Cleanups (before → after), threshold alerts, notification results, config changes, logins |
| Settings | Every option as a form, saved to `config.ini` and applied live; reload from file; clear history |
| Account | Change password, sign out |

Security: Argon2id password hash, random 256-bit session cookie (`HttpOnly`, `SameSite=Strict`), login rate limit (5 failures / 5 min per IP), same-origin check on writes, strict CSP, no external assets or CDNs. Secrets are write-only through the API. Binds to `127.0.0.1` by default; if you expose it, put a TLS reverse proxy in front.

`GET /metrics` serves Prometheus gauges (session cookie or `Authorization: Bearer <metrics_token>`).

## 🧹 Memory Cleanup Engine

### Strategy Selection

The cleaner picks the best available strategy automatically:

1. **If `cleanmem_path` is set and the file exists** → runs the external binary (legacy / Windows-only tool support)
2. **Otherwise** → activates the built-in native OS engine (recommended)

No configuration change is needed when moving between platforms.

### Native Cleanup — How It Works Per Platform

#### 🪟 Windows

A three-stage pipeline that replicates what tools like CleanMem, RAMMap, and Process Hacker do internally — using only Win32/NT APIs (no WMI, no PowerShell, no shell commands):

| Stage | API | Effect | Requires |
|-------|-----|--------|----------|
| 1 | `EnumProcesses` + `EmptyWorkingSet` (psapi.dll) | Trims the working set of every accessible process, moving pages from active RAM into the Standby/Modified lists | Any user (system processes skipped silently) |
| 2 | `NtSetSystemInformation(MemoryFlushModifiedList)` (ntdll.dll) | Writes Modified-list pages to the pagefile, converting them to Standby pages | Administrator |
| 3 | `NtSetSystemInformation(MemoryPurgeStandbyList)` (ntdll.dll) | Converts Standby pages to **Free RAM** — the number you see go up in Task Manager | Administrator |

> **Tip:** Run as Administrator for full effect. Without it, Stage 1 still trims accessible process working sets.

#### 🐧 Linux

| Stage | Method | Effect | Requires |
|-------|--------|--------|----------|
| 1 | `sync(2)` syscall | Flushes dirty filesystem pages to disk, maximising what can be dropped | Any user |
| 2 | `echo 3 > /proc/sys/vm/drop_caches` | Drops pagecache + dentries + inodes (non-destructive — only clean pages are dropped) | root / `CAP_SYS_ADMIN` |
| Fallback | `malloc_trim(0)` | Returns the monitor's own free heap pages to the OS | Any user |

> **Tip:** Run with `sudo memory-monitor` for the full cache-drop effect.

#### 🍎 macOS

| Stage | Method | Effect | Requires |
|-------|--------|--------|----------|
| 1 | `/usr/bin/purge` | Flushes the disk buffer cache (Apple's built-in tool) | root |
| Fallback | `malloc_zone_pressure_relief(NULL, 0)` | Asks all malloc zones to return free pages to the kernel | Any user |

> **Tip:** Run with `sudo memory-monitor` so `purge` can flush the disk cache.

## 🔔 Notification System

### Visual Indicators

| Memory Usage | Color | Status |
|-------------|-------|--------|
| Below threshold − 5% | 🟢 Green | OK |
| Within 5% of threshold | 🟡 Yellow | WARNING |
| At or above threshold | 🔴 Red | CRITICAL |

### Desktop Notifications

The monitor supports GNTP (Growl Notification Transport Protocol) for desktop notifications:

- **Normal Priority (0)**: Successful cleanup notifications
- **Emergency Priority (2)**: Critical memory alerts when cleanup fails

## 📊 Usage Examples

### Basic Monitoring (native engine)
```bash
# Leave cleanmem_path empty in config.ini — native engine runs automatically
memory-monitor
```

### With Elevated Privileges (recommended for full cleanup)
```bash
# Linux / macOS
sudo memory-monitor

# Windows — run the terminal as Administrator, then:
memory-monitor
```

### Legacy External Tool
```ini
# config.ini — point to an existing binary to use it instead of the native engine
[Settings]
cleanmem_path = C:\Tools\cleanmem.exe
```

### Silent / Background Mode
```bash
# Linux / macOS
nohup sudo memory-monitor &

# Windows (run terminal as Administrator)
start /B memory-monitor
```

## 🔧 Platform Requirements

| Platform | Minimum Privilege | Full Cleanup Privilege |
|----------|------------------|----------------------|
| Windows | Standard user (Stage 1 only) | Administrator |
| Linux | Any user (malloc_trim only) | root / CAP_SYS_ADMIN |
| macOS | Any user (malloc zone relief only) | root (sudo) |

No external tools are required on any platform. `cleanmem.exe` remains supported for Windows users who already have it, but is fully optional.

## 📈 Performance

Memory Monitor is designed for minimal resource usage:

- **Memory footprint**: ~10–30 MB (including the web server)
- **CPU usage**: <1% at default 60 s interval
- **Binary size**: ~2–3 MB (release mode)

## 🛠️ Development

### Building
```bash
cargo build
cargo build --release  # Optimised build
```

### Testing
```bash
cargo test
cargo test -- --nocapture  # Show output
```

### Running Examples
```bash
cargo run --example basic
```

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

---

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)

---

## 🎯 Roadmap

- [x] Multi-platform native memory cleanup (Windows, Linux, macOS)
- [ ] Multiple threshold levels
- [ ] Email notifications
- [ ] Slack/Telegram integration
- [x] Prometheus metrics endpoint
- [x] Web UI dashboard
- [ ] Docker support

## ⚡ Changelog

### v0.2.5
- **add metric for musl**

### v0.2.0
- **Smooth refresh**: frames are composed in memory and overwritten in place (no full-screen clear per tick); sub-character gauge, live graph, separate `refresh_interval_ms`; cleanup runs on a worker thread so the UI never freezes; terminal restored on Ctrl+C / SIGTERM
- **Display options**: `show_title`, `show_header`, `clean_mode` (+ `--title/--header/--clean` flags)
- **Web management dashboard** (login, live, history, statistics, events, processes, settings, account; light/dark)
- **Hot reload** of `config.ini` (file watcher + web UI)
- SQLite history with retention, CSV export, Prometheus `/metrics`
- Cleaner and notifier no longer print to the terminal; results are logged as events

### v0.1.4 (2026-05-06)
- **Multi-platform native memory cleanup** — no external tools required
- Windows: `EmptyWorkingSet` + `NtSetSystemInformation` (MemoryFlushModifiedList + MemoryPurgeStandbyList) via psapi/ntdll
- Linux: `sync(2)` + `/proc/sys/vm/drop_caches=3` + `malloc_trim` fallback
- macOS: `/usr/bin/purge` + `malloc_zone_pressure_relief` fallback
- Auto-fallback: if `cleanmem_path` is unset or binary not found, native engine activates automatically
- `cleanmem_path` remains fully supported for legacy compatibility
- Added `libc` (Linux/macOS) and `windows-sys` (Windows) platform dependencies

### v0.1.3
- Config file search across multiple directories and candidate filenames
- Platform-specific config paths (APPDATA, XDG_CONFIG_HOME, ~/Library)

### v0.1.0 (2025-11-01)
- Initial release
- Basic memory monitoring
- CleanMem integration
- Growl/GNTP notifications
- Config file support

## 🙏 Acknowledgments

- [Growl](http://growl.info/) — Notification system
- [CleanMem](https://www.pcwintech.com/cleanmem) — Memory optimisation tool (optional, legacy)
- Rust community for excellent crates

---

**Made with ❤️ using Rust**

