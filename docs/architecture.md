# Architecture

## Overview

```mermaid
flowchart LR
    subgraph proc[memory-monitor process]
        direction TB
        M[Monitor thread<br/>sample · check · render]
        W[Web thread<br/>tokio + axum]
        C[Cleanup worker<br/>short-lived thread]
        G[Growl worker<br/>short-lived thread]
        S[(Shared state<br/>config · live · logs · sessions)]
        D[(SQLite<br/>samples · events)]
    end
    T[Terminal]:::ext
    B[Browser]:::ext
    F[[config.ini]]:::ext
    N[Growl / GNTP]:::ext
    P[Prometheus]:::ext

    M -- frame --> T
    M <--> S
    W <--> S
    M -- samples, events --> D
    W -- queries --> D
    B <-- HTTP · SSE --> W
    P -- /metrics --> W
    W -- Cmd: clean · reload · test --> M
    M -- spawn --> C
    C -- CleanDone --> M
    M -- spawn --> G --> N
    F <-- mtime poll / save --> M
    W -- save --> F

    classDef ext fill:#eef,stroke:#88a,color:#223
```

## Modules

| Module | Responsibility |
|--------|----------------|
| `main.rs` | CLI parsing, first-run password, starts the web server, Ctrl+C / SIGTERM handler |
| `monitor.rs` | The loop: sample → events → history → threshold check → render → wait for the next tick or a command |
| `ui.rs` | Pure frame composition (`render`) and terminal setup/restore. No I/O during composition, so it is unit-testable |
| `state.rs` | `Shared` (config, live snapshot, log ring, sessions, command channel), `Cmd`, `Overrides` |
| `config.rs` | INI load / save / validate, config discovery, the web-facing `ConfigDto` |
| `db.rs` | SQLite storage, down-sampling, statistics, retention |
| `web.rs` | axum router, auth, security headers, JSON/SSE/CSV/Prometheus endpoints |
| `auth.rs` | Argon2id hashing, tokens, constant-time compare |
| `cleaner.rs` | Native per-OS cleanup + external cleaner |
| `notification.rs` | GNTP connect (with probe timeout) and send; never prints |
| `web/index.html` | The whole dashboard (inline CSS/JS, no dependencies), embedded with `include_str!` |

## Threads and ownership

- **Monitor thread** owns the `System` handle, the notifier slot and all timers. It is the only writer of the live snapshot.
- **Web thread** runs a small tokio runtime (2 workers). Blocking work (SQLite, Argon2, process listing) goes through `spawn_blocking`.
- The two sides talk through `Arc<Shared>` and an `mpsc` channel of `Cmd` values. The monitor waits for the next tick with `recv_timeout`, so a command (e.g. *clean now*) wakes it immediately.
- Anything slow — cleanup, Growl connect/send — runs on a short-lived worker thread and reports back as a `Cmd` or an event. The render loop never blocks on I/O.

## One tick

```mermaid
flowchart TD
    A[tick start] --> B{config file<br/>mtime changed?}
    B -- yes --> B1[load · compare · apply · 'config' event]
    B -- no --> C
    B1 --> C[sample memory · swap · CPU]
    C --> D{status changed?}
    D -- to critical / back to ok --> D1['alert' event]
    D -- no --> E
    D1 --> E[push to graph buffer]
    E --> F{history_interval<br/>elapsed?}
    F -- yes --> F1[insert sample]
    F -- no --> G
    F1 --> G{check_interval elapsed?}
    G -- yes and ≥ threshold and cooled down --> G1[spawn cleanup worker]
    G -- no --> H
    G1 --> H{verify due?}
    H -- yes --> H1[store 'after' usage on the clean event]
    H -- no --> I
    H1 --> I[publish live snapshot]
    I --> J[render + write frame if changed]
    J --> K[wait for deadline or command]
    K --> A
```

## Login flow

```mermaid
sequenceDiagram
    participant B as Browser
    participant W as Web
    participant S as Shared
    B->>W: POST /api/login {user, password}
    W->>S: check per-IP failure counter
    W->>W: Argon2id verify (blocking pool)
    alt valid
        W->>S: store session (token, expiry)
        W-->>B: 200 + Set-Cookie mm_session
        B->>W: GET /api/live (cookie)
        W-->>B: SSE stream
    else invalid
        W->>S: count failure, 'auth' warn event
        W-->>B: 401 (429 after 5)
    end
```

## Status model

```mermaid
stateDiagram-v2
    [*] --> ok
    ok --> warning: usage ≥ threshold − 5
    warning --> critical: usage ≥ threshold
    critical --> warning: usage drops below threshold
    warning --> ok: usage < threshold − 5
    critical --> ok: big drop (cleanup)
```

Entering `critical` records an `alert` warning; leaving it for `ok` records an informational `alert`.

## Data

```
samples(ts PK, used_pct, used, total, swap_used, swap_total, cpu_pct)
events (id PK, ts, kind, level, before_pct, after_pct, success, method, message)
```

SQLite runs in WAL mode. History queries are bucketed in SQL (`GROUP BY ts/bucket`) so a 30-day chart stays ~400 points regardless of the sampling rate. Percentiles use `ORDER BY … LIMIT 1 OFFSET`, and the hour-of-day chart groups by `((ts + tz) / 3600) % 24`.

## Design decisions

- **One binary, no runtime dependencies** — the UI is embedded, SQLite is bundled.
- **Config file is the source of truth** — the web UI edits the same file the user can edit; both paths converge through one reload routine.
- **Display flags are overrides, not config** — `--clean` never gets persisted by an unrelated save from the web UI.
- **Terminal output is composed, not streamed** — makes flicker-free updates and unit tests possible.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)