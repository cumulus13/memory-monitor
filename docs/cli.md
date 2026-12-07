# Command line

```
memory-monitor [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `-c, --config <FILE>` | Use this config file (created with defaults if missing). `--config=FILE` also works. A bare `config.ini` means “use the normal search”; write `./config.ini` to force the current directory. |
| `--clean` / `--no-clean` | Force clean mode on / off |
| `--title` / `--no-title` | Force the title banner on / off |
| `--header` / `--no-header` | Force the header block on / off |
| `--no-web` | Do not start the web dashboard (this run only) |
| `--host <HOST>` | Web bind address (this run only) |
| `--port <PORT>` | Web port (this run only) |
| `--set-password [PW]` | Set the dashboard password and exit. Prompts (hidden input, with confirmation) when `PW` is omitted |
| `-V, --version` | Print the version |
| `-h, --help` | Print help |

## Precedence

- **Display flags** (`--clean`, `--title`, `--header` and their negations) override the `[Display]` section for the whole run, even after hot reloads. The Settings page shows a notice while a flag is active.
- **`--no-web`, `--host`, `--port`** only affect the current process; they are not written to the file unless you save the web settings (which would persist the effective values).
- Everything else comes from the config file.

## Exit

`Ctrl+C` (SIGINT) or SIGTERM stops the monitor, restores the terminal (cursor, alternate screen) and exits with code 0. `--set-password` exits 0 on success, 1 on error. Usage errors exit with 2.

## Examples

```bash
memory-monitor --clean --no-web                  # minimal terminal gauge
memory-monitor --no-header                       # keep the title, drop the header block
memory-monitor -c ./prod.ini --port 9100
memory-monitor --set-password 'correct horse battery'   # non-interactive (visible in shell history!)
```

> Prefer the interactive `--set-password` prompt: a password given as an argument ends up in your shell history and the process list.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)