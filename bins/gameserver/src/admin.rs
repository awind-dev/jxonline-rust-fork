//! Local-only bot/trade administration socket.
//! Path: `JX_ADMIN_SOCKET` or default `.run/gameserver-admin.sock`, mode 0600.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::listen::World;

pub fn spawn(world: Arc<World>) {
    let path = std::env::var("JX_ADMIN_SOCKET")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".run/gameserver-admin.sock"));
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::remove_file(&path);
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("admin: cannot bind {}: {err}", path.display());
            return;
        }
    };
    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    println!("admin: local socket {}", path.display());
    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let w = Arc::clone(&world);
                    thread::spawn(move || {
                        let _ = handle(stream, w);
                    });
                }
                Err(_) => thread::sleep(Duration::from_millis(50)),
            }
        }
    });
}

fn handle(mut stream: UnixStream, world: Arc<World>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let cmd = line.trim();
        let resp = match cmd {
            "status" | "info" => {
                let players = world
                    .accounts
                    .lock()
                    .map(|a| a.values().filter(|x| x.role.is_some()).count())
                    .unwrap_or(0);
                let (completed, failed, active) = world
                    .trades
                    .lock()
                    .map(|t| (t.completed, t.failed, t.sessions.len()))
                    .unwrap_or((0, 0, 0));
                let frame = world.frames.load(std::sync::atomic::Ordering::Relaxed);
                format!(
                    "ok status frame={frame} players={players} trade_active={active} trade_ok={completed} trade_fail={failed}\n{}",
                    crate::bot::status_text(&world)
                )
            }
            "bots" => format!("ok bots\n{}", crate::bot::status_text(&world)),
            "reload" => {
                crate::bot::init(&world);
                let n = world.bots.lock().map(|b| b.bots.len()).unwrap_or(0);
                format!("ok reload bots={n}\n")
            }
            "trades" => {
                let t = world.trades.lock().expect("trades");
                let mut out = format!(
                    "ok trades completed={} failed={} active={}\n",
                    t.completed,
                    t.failed,
                    t.sessions.len()
                );
                for a in t.audit.iter().rev().take(20) {
                    out.push_str(a);
                    out.push('\n');
                }
                out
            }
            "help" => "ok commands: status bots trades reload help quit\n".to_string(),
            "quit" => "ok bye\n".to_string(),
            other => format!("fail unknown_command {other}\n"),
        };
        stream.write_all(resp.as_bytes())?;
        stream.flush()?;
        if cmd == "quit" {
            break;
        }
    }
    Ok(())
}
