# Installation

## Prebuilt binaries (recommended)

Every [GitHub release](https://github.com/cumulus13/memory-monitor/releases) contains archives for:

| Platform | Archive |
|----------|---------|
| Linux x86_64 | `memory-monitor-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux arm64 | `memory-monitor-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| Linux x86_64, **static (musl)** | `memory-monitor-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux arm64, **static (musl)** | `memory-monitor-<version>-aarch64-unknown-linux-musl.tar.gz` |
| Windows x86_64 | `memory-monitor-<version>-x86_64-pc-windows-msvc.zip` |
| macOS Apple Silicon | `memory-monitor-<version>-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `memory-monitor-<version>-x86_64-apple-darwin.tar.gz` |

Each archive contains the binary, `README.md`, `LICENSE`, `CHANGELOG.md`, `config.ini.example`, `memory-monitor.png` (Growl icon), `docs/` and `contrib/` (service files).

Verify the download with the `SHA256SUMS` file attached to the release:

```bash
sha256sum -c SHA256SUMS --ignore-missing          # Linux
shasum -a 256 -c SHA256SUMS --ignore-missing      # macOS
```
```powershell
Get-FileHash .\memory-monitor-*.zip -Algorithm SHA256   # compare with SHA256SUMS
```

### Which Linux build?

- **Debian, Ubuntu, Fedora, Arch, …** (glibc): the `-gnu` archive.
- **Alpine, or any other musl-based distro, containers, or very old glibc**: use the `-musl` archive. It is fully static and has no runtime dependencies.

Using the `-gnu` build on Alpine fails with errors such as `Error relocating …: __res_init: symbol not found` / `fcntl64: symbol not found`. Switch to the `-musl` archive (or install `gcompat`, which is a less reliable workaround).

### Linux / macOS

```bash
tar xzf memory-monitor-*.tar.gz
sudo install -m 0755 memory-monitor-*/memory-monitor /usr/local/bin/
memory-monitor --version
```

macOS may quarantine downloaded binaries: `xattr -d com.apple.quarantine /usr/local/bin/memory-monitor`.

### Windows

Unzip, then run `memory-monitor.exe` from a terminal (**run it as Administrator** for the full cleanup — see [Cleanup engine](cleanup-engine.md)). Add the folder to `PATH` if you want to start it from anywhere.

## From crates.io

```bash
cargo install memory-monitor --locked
```

## From source

```bash
git clone https://github.com/cumulus13/memory-monitor
cd memory-monitor
cargo build --release --locked
./target/release/memory-monitor --version
```

### Requirements

| | |
|---|---|
| Rust | **1.89 or newer** (checked in CI) |
| C compiler | needed once, to build the bundled SQLite (`gcc`/`clang` on Linux/macOS, MSVC Build Tools on Windows) |
| Runtime | no external dependencies; Growl is optional |

## Where files live

| File | Location |
|------|----------|
| `config.ini` | first match of the [search order](configuration.md#where-the-config-file-is-found); created with defaults if none exists |
| History database | `db_path` (relative paths are resolved **next to the config file**) |

## Uninstall

Delete the binary, the config file and the database file. Nothing else is installed or modified on your system.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)
