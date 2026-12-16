//! Standalone JX Login Gateway & GameServer Router (`bishop`).
//! Defaults (loopback): client port `5622`, GameServer link port `5632`, Goddess `127.0.0.1:5001`.

mod client_session;
mod gs_link;
mod state;

use std::env;
use std::io::Write;
use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

use jx_role::{GoddessClient, DEFAULT_BISHOP_CLIENT_PORT, DEFAULT_BISHOP_GS_PORT};

use crate::client_session::serve_client;
use crate::gs_link::serve_gs;
use crate::state::BishopState;

fn env_usize(name: &str, default: usize) -> usize {
    env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let client_port: u16 = args
        .next()
        .or_else(|| env::var("JX_BISHOP_CLIENT_PORT").ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_BISHOP_CLIENT_PORT);
    let gs_port: u16 = args
        .next()
        .or_else(|| env::var("JX_BISHOP_GS_PORT").ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_BISHOP_GS_PORT);
    let goddess_addr = args
        .next()
        .or_else(|| env::var("JX_GODDESS_ADDR").ok())
        .unwrap_or_else(|| "127.0.0.1:5001".to_string());
    let bind_host = env::var("JX_BIND_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let gs_bind_host = env::var("JX_GS_LINK_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let internal_token = Arc::new(env::var("JX_INTERNAL_TOKEN").unwrap_or_default());
    let max_conns = env_usize("JX_MAX_CONNS", 512).max(1);
    if internal_token.is_empty() {
        eprintln!("bishop: WARNING JX_INTERNAL_TOKEN is unset (internal link auth disabled; loopback only)");
    }

    let owner_id = format!("bishop-{client_port}-{}", std::process::id());
    let goddess = Arc::new(GoddessClient::new(&goddess_addr, owner_id));
    match goddess.ping() {
        Ok((roles, accts, locked)) => {
            println!(
                "bishop: connected to goddess {goddess_addr} ({accts} accounts, {roles} roles, {locked} locked)"
            );
        }
        Err(err) => {
            eprintln!("bishop: goddess not reachable at {goddess_addr} ({err}); will retry on demand");
        }
    }

    let state = Arc::new(BishopState::new(goddess));

    let gs_listener = match TcpListener::bind((gs_bind_host.as_str(), gs_port)) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("bishop: failed to bind gs listener {gs_bind_host}:{gs_port}: {err}");
            return ExitCode::from(1);
        }
    };
    println!("bishop: gs listener {gs_bind_host}:{gs_port}");
    let _ = std::io::stdout().flush();

    let gs_state = Arc::clone(&state);
    let gs_tok = Arc::clone(&internal_token);
    let gs_active = Arc::new(AtomicUsize::new(0));
    thread::spawn(move || {
        for conn in gs_listener.incoming() {
            match conn {
                Ok(stream) => {
                    if gs_active.fetch_add(1, Ordering::Relaxed) >= 16 {
                        gs_active.fetch_sub(1, Ordering::Relaxed);
                        drop(stream);
                        continue;
                    }
                    let s = Arc::clone(&gs_state);
                    let tok = Arc::clone(&gs_tok);
                    let guard = Arc::clone(&gs_active);
                    thread::spawn(move || {
                        let _ = serve_gs(stream, s, tok);
                        guard.fetch_sub(1, Ordering::Relaxed);
                    });
                }
                Err(err) => {
                    eprintln!("bishop: gs accept error: {err}");
                }
            }
        }
    });

    let client_listener = match TcpListener::bind((bind_host.as_str(), client_port)) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("bishop: failed to bind client listener {bind_host}:{client_port}: {err}");
            return ExitCode::from(1);
        }
    };
    println!("listening {bind_host}:{client_port}");
    let _ = std::io::stdout().flush();

    let active = Arc::new(AtomicUsize::new(0));
    for conn in client_listener.incoming() {
        match conn {
            Ok(stream) => {
                if active.fetch_add(1, Ordering::Relaxed) >= max_conns {
                    active.fetch_sub(1, Ordering::Relaxed);
                    drop(stream);
                    continue;
                }
                let peer_ip = stream.peer_addr().map(|a| a.ip()).unwrap_or(std::net::IpAddr::from([0, 0, 0, 0]));
                let s = Arc::clone(&state);
                let guard = Arc::clone(&active);
                thread::spawn(move || {
                    let _ = serve_client(stream, s, peer_ip);
                    guard.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(err) => {
                eprintln!("bishop: client accept error: {err}");
            }
        }
    }

    ExitCode::SUCCESS
}
