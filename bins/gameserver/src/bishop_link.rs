//! Persistent TCP client link from `GameServer` to `Bishop` (`gs_port`, default `5632`).

use std::collections::HashMap;
use std::io::{BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use jx_role::net::read_line_capped;
use jx_role::{BishopToGs, GsToBishop};

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const TICKET_TTL: Duration = Duration::from_secs(30);
const MAX_LINE: usize = 64 * 1024;

pub struct PendingTicket {
    pub account: String,
    pub role: String,
    pub expires_at: Instant,
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_bishop_link(
    bishop_addr: String,
    server_id: String,
    public_host: String,
    public_port: u16,
    maps: Vec<i32>,
    capacity: u32,
    tickets: Arc<Mutex<HashMap<String, PendingTicket>>>,
    online_counter: Arc<AtomicU32>,
) -> mpsc::Sender<GsToBishop> {
    let internal_token = std::env::var("JX_INTERNAL_TOKEN").unwrap_or_default();
    let (app_tx, app_rx) = mpsc::channel::<GsToBishop>();
    let active_writer: Arc<Mutex<Option<mpsc::Sender<GsToBishop>>>> = Arc::new(Mutex::new(None));

    // Forward outbound messages (`PlayerState`, etc.) to whichever connection is currently live.
    let fwd_writer = Arc::clone(&active_writer);
    thread::spawn(move || {
        while let Ok(msg) = app_rx.recv() {
            let guard = fwd_writer.lock().expect("bishop active_writer");
            if let Some(tx) = guard.as_ref() {
                let _ = tx.send(msg);
            }
        }
    });

    thread::spawn(move || {
        let mut logged_offline = false;
        loop {
            let sock = match bishop_addr
                .to_socket_addrs()
                .ok()
                .and_then(|mut it| it.next())
            {
                Some(sa) => sa,
                None => {
                    if !logged_offline {
                        eprintln!("bishop: unable to resolve {bishop_addr}; retrying...");
                        logged_offline = true;
                    }
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };

            let stream = match TcpStream::connect_timeout(&sock, Duration::from_secs(3)) {
                Ok(s) => s,
                Err(err) => {
                    if !logged_offline {
                        eprintln!("bishop: not reachable at {bishop_addr} ({err}); retrying...");
                        logged_offline = true;
                    }
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };
            logged_offline = false;
            let _ = stream.set_nodelay(true);

            let Ok(mut writer) = stream.try_clone() else {
                thread::sleep(Duration::from_secs(2));
                continue;
            };
            let mut reader = BufReader::new(stream);

            let (conn_tx, conn_rx) = mpsc::channel::<GsToBishop>();
            let _ = conn_tx.send(GsToBishop::Register {
                server_id: server_id.clone(),
                public_host: public_host.clone(),
                public_port,
                maps: maps.clone(),
                capacity,
                auth: internal_token.clone(),
            });
            *active_writer.lock().expect("bishop active_writer") = Some(conn_tx.clone());

            let hb_online = Arc::clone(&online_counter);
            let writer_handle = thread::spawn(move || loop {
                let msg = match conn_rx.recv_timeout(HEARTBEAT_INTERVAL) {
                    Ok(m) => m,
                    Err(mpsc::RecvTimeoutError::Timeout) => GsToBishop::Heartbeat {
                        online: hb_online.load(Ordering::Relaxed),
                    },
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };
                let Ok(mut line) = serde_json::to_string(&msg) else {
                    continue;
                };
                line.push('\n');
                if writer.write_all(line.as_bytes()).is_err() || writer.flush().is_err() {
                    break;
                }
            });

            loop {
                let Ok(Some(line)) = read_line_capped(&mut reader, MAX_LINE) else {
                    break;
                };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                match serde_json::from_str::<BishopToGs>(trimmed) {
                    Ok(BishopToGs::Registered { assigned_id }) => {
                        println!(
                            "bishop: registered as gs#{assigned_id} at {bishop_addr} ({} maps)",
                            maps.len()
                        );
                        let _ = std::io::stdout().flush();
                    }
                    Ok(BishopToGs::PermitPlayerLogin {
                        token,
                        account,
                        role,
                        ..
                    }) => {
                        let now = Instant::now();
                        let cur_online = online_counter.load(Ordering::Relaxed);
                        let (permitted, reason) = if cur_online >= capacity {
                            (false, Some("gs_full".to_string()))
                        } else {
                            let mut guard = tickets.lock().expect("gs tickets");
                            guard.retain(|_, t| t.expires_at > now);
                            guard.insert(
                                token.clone(),
                                PendingTicket {
                                    account,
                                    role,
                                    expires_at: now + TICKET_TTL,
                                },
                            );
                            (true, None)
                        };
                        if conn_tx
                            .send(GsToBishop::PermitReply {
                                token,
                                permitted,
                                reason,
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                    Ok(BishopToGs::KickAccount { account }) => {
                        eprintln!("bishop: kick notice for account {account}");
                    }
                    Err(err) => {
                        eprintln!("bishop: malformed message from {bishop_addr}: {err}");
                    }
                }
            }

            *active_writer.lock().expect("bishop active_writer") = None;
            drop(conn_tx);
            let _ = writer_handle.join();
            eprintln!("bishop: disconnected from {bishop_addr}; reconnecting...");
            thread::sleep(Duration::from_secs(2));
        }
    });

    app_tx
}
