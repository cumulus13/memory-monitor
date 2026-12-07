# Notifications (Growl / GNTP)

Memory Monitor can send desktop notifications through any GNTP (Growl Notification Transport Protocol) receiver (Growl for Windows, Growl-compatible tools, …). Notifications are optional; without a reachable receiver everything else works and the status shows `Growl: off`.

## Setup

```ini
[Growl]
host = localhost
port = 23053
# only if the receiver requires one
password =
app_name = Memory Monitor
```

Make sure the receiver accepts network/local applications and, if you set a password, that it matches.

## Connection behaviour

- At startup (and after every change to the `[Growl]` settings or `icon_path`) a TCP probe with a **1 second timeout** checks that the port is open, then the application is registered with one notification type, *Memory Alert*.
- Reconnects after config changes happen on a background thread; the UI never waits for the network.
- Sending also happens off the main loop. Failures become `notify` events (level `warn`) instead of terminal output.

## What is sent

| When | Title |
|------|-------|
| Cleanup finished successfully | `🧹 Memory Cleaned` — includes the usage before the cleanup |
| Cleanup failed | `🔴 Memory Critical` — memory is still high |

## Testing

Dashboard → **Test notification** (or Settings → **Test Growl**). A `notify` event reports success or the exact error, e.g. `Growl not reachable at 127.0.0.1:23053 (Connection refused)`.

## Icon

`icon_path` (default `memory-monitor.png`) is looked up as written, then next to the executable, then in the working directory. A missing icon is not an error.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)