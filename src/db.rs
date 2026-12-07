//! File: src/db.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Description: SQLite-backed storage for memory samples and events.
//! License: MIT

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;

pub struct Db {
    conn: Mutex<Connection>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Sample {
    pub ts: i64,
    pub used_pct: f64,
    pub used: u64,
    pub total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub cpu_pct: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Event {
    pub id: i64,
    pub ts: i64,
    pub kind: String,
    pub level: String,
    pub before_pct: Option<f64>,
    pub after_pct: Option<f64>,
    pub success: Option<bool>,
    pub method: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Point {
    pub t: i64,
    pub avg: f64,
    pub min: f64,
    pub max: f64,
    pub cpu: f64,
    pub swap: f64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Stats {
    pub samples: i64,
    pub min: f64,
    pub avg: f64,
    pub max: f64,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub peak_ts: Option<i64>,
    pub avg_cpu: f64,
    pub above_threshold_pct: f64,
    pub cleanups: i64,
    pub cleanups_ok: i64,
    pub avg_freed: f64,
    pub best_freed: f64,
    pub alerts: i64,
    pub hourly: Vec<f64>,
}

impl Db {
    pub fn open(path: &str) -> rusqlite::Result<Db> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            Connection::open(path)?
        };
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA busy_timeout=5000;
             CREATE TABLE IF NOT EXISTS samples(
                ts INTEGER PRIMARY KEY,
                used_pct REAL NOT NULL,
                used INTEGER NOT NULL,
                total INTEGER NOT NULL,
                swap_used INTEGER NOT NULL DEFAULT 0,
                swap_total INTEGER NOT NULL DEFAULT 0,
                cpu_pct REAL NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS events(
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts INTEGER NOT NULL,
                kind TEXT NOT NULL,
                level TEXT NOT NULL,
                before_pct REAL,
                after_pct REAL,
                success INTEGER,
                method TEXT NOT NULL DEFAULT '',
                message TEXT NOT NULL DEFAULT ''
             );
             CREATE INDEX IF NOT EXISTS idx_events_ts ON events(ts);",
        )?;
        Ok(Db {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn insert_sample(&self, s: &Sample) -> rusqlite::Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO samples(ts,used_pct,used,total,swap_used,swap_total,cpu_pct)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![
                s.ts,
                s.used_pct,
                s.used as i64,
                s.total as i64,
                s.swap_used as i64,
                s.swap_total as i64,
                s.cpu_pct
            ],
        )?;
        Ok(())
    }

    /// Insert an event and return its id.
    #[allow(clippy::too_many_arguments)]
    pub fn insert_event(
        &self,
        ts: i64,
        kind: &str,
        level: &str,
        before: Option<f64>,
        after: Option<f64>,
        success: Option<bool>,
        method: &str,
        message: &str,
    ) -> rusqlite::Result<i64> {
        let c = self.lock();
        c.execute(
            "INSERT INTO events(ts,kind,level,before_pct,after_pct,success,method,message)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                ts,
                kind,
                level,
                before,
                after,
                success.map(|b| b as i64),
                method,
                message
            ],
        )?;
        Ok(c.last_insert_rowid())
    }

    pub fn set_event_after(&self, id: i64, after: f64) -> rusqlite::Result<()> {
        self.lock().execute(
            "UPDATE events SET after_pct=?1 WHERE id=?2",
            params![after, id],
        )?;
        Ok(())
    }

    pub fn events(
        &self,
        limit: i64,
        offset: i64,
        kind: Option<&str>,
    ) -> rusqlite::Result<(Vec<Event>, i64)> {
        let c = self.lock();
        let map = |r: &rusqlite::Row| -> rusqlite::Result<Event> {
            Ok(Event {
                id: r.get(0)?,
                ts: r.get(1)?,
                kind: r.get(2)?,
                level: r.get(3)?,
                before_pct: r.get(4)?,
                after_pct: r.get(5)?,
                success: r.get::<_, Option<i64>>(6)?.map(|v| v != 0),
                method: r.get(7)?,
                message: r.get(8)?,
            })
        };
        let (rows, total) = if let Some(k) = kind {
            let mut st = c.prepare(
                "SELECT id,ts,kind,level,before_pct,after_pct,success,method,message
                 FROM events WHERE kind=?1 ORDER BY ts DESC, id DESC LIMIT ?2 OFFSET ?3",
            )?;
            let rows = st
                .query_map(params![k, limit, offset], map)?
                .collect::<Result<Vec<_>, _>>()?;
            let total: i64 = c.query_row(
                "SELECT COUNT(*) FROM events WHERE kind=?1",
                params![k],
                |r| r.get(0),
            )?;
            (rows, total)
        } else {
            let mut st = c.prepare(
                "SELECT id,ts,kind,level,before_pct,after_pct,success,method,message
                 FROM events ORDER BY ts DESC, id DESC LIMIT ?1 OFFSET ?2",
            )?;
            let rows = st
                .query_map(params![limit, offset], map)?
                .collect::<Result<Vec<_>, _>>()?;
            let total: i64 = c.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?;
            (rows, total)
        };
        Ok((rows, total))
    }

    /// Downsampled history between `from` and `to` (unix seconds), at most ~`max_points` points.
    pub fn history(&self, from: i64, to: i64, max_points: i64) -> rusqlite::Result<Vec<Point>> {
        let span = (to - from).max(1);
        let bucket = (span / max_points.max(10)).max(1);
        let c = self.lock();
        let mut st = c.prepare(
            "SELECT (ts/?3)*?3 AS t,
                    AVG(used_pct), MIN(used_pct), MAX(used_pct), AVG(cpu_pct),
                    AVG(CASE WHEN swap_total>0 THEN swap_used*100.0/swap_total ELSE 0 END)
             FROM samples WHERE ts>=?1 AND ts<=?2 GROUP BY t ORDER BY t",
        )?;
        let rows = st
            .query_map(params![from, to, bucket], |r| {
                Ok(Point {
                    t: r.get(0)?,
                    avg: r.get(1)?,
                    min: r.get(2)?,
                    max: r.get(3)?,
                    cpu: r.get(4)?,
                    swap: r.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Raw samples for CSV export (capped).
    pub fn raw_samples(&self, from: i64, to: i64, cap: i64) -> rusqlite::Result<Vec<Sample>> {
        let c = self.lock();
        let mut st = c.prepare(
            "SELECT ts,used_pct,used,total,swap_used,swap_total,cpu_pct
             FROM samples WHERE ts>=?1 AND ts<=?2 ORDER BY ts LIMIT ?3",
        )?;
        let rows = st
            .query_map(params![from, to, cap], |r| {
                Ok(Sample {
                    ts: r.get(0)?,
                    used_pct: r.get(1)?,
                    used: r.get::<_, i64>(2)? as u64,
                    total: r.get::<_, i64>(3)? as u64,
                    swap_used: r.get::<_, i64>(4)? as u64,
                    swap_total: r.get::<_, i64>(5)? as u64,
                    cpu_pct: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Aggregate statistics. `tz_offset_min` is the client's offset from UTC in minutes (east positive).
    pub fn stats(
        &self,
        from: i64,
        to: i64,
        threshold: f64,
        tz_offset_min: i64,
    ) -> rusqlite::Result<Stats> {
        let c = self.lock();
        let mut s = Stats::default();

        let (n, mn, avg, mx, cpu): (i64, Option<f64>, Option<f64>, Option<f64>, Option<f64>) = c.query_row(
            "SELECT COUNT(*),MIN(used_pct),AVG(used_pct),MAX(used_pct),AVG(cpu_pct) FROM samples WHERE ts>=?1 AND ts<=?2",
            params![from, to],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        s.samples = n;
        s.min = mn.unwrap_or(0.0);
        s.avg = avg.unwrap_or(0.0);
        s.max = mx.unwrap_or(0.0);
        s.avg_cpu = cpu.unwrap_or(0.0);

        if n > 0 {
            let pct = |p: f64| -> rusqlite::Result<f64> {
                let off = (((n - 1) as f64) * p).round() as i64;
                Ok(c.query_row(
                    "SELECT used_pct FROM samples WHERE ts>=?1 AND ts<=?2 ORDER BY used_pct LIMIT 1 OFFSET ?3",
                    params![from, to, off],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or(0.0))
            };
            s.p50 = pct(0.50)?;
            s.p95 = pct(0.95)?;
            s.p99 = pct(0.99)?;

            s.peak_ts = c
                .query_row(
                    "SELECT ts FROM samples WHERE ts>=?1 AND ts<=?2 ORDER BY used_pct DESC, ts DESC LIMIT 1",
                    params![from, to],
                    |r| r.get(0),
                )
                .optional()?;

            let above: i64 = c.query_row(
                "SELECT COUNT(*) FROM samples WHERE ts>=?1 AND ts<=?2 AND used_pct>=?3",
                params![from, to, threshold],
                |r| r.get(0),
            )?;
            s.above_threshold_pct = above as f64 * 100.0 / n as f64;
        }

        let (cl, ok, avg_freed, best): (i64, Option<i64>, Option<f64>, Option<f64>) = c.query_row(
            "SELECT COUNT(*), SUM(success),
                    AVG(CASE WHEN after_pct IS NOT NULL THEN before_pct-after_pct END),
                    MAX(CASE WHEN after_pct IS NOT NULL THEN before_pct-after_pct END)
             FROM events WHERE kind='clean' AND ts>=?1 AND ts<=?2",
            params![from, to],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        s.cleanups = cl;
        s.cleanups_ok = ok.unwrap_or(0);
        s.avg_freed = avg_freed.unwrap_or(0.0);
        s.best_freed = best.unwrap_or(0.0);
        s.alerts = c.query_row(
            "SELECT COUNT(*) FROM events WHERE level IN ('warn','error') AND ts>=?1 AND ts<=?2",
            params![from, to],
            |r| r.get(0),
        )?;

        // Average usage by local hour of day.
        let mut hourly = vec![0.0f64; 24];
        let mut st = c.prepare(
            "SELECT ((ts+?3)/3600)%24 AS h, AVG(used_pct) FROM samples
             WHERE ts>=?1 AND ts<=?2 GROUP BY h",
        )?;
        let rows = st.query_map(params![from, to, tz_offset_min * 60], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?))
        })?;
        for row in rows {
            let (h, v) = row?;
            if (0..24).contains(&h) {
                hourly[h as usize] = v;
            }
        }
        s.hourly = hourly;
        Ok(s)
    }

    pub fn prune(&self, older_than_ts: i64) -> rusqlite::Result<usize> {
        let c = self.lock();
        let a = c.execute("DELETE FROM samples WHERE ts<?1", params![older_than_ts])?;
        let b = c.execute("DELETE FROM events WHERE ts<?1", params![older_than_ts])?;
        Ok(a + b)
    }

    pub fn clear_history(&self) -> rusqlite::Result<()> {
        let c = self.lock();
        c.execute("DELETE FROM samples", [])?;
        c.execute("DELETE FROM events", [])?;
        c.execute_batch("VACUUM;")?;
        Ok(())
    }

    pub fn counts(&self) -> rusqlite::Result<(i64, i64)> {
        let c = self.lock();
        Ok((
            c.query_row("SELECT COUNT(*) FROM samples", [], |r| r.get(0))?,
            c.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(ts: i64, pct: f64) -> Sample {
        Sample {
            ts,
            used_pct: pct,
            used: 1,
            total: 2,
            swap_used: 0,
            swap_total: 0,
            cpu_pct: 10.0,
        }
    }

    #[test]
    fn history_and_stats() {
        let db = Db::open(":memory:").unwrap();
        for i in 0..100 {
            db.insert_sample(&sample(1000 + i, i as f64)).unwrap();
        }
        let h = db.history(1000, 1099, 10).unwrap();
        assert!(!h.is_empty() && h.len() <= 12);
        let st = db.stats(1000, 1099, 90.0, 0).unwrap();
        assert_eq!(st.samples, 100);
        assert_eq!(st.min, 0.0);
        assert_eq!(st.max, 99.0);
        assert!((st.above_threshold_pct - 10.0).abs() < 1e-9);
        assert!(st.p95 >= 94.0 && st.p95 <= 95.0);
        assert_eq!(st.hourly.len(), 24);
    }

    #[test]
    fn events_and_prune() {
        let db = Db::open(":memory:").unwrap();
        let id = db
            .insert_event(
                500,
                "clean",
                "info",
                Some(90.0),
                None,
                Some(true),
                "native",
                "ok",
            )
            .unwrap();
        db.set_event_after(id, 70.0).unwrap();
        db.insert_event(600, "config", "info", None, None, None, "", "reload")
            .unwrap();
        let (ev, total) = db.events(10, 0, None).unwrap();
        assert_eq!(total, 2);
        assert_eq!(ev[0].kind, "config");
        let (ev, total) = db.events(10, 0, Some("clean")).unwrap();
        assert_eq!(total, 1);
        assert_eq!(ev[0].after_pct, Some(70.0));
        let st = db.stats(0, 1000, 80.0, 0).unwrap();
        assert_eq!(st.cleanups, 1);
        assert!((st.avg_freed - 20.0).abs() < 1e-9);
        assert_eq!(db.prune(550).unwrap(), 1);
    }
}
