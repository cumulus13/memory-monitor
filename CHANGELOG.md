# Changelog

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.2.11]

### Added
- Author footer (name, email, repository link) on the dashboard and login page.
- Static **musl** release builds (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`) that run on Alpine and other musl systems; musl build/test job in CI.
- `memory-monitor set-password` is accepted as a shortcut for `--set-password`.

### [0.2.10]
- macOS build failed: `libc::malloc_trim` is glibc-only. macOS now calls `malloc_zone_pressure_relief` (libSystem); on Linux `malloc_trim` is compiled only for glibc targets.

## [0.2.1]

### Fixed
- Doc test in `src/lib.rs` did not compile (`monitor` was not `mut`), which failed `cargo test` — and therefore every CI and release job — on all platforms.
- Security: updated dependencies flagged by `cargo audit` (`serde_json`, `crossbeam-epoch`, bundled SQLite via `rusqlite` 0.43, `anyhow`, `rustix`).

### Changed
- Minimum supported Rust version is now **1.89** (required by `rusqlite` 0.43 and `uuid`).
- Removed the redundant `homepage` key from `Cargo.toml`.

## [0.2.0]

### Added
- **Web management dashboard**: login, live view (server-sent events), history, statistics, events, top processes, settings, account; light/dark theme; no external assets.
- **Hot reload** of `config.ini` (file watcher and web UI); `[Display]` and `[Web]` sections.
- **Display options**: `show_title`, `show_header`, `clean_mode`, `show_graph`, `alt_screen`, `refresh_interval_ms`; CLI flags `--title/--no-title`, `--header/--no-header`, `--clean/--no-clean`.
- SQLite history with retention, CSV export, statistics (percentiles, hour-of-day, cleanup effectiveness) and Prometheus `/metrics`.
- Argon2id password hashing, first-run password generation, `--set-password`, login rate limiting, CSRF and security headers.
- CLI: `--config`, `--no-web`, `--host`, `--port`, `--version`, `--help`.
- GitHub Actions: CI on Linux (x64/arm64), Windows, macOS (arm64 and `macos-15-intel`), MSRV check, weekly `cargo audit`, release automation for five targets with checksums, Dependabot.
- Complete documentation under `docs/`, plus `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md` and service files in `contrib/`.

### Changed
- **Smooth terminal refresh**: frames are composed in memory and overwritten in place instead of clearing the screen every tick; eighth-block gauge; auto-scaled graph; terminal restored on Ctrl+C and SIGTERM.
- Cleanup runs on a worker thread and its result is verified ~30 s later without blocking (replaces the blocking sleep); new `cooldown` option.
- Cleaner and notifier no longer print to the terminal; results are logged as events. `GntpNotifier::notify` now returns `Result`, `MemoryCleaner::clean` returns `CleanOutcome`.
- Minimum supported Rust version is now **1.85**.

### Fixed
- Non-terminal output (services, pipes) no longer contains escape sequences.

## [0.1.5]
- Maintenance release.

## [0.1.4] - 2026-05-06
- **Multi-platform native memory cleanup** — no external tools required.
- Windows: `EmptyWorkingSet` + `NtSetSystemInformation` (MemoryFlushModifiedList + MemoryPurgeStandbyList).
- Linux: `sync(2)` + `/proc/sys/vm/drop_caches=3` + `malloc_trim` fallback.
- macOS: `/usr/bin/purge` + `malloc_trim` / `malloc_zone_pressure_relief` fallback.
- Automatic fallback: the native engine is used when `cleanmem_path` is unset or the binary is missing; `cleanmem_path` remains supported.

## [0.1.0] – [0.1.3]
- Initial releases: memory monitoring, threshold-based cleanup with an external tool, Growl/GNTP notifications, colour terminal output.

[0.2.11]: https://github.com/cumulus13/memory-monitor/compare/v0.2.4...HEAD
[0.2.2]: https://github.com/cumulus13/memory-monitor/releases/tag/v0.2.2
[0.2.1]: https://github.com/cumulus13/memory-monitor/releases/tag/v0.2.1
[0.2.0]: https://github.com/cumulus13/memory-monitor/releases/tag/v0.2.0
