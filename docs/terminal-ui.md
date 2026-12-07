# Terminal UI

## Flicker-free refresh

Earlier versions cleared the whole screen on every update. The renderer now

1. builds the complete frame in memory,
2. moves the cursor home and **overwrites each line in place**, erasing only to the end of each line and below the frame,
3. writes everything with a single flush,
4. skips the write entirely when nothing changed,
5. clears the screen only on start and when the terminal is resized.

The bar uses eighth-block characters (`▏▎▍▌▋▊▉█`), so it moves in 1/8-cell steps. `┃` marks the threshold. Set `refresh_interval_ms = 250` for a very smooth feel; sampling, display and the 60 s threshold check are independent.

## Layout

```
════════════════════════════════════════════════════   ← header (show_header)
  🚀 Memory Monitor & Auto-Cleaner  v0.2.0             ← title (show_title)
════════════════════════════════════════════════════
⚙  Threshold 98%  ·  Check 60s  ·  Refresh 250ms  ·  Cleaner: native
🔔 Growl: off  ·  🌐 Web: http://127.0.0.1:8787

🟢 Memory Status: OK   2026-12-06 18:40:04  ·  host  ·  up 3m 12s
  13.28%  ██████████▋░░░░░░░░░░░░░░░░░░░░░░░░░░░┃
📊 530.3 MB / 3.9 GB   💾 swap 0 B / 0 B   🧠 cpu 4%   🎯 98%
                                                       ▂▃▃▃▃▅▅
                                          ▂▃▃▄▅▅▅▅▅▅▅██████████   ← graph (show_graph)
⏳ next check in 56s  ·  last cleanup: never
Activity                                                ← activity log
18:40:04 • Monitor started — threshold 98%, check every 60s
```

Colours: green below `threshold − 5`, yellow within 5 points of it, red at or above it. The graph auto-scales to the visible data so stable low usage still draws a line. The activity log fills the rows that are left; it is hidden when the terminal is too short.

## Title, header and clean mode

| Setting | Effect |
|---------|--------|
| `show_title = false` / `--no-title` | Hides the banner line |
| `show_header = false` / `--no-header` | Hides the rules and the two settings lines |
| `clean_mode = true` / `--clean` | Hides **everything** except the gauge, the byte/CPU line and a small graph |

Title and header are independent: you can keep one without the other. The settings can be changed live from the web UI.

## Non-interactive output

When stdout is not a terminal (service, pipe, redirect) no escape sequences are written. Events are printed as plain log lines instead:

```
[2026-12-06 18:39:08] INFO  Monitor started — threshold 99%, check every 5s, refresh 500ms
[2026-12-06 18:39:41] WARN  Memory at 99.12% — running cleanup (auto)
```

## Terminals

Any ANSI/VT terminal works (Windows Terminal, conhost on Windows 10+, iTerm2, Terminal.app, GNOME Terminal, tmux, …). Emoji widths vary between terminals; lines are truncated to the terminal width so a narrow window never wraps and corrupts the layout.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)