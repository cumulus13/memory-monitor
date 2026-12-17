//! File: src/main.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Date: 2026-05-06
//! Description: CLI entry point — argument parsing, first-run setup, web server start.
//! License: MIT

use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use memory_monitor::auth;
use memory_monitor::config::MonitorConfig;
use memory_monitor::state::Overrides;
use memory_monitor::{ui, web, MemoryMonitor};

const HELP: &str = "\
memory-monitor — memory monitor & auto-cleaner with a web dashboard

USAGE:
    memory-monitor [OPTIONS]

OPTIONS:
    -c, --config <FILE>     Use this config file (created if missing)
        --clean             Clean mode: hide title, header and activity log (gauge only)
        --no-clean          Disable clean mode (overrides config)
        --title / --no-title        Show / hide the title banner
        --header / --no-header      Show / hide the header block
        --no-web            Do not start the web dashboard
        --host <HOST>       Web bind address (overrides config for this run)
        --port <PORT>       Web port (overrides config for this run)
        --set-password [PW] Set the web password and exit (prompts when PW is omitted)
    -V, --version           Print version
    -h, --help              Print this help

Display flags override the [Display] section of the config file. Everything else
can be changed at runtime from the web UI or by editing the config file (hot reload).
";

struct Cli {
    config: String,
    overrides: Overrides,
    no_web: bool,
    host: Option<String>,
    port: Option<u16>,
    set_password: Option<Option<String>>,
}

fn parse_args() -> Result<Cli, String> {
    let mut cli = Cli {
        config: "config.ini".to_string(),
        overrides: Overrides::default(),
        no_web: false,
        host: None,
        port: None,
        set_password: None,
    };
    let mut args = std::env::args().skip(1).peekable();
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{}", HELP);
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("memory-monitor {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "-c" | "--config" => cli.config = args.next().ok_or("--config needs a file")?,
            "--clean" => cli.overrides.clean_mode = Some(true),
            "--no-clean" => cli.overrides.clean_mode = Some(false),
            "--title" => cli.overrides.show_title = Some(true),
            "--no-title" => cli.overrides.show_title = Some(false),
            "--header" => cli.overrides.show_header = Some(true),
            "--no-header" => cli.overrides.show_header = Some(false),
            "--no-web" => cli.no_web = true,
            "--host" => cli.host = Some(args.next().ok_or("--host needs a value")?),
            "--port" => {
                cli.port = Some(
                    args.next()
                        .ok_or("--port needs a value")?
                        .parse()
                        .map_err(|_| "invalid --port")?,
                )
            }
            "--set-password" | "set-password" => {
                let pw = match args.peek() {
                    Some(n) if !n.starts_with('-') => args.next(),
                    _ => None,
                };
                cli.set_password = Some(pw);
            }
            other => {
                if let Some(v) = other.strip_prefix("--config=") {
                    cli.config = v.to_string();
                } else {
                    return Err(format!("unknown option: {}\n\n{}", other, HELP));
                }
            }
        }
    }
    Ok(cli)
}

/// Read a line without echo when attached to a terminal.
fn read_secret(prompt: &str) -> String {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    print!("{}", prompt);
    std::io::stdout().flush().ok();
    if !std::io::stdin().is_terminal() {
        let mut s = String::new();
        std::io::stdin().read_line(&mut s).ok();
        return s.trim_end_matches(['\r', '\n']).to_string();
    }
    let mut buf = String::new();
    crossterm::terminal::enable_raw_mode().ok();
    loop {
        match event::read() {
            Ok(Event::Key(k)) if k.kind != KeyEventKind::Release => match k.code {
                KeyCode::Enter => break,
                KeyCode::Backspace => {
                    buf.pop();
                }
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    crossterm::terminal::disable_raw_mode().ok();
                    println!();
                    std::process::exit(130);
                }
                KeyCode::Char(c) => buf.push(c),
                _ => {}
            },
            Ok(_) => {}
            Err(_) => break,
        }
    }
    crossterm::terminal::disable_raw_mode().ok();
    println!();
    buf
}

fn set_password(cli: &Cli, pw: Option<String>) -> Result<(), String> {
    let (mut cfg, path) = MonitorConfig::load_with_path(&cli.config);
    let pw = match pw {
        Some(p) => p,
        None => {
            let a = read_secret("New web password: ");
            let b = read_secret("Repeat password:   ");
            if a != b {
                return Err("passwords do not match".into());
            }
            a
        }
    };
    if pw.chars().count() < auth::MIN_PASSWORD_LEN {
        return Err(format!(
            "password must be at least {} characters",
            auth::MIN_PASSWORD_LEN
        ));
    }
    cfg.web_password_hash = auth::hash_password(&pw)?;
    cfg.save_to_path(&path)
        .map_err(|e| format!("cannot write {}: {}", path.display(), e))?;
    println!(
        "✅ Web password updated for user '{}' in {}",
        cfg.web_username,
        path.display()
    );
    Ok(())
}

fn main() {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(2);
        }
    };

    if let Some(pw) = cli.set_password.clone() {
        if let Err(e) = set_password(&cli, pw) {
            eprintln!("❌ {}", e);
            std::process::exit(1);
        }
        return;
    }

    let (mut config, config_path): (MonitorConfig, PathBuf) =
        MonitorConfig::load_with_path(&cli.config);

    // First run: make sure the dashboard is never open without a password.
    let mut first_run_password: Option<String> = None;
    if config.web_enabled && !cli.no_web && config.web_password_hash.is_empty() {
        let pw = auth::random_password(16);
        match auth::hash_password(&pw) {
            Ok(h) => {
                config.web_password_hash = h;
                if config.save_to_path(&config_path).is_ok() {
                    first_run_password = Some(pw);
                }
            }
            Err(e) => eprintln!("⚠️  {}", e),
        }
    }
    if cli.no_web {
        config.web_enabled = false;
    }
    if let Some(h) = &cli.host {
        config.web_host = h.clone();
    }
    if let Some(p) = cli.port {
        config.web_port = p;
    }

    let clean = cli.overrides.clean_mode.unwrap_or(config.clean_mode);
    let monitor_verbose = !clean;
    let mut monitor = MemoryMonitor::build(
        config.clone(),
        config_path.clone(),
        cli.overrides.clone(),
        monitor_verbose,
    );
    let shared = monitor.shared();

    if config.web_enabled {
        match web::spawn(shared.clone()) {
            Ok(_) => {
                if !clean {
                    println!(
                        "\n🌐 Web dashboard: http://{}:{}  (user: {})",
                        config.web_host, config.web_port, config.web_username
                    );
                }
            }
            Err(e) => {
                eprintln!("⚠️  Web dashboard disabled: {}", e);
                shared.log("error", format!("Web dashboard disabled: {}", e));
            }
        }
        if let Some(pw) = &first_run_password {
            println!(
                "\n🔑 First run — generated web password for '{}':\n\n      {}\n",
                config.web_username, pw
            );
            println!(
                "   It is stored hashed in {}. Change it with: memory-monitor --set-password",
                config_path.display()
            );
            if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                print!("\nPress Enter to continue… ");
                std::io::stdout().flush().ok();
                let mut s = String::new();
                std::io::stdin().read_line(&mut s).ok();
            }
        }
    }

    ctrlc::set_handler(move || {
        ui::restore_terminal();
        println!("\n👋 Monitoring stopped by user");
        std::process::exit(0);
    })
    .expect("Error setting Ctrl-C handler");

    monitor.monitor();
}
