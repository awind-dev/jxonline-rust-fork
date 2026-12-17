//! TCP listener session handler for GameServer -> Bishop control links.

use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::sync::{mpsc, Arc};
use std::thread;

use jx_role::net::{constant_time_eq, read_line_capped};
use jx_role::{BishopToGs, GsToBishop};

use crate::state::BishopState;

const MAX_LINE: usize = 64 * 1024;

pub fn serve_gs(stream: TcpStream, state: Arc<BishopState>, internal_token: Arc<String>) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(60)));
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let Some(first_line) = read_line_capped(&mut reader, MAX_LINE)? else {
        // Silent exit for readiness/port probes.
        return Ok(());
    };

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
        auth,
    } = first_msg
    else {
        eprintln!("bishop: expected Register on gs link, got {first_msg:?}");
        return Ok(());
    };
    if !internal_token.is_empty() && !constant_time_eq(auth.as_bytes(), internal_token.as_bytes()) {
        eprintln!("bishop: rejecting gs link with invalid internal token");
        return Ok(());
    }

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

    loop {
        let Ok(Some(line)) = read_line_capped(&mut reader, MAX_LINE) else {
            break;
        };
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
