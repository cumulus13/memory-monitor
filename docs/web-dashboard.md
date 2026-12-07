# Web dashboard

Open `http://<host>:<port>` (default <http://127.0.0.1:8787>). The whole UI is a single embedded page: no CDN, no external fonts, no telemetry. It works offline and follows your system light/dark preference (toggle in the top bar; the choice is remembered in the browser).

## Signing in

Username and password come from `[Web] username` and `password_hash`. See [Getting started](getting-started.md) for the first-run password. After five failed attempts from one address the login is blocked for five minutes. Sessions last `session_ttl` seconds and are lost when the monitor restarts.

## Pages

### Dashboard
- **Gauge** — animated ring with the current usage, a tick at the threshold and the status (OK / WARNING / CRITICAL).
- **Live chart** — the last 15 minutes, fed by a server-sent-events stream (`/api/live`) and seeded from stored history.
- **Cards** — CPU, swap, threshold and time to the next check, last cleanup and its result, Growl state, uptime.
- **Clean now** — runs a cleanup immediately (asks for confirmation).
- **Test notification** — sends a Growl test; the result appears under Events.
- Recent events and the top memory-hungry processes.

### History
Pick 15 m, 1 h, 6 h, 24 h, 7 d or 30 d. The line is the average, the shaded band is min–max inside each bucket. Options: auto-scale the Y axis, overlay CPU, export the range as CSV. Hover for exact values. Long ranges are down-sampled on the server (≈400 points).

### Statistics
For 1 h – 30 d: average, median, minimum, peak (with timestamp), 95th/99th percentile, share of time above the threshold, average CPU, number of cleanups and their success rate, average and best memory freed, alerts, sample count, and a **usage-by-hour-of-day** chart in your local time (bars reaching the threshold turn red).

### Processes
Top 10 / 25 / 50 / 100 processes by memory, sortable, refreshed every 4 s. Per-process CPU needs two samples, so it reads 0 on the very first refresh.

### Events
Filterable, paged log: `clean` (with *before → after* usage; the *after* value is filled in ~30 s after the cleanup), `alert` (threshold crossed / back to normal), `notify` (Growl results), `config` (reloads), `auth` (logins, failures, password changes) and `start`.

### Settings
Every option from [Configuration](configuration.md) as a form, grouped by section.
- **Save & apply** writes `config.ini` and applies it immediately; options that need a restart carry a *restart* badge.
- **Reload from file** re-reads the file (useful after editing it by hand).
- **Test Growl**, and **Clear history…** (deletes all samples and events, with confirmation).
- Secrets (Growl password, metrics token) are write-only: the field shows whether a value is set; leave it empty to keep it or press **Clear** to remove it.
- A banner explains when command-line flags override display options.

### Account
Change the password (current password required, at least 8 characters; other sessions are signed out) and sign out.

## Keyboard & accessibility
Everything is reachable with Tab/Shift-Tab, focus rings are visible, dialogs are native `<dialog>` elements and animations are disabled with *prefers-reduced-motion*.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)