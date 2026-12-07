# Getting started

1. **Install** the binary ([Installation](installation.md)).
2. **Run it**:

   ```bash
   memory-monitor
   ```

   On the very first start it
   - creates a `config.ini` with defaults,
   - starts the web dashboard on `http://127.0.0.1:8787`,
   - generates a random password for the user `admin`, **prints it once** and stores only its Argon2id hash.

   Copy the password, press Enter, and the live terminal view appears.

3. **Open the dashboard** at <http://127.0.0.1:8787> and sign in as `admin`.
4. **Pick a threshold** — Settings → *Cleanup threshold*. Memory at or above this percentage triggers a cleanup. Changes apply immediately (hot reload).
5. **Elevate for full cleanup** (optional but recommended): run as Administrator (Windows) or with `sudo` (Linux/macOS). See [Cleanup engine](cleanup-engine.md).
6. **Optional:** enable Growl notifications — [Notifications](notifications.md).
7. **Run it in the background** as a service — [Deployment](deployment.md).

## Handy variations

```bash
memory-monitor --clean                 # gauge only
memory-monitor --no-title --no-header  # hide banner and header block
memory-monitor --no-web                # terminal only
memory-monitor --port 9000             # different dashboard port for this run
memory-monitor --set-password          # change the dashboard password and exit
memory-monitor -c /etc/memory-monitor/config.ini
```

## Forgot the password?

```bash
memory-monitor --set-password
```

This edits the config file directly; a running instance picks up the new hash within about a second.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)