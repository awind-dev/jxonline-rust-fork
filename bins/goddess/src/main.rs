//! Standalone JX RoleDB server (`goddess`), defaulting to TCP `127.0.0.1:5001` and `data/roledb/`.

mod ladder;
mod store;

use std::env;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use jx_role::net::{constant_time_eq, read_line_capped};
use jx_role::{Request, Response};

use crate::store::RoleStore;

const BACKUP_INTERVAL: Duration = Duration::from_secs(600);
/// The original ranks the characters once a day, with its backup.
const LADDER_INTERVAL: Duration = Duration::from_secs(24 * 3600);
const MAX_LINE: usize = 64 * 1024;

fn write_reply(writer: &mut TcpStream, resp: &Response) -> std::io::Result<()> {
    let mut out = serde_json::to_string(resp).unwrap_or_else(|_| {
        r#"{"status":"error","data":{"code":"encode","message":"encode error"}}"#.into()
    });
    out.push('\n');
    writer.write_all(out.as_bytes())?;
    writer.flush()
}

fn serve_client(
    stream: TcpStream,
    store: Arc<Mutex<RoleStore>>,
    internal_token: Arc<String>,
) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(120)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    // Authenticate the internal connection before accepting any RPC.
    if !internal_token.is_empty() {
        let Some(first) = read_line_capped(&mut reader, MAX_LINE)? else {
            return Ok(());
        };
        let ok = match serde_json::from_str::<Request>(first.trim()) {
            Ok(Request::Hello { token }) => constant_time_eq(token.as_bytes(), internal_token.as_bytes()),
            _ => false,
        };
        if !ok {
            let _ = write_reply(
                &mut writer,
                &Response::Error {
                    code: "unauthorized".to_string(),
                    message: "invalid internal token".to_string(),
                },
            );
            return Ok(());
        }
        write_reply(&mut writer, &Response::Ok)?;
    }

    loop {
        let Some(line) = read_line_capped(&mut reader, MAX_LINE)? else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Request>(trimmed) {
            Ok(Request::Hello { .. }) => Response::Error {
                code: "bad_request".to_string(),
                message: "duplicate hello".to_string(),
            },
            Ok(req) => store.lock().expect("roledb store").handle(req),
            Err(err) => Response::Error {
                code: "bad_request".to_string(),
                message: err.to_string(),
            },
        };
        write_reply(&mut writer, &resp)?;
    }
    Ok(())
}

fn env_usize(name: &str, default: usize) -> usize {
    env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let db_dir = args
        .next()
        .or_else(|| env::var("JX_GODDESS_DIR").ok())
        .unwrap_or_else(|| "data/roledb".to_string());
    let port: u16 = args
        .next()
        .or_else(|| env::var("JX_GODDESS_PORT").ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(5001);
    let bind_host = env::var("JX_BIND_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let internal_token = Arc::new(env::var("JX_INTERNAL_TOKEN").unwrap_or_default());
    let max_conns = env_usize("JX_MAX_CONNS", 256).max(1);
    let active = Arc::new(AtomicUsize::new(0));

    let mut store = match RoleStore::open(&db_dir) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("goddess: failed to open {db_dir}: {err}");
            return ExitCode::from(1);
        }
    };
    if env::var("JX_DEV_VIP").ok().as_deref() == Some("1") {
        store.seed_ten_sect_accounts();
        eprintln!("goddess: JX_DEV_VIP=1 -> seeded dev VIP accounts (do NOT use in production)");
    }
    store.update_world_ranking();
    store.update_ladder();
    let (accts, roles) = store.counts();
    println!("goddess: opened {db_dir} ({accts} accounts, {roles} roles)");
    if internal_token.is_empty() {
        eprintln!("goddess: WARNING JX_INTERNAL_TOKEN is unset (internal RPC auth disabled; loopback only)");
    }

    let shared = Arc::new(Mutex::new(store));
    let backup_store = Arc::clone(&shared);
    thread::spawn(move || loop {
        thread::sleep(BACKUP_INTERVAL);
        match backup_store.lock().expect("roledb store").backup_snapshot() {
            Ok(Some(path)) => println!("goddess: snapshot written to {}", path.display()),
            Ok(None) => {}
            Err(err) => eprintln!("goddess: snapshot error: {err}"),
        }
    });

    let ladder_store = Arc::clone(&shared);
    thread::spawn(move || loop {
        thread::sleep(LADDER_INTERVAL);
        ladder_store.lock().expect("roledb store").update_ladder();
    });

    let listener = match TcpListener::bind((bind_host.as_str(), port)) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("goddess: failed to bind {bind_host}:{port}: {err}");
            return ExitCode::from(1);
        }
    };
    println!("listening {bind_host}:{port}");
    let _ = std::io::stdout().flush();

    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                if active.fetch_add(1, Ordering::Relaxed) >= max_conns {
                    active.fetch_sub(1, Ordering::Relaxed);
                    drop(stream);
                    continue;
                }
                let s = Arc::clone(&shared);
                let tok = Arc::clone(&internal_token);
                let guard = active.clone();
                thread::spawn(move || {
                    let _ = serve_client(stream, s, tok);
                    guard.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(err) => {
                eprintln!("goddess: accept error: {err}");
            }
        }
    }
    ExitCode::SUCCESS
}
