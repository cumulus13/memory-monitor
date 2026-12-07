# Configuration reference

Configuration is a plain INI file. Every key is optional — missing keys fall back to the defaults below, and out-of-range values from a hand-edited file are clamped to the nearest valid value instead of stopping the program.

## Where the config file is found

With no `--config` flag, the first existing file is used, searching these directories in order:

1. the directory of the executable
2. the current working directory
3. platform directories
   - **Windows:** `%APPDATA%\memory-monitor`, `%PROGRAMDATA%\memory-monitor`
   - **Linux:** `$XDG_CONFIG_HOME/memory-monitor` (default `~/.config/memory-monitor`), `/etc/memory-monitor`
   - **macOS:** `~/Library/Application Support/memory-monitor`, `/Library/Application Support/memory-monitor`

Accepted file names: `config.ini`, `memory-monitor.ini`, `memory_monitor.ini`, `<exe-name>.ini`, `<exe-name>.conf`, `<exe-name>_config.ini`.

If nothing is found a default `config.ini` is created next to the executable (or in the platform directory when that is read-only). `-c/--config <file>` always wins and is created if missing.

## Hot reload

The file's modification time is checked on every refresh tick. When it changes, the new values are applied **without restarting**:

| Applied live | Needs a restart |
|--------------|-----------------|
| threshold, check interval, cooldown | `[Web] enabled`, `host`, `port`, `db_path` |
| cleaner path, Growl settings (reconnects in the background) | `[Display] alt_screen` |
| all other `[Display]` options, refresh interval | |
| history interval, retention, session lifetime, username, password hash, metrics token | |

Settings saved from the web UI go through the same path. A reload is recorded as a `config` event. Command-line display flags (`--clean`, `--no-title`, …) keep precedence over the file for the whole run.

> The web UI rewrites the file in a canonical form (with comments). Hand-written comments are not preserved when you save from the UI.

## `[Settings]`

| Key | Default | Range | Description |
|-----|---------|-------|-------------|
| `threshold` | `98.0` | 1 – 100 | Memory usage (%) that triggers an automatic cleanup. Status turns *warning* within 5 points below it. |
| `check_interval` | `60` | 1 – 86400 | Seconds between threshold checks. (Sampling, display and history are independent of this.) |
| `cooldown` | `30` | 0 – 86400 | Minimum seconds between two **automatic** cleanups. |
| `cleanmem_path` | `cleanmem.exe` | — | Optional external cleaner. If the file does not exist (or the value is empty) the built-in native engine is used. |
| `icon_path` | `memory-monitor.png` | — | Icon sent with Growl notifications. Looked up as given, next to the executable, then in the working directory. |

## `[Growl]`

| Key | Default | Description |
|-----|---------|-------------|
| `host` | `localhost` | GNTP server host |
| `port` | `23053` | GNTP port (1 – 65535) |
| `password` | *(empty)* | GNTP password, if the receiver requires one. Write-only in the web UI. |
| `app_name` | `Memory Monitor` | Application name shown by Growl |

## `[Display]`

| Key | Default | Description |
|-----|---------|-------------|
| `show_title` | `true` | Show the title banner |
| `show_header` | `true` | Show the header block (rules + settings summary) |
| `clean_mode` | `false` | Gauge only — hides title, header and activity log |
| `show_graph` | `true` | Show the history graph (when the terminal is tall enough) |
| `alt_screen` | `true` | Draw in the terminal's alternate screen; your scrollback is restored on exit |
| `refresh_interval_ms` | `1000` | Terminal/live refresh in milliseconds (100 – 60000). 250 looks very smooth. |

Booleans accept `true/false`, `yes/no`, `on/off`, `1/0`.

## `[Web]`

| Key | Default | Description |
|-----|---------|-------------|
| `enabled` | `true` | Start the dashboard |
| `host` | `127.0.0.1` | Bind address. `0.0.0.0` exposes it to the network — see [Security](security.md) |
| `port` | `8787` | Port (1 – 65535) |
| `username` | `admin` | Login name (1 – 64 characters) |
| `password_hash` | *(generated)* | Argon2id PHC string. Never write a plain password here — use `--set-password` or the web UI |
| `session_ttl` | `86400` | Session lifetime in seconds (≥ 60) |
| `history_interval` | `5` | Seconds between samples stored in the database (1 – 3600) |
| `retention_days` | `30` | Samples and events older than this are deleted hourly (1 – 3650) |
| `db_path` | `memory-monitor.db` | SQLite file. Relative paths are resolved **next to the config file**. `:memory:` keeps history in RAM only |
| `metrics_token` | *(empty)* | Bearer token that lets Prometheus scrape `/metrics` without a login |

## Complete example

See [`config.ini.example`](../config.ini.example).

## Validation

The web UI and API reject invalid values with an explanatory error (nothing is written). Values containing line breaks are rejected, and `#`/`;` are not allowed in the username because they start INI comments.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)