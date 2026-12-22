//! Server-authoritative player-to-player trading.
//!
//! Lock order everywhere: `accounts` -> `trades` -> `ground_items`.
//! Escrow items are removed from bag at offer time and returned on cancel/timeout.
//!
//! Verified against `jx_linux_y` (6.0 Bạch Kim):
//! - `KItemList::TradeCheckCanPlace` (`0x08076930`)
//! - `KPlayer::TradeMoveMoney` (`0x080c28d0`)
//! - `KPlayer::CancelTrade` (`0x080c2740`)
//! - `KProtocolProcess::IsPermitedInTrade` (`0x080f0550`)
//! - `KInventory::AddMoney` (`0x08203a70`)

use std::collections::HashMap;
use std::str::SplitWhitespace;
use std::sync::atomic::Ordering;

use crate::combat::scene_dist;
use crate::item::{GroundItem, GroundKind, ItemInstance, ITEM_GENRE_QUEST};
use crate::listen::{Account, Role, World};
use crate::team::fnv1a;

const MAX_TRADE_DIST: f64 = 520.0;
const INVITE_TTL_TICKS: u64 = 18 * 30;
const SESSION_TTL_TICKS: u64 = 18 * 120;
/// `GameDataDef.h:94-96`: `TRADE_ROOM_WIDTH = 10`, `TRADE_ROOM_HEIGHT = 4`, `MAX_TRADE_ITEM = 40`.
pub const TRADE_ROOM_WIDTH: usize = 10;
pub const TRADE_ROOM_HEIGHT: usize = 4;
pub const MAX_OFFER_ITEMS: usize = TRADE_ROOM_WIDTH * TRADE_ROOM_HEIGHT;

/// Exact match to `jx_linux_y::KInventory::AddMoney` (`0x08203a70`):
/// rejects `i32` overflow/underflow or negative totals instead of saturating.
pub fn checked_add_cash(cur: i32, delta: i32) -> Option<i32> {
    cur.checked_add(delta).filter(|&v| v >= 0)
}

/// First-fit placement check on a `TRADE_ROOM_WIDTH x TRADE_ROOM_HEIGHT` (10x4) grid.
fn can_fit_trade_room(items: &[ItemInstance], extra: Option<&ItemInstance>) -> bool {
    let total = items.len() + usize::from(extra.is_some());
    if total > MAX_OFFER_ITEMS {
        return false;
    }
    let mut grid = [false; TRADE_ROOM_WIDTH * TRADE_ROOM_HEIGHT];
    let try_place = |grid: &mut [bool; TRADE_ROOM_WIDTH * TRADE_ROOM_HEIGHT], it: &ItemInstance| -> bool {
        let w = (it.width.max(1) as usize).min(TRADE_ROOM_WIDTH);
        let h = (it.height.max(1) as usize).min(TRADE_ROOM_HEIGHT);
        for y in 0..=(TRADE_ROOM_HEIGHT - h) {
            for x in 0..=(TRADE_ROOM_WIDTH - w) {
                let mut fits = true;
                'cell: for dy in 0..h {
                    for dx in 0..w {
                        if grid[(y + dy) * TRADE_ROOM_WIDTH + (x + dx)] {
                            fits = false;
                            break 'cell;
                        }
                    }
                }
                if fits {
                    for dy in 0..h {
                        for dx in 0..w {
                            grid[(y + dy) * TRADE_ROOM_WIDTH + (x + dx)] = true;
                        }
                    }
                    return true;
                }
            }
        }
        false
    };
    for it in items {
        if !try_place(&mut grid, it) {
            return false;
        }
    }
    if let Some(it) = extra {
        if !try_place(&mut grid, it) {
            return false;
        }
    }
    true
}

#[derive(Clone, Default)]
pub struct Offer {
    pub cash: i32,
    pub items: Vec<ItemInstance>,
}

pub struct TradeSession {
    pub id: u32,
    pub requester: String,
    pub target: String,
    pub accepted: bool,
    pub offers: [Offer; 2],
    pub locked: [bool; 2],
    pub confirmed: [bool; 2],
    pub created_tick: u64,
}

#[derive(Default)]
pub struct TradeManager {
    pub next_id: u32,
    pub sessions: Vec<TradeSession>,
    pub completed: u64,
    pub failed: u64,
    pub audit: Vec<String>,
}

impl TradeManager {
    fn alloc_id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.next_id
    }
}

fn other(side: usize) -> usize {
    1 - side
}

fn side_of(session: &TradeSession, account: &str) -> Option<usize> {
    if session.requester == account {
        Some(0)
    } else if session.target == account {
        Some(1)
    } else {
        None
    }
}

/// True when `account` currently participates in an accepted trade session.
pub fn is_trading(world: &World, account: &str) -> bool {
    let trades = world.trades.lock().expect("trades");
    trades
        .sessions
        .iter()
        .any(|s| s.accepted && side_of(s, account).is_some())
}

/// Returns a cloned snapshot of items currently held in trade escrow for `account`.
/// Used during periodic/forced account snapshots so crash recovery never loses escrowed items.
pub fn escrowed_items_for(world: &World, account: &str) -> Vec<ItemInstance> {
    let trades = world.trades.lock().expect("trades");
    let mut out = Vec::new();
    for s in &trades.sessions {
        if let Some(side) = side_of(s, account) {
            out.extend(s.offers[side].items.iter().cloned());
        }
    }
    out
}

fn find_player_hash(accounts: &HashMap<String, Account>, hash: u32) -> Option<String> {
    accounts
        .iter()
        .find(|(k, a)| a.role.is_some() && fnv1a(k) == hash)
        .map(|(k, _)| k.clone())
}

fn role_of<'a>(account: &str, accounts: &'a HashMap<String, Account>) -> Option<&'a Role> {
    accounts.get(account).and_then(|a| a.role.as_ref())
}

/// Borrow both player roles mutably.
fn with_roles_mut<R>(
    a: &str,
    b: &str,
    accounts: &mut HashMap<String, Account>,
    f: impl FnOnce(&mut Role, &mut Role) -> R,
) -> Option<R> {
    if a == b {
        return None;
    }
    let [r0, r1] = accounts.get_disjoint_mut([a, b]);
    let r0 = r0?.role.as_mut()?;
    let r1 = r1?.role.as_mut()?;
    Some(f(r0, r1))
}

fn party_name(account: &str, accounts: &HashMap<String, Account>) -> String {
    accounts
        .get(account)
        .and_then(|a| a.role.as_ref())
        .map(|r| r.name.clone())
        .unwrap_or_else(|| account.to_string())
}

fn clean_name(s: &str) -> String {
    s.replace(' ', "_").replace(['\r', '\n'], "_")
}

fn describe_offer(side: &str, offer: &Offer, uid_side: &str) -> String {
    let mut out = String::new();
    for it in &offer.items {
        out.push_str(&format!(
            "trade_item {side} {} {} {} {}\n",
            it.uid,
            it.count,
            it.sell_price(),
            clean_name(&it.name)
        ));
    }
    out.push_str(&format!("trade_cash {uid_side} {}\n", offer.cash));
    out
}

fn push_role_events(role: &mut Role, lines: &str) {
    for l in lines.lines() {
        if !l.trim().is_empty() {
            role.pending_events.push(l.trim().to_string());
        }
    }
}

/// Append escrow items back to a role's bag; if the bag is full, drop at feet
/// in `world.ground_items` so value is never silently deleted.
/// Lock order: caller may hold `accounts` and `trades`, this only acquires `ground_items`.
fn return_items(world: &World, role: &mut Role, items: Vec<ItemInstance>) {
    let now = world.frames.load(Ordering::Relaxed);
    for item in items {
        let iname = item.name.clone();
        if let Err(returned) = role.stats.add_to_bag(item) {
            let drop_id = world.next_uid.fetch_add(1, Ordering::Relaxed);
            {
                let mut ground = world.ground_items.lock().expect("ground_items");
                ground.push(GroundItem {
                    id: drop_id,
                    world: role.world,
                    x: role.x,
                    y: role.y,
                    spawned_tick: now,
                    owner: None,
                    belong_until: 0,
                    life_ticks: crate::item::DEFAULT_GROUND_LIFE_TICKS,
                    kind: GroundKind::Item(returned),
                });
            }
            role.pending_events
                .push(format!("msg Hành trang đầy! [{iname}] đã rơi xuống đất dưới chân bạn."));
        }
    }
}

fn restore_side(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    account: &str,
    items: Vec<ItemInstance>,
    lines: &str,
) {
    if let Some(role) = accounts.get_mut(account).and_then(|a| a.role.as_mut()) {
        return_items(world, role, items);
        role.inv_dirty = true;
        push_role_events(role, lines);
    }
}

/// Return escrow items to a dropped role (used when a player disconnects).
pub fn close_for_player(world: &World, account: &str, reason: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut trades = world.trades.lock().expect("trades");
    loop {
        let Some(pos) = trades.sessions.iter().position(|s| side_of(s, account).is_some()) else {
            break;
        };
        let sess = trades.sessions.remove(pos);
        trades.failed += 1;
        let lines = format!("trade_closed {reason}\n");
        restore_side(world, &mut accounts, &sess.requester, sess.offers[0].items.clone(), &lines);
        restore_side(world, &mut accounts, &sess.target, sess.offers[1].items.clone(), &lines);
    }
}

fn expire_sessions(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    trades: &mut TradeManager,
    now: u64,
) {
    let mut expired: Vec<TradeSession> = Vec::new();
    trades.sessions.retain(|s| {
        let ttl = if s.accepted { SESSION_TTL_TICKS } else { INVITE_TTL_TICKS };
        if now.saturating_sub(s.created_tick) > ttl {
            expired.push(TradeSession {
                id: s.id,
                requester: s.requester.clone(),
                target: s.target.clone(),
                accepted: s.accepted,
                offers: [
                    Offer { cash: 0, items: s.offers[0].items.clone() },
                    Offer { cash: 0, items: s.offers[1].items.clone() },
                ],
                locked: [false, false],
                confirmed: [false, false],
                created_tick: s.created_tick,
            });
            false
        } else {
            true
        }
    });
    for sess in expired {
        trades.failed += 1;
        let lines = "trade_closed timeout\n";
        restore_side(world, accounts, &sess.requester, sess.offers[0].items.clone(), lines);
        restore_side(world, accounts, &sess.target, sess.offers[1].items.clone(), lines);
    }
}

/// Called from the gameserver tick.
pub fn tick(world: &World, now: u64) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut trades = world.trades.lock().expect("trades");
    expire_sessions(world, &mut accounts, &mut trades, now);
}

