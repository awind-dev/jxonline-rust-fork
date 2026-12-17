//! Shared Bishop routing state: registered GameServers, map table, handoff tokens, online players.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use jx_role::{BishopToGs, GoddessClient};

const HANDOFF_TIMEOUT: Duration = Duration::from_secs(5);
const LOGIN_WINDOW: Duration = Duration::from_secs(60);
const LOGIN_BLOCK: Duration = Duration::from_secs(120);
const LOGIN_MAX_FAILS: u32 = 10;

#[derive(Default)]
struct LoginGuard {
    failed: u32,
    window_start: Option<Instant>,
    blocked_until: Option<Instant>,
}

pub struct RegisteredGs {
    pub id: u32,
    pub server_id: String,
    pub public_host: String,
    pub public_port: u16,
    pub maps: HashSet<i32>,
    pub capacity: u32,
    pub online: u32,
    pub tx: mpsc::Sender<BishopToGs>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GsSummary {
    pub id: u32,
    pub server_id: String,
    pub public_host: String,
    pub public_port: u16,
    pub online: u32,
    pub capacity: u32,
    pub map_count: usize,
}

pub struct BishopState {
    pub goddess: Arc<GoddessClient>,
    next_gs_id: AtomicU32,
    token_seq: AtomicU64,
    servers: Mutex<HashMap<u32, RegisteredGs>>,
    pending_permits: Mutex<HashMap<String, (u32, mpsc::SyncSender<Result<(), String>>)>>,
    online_accounts: Mutex<HashMap<String, (u32, String)>>,
    login_guard: Mutex<HashMap<IpAddr, LoginGuard>>,
}

impl BishopState {
    pub fn new(goddess: Arc<GoddessClient>) -> Self {
        Self {
            goddess,
            next_gs_id: AtomicU32::new(1),
            token_seq: AtomicU64::new(1),
            servers: Mutex::new(HashMap::new()),
            pending_permits: Mutex::new(HashMap::new()),
            online_accounts: Mutex::new(HashMap::new()),
            login_guard: Mutex::new(HashMap::new()),
        }
    }

    pub fn login_allowed(&self, ip: IpAddr) -> bool {
        let mut guard = self.login_guard.lock().expect("login_guard");
        let now = Instant::now();
        let entry = guard.entry(ip).or_default();
        if let Some(until) = entry.blocked_until {
            if now < until {
                return false;
            }
            entry.blocked_until = None;
            entry.failed = 0;
            entry.window_start = Some(now);
        }
        if let Some(start) = entry.window_start {
            if now.duration_since(start) > LOGIN_WINDOW {
                entry.failed = 0;
                entry.window_start = Some(now);
            }
        } else {
            entry.window_start = Some(now);
        }
        if guard.len() > 4096 {
            guard.retain(|_, g| g.blocked_until.map_or(true, |u| u > now));
        }
        true
    }

    pub fn record_login(&self, ip: IpAddr, ok: bool) {
        let mut guard = self.login_guard.lock().expect("login_guard");
        let entry = guard.entry(ip).or_default();
        if ok {
            entry.failed = 0;
            entry.blocked_until = None;
            entry.window_start = Some(Instant::now());
        } else {
            entry.failed = entry.failed.saturating_add(1);
            if entry.failed >= LOGIN_MAX_FAILS {
                entry.blocked_until = Some(Instant::now() + LOGIN_BLOCK);
            }
        }
    }

    pub fn register_gs(
        &self,
        server_id: String,
        public_host: String,
        public_port: u16,
        maps: Vec<i32>,
        capacity: u32,
        tx: mpsc::Sender<BishopToGs>,
    ) -> u32 {
        let id = self.next_gs_id.fetch_add(1, Ordering::Relaxed);
        let gs = RegisteredGs {
            id,
            server_id,
            public_host,
            public_port,
            maps: maps.into_iter().collect(),
            capacity: capacity.max(1),
            online: 0,
            tx,
        };
        self.servers.lock().expect("bishop servers").insert(id, gs);
        id
    }

    pub fn unregister_gs(&self, gs_id: u32) {
        self.servers.lock().expect("bishop servers").remove(&gs_id);

        let mut drained = Vec::new();
        {
            let mut pending = self.pending_permits.lock().expect("bishop pending_permits");
            let doomed: Vec<String> = pending
                .iter()
                .filter_map(|(tok, (owner, _))| (*owner == gs_id).then(|| tok.clone()))
                .collect();
            for tok in doomed {
                if let Some((_, tx)) = pending.remove(&tok) {
                    drained.push(tx);
                }
            }
        }
        for tx in drained {
            let _ = tx.send(Err("gs_disconnected".to_string()));
        }

        self.online_accounts
            .lock()
            .expect("bishop online_accounts")
            .retain(|_, (owner, _)| *owner != gs_id);
    }

    pub fn update_heartbeat(&self, gs_id: u32, online: u32) {
        if let Some(gs) = self.servers.lock().expect("bishop servers").get_mut(&gs_id) {
            gs.online = online;
        }
    }

    pub fn update_player_state(&self, gs_id: u32, account: String, role: String, online: bool) {
        let key = account.trim().to_ascii_lowercase();
        let mut map = self.online_accounts.lock().expect("bishop online_accounts");
        if online {
            map.insert(key, (gs_id, role));
        } else if map.get(&key).is_some_and(|(owner, _)| *owner == gs_id) {
            map.remove(&key);
        }
    }

    pub fn list_servers(&self) -> Vec<GsSummary> {
        let mut out: Vec<GsSummary> = self
            .servers
            .lock()
            .expect("bishop servers")
            .values()
            .map(|gs| GsSummary {
                id: gs.id,
                server_id: gs.server_id.clone(),
                public_host: gs.public_host.clone(),
                public_port: gs.public_port,
                online: gs.online,
                capacity: gs.capacity,
                map_count: gs.maps.len(),
            })
            .collect();
        out.sort_by_key(|s| s.id);
        out
    }

    pub fn total_online(&self) -> u32 {
        self.servers
            .lock()
            .expect("bishop servers")
            .values()
            .map(|gs| gs.online)
            .sum()
    }

    fn generate_token(&self) -> String {
        let _ = self.token_seq.fetch_add(1, Ordering::Relaxed);
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).expect("OS CSPRNG unavailable");
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn pick_server(&self, world: i32) -> Result<(u32, String, mpsc::Sender<BishopToGs>), String> {
        let servers = self.servers.lock().expect("bishop servers");
        if servers.is_empty() {
            return Err("no_gameserver".to_string());
        }
        let target = servers
            .values()
            .filter(|s| s.maps.contains(&world) && s.online < s.capacity)
            .min_by_key(|s| (s.online, s.id))
            .or_else(|| {
                servers
                    .values()
                    .filter(|s| s.online < s.capacity)
                    .min_by_key(|s| (s.online, s.id))
            });
        let Some(gs) = target else {
            return Err("gs_full".to_string());
        };
        Ok((
            gs.id,
            format!("{}:{}", gs.public_host, gs.public_port),
            gs.tx.clone(),
        ))
    }

    pub fn request_handoff(
        &self,
        account: &str,
        role: &str,
        world: i32,
    ) -> Result<(String, String), String> {
        let (gs_id, gs_addr, gs_tx) = self.pick_server(world)?;
        let token = self.generate_token();
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.pending_permits
            .lock()
            .expect("bishop pending_permits")
            .insert(token.clone(), (gs_id, reply_tx));

        if gs_tx
            .send(BishopToGs::PermitPlayerLogin {
                token: token.clone(),
                account: account.to_string(),
                role: role.to_string(),
                world,
            })
            .is_err()
        {
            self.pending_permits
                .lock()
                .expect("bishop pending_permits")
                .remove(&token);
            return Err("gs_disconnected".to_string());
        }

        match reply_rx.recv_timeout(HANDOFF_TIMEOUT) {
            Ok(Ok(())) => Ok((gs_addr, token)),
            Ok(Err(reason)) => Err(reason),
            Err(_) => {
                self.pending_permits
                    .lock()
                    .expect("bishop pending_permits")
                    .remove(&token);
                Err("gs_timeout".to_string())
            }
        }
    }

