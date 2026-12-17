# Troubleshooting & FAQ

## The dashboard

**I lost the password.** Run `memory-monitor --set-password` (add `-c <file>` if the config is not in the default place).

**“authentication required” right after logging in.** Cookies are `SameSite=Strict`. Open the dashboard directly (not inside an iframe or via a different host name than the one you logged in with). Behind a proxy, forward the `Host` header.

**“cross-origin request rejected”.** A write came with an `Origin` that does not match `Host`. Typical cause: a proxy that rewrites `Host`. Use `proxy_set_header Host $host;` (nginx) or Caddy's default behaviour.

**The live chart does not move behind a proxy.** The `/api/live` stream is being buffered. See `contrib/nginx.conf` / `contrib/Caddyfile`.

**“too many attempts, retry in N s”.** Five failed logins from one address. Wait, or restart the monitor (counters are in memory). Behind a proxy all users share one address — see [Security](security.md#known-limitations).

**Port already in use.** `Web dashboard disabled: cannot bind 127.0.0.1:8787` — change `[Web] port` or use `--port`. The terminal monitor keeps running.

**Changing host/port/db_path in Settings has no effect.** These need a restart (marked with a *restart* badge).

**History is empty.** Samples are stored while the monitor runs, every `history_interval` seconds. If the database could not be opened, a warning is printed at startup and history is kept in memory only.

## Cleanup

**“partial/failed” with a privilege tip.** Run as Administrator (Windows) or with `sudo` (Linux/macOS) — see [Cleanup engine](cleanup-engine.md).

**Memory goes straight back up after a cleanup.** Caches refill by design; that is normal. Raise the threshold, or increase `cooldown`.

**It never cleans.** Check that the threshold is below the actual usage and that `check_interval` has elapsed; the *Next check* card and the activity log show timing. The percentage is computed by the `sysinfo` crate (used ÷ total), so it can differ slightly from what `top`, Task Manager or Activity Monitor report.

## Terminal

**Garbled box characters or emoji.** Use a UTF-8 terminal and a font with emoji support, or hide the decorations: `--no-title --no-header` or `--clean`.

**Colours show as `←[91m` on old Windows consoles.** Use Windows Terminal or Windows 10+ conhost with virtual terminal support.

**The screen is not restored after a crash.** Run `reset`, or `printf '\e[?1049l\e[?25h'`.

**Nothing is drawn when piped.** Intentional: without a terminal the program prints plain log lines (see [Terminal UI](terminal-ui.md#non-interactive-output)).

## Notifications

**`Growl not reachable at host:port`.** The receiver is not running, listens elsewhere, or a firewall blocks it. Test with `nc -vz host 23053`. Use Settings → *Test Growl* to retry after fixing it.

**Registration failed.** Check the GNTP password and that the receiver allows applications from this machine.

## Running the binary

**`Error relocating …: __res_init: symbol not found` / `fcntl64: symbol not found` (Alpine).** You are running the glibc (`-gnu`) build on a musl system. Download the `-musl` archive instead ([Installation](installation.md#which-linux-build)).

**`unknown option: …`.** Options start with two dashes: `memory-monitor --set-password`. (`set-password` without dashes is accepted as a shortcut.)

## Build

**`linker`/`cc` not found while building.** Install a C toolchain (`build-essential`, Xcode command line tools, or MSVC Build Tools) — the bundled SQLite needs one.

**`rustc 1.xx is not supported`.** Update Rust to 1.89 or newer (`rustup update`).

## Reporting a bug

Include `memory-monitor --version`, your OS, the relevant (secret-free) config, and the activity log or the *Events* page. Use the [issue template](https://github.com/cumulus13/memory-monitor/issues/new/choose).

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)