/// Handle a trade command for the player `name`.
/// Returns `(protocol_reply, accounts_to_save_immediately)`.
pub fn command(world: &World, name: &str, verb: &str, parts: &mut SplitWhitespace) -> (String, Vec<String>) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut trades = world.trades.lock().expect("trades");
    let now = world.frames.load(Ordering::Relaxed);

    // Verify caller has an in-world role.
    let (my_world, my_x, my_y) = match accounts.get(name).and_then(|a| a.role.as_ref()) {
        Some(r) => (r.world, r.x, r.y),
        None => return ("fail enter first\n".to_string(), Vec::new()),
    };

    let mut save_accts = Vec::new();
    let reply = match verb {
        "trade" => {
            let Some(target_hash) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return ("fail trade <player_id>\n".to_string(), Vec::new());
            };
            if target_hash == fnv1a(name) {
                return ("fail trade_self\n".to_string(), Vec::new());
            }
            let Some(target) = find_player_hash(&accounts, target_hash) else {
                return ("fail no_target\n".to_string(), Vec::new());
            };
            if let Some(sess) = trades.sessions.iter().find(|s| {
                side_of(s, name).is_some() && side_of(s, &target).is_some() && !s.accepted
            }) {
                return (format!("fail trade_pending {}\n", sess.id), Vec::new());
            }
            if let Some(sess) = trades.sessions.iter().find(|s| side_of(s, name).is_some()) {
                return (format!("fail trade_busy {}\n", sess.id), Vec::new());
            }
            if let Some(sess) = trades.sessions.iter().find(|s| side_of(s, &target).is_some()) {
                return (format!("fail target_busy {}\n", sess.id), Vec::new());
            }
            let Some(trole) = role_of(&target, &accounts) else {
                return ("fail no_target\n".to_string(), Vec::new());
            };
            if trole.world != my_world || scene_dist(trole.x, trole.y, my_x, my_y) > MAX_TRADE_DIST {
                return ("fail trade_too_far\n".to_string(), Vec::new());
            }
            if trole.stats.is_dead() {
                return ("fail dead\n".to_string(), Vec::new());
            }
            let id = trades.alloc_id();
            let target_name = clean_name(&trole.name);
            let my_name_display = accounts
                .get(name)
                .and_then(|a| a.role.as_ref())
                .map(|r| clean_name(&r.name))
                .unwrap_or_else(|| name.to_string());
            let req_line = format!("trade_request {id} {my_name_display}\n");
            if let Some(r) = accounts.get_mut(&target).and_then(|a| a.role.as_mut()) {
                push_role_events(r, &req_line);
            }
            trades.sessions.push(TradeSession {
                id,
                requester: name.to_string(),
                target,
                accepted: false,
                offers: [Offer::default(), Offer::default()],
                locked: [false, false],
                confirmed: [false, false],
                created_tick: now,
            });
            format!("msg Đã gửi lời mời giao dịch tới [{target_name}].\nok trade {id}\n")
        }
        "trade_accept" => {
            let sess = trades
                .sessions
                .iter_mut()
                .filter(|s| !s.accepted && side_of(s, name) == Some(1))
                .max_by_key(|s| s.id);
            let Some(sess) = sess else {
                return ("fail no_invite\n".to_string(), Vec::new());
            };
            sess.accepted = true;
            let other_party = sess.requester.clone();
            let mut lines = format!(
                "trade_open {} {}\n",
                sess.id,
                clean_name(&party_name(&other_party, &accounts))
            );
            lines.push_str(&describe_offer("me", &sess.offers[1], "me"));
            let mut other_lines = format!(
                "trade_open {} {}\n",
                sess.id,
                clean_name(&party_name(name, &accounts))
            );
            other_lines.push_str(&describe_offer("them", &sess.offers[1], "them"));
            if let Some(r) = accounts.get_mut(&other_party).and_then(|a| a.role.as_mut()) {
                push_role_events(r, &other_lines);
            }
            format!("{lines}ok trade_accept {}\n", sess.id)
        }
        "trade_decline" | "trade_cancel" => {
            let Some(idx) = trades.sessions.iter().position(|s| {
                side_of(s, name).is_some() && (!s.accepted || verb == "trade_cancel")
            }) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let sess = trades.sessions.remove(idx);
            trades.failed += 1;
            let reason = if verb == "trade_decline" { "declined" } else { "cancelled" };
            let mut mine = String::new();
            mine.push_str(&format!("trade_closed {reason}\n"));
            for (side, account) in [(0usize, sess.requester.as_str()), (1usize, sess.target.as_str())] {
                let lines = format!("trade_closed {reason}\n");
                if let Some(r) = accounts.get_mut(account).and_then(|a| a.role.as_mut()) {
                    let items = sess.offers[side].items.clone();
                    return_items(world, r, items);
                    r.inv_dirty = true;
                    if account != name {
                        push_role_events(r, &lines);
                    }
                }
            }
            mine.push_str(&format!("ok {verb} {}\n", sess.id));
            mine
        }
        "trade_offer" => {
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return ("fail trade_offer <item_uid> [qty]\n".to_string(), Vec::new());
            };
            let qty = parts.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).max(1);
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            if trades.sessions[idx].locked[side] {
                return ("msg Hãy mở khóa trước khi thay đổi vật phẩm giao dịch!\nfail trade_locked\n".to_string(), Vec::new());
            }
            let sess_id = trades.sessions[idx].id;
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            // Remove item from my bag -> escrow.
            let taken = {
                let Some(role) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) else {
                    return ("fail enter first\n".to_string(), Vec::new());
                };
                if role.stats.is_dead() {
                    return ("fail player_dead\n".to_string(), Vec::new());
                }
                if role.stats.equipped.iter().flatten().any(|e| e.uid == uid) {
                    return ("fail equipped\n".to_string(), Vec::new());
                }
                if trades.sessions[idx].offers[side].items.iter().any(|i| i.uid == uid) {
                    return ("fail already_offered\n".to_string(), Vec::new());
                }
                let Some(bi) = role.stats.bag.iter().position(|i| i.uid == uid) else {
                    return ("fail no_item\n".to_string(), Vec::new());
                };
                if role.stats.bag[bi].genre == ITEM_GENRE_QUEST {
                    return ("msg Không thể giao dịch vật phẩm nhiệm vụ!\nfail quest_item\n".to_string(), Vec::new());
                }
                let avail = role.stats.bag[bi].count.max(1) as u32;
                if qty > avail {
                    return ("fail not_enough\n".to_string(), Vec::new());
                }
                if !can_fit_trade_room(&trades.sessions[idx].offers[side].items, Some(&role.stats.bag[bi])) {
                    return ("msg Khung giao dịch (10x4) không đủ chỗ trống!\nfail offer_full\n".to_string(), Vec::new());
                }
                if role.stats.bag[bi].count > qty as u16 {
                    role.stats.bag[bi].count -= qty as u16;
                    let mut part = role.stats.bag[bi].clone();
                    part.uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                    part.count = qty as u16;
                    part
                } else {
                    role.stats.bag.remove(bi)
                }
            };
            let entry = &mut trades.sessions[idx];
            entry.offers[side].items.push(taken.clone());
            entry.locked = [false, false];
            entry.confirmed = [false, false];
            let line = format!(
                "trade_item me {} {} {} {}\n",
                taken.uid,
                taken.count,
                taken.sell_price(),
                clean_name(&taken.name)
            );
            let other_line = format!(
                "trade_item them {} {} {} {}\n",
                taken.uid,
                taken.count,
                taken.sell_price(),
                clean_name(&taken.name)
            );
            if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                r.inv_dirty = true;
            }
            send_to_player(
                &other_party,
                &mut accounts,
                &format!("{other_line}trade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\n"),
            );
            format!("{line}trade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\nok trade_offer {sess_id}\n")
        }
        "trade_remove" => {
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return ("fail trade_remove <item_uid>\n".to_string(), Vec::new());
            };
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            if trades.sessions[idx].locked[side] {
                return ("msg Hãy mở khóa trước khi gỡ vật phẩm giao dịch!\nfail trade_locked\n".to_string(), Vec::new());
            }
            let sess_id = trades.sessions[idx].id;
            let Some(ii) = trades.sessions[idx].offers[side].items.iter().position(|i| i.uid == uid) else {
                return ("fail no_offer\n".to_string(), Vec::new());
            };
            let item = trades.sessions[idx].offers[side].items.remove(ii);
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            trades.sessions[idx].locked = [false, false];
            trades.sessions[idx].confirmed = [false, false];
            if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                return_items(world, r, vec![item]);
                r.inv_dirty = true;
                r.stat_dirty = false;
            }
            send_to_player(
                &other_party,
                &mut accounts,
                &format!("trade_item_remove them {uid}\ntrade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\n"),
            );
            format!("trade_item_remove me {uid}\ntrade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\nok trade_remove {sess_id}\n")
        }
        "trade_cash" => {
            let Some(amount) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return ("fail trade_cash <amount>\n".to_string(), Vec::new());
            };
            if amount < 0 {
                return ("fail bad_amount\n".to_string(), Vec::new());
            }
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            // Verified against `jx_linux_y::KPlayer::TradeMoveMoney` (`0x080c28d0`).
            if trades.sessions[idx].locked[side] {
                return ("msg Hãy mở khóa trước khi đổi ngân lượng giao dịch!\nfail trade_locked\n".to_string(), Vec::new());
            }
            let sess_id = trades.sessions[idx].id;
            let my_cash = accounts.get(name).and_then(|a| a.role.as_ref()).map(|r| r.stats.cash).unwrap_or(0);
            if amount > my_cash {
                return ("fail not_enough_cash\n".to_string(), Vec::new());
            }
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            trades.sessions[idx].offers[side].cash = amount;
            trades.sessions[idx].locked = [false, false];
            trades.sessions[idx].confirmed = [false, false];
            send_to_player(
                &other_party,
                &mut accounts,
                &format!("trade_cash them {amount}\ntrade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\n"),
            );
            format!("trade_cash me {amount}\ntrade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\nok trade_cash {sess_id}\n")
        }
        "trade_lock" => {
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            {
                let Some(role) = accounts.get(name).and_then(|a| a.role.as_ref()) else {
                    return ("fail enter first\n".to_string(), Vec::new());
                };
                if role.stats.is_dead() {
                    return ("fail player_dead\n".to_string(), Vec::new());
                }
                if role.stats.cash < trades.sessions[idx].offers[side].cash {
                    return ("fail not_enough_cash\n".to_string(), Vec::new());
                }
            }
            trades.sessions[idx].locked[side] = true;
            let other_party = if other(side) == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };
            send_to_player(&other_party, &mut accounts, "trade_locked them 1\n");
            format!("trade_locked me 1\nok trade_lock {sess_id}\n")
        }
        "trade_unlock" => {
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            trades.sessions[idx].locked[side] = false;
            trades.sessions[idx].confirmed = [false, false];
            let other_party = if other(side) == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };
            send_to_player(
                &other_party,
                &mut accounts,
                "trade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\n",
            );
            format!("trade_locked me 0\ntrade_confirmed me 0\ntrade_confirmed them 0\nok trade_unlock {sess_id}\n")
        }
        "trade_unconfirm" => {
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            trades.sessions[idx].confirmed[side] = false;
            let other_party = if other(side) == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };
            send_to_player(&other_party, &mut accounts, "trade_confirmed them 0\n");
            format!("trade_confirmed me 0\nok trade_unconfirm {sess_id}\n")
        }
        "trade_confirm" => {
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            if !trades.sessions[idx].locked[0] || !trades.sessions[idx].locked[1] {
                return ("msg Hai bên cần khóa giao dịch trước khi xác nhận!\nfail not_locked\n".to_string(), Vec::new());
            }
            {
                let Some(role) = accounts.get(name).and_then(|a| a.role.as_ref()) else {
                    return ("fail enter first\n".to_string(), Vec::new());
                };
                if role.stats.is_dead() {
                    return ("fail player_dead\n".to_string(), Vec::new());
                }
            }
            trades.sessions[idx].confirmed[side] = true;
            let other_party = if other(side) == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };

            if trades.sessions[idx].confirmed[0] && trades.sessions[idx].confirmed[1] {
                // Validate and commit BEFORE removing session so bag_full / cash_overflow keeps trade open.
                let outcome = commit_trade(&trades.sessions[idx], &mut accounts);
                match outcome {
                    Ok(()) => {
                        let sess = trades.sessions.remove(idx);
                        trades.completed += 1;
                        trades.audit.push(format!(
                            "trade#{} ok: {} <-> {}",
                            sess.id, sess.requester, sess.target
                        ));
                        let mut out = String::new();
                        for (account, trade_side) in [(&sess.requester, 0usize), (&sess.target, 1usize)] {
                            let lines = "trade_result ok\ntrade_closed ok\n";
                            if let Some(r) = accounts.get_mut(account).and_then(|a| a.role.as_mut()) {
                                push_role_events(r, lines);
                                r.pending_events.push("msg Giao dịch thành công!".to_string());
                                r.stat_dirty = false;
                                r.inv_dirty = true;
                                if trade_side == side_of(&sess, name).unwrap_or(usize::MAX) {
                                    out.push_str("msg Giao dịch thành công!\n");
                                }
                            }
                        }
                        save_accts.push(sess.requester);
                        save_accts.push(sess.target);
                        out.push_str(&format!("ok trade_confirm {sess_id}\n"));
                        out
                    }
                    Err(reason) => {
                        trades.sessions[idx].confirmed = [false, false];
                        if reason == "cash_overflow" {
                            trades.sessions[idx].offers[0].cash = 0;
                            trades.sessions[idx].offers[1].cash = 0;
                            trades.sessions[idx].locked = [false, false];
                        }
                        let msg = match reason {
                            "bag_full" => "Hành trang không đủ chỗ trống! Giao dịch vẫn được giữ mở.",
                            "cash_overflow" => "Ngân lượng vượt giới hạn! Đã đặt lại tiền giao dịch về 0.",
                            "not_enough_cash" => "Không đủ ngân lượng để hoàn tất giao dịch!",
                            _ => "Không thể hoàn tất giao dịch!",
                        };
                        let reset_lines = if reason == "cash_overflow" {
                            "trade_cash me 0\ntrade_cash them 0\ntrade_locked me 0\ntrade_locked them 0\ntrade_confirmed me 0\ntrade_confirmed them 0\n"
                        } else {
                            "trade_confirmed me 0\ntrade_confirmed them 0\n"
                        };
                        send_to_player(
                            &other_party,
                            &mut accounts,
                            &format!("msg {msg}\n{reset_lines}"),
                        );
                        format!("msg {msg}\n{reset_lines}fail {reason}\n")
                    }
                }
            } else {
                send_to_player(&other_party, &mut accounts, "trade_confirmed them 1\n");
                format!("trade_confirmed me 1\nok trade_confirm {sess_id}\n")
            }
        }
        _ => "fail unknown_trade_cmd\n".to_string(),
    };
    (reply, save_accts)
}

