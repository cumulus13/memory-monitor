# Deployment

Memory Monitor is a single static-ish binary plus a config file. When stdout is not a terminal it prints plain log lines (no escape codes), which suits service managers.

> **Set the password first.** A service has no terminal to show the first-run password, so run `memory-monitor -c <config> --set-password` once before enabling it. (If you skip this, the generated password is written to the service log — `journalctl -u memory-monitor | grep -A2 "generated web password"` — and nowhere else.)

## Linux (systemd)

```bash
sudo install -m 0755 memory-monitor /usr/local/bin/
sudo mkdir -p /etc/memory-monitor
sudo memory-monitor -c /etc/memory-monitor/config.ini --set-password   # creates the file too
sudo install -m 0644 contrib/memory-monitor.service /etc/systemd/system/
```

In `/etc/memory-monitor/config.ini` point the database at the state directory:

```ini
[Web]
db_path = /var/lib/memory-monitor/memory-monitor.db
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now memory-monitor
journalctl -u memory-monitor -f
```

The unit runs as root so `drop_caches` works. If you do not need the cache drop you can run it as an unprivileged user (add `User=`/`Group=` and make the config and state directories writable by that user); cleanups then only trim the monitor's own heap.

### Alpine Linux (OpenRC)

Use the `-musl` archive. Create `/etc/init.d/memory-monitor`:

```sh
#!/sbin/openrc-run
name="memory-monitor"
command="/usr/local/bin/memory-monitor"
command_args="--config /etc/memory-monitor/config.ini"
command_background=true
pidfile="/run/${RC_SVCNAME}.pid"
output_log="/var/log/memory-monitor.log"
error_log="/var/log/memory-monitor.log"
depend() { need net; }
```

```sh
chmod +x /etc/init.d/memory-monitor
memory-monitor -c /etc/memory-monitor/config.ini --set-password
rc-update add memory-monitor default && rc-service memory-monitor start
```

## macOS (launchd)

```bash
sudo install -m 0755 memory-monitor /usr/local/bin/
sudo mkdir -p "/Library/Application Support/memory-monitor"
sudo memory-monitor -c "/Library/Application Support/memory-monitor/config.ini" --set-password
sudo cp contrib/io.github.cumulus13.memory-monitor.plist /Library/LaunchDaemons/
sudo launchctl bootstrap system /Library/LaunchDaemons/io.github.cumulus13.memory-monitor.plist
```

## Windows

Run elevated PowerShell with [`contrib/windows-task.ps1`](../contrib/windows-task.ps1) (edit the paths first). It registers a Scheduled Task that starts at boot as SYSTEM with highest privileges and restarts on failure. Any service wrapper such as NSSM works the same way: executable `memory-monitor.exe`, arguments `--config C:\ProgramData\memory-monitor\config.ini`.

Allow the port in the Windows firewall only if you bind to a non-loopback address.

## Remote access with HTTPS

The dashboard speaks plain HTTP and listens on `127.0.0.1` by default. For remote access keep that default and put a TLS reverse proxy in front:

- Caddy: [`contrib/Caddyfile`](../contrib/Caddyfile) (automatic certificates)
- nginx: [`contrib/nginx.conf`](../contrib/nginx.conf)

Requirements for any proxy:
1. forward the original `Host` header (the dashboard rejects writes whose `Origin` does not match `Host`),
2. do **not** buffer `/api/live` (server-sent events) and allow a long read timeout,
3. consider extra protection (VPN, SSO, IP allow-list) — see [Security](security.md).

Binding directly to `0.0.0.0` is possible (`host = 0.0.0.0`) but sends the password and session cookie in clear text on your network. Do not do that over untrusted networks.

## Prometheus & Grafana

Set `metrics_token`, then scrape `/metrics` with a bearer token ([HTTP API](api.md#prometheus)). Useful alert: `memory_monitor_used_percent > 95 for 10m`.

## Backups & maintenance

- Back up `config.ini` (contains the Growl password and the password hash — keep it private).
- The SQLite database is safe to copy while running (WAL mode); deleting it only loses history.
- Retention (`retention_days`) is enforced hourly; use *Clear history* in Settings to wipe everything.

## Upgrading

Replace the binary and restart. Config files from 0.1.x keep working: the new `[Display]` and `[Web]` sections are filled with defaults, and the database schema is created automatically.


## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)
