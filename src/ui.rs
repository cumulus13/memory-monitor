//! File: src/ui.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Description: Flicker-free terminal renderer. The whole frame is composed in memory and
//!              written with one syscall; lines are overwritten in place (cursor-home +
//!              erase-to-end-of-line) instead of clearing the screen on every refresh.
//! License: MIT

use crate::state::{Live, LogLine};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[91m";
const GREEN: &str = "\x1b[92m";
const YELLOW: &str = "\x1b[93m";
const CYAN: &str = "\x1b[96m";
const MAGENTA: &str = "\x1b[95m";
const GRAY: &str = "\x1b[90m";

static IN_ALT_SCREEN: AtomicBool = AtomicBool::new(false);
static CURSOR_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Prepare the terminal. Safe to call once before the first frame.
pub fn init_terminal(alt_screen: bool) {
    // Any crossterm command enables ANSI/VT processing on Windows consoles.
    let _ = crossterm::execute!(std::io::stdout(), crossterm::cursor::Hide);
    let mut out = std::io::stdout();
    if alt_screen {
        let _ = out.write_all(b"\x1b[?1049h");
        IN_ALT_SCREEN.store(true, Ordering::SeqCst);
    }
    let _ = out.write_all(b"\x1b[?25l\x1b[2J\x1b[H");
    let _ = out.flush();
    CURSOR_HIDDEN.store(true, Ordering::SeqCst);
}

/// Restore the terminal (idempotent). Used on normal exit and from the Ctrl+C handler.
pub fn restore_terminal() {
    let mut out = std::io::stdout();
    if CURSOR_HIDDEN.swap(false, Ordering::SeqCst) {
        let _ = out.write_all(b"\x1b[0m\x1b[?25h");
    }
    if IN_ALT_SCREEN.swap(false, Ordering::SeqCst) {
        let _ = out.write_all(b"\x1b[?1049l");
    }
    let _ = out.flush();
}

pub struct FrameInput<'a> {
    pub live: &'a Live,
    pub history: &'a [f64],
    pub logs: &'a [LogLine],
    pub show_title: bool,
    pub show_header: bool,
    pub clean_mode: bool,
    pub show_graph: bool,
    pub cleaner_name: String,
    pub growl: String,
    pub web: String,
    pub width: usize,
    pub height: usize,
}

fn status_color(status: &str) -> &'static str {
    match status {
        "critical" => RED,
        "warning" => YELLOW,
        _ => GREEN,
    }
}

fn pct_color(v: f64, threshold: f64) -> &'static str {
    if v >= threshold {
        RED
    } else if v >= threshold - 5.0 {
        YELLOW
    } else {
        GREEN
    }
}

/// Approximate display width of a char (emoji / wide symbols count as two cells).
fn cw(c: char) -> usize {
    let u = c as u32;
    if u == 0xFE0F || u == 0x200D {
        0
    } else if u >= 0x1F000 || (0x2E80..=0xA4CF).contains(&u) || (0xAC00..=0xD7A3).contains(&u) {
        2
    } else {
        1
    }
}

/// Truncate to `width` display cells, ignoring ANSI escape sequences.
fn fit(s: &str, width: usize) -> String {
    let mut out = String::with_capacity(s.len());
    let mut w = 0usize;
    let mut chars = s.chars().peekable();
    let mut truncated = false;
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            out.push(c);
            for n in chars.by_ref() {
                out.push(n);
                if n.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        let k = cw(c);
        if w + k > width {
            truncated = true;
            break;
        }
        w += k;
        out.push(c);
    }
    if truncated {
        out.push_str(RESET);
    }
    out
}

pub fn human_bytes(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} {}", b, U[0])
    } else {
        format!("{:.1} {}", v, U[i])
    }
}

/// Smooth horizontal bar using eighth-block characters, with a threshold marker.
fn bar(pct: f64, threshold: f64, width: usize, color: &str) -> String {
    let width = width.max(4);
    let eighths_total = width * 8;
    let filled = ((pct.clamp(0.0, 100.0) / 100.0) * eighths_total as f64).round() as usize;
    let full = filled / 8;
    let rem = filled % 8;
    let marker = ((threshold.clamp(0.0, 100.0) / 100.0) * width as f64).floor() as usize;
    const PART: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];

    let mut s = String::new();
    for i in 0..width {
        if i == marker.min(width - 1) {
            s.push_str(&format!("{}{}┃{}", RESET, BOLD, RESET));
            continue;
        }
        if i < full {
            s.push_str(&format!("{}█", color));
        } else if i == full && rem > 0 {
            s.push_str(&format!("{}{}", color, PART[rem]));
        } else {
            s.push_str(&format!("{}░", GRAY));
        }
    }
    s.push_str(RESET);
    s
}

/// Multi-row block graph of the recent history (0..100%).
fn graph(history: &[f64], threshold: f64, width: usize, rows: usize) -> Vec<String> {
    const BLOCKS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let width = width.max(8);
    let take = history.len().min(width);
    let data = &history[history.len() - take..];
    // Auto-scale to the visible data so low, stable usage still draws a visible line.
    let (mut lo, mut hi) = data
        .iter()
        .fold((100.0f64, 0.0f64), |(l, h), &v| (l.min(v), h.max(v)));
    if data.is_empty() {
        lo = 0.0;
        hi = 100.0;
    }
    lo = (lo - 3.0).max(0.0).floor();
    hi = (hi + 3.0).min(100.0).ceil();
    if hi - lo < 10.0 {
        hi = (lo + 10.0).min(100.0);
        lo = (hi - 10.0).max(0.0);
    }
    let mut lines = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = String::new();
        // left pad when history is shorter than the width
        for _ in 0..(width - take) {
            line.push(' ');
        }
        for &v in data {
            let level =
                (((v - lo).clamp(0.0, hi - lo) / (hi - lo)) * (rows * 8) as f64).round() as usize;
            let below = (rows - 1 - r) * 8;
            let cell = level.saturating_sub(below).min(8);
            if cell == 0 {
                line.push(' ');
            } else {
                line.push_str(pct_color(v, threshold));
                line.push(BLOCKS[cell]);
            }
        }
        line.push_str(RESET);
        lines.push(line);
    }
    lines
}

fn fmt_ts(ts: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| d.format("%H:%M:%S").to_string())
        .unwrap_or_default()
}

fn fmt_uptime(secs: u64) -> String {
    let (d, h, m, s) = (
        secs / 86400,
        (secs % 86400) / 3600,
        (secs % 3600) / 60,
        secs % 60,
    );
    if d > 0 {
        format!("{}d {}h {}m", d, h, m)
    } else if h > 0 {
        format!("{}h {}m {}s", h, m, s)
    } else if m > 0 {
        format!("{}m {}s", m, s)
    } else {
        format!("{}s", s)
    }
}

/// Compose a full frame. Every line ends with erase-to-EOL, the frame ends with erase-below.
pub fn render(f: &FrameInput) -> String {
    let w = f.width.max(20);
    let h = f.height.max(3);
    let l = f.live;
    let col = status_color(l.status);
    let (emoji, label) = match l.status {
        "critical" => ("🔴", "CRITICAL"),
        "warning" => ("🟡", "WARNING"),
        _ => ("🟢", "OK"),
    };

    let mut lines: Vec<String> = Vec::new();

    if f.clean_mode {
        // Gauge only.
        let bar_w = w.saturating_sub(22).clamp(8, 70);
        lines.push(format!(
            "{}{}{} {}{:>6.2}%{} {}",
            col,
            emoji,
            RESET,
            BOLD,
            l.used_pct,
            RESET,
            bar(l.used_pct, l.threshold, bar_w, col)
        ));
        lines.push(format!(
            "{}{} / {}  ·  swap {} / {}  ·  cpu {:.0}%{}",
            DIM,
            human_bytes(l.used),
            human_bytes(l.total),
            human_bytes(l.swap_used),
            human_bytes(l.swap_total),
            l.cpu_pct,
            RESET
        ));
        if f.show_graph && h > 6 {
            lines.extend(graph(f.history, l.threshold, w, 2));
        }
    } else {
        let rule = "═".repeat(w);
        if f.show_header {
            lines.push(format!("{}{}{}{}", MAGENTA, BOLD, rule, RESET));
        }
        if f.show_title {
            lines.push(format!(
                "{}{}  🚀 Memory Monitor & Auto-Cleaner  {}v{}{}",
                MAGENTA, BOLD, RESET, l.version, RESET
            ));
        }
        if f.show_header {
            lines.push(format!("{}{}{}{}", MAGENTA, BOLD, rule, RESET));
            lines.push(format!(
                "{}⚙  Threshold {}%  ·  Check {}s  ·  Refresh {}ms  ·  Cleaner: {}{}",
                CYAN, l.threshold, l.check_interval, l.refresh_ms, f.cleaner_name, RESET
            ));
            lines.push(format!(
                "{}🔔 Growl: {}  ·  🌐 Web: {}{}",
                CYAN, f.growl, f.web, RESET
            ));
        }
        if f.show_title || f.show_header {
            lines.push(String::new());
        }

        lines.push(format!(
            "{}{}{} Memory Status: {}{}{}   {}{}  ·  {}  ·  up {}{}",
            col,
            BOLD,
            emoji,
            label,
            RESET,
            "",
            DIM,
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            l.hostname,
            fmt_uptime(l.uptime),
            RESET
        ));

        let bar_w = w.saturating_sub(18).clamp(10, 80);
        lines.push(format!(
            "{}{:>7.2}%{}  {}",
            col,
            l.used_pct,
            RESET,
            bar(l.used_pct, l.threshold, bar_w, col)
        ));
        lines.push(format!(
            "📊 {} / {}   💾 swap {} / {}   🧠 cpu {:.0}%   🎯 {}%",
            human_bytes(l.used),
            human_bytes(l.total),
            human_bytes(l.swap_used),
            human_bytes(l.swap_total),
            l.cpu_pct,
            l.threshold
        ));

        if f.show_graph && h > 14 {
            lines.push(String::new());
            lines.extend(graph(f.history, l.threshold, w, 3));
        }

        lines.push(String::new());
        let last = match (l.last_clean_ts, l.last_clean_ok) {
            (Some(ts), Some(true)) => format!("{} ✅", fmt_ts(ts)),
            (Some(ts), _) => format!("{} ⚠️", fmt_ts(ts)),
            _ => "never".to_string(),
        };
        let state = if l.cleaning {
            format!("{}{}🧹 cleaning…{}", YELLOW, BOLD, RESET)
        } else {
            format!("⏳ next check in {}s", l.next_check_in)
        };
        lines.push(format!("{}  ·  last cleanup: {}", state, last));

        // Activity log fills the remaining rows.
        let used = lines.len() + 2;
        let room = h.saturating_sub(used);
        if room >= 2 && !f.logs.is_empty() {
            lines.push(format!("{}{}Activity{}", BOLD, GRAY, RESET));
            let n = room - 1;
            let start = f.logs.len().saturating_sub(n);
            for e in &f.logs[start..] {
                let (c, ic) = match e.level.as_str() {
                    "error" => (RED, "✖"),
                    "warn" => (YELLOW, "⚠"),
                    _ => (GRAY, "•"),
                };
                lines.push(format!(
                    "{}{} {} {}{}",
                    c,
                    fmt_ts(e.ts),
                    ic,
                    e.message.replace('\n', " "),
                    RESET
                ));
            }
        }
    }

    let max_rows = h.saturating_sub(1).max(1);
    lines.truncate(max_rows);

    let mut out = String::with_capacity(lines.len() * (w + 16));
    out.push_str("\x1b[H");
    for (i, line) in lines.iter().enumerate() {
        out.push_str(&fit(line, w));
        out.push_str(RESET);
        out.push_str("\x1b[K");
        if i + 1 < lines.len() {
            out.push_str("\r\n");
        }
    }
    out.push_str("\x1b[J");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_ignores_ansi_and_truncates() {
        let s = format!("{}hello world{}", RED, RESET);
        let t = fit(&s, 5);
        assert!(t.contains("hello"));
        assert!(!t.contains("world"));
    }

    #[test]
    fn bar_has_requested_width() {
        let b = bar(50.0, 90.0, 20, GREEN);
        let visible: usize = b
            .split('\x1b')
            .map(|seg| {
                let after = seg
                    .find(|c: char| c.is_ascii_alphabetic())
                    .map(|i| &seg[i + 1..])
                    .unwrap_or(seg);
                after.chars().count()
            })
            .sum();
        assert_eq!(visible, 20);
    }

    #[test]
    fn human_bytes_formats() {
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1536), "1.5 KB");
    }

    #[test]
    fn graph_rows() {
        let g = graph(&[10.0, 50.0, 100.0], 90.0, 10, 3);
        assert_eq!(g.len(), 3);
        // flat low usage must still draw something
        let flat = graph(&[2.0, 2.0, 2.0, 2.0], 90.0, 10, 2);
        assert!(flat
            .iter()
            .any(|l| l.chars().any(|c| ('▁'..='█').contains(&c))));
    }
}