    pub fn resolve_permit(&self, token: &str, permitted: bool, reason: Option<String>) {
        let waiter = self
            .pending_permits
            .lock()
            .expect("bishop pending_permits")
            .remove(token);
        if let Some((_, tx)) = waiter {
            let res = if permitted {
                Ok(())
            } else {
                Err(reason.unwrap_or_else(|| "denied".to_string()))
            };
            let _ = tx.send(res);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn test_state() -> Arc<BishopState> {
        let goddess = Arc::new(GoddessClient::new("127.0.0.1:0", "bishop-test"));
        Arc::new(BishopState::new(goddess))
    }

    #[test]
    fn routes_by_map_load_and_fallback() {
        let st = test_state();
        assert_eq!(st.pick_server(53).unwrap_err(), "no_gameserver");

        let (tx1, _rx1) = mpsc::channel();
        let (tx2, _rx2) = mpsc::channel();
        let (tx3, _rx3) = mpsc::channel();

        let id1 = st.register_gs("gs-a".into(), "10.0.0.1".into(), 6661, vec![53, 54], 100, tx1);
        let id2 = st.register_gs("gs-b".into(), "10.0.0.2".into(), 6662, vec![53, 80], 100, tx2);
        let id3 = st.register_gs("gs-c".into(), "10.0.0.3".into(), 6663, vec![78], 2, tx3);

        st.update_heartbeat(id1, 30);
        st.update_heartbeat(id2, 10);
        st.update_heartbeat(id3, 2); // full

        // World 53 matches gs-a (30) and gs-b (10) -> chooses least loaded gs-b
        let (picked, addr, _) = st.pick_server(53).unwrap();
        assert_eq!(picked, id2);
        assert_eq!(addr, "10.0.0.2:6662");

        // World 54 only on gs-a
        let (picked54, _, _) = st.pick_server(54).unwrap();
        assert_eq!(picked54, id1);

        // World 78 only on full gs-c -> falls back to least-loaded non-full server (gs-b)
        let (fallback, _, _) = st.pick_server(78).unwrap();
        assert_eq!(fallback, id2);

        // Mark gs-a and gs-b full -> returns gs_full
        st.update_heartbeat(id1, 100);
        st.update_heartbeat(id2, 100);
        assert_eq!(st.pick_server(53).unwrap_err(), "gs_full");
    }

    #[test]
    fn permit_handoff_round_trip_and_disconnect_unblocks() {
        let st = test_state();
        let (tx, rx) = mpsc::channel();
        let gs_id = st.register_gs("gs-1".into(), "127.0.0.1".into(), 6666, vec![53], 100, tx);

        let responder_state = Arc::clone(&st);
        let h1 = thread::spawn(move || {
            let msg = rx.recv().unwrap();
            let BishopToGs::PermitPlayerLogin { token, account, role, world } = msg else {
                panic!("unexpected message");
            };
            assert_eq!(account, "huy");
            assert_eq!(role, "Huy");
            assert_eq!(world, 53);
            responder_state.resolve_permit(&token, true, None);
        });

        let (addr, token) = st.request_handoff("huy", "Huy", 53).unwrap();
        assert_eq!(addr, "127.0.0.1:6666");
        assert_eq!(token.len(), 32);
        h1.join().unwrap();

        // Now test disconnect unblocking an in-flight permit immediately
        let (tx2, rx2) = mpsc::channel();
        let st2 = test_state();
        let gs2 = st2.register_gs("gs-2".into(), "127.0.0.1".into(), 6667, vec![53], 100, tx2);
        let st2_killer = Arc::clone(&st2);
        let h2 = thread::spawn(move || {
            let _ = rx2.recv().unwrap();
            st2_killer.unregister_gs(gs2);
        });
        let err = st2.request_handoff("huy", "Huy", 53).unwrap_err();
        assert_eq!(err, "gs_disconnected");
        h2.join().unwrap();
        let _ = gs_id;
    }
}