fn send_to_player(account: &str, accounts: &mut HashMap<String, Account>, lines: &str) {
    if let Some(r) = accounts.get_mut(account).and_then(|a| a.role.as_mut()) {
        push_role_events(r, lines);
    }
}

fn commit_trade(sess: &TradeSession, accounts: &mut HashMap<String, Account>) -> Result<(), &'static str> {
    let outcome = with_roles_mut(&sess.requester, &sess.target, accounts, |r0, r1| {
        if r0.stats.is_dead() || r1.stats.is_dead() {
            return Err("dead");
        }
        if r0.stats.cash < sess.offers[0].cash || r1.stats.cash < sess.offers[1].cash {
            return Err("not_enough_cash");
        }
        let next0 = checked_add_cash(r0.stats.cash - sess.offers[0].cash, sess.offers[1].cash)
            .ok_or("cash_overflow")?;
        let next1 = checked_add_cash(r1.stats.cash - sess.offers[1].cash, sess.offers[0].cash)
            .ok_or("cash_overflow")?;
        // Pre-validate bag capacity on clones.
        let mut sim0 = r0.stats.clone();
        for it in &sess.offers[1].items {
            if sim0.add_to_bag(it.clone()).is_err() {
                return Err("bag_full");
            }
        }
        let mut sim1 = r1.stats.clone();
        for it in &sess.offers[0].items {
            if sim1.add_to_bag(it.clone()).is_err() {
                return Err("bag_full");
            }
        }
        // Transfer cash and escrowed items.
        r0.stats.cash = next0;
        r1.stats.cash = next1;
        for it in &sess.offers[1].items {
            let _ = r0.stats.add_to_bag(it.clone());
        }
        for it in &sess.offers[0].items {
            let _ = r1.stats.add_to_bag(it.clone());
        }
        r0.stat_dirty = false;
        r0.inv_dirty = false;
        r1.stat_dirty = false;
        r1.inv_dirty = false;
        Ok(())
    });
    match outcome {
        Some(res) => res,
        None => Err("target_left"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{CharacterStats, PlayerTables};
    use jx_data::DataRoot;
    use std::path::Path;

    fn make_item(uid: u32, w: u8, h: u8, genre: u8) -> ItemInstance {
        ItemInstance {
            uid,
            name: format!("item_{uid}"),
            genre,
            count: 1,
            detail: 0,
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_faction: None,
            quality: 0,
            price: 10,
            icon: String::new(),
            obj_idx: 0,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: 10,
            max_durability: 10,
            width: w,
            height: h,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            gold_set_id: 0,
            gold_set_total: 0,
            magic: Vec::new(),
            magic_times: Vec::new(),
            magic_level_sum: 0,
            base_price: 0,
        }
    }

    fn make_role(name: &str, tables: &PlayerTables) -> Role {
        Role {
            name: name.into(),
            world: 53,
            x: 50000,
            y: 100000,
            stats: CharacterStats::new_wood(tables),
            stat_dirty: false,
            inv_dirty: false,
            last_combat_tick: 0,
            last_trap_id: 0,
            dialog: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            open_box_at: None,
            open_shop_at: None,
            open_shop_id: 0,
            open_ktc: false,
            active_aura: None,
            status: crate::combat::CombatStatus::default(),
            last_move_at: None,
            last_attack_at: None,
            pk_switch_at: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
            revenge: Default::default(),
        }
    }

    fn load_tables() -> Option<PlayerTables> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let root = DataRoot::open(path).ok()?;
        Some(PlayerTables::load(&root))
    }

    #[test]
    fn checked_add_cash_rejects_overflow_and_negative() {
        assert_eq!(checked_add_cash(100, 50), Some(150));
        assert_eq!(checked_add_cash(100, -100), Some(0));
        assert_eq!(checked_add_cash(100, -101), None);
        assert_eq!(checked_add_cash(i32::MAX, 1), None);
        assert_eq!(checked_add_cash(i32::MAX - 5, 5), Some(i32::MAX));
        assert_eq!(checked_add_cash(i32::MAX - 5, 6), None);
    }

    #[test]
    fn trade_room_grid_is_10x4() {
        assert_eq!(TRADE_ROOM_WIDTH, 10);
        assert_eq!(TRADE_ROOM_HEIGHT, 4);
        assert_eq!(MAX_OFFER_ITEMS, 40);

        let items: Vec<ItemInstance> = (0..39).map(|i| make_item(i + 1, 1, 1, 0)).collect();
        let extra = make_item(40, 1, 1, 0);
        assert!(can_fit_trade_room(&items, Some(&extra)));

        let full: Vec<ItemInstance> = (0..40).map(|i| make_item(i + 1, 1, 1, 0)).collect();
        assert!(!can_fit_trade_room(&full, Some(&make_item(41, 1, 1, 0))));
    }

    #[test]
    fn trade_room_rejects_oversized_layout() {
        // Fill two rows across width 10 with 2x2 blocks (5 * 2x2 = 10x2), leaving 10x2.
        let mut items: Vec<ItemInstance> = (0..10).map(|i| make_item(i + 1, 2, 2, 0)).collect();
        assert!(can_fit_trade_room(&items, None));
        assert!(!can_fit_trade_room(&items, Some(&make_item(99, 1, 1, 0))));
        items.pop();
        assert!(can_fit_trade_room(&items, Some(&make_item(99, 2, 2, 0))));
        assert!(!can_fit_trade_room(&items, Some(&make_item(99, 3, 2, 0))));
    }

    #[test]
    fn commit_trade_rejects_cash_overflow_without_mutating_roles() {
        let Some(tables) = load_tables() else { return };
        let mut accounts = HashMap::new();
        let mut r0 = make_role("A", &tables);
        r0.stats.cash = i32::MAX - 10;
        let mut r1 = make_role("B", &tables);
        r1.stats.cash = 100;
        accounts.insert("a".into(), Account { password: String::new(), role: Some(r0), active_session: None });
        accounts.insert("b".into(), Account { password: String::new(), role: Some(r1), active_session: None });

        let sess = TradeSession {
            id: 1,
            requester: "a".into(),
            target: "b".into(),
            accepted: true,
            created_tick: 0,
            offers: [
                Offer { items: Vec::new(), cash: 0 },
                Offer { items: Vec::new(), cash: 20 },
            ],
            locked: [true, true],
            confirmed: [true, true],
        };

        assert_eq!(commit_trade(&sess, &mut accounts), Err("cash_overflow"));
        assert_eq!(accounts["a"].role.as_ref().unwrap().stats.cash, i32::MAX - 10);
        assert_eq!(accounts["b"].role.as_ref().unwrap().stats.cash, 100);
    }

    #[test]
    fn commit_trade_rejects_bag_full_without_mutating_roles() {
        let Some(tables) = load_tables() else { return };
        let mut accounts = HashMap::new();
        let mut r0 = make_role("A", &tables);
        // Fill r0's bag completely (5 pages x 6x10 = 300 1x1 items).
        for uid in 1..=300 {
            let it = make_item(uid, 1, 1, 0);
            if r0.stats.add_to_bag(it).is_err() {
                break;
            }
        }
        r0.stats.cash = 500;
        let mut r1 = make_role("B", &tables);
        r1.stats.cash = 100;
        accounts.insert("a".into(), Account { password: String::new(), role: Some(r0), active_session: None });
        accounts.insert("b".into(), Account { password: String::new(), role: Some(r1), active_session: None });

        let sess = TradeSession {
            id: 2,
            requester: "a".into(),
            target: "b".into(),
            accepted: true,
            created_tick: 0,
            offers: [
                Offer { items: Vec::new(), cash: 50 },
                Offer { items: vec![make_item(999, 1, 1, 0)], cash: 0 },
            ],
            locked: [true, true],
            confirmed: [true, true],
        };

        assert_eq!(commit_trade(&sess, &mut accounts), Err("bag_full"));
        assert_eq!(accounts["a"].role.as_ref().unwrap().stats.cash, 500);
        assert_eq!(accounts["b"].role.as_ref().unwrap().stats.cash, 100);
    }

    #[test]
    fn commit_trade_transfers_items_and_cash_atomically() {
        let Some(tables) = load_tables() else { return };
        let mut accounts = HashMap::new();
        let mut r0 = make_role("A", &tables);
        r0.stats.cash = 1000;
        let mut r1 = make_role("B", &tables);
        r1.stats.cash = 500;
        accounts.insert("a".into(), Account { password: String::new(), role: Some(r0), active_session: None });
        accounts.insert("b".into(), Account { password: String::new(), role: Some(r1), active_session: None });

        let sess = TradeSession {
            id: 3,
            requester: "a".into(),
            target: "b".into(),
            accepted: true,
            created_tick: 0,
            offers: [
                Offer { items: vec![make_item(10, 1, 1, 0)], cash: 200 },
                Offer { items: vec![make_item(20, 2, 2, 0)], cash: 50 },
            ],
            locked: [true, true],
            confirmed: [true, true],
        };

        assert_eq!(commit_trade(&sess, &mut accounts), Ok(()));
        let ra = accounts["a"].role.as_ref().unwrap();
        let rb = accounts["b"].role.as_ref().unwrap();
        assert_eq!(ra.stats.cash, 850);
        assert_eq!(rb.stats.cash, 650);
        assert!(ra.stats.bag.iter().any(|i| i.uid == 20));
        assert!(rb.stats.bag.iter().any(|i| i.uid == 10));
    }
}
