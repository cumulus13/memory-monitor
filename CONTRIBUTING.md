# Contributing

Thanks for helping improve Memory Monitor! Bug reports, ideas and pull requests are all welcome.

## Ground rules

- Be kind — see the [Code of Conduct](CODE_OF_CONDUCT.md).
- Security problems go through [SECURITY.md](SECURITY.md), not public issues.
- Open an issue first for larger changes so we can agree on the approach.

## Setup

```bash
git clone https://github.com/<you>/memory-monitor && cd memory-monitor
cargo test --all-targets
```

Requires Rust 1.89+ and a C compiler. More in [docs/development.md](docs/development.md).

## Before you open a pull request

```bash
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

CI runs the same checks on Linux, Windows and macOS (Apple Silicon and Intel). Please also:

- add or update tests for behaviour changes,
- update `docs/` and `README.md` when options, flags or endpoints change,
- add a line under **Unreleased** in `CHANGELOG.md`,
- keep `web/index.html` self-contained (no CDNs, no external fonts) and escape server text with `esc()`,
- keep the monitor loop non-blocking (spawn a thread for slow work).

## Commit & PR style

Small, focused commits with a clear subject line (imperative mood, ≤ 72 chars). Explain *why* in the body when it is not obvious. Fill in the pull request template.

## Adding a configuration option

See “Code style” in [docs/development.md](docs/development.md#code-style) for the checklist (config struct, parsing, serialisation, validation, web DTO, Settings form, docs).

## License

By contributing you agree that your contributions are licensed under the [MIT License](LICENSE).
