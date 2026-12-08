# Cleanup engine

When usage reaches the threshold at a check (and the cooldown has elapsed) a cleanup runs on a worker thread, so the UI never freezes. You can also trigger one from the dashboard.

## Strategy selection

1. `cleanmem_path` set **and** the file exists → run that executable (legacy mode, success = exit code 0).
2. Otherwise → the built-in native engine for the current OS.

No configuration change is needed when you move a config between platforms.

## What the native engine does

| OS | Steps | Needs |
|----|-------|-------|
| **Windows** | 1) `EmptyWorkingSet` on every accessible process 2) flush the Modified page list 3) purge the Standby list (`NtSetSystemInformation`) | Step 1: any user. Steps 2–3: **Administrator** |
| **Linux** | 1) `sync(2)` 2) `echo 3 > /proc/sys/vm/drop_caches` (page cache, dentries, inodes — only clean pages are dropped) 3) `malloc_trim(0)` on glibc (always run, also without root) | Step 2: root / `CAP_SYS_ADMIN` |
| **macOS** | 1) `/usr/bin/purge` 2) `malloc_zone_pressure_relief` (always run, also without root) | `purge`: root |

Without the elevated privilege the cleanup still runs the unprivileged steps and reports a *partial* result with a tip (visible in the activity log and Events).

## Verification

Right after a cleanup the event is stored with the usage *before*. About 30 seconds later the usage is read again and written to the same event as *after* (without blocking anything). The dashboard shows `before → after`, and Statistics aggregates the average and best amount freed.

## Safety notes

- Dropping caches is non-destructive but temporarily slows file access while caches refill.
- Trimming working sets on Windows makes processes page memory back in on demand; expect a short burst of disk activity.
- The `cooldown` setting prevents back-to-back cleanups when usage stays above the threshold.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)
