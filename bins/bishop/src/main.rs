//! Standalone JX Login Gateway & GameServer Router (`bishop`).
//! Defaults: client port `5622`, GameServer link port `5632`, Goddess `127.0.0.1:5001`.

mod client_session;
mod gs_link;
mod state;

use std::env;
use std::io::Write;
use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use jx_role::{GoddessClient, DEFAULT_BISHOP_CLIENT_PORT, DEFAULT_BISHOP_GS_PORT};

use crate::client_session::serve_client;
use crate::gs_link::serve_gs;
use crate::state::BishopState;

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

    let gs_listener = match TcpListener::bind(("0.0.0.0", gs_port)) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("bishop: failed to bind gs listener 0.0.0.0:{gs_port}: {err}");
            return ExitCode::from(1);
        }
    };
    println!("bishop: gs listener 0.0.0.0:{gs_port}");
    let _ = std::io::stdout().flush();

    let gs_state = Arc::clone(&state);
    thread::spawn(move || {
        for conn in gs_listener.incoming() {
            match conn {
                Ok(stream) => {
                    let s = Arc::clone(&gs_state);
                    thread::spawn(move || {
                        let _ = serve_gs(stream, s);
                    });
                }
                Err(err) => {
                    eprintln!("bishop: gs accept error: {err}");
                }
            }
        }
    });

    let client_listener = match TcpListener::bind(("0.0.0.0", client_port)) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("bishop: failed to bind client listener 0.0.0.0:{client_port}: {err}");
            return ExitCode::from(1);
        }
    };
    println!("listening 0.0.0.0:{client_port}");
    let _ = std::io::stdout().flush();

    for conn in client_listener.incoming() {
        match conn {
            Ok(stream) => {
                let s = Arc::clone(&state);
                thread::spawn(move || {
                    let _ = serve_client(stream, s);
                });
            }
            Err(err) => {
                eprintln!("bishop: client accept error: {err}");
            }
        }
    }

    ExitCode::SUCCESS
}
