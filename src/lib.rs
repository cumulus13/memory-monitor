//! File: src\lib.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Date: 2026-05-06
//! Description:
//! License: MIT

//! Memory Monitor & Auto-Cleaner
//!
//! A high-performance memory monitoring daemon with automatic cleanup
//! and Growl/GNTP notification support.
//!
//! # Quick Start
//!
//! ```no_run
//! use memory_monitor::MemoryMonitor;
//!
//! let mut monitor = MemoryMonitor::new();
//! monitor.monitor();
//! ```
//!
//! # Features
//!
//! - Real-time memory usage tracking
//! - Automatic memory cleanup when threshold exceeded
//! - GNTP/Growl desktop notifications
//! - Configurable thresholds and intervals
//! - Flicker-free, color-coded terminal interface (title/header/clean modes)
//! - Web management dashboard: login, live view, history, statistics, hot-reload config

pub mod auth;
pub mod cleaner;
pub mod config;
pub mod db;
pub mod monitor;
pub mod notification;
pub mod state;
pub mod ui;
pub mod web;

pub use config::MonitorConfig;
pub use monitor::MemoryMonitor;
