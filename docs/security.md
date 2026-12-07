# Security

## Model

Memory Monitor often runs with elevated privileges (to drop caches / purge memory). The web dashboard therefore matters: anyone who can sign in can trigger cleanups, read process names, and change settings such as the external cleaner path. Treat dashboard access like administrative access to the host.

## Built-in protections

| Area | Measure |
|------|---------|
| Passwords | Argon2id (random salt) in the config file; never returned by the API; minimum 8 characters when changed through the UI/CLI |
| First run | A random 16-character password is generated; the dashboard is never open without one |
| Sessions | 256-bit random token from the OS CSPRNG, `HttpOnly`, `SameSite=Strict`, server-side expiry (`session_ttl`); held in memory (restart = everyone signed out); changing the password signs out all other sessions |
| Brute force | 5 failed logins per client address per 5 minutes, then `429` with `Retry-After`. Every failure is logged as an `auth` event |
| CSRF | `SameSite=Strict` cookie, JSON-only bodies, and writes with a mismatching `Origin`/`Host` are rejected (`403`) |
| Browser hardening | `Content-Security-Policy` (same-origin only, no framing), `X-Content-Type-Options`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store` on API responses |
| Output encoding | All server-provided text (process names, messages) is HTML-escaped in the UI |
| Secrets | Growl password and metrics token are write-only through the API; the config file is written atomically |
| Network | Binds to `127.0.0.1` by default |
| Supply chain | No external scripts, fonts or CDNs; CI runs `cargo audit` weekly and Dependabot keeps dependencies and actions current |

## Hardening checklist

- [ ] Keep `host = 127.0.0.1`; expose through a TLS reverse proxy only if needed ([Deployment](deployment.md#remote-access-with-https)).
- [ ] Restrict the config file: `chmod 600 config.ini` (Linux/macOS) or an ACL for administrators only (Windows).
- [ ] Use a long unique password; rotate with `memory-monitor --set-password`.
- [ ] Set a strong `metrics_token` if Prometheus scrapes remotely, and rotate it when people leave.
- [ ] Prefer a VPN / SSO / IP allow-list in front of the dashboard on shared networks.
- [ ] Review `auth` events regularly (Events → *auth*).
- [ ] Do not set `cleanmem_path` to a location writable by untrusted users — it is executed with the monitor's privileges.

## Known limitations

- **No built-in TLS.** The session cookie is not marked `Secure` because the server itself speaks HTTP; a TLS-terminating proxy should add that (or at least serve over HTTPS only).
- **Login throttling is per peer address.** Behind a reverse proxy every client appears as the proxy's address, so one attacker can lock out everyone for five minutes. Do your own rate limiting at the proxy if this matters.
- **Single user.** One username/password; no roles or audit of individual actions beyond the event log.
- **Sessions are in memory** and are not shared between instances.

## Reporting a vulnerability

See [SECURITY.md](../SECURITY.md). Please do not open public issues for security problems.
