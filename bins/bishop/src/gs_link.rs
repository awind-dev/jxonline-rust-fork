//! TCP listener session handler for GameServer -> Bishop control links.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::{mpsc, Arc};
use std::thread;

use jx_role::{BishopToGs, GsToBishop};

use crate::state::BishopState;

pub fn serve_gs(stream: TcpStream, state: Arc<BishopState>) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let mut first_line = String::new();
    if reader.read_line(&mut first_line)? == 0 {
        // Silent exit for readiness/port probes.
        return Ok(());
    }

    let first_msg = match serde_json::from_str::<GsToBishop>(first_line.trim()) {
        Ok(msg) => msg,
        Err(err) => {
            eprintln!("bishop: invalid gs handshake: {err}");
            return Ok(());
        }
    };

    let GsToBishop::Register {
        server_id,
        public_host,
        public_port,
        maps,
        capacity,
    } = first_msg
    else {
        eprintln!("bishop: expected Register on gs link, got {first_msg:?}");
        return Ok(());
    };

    let map_count = maps.len();
    let (tx, rx) = mpsc::channel::<BishopToGs>();
    let writer_handle = thread::spawn(move || {
        while let Ok(msg) = rx.recv() {
            let Ok(mut line) = serde_json::to_string(&msg) else {
                continue;
            };
            line.push('\n');
            if writer.write_all(line.as_bytes()).is_err() || writer.flush().is_err() {
                break;
            }
        }
    });

    let gs_id = state.register_gs(
        server_id.clone(),
        public_host.clone(),
        public_port,
        maps,
        capacity,
        tx.clone(),
    );
    let _ = tx.send(BishopToGs::Registered { assigned_id: gs_id });
    println!(
        "bishop: gs#{gs_id} ({server_id}) registered at {public_host}:{public_port} ({map_count} maps, cap={capacity})"
    );
    let _ = std::io::stdout().flush();

    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match serde_json::from_str::<GsToBishop>(trimmed) {
            Ok(GsToBishop::Heartbeat { online }) => {
                state.update_heartbeat(gs_id, online);
            }
            Ok(GsToBishop::PermitReply {
                token,
                permitted,
                reason,
            }) => {
                state.resolve_permit(&token, permitted, reason);
            }
            Ok(GsToBishop::PlayerState {
                account,
                role,
                online,
            }) => {
                state.update_player_state(gs_id, account, role, online);
            }
            Ok(GsToBishop::Register { .. }) => {}
            Err(err) => {
                eprintln!("bishop: malformed message from gs#{gs_id}: {err}");
            }
        }
    }

    drop(tx);
    state.unregister_gs(gs_id);
    let _ = writer_handle.join();
    println!("bishop: gs#{gs_id} ({server_id}) disconnected");
    let _ = std::io::stdout().flush();
    Ok(())
}
