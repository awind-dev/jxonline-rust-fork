//! Standalone JX RoleDB server (`goddess`), defaulting to TCP port `5001` and `data/roledb/`.

mod store;

use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use jx_role::{Request, Response};

use crate::store::RoleStore;

const BACKUP_INTERVAL: Duration = Duration::from_secs(600);

fn serve_client(stream: TcpStream, store: Arc<Mutex<RoleStore>>) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Request>(trimmed) {
            Ok(req) => store.lock().expect("roledb store").handle(req),
            Err(err) => Response::Error {
                code: "bad_request".to_string(),
                message: err.to_string(),
            },
        };
        let mut out = serde_json::to_string(&resp).unwrap_or_else(|_| {
            r#"{"status":"error","data":{"code":"encode","message":"encode error"}}"#.into()
        });
        out.push('\n');
        writer.write_all(out.as_bytes())?;
        writer.flush()?;
    }
    Ok(())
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

    let mut store = match RoleStore::open(&db_dir) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("goddess: failed to open {db_dir}: {err}");
            return ExitCode::from(1);
        }
    };
    store.seed_ten_sect_accounts();
    let (accts, roles) = store.counts();
    println!("goddess: opened {db_dir} ({accts} accounts, {roles} roles)");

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

    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("goddess: failed to bind 0.0.0.0:{port}: {err}");
            return ExitCode::from(1);
        }
    };
    println!("listening 0.0.0.0:{port}");
    let _ = std::io::stdout().flush();

    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                let s = Arc::clone(&shared);
                thread::spawn(move || {
                    if let Err(err) = serve_client(stream, s) {
                        let _ = err;
                    }
                });
            }
            Err(err) => {
                eprintln!("goddess: accept error: {err}");
            }
        }
    }
    ExitCode::SUCCESS
}
