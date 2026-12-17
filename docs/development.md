# Development

## Prerequisites

Rust 1.89+ (stable recommended), a C compiler, and — for the web UI sanity check — Node.js (any recent version).

```bash
git clone https://github.com/cumulus13/memory-monitor && cd memory-monitor
cargo run -- --config ./dev.ini --no-title
```

## Everyday commands

```bash
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked          # unit + web smoke test
cargo doc --no-deps --open
```

The web smoke test (`tests/web_smoke.rs`) starts the real server on a free port with an in-memory database and exercises login, session cookies, protected endpoints, config validation and save, CSRF rejection and logout over plain HTTP.

## Working on the dashboard

`web/index.html` is a single file embedded with `include_str!`. Rebuild (`cargo run`) to see changes. Rules enforced by CI:

- the inline script must parse (`node --check`),
- no externally loaded resources (`src="http…"`, `<link href="http…">`, `url(http…)`, `@import` are rejected) — the CSP only allows same-origin; plain `<a href>` links are fine,
- escape every server-provided string with `esc()` before putting it in `innerHTML`.

Handy trick for a quick manual run without a password prompt: `memory-monitor -c ./dev.ini --set-password devpassword`.

## Project layout

```
src/            Rust sources (see Architecture)
web/index.html  Dashboard
tests/          Integration tests
examples/       Library usage
docs/           This documentation
contrib/        systemd, launchd, Windows task, Caddy, nginx
scripts/        Release helper scripts
.github/        Workflows, Dependabot, issue / PR templates
```

## Continuous integration

| Workflow | Triggers | Does |
|----------|----------|------|
| `ci.yml` | push, PR | rustfmt, clippy (`-D warnings`), rustdoc (`-D warnings`), web UI sanity, tests on **Linux x64/arm64, Windows, macOS arm64 and macOS Intel**, MSRV 1.89 check |
| `security.yml` | weekly, `Cargo.*` changes | `cargo audit` |
| `release.yml` | tag `vX.Y.Z`, manual | builds release archives for seven targets (incl. static musl), publishes a GitHub release, optionally publishes to crates.io |
| Dependabot | weekly | updates Actions and Cargo dependencies (grouped) |

Runner notes: the Intel macOS job uses **`macos-15-intel`** (the old `macos-13` image has been retired by GitHub) and Apple Silicon uses `macos-latest` / `macos-15`. GitHub has announced the end of Intel macOS runners after the macOS 15 image is retired (Fall 2027); when that happens, drop the `x86_64-apple-darwin` entries from `ci.yml` and `release.yml` (or cross-compile from Apple Silicon with `--target x86_64-apple-darwin`).

Lint workflows locally with [actionlint](https://github.com/rhysd/actionlint): `actionlint -config-file .github/actionlint.yaml`.

## Releasing

1. Update the version in `Cargo.toml` **and** `VERSION`, run `cargo build` so `Cargo.lock` follows.
2. Move the *Unreleased* notes in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading — the release page body is taken from that section.
3. Commit, then tag and push:
   ```bash
   git tag vX.Y.Z && git push origin main vX.Y.Z
   ```
4. The `Release` workflow checks that the tag equals the `Cargo.toml` version, builds and tests all targets, attaches the archives plus `SHA256SUMS`, and marks tags containing `-` (e.g. `v0.3.0-rc.1`) as pre-releases.
5. *(Optional)* crates.io: add the repository secret `CARGO_REGISTRY_TOKEN` and the repository variable `PUBLISH_CRATES=true`; stable tags are then published automatically.

To rehearse: *Actions → Release → Run workflow* with **dry_run** — it builds every target and uploads the archives as workflow artifacts without creating a release.

## Pinning actions

Workflows use major version tags (`actions/checkout@v7`, …) and Dependabot proposes updates weekly. If your policy requires it, replace tags with full commit SHAs — Dependabot understands both.

## Code style

- Keep the terminal path free of `println!` while the UI is active: report through `Shared::log` / `Shared::event`.
- Never block the monitor loop: spawn a thread for anything that touches the network or takes more than a few milliseconds.
- New config options need: a field + default in `MonitorConfig`, parsing in `load_from_path`, output in `to_ini_string`, validation, the web DTO (if editable), the Settings schema in `web/index.html`, and documentation in `docs/configuration.md`.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)
