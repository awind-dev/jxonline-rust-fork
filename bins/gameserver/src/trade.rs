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
use crate::item::{grid_can_place, BAG_GRID_H, BAG_GRID_W, BAG_TABS, GroundItem, GroundKind, ItemInstance, ITEM_GENRE_QUEST};
use crate::listen::{Account, Role, World};
use crate::team::fnv1a;

const MAX_TRADE_DIST: f64 = 520.0;
const INVITE_TTL_TICKS: u64 = 18 * 30;
/// `KItemList::Init` (`0x080778f0`): `KInventory::Init(m_Room + 2, 8, 4)`. `[SelfItemsBox]` of
/// `UiTrade.ini` has the same 8x4 cells.
pub const TRADE_ROOM_WIDTH: usize = 8;
pub const TRADE_ROOM_HEIGHT: usize = 4;

/// Exact match to `jx_linux_y::KInventory::AddMoney` (`0x08203a70`):
/// rejects `i32` overflow/underflow or negative totals instead of saturating.
pub fn checked_add_cash(cur: i32, delta: i32) -> Option<i32> {
    cur.checked_add(delta).filter(|&v| v >= 0)
}

/// The cell of the trade room for an item of `w` x `h` cells: `want` when it is free, or the
/// first free one. `items` have their place in the room in `grid_x` and `grid_y`.
fn room_cell(items: &[ItemInstance], (w, h): (usize, usize), want: Option<(u8, u8)>) -> Option<(u8, u8)> {
    let free = |&(x, y): &(u8, u8)| {
        let (x, y) = (x as usize, y as usize);
        x + w <= TRADE_ROOM_WIDTH
            && y + h <= TRADE_ROOM_HEIGHT
            && items.iter().all(|it| {
                let (ix, iy, (iw, ih)) = (it.grid_x as usize, it.grid_y as usize, it.dims());
                x + w <= ix || ix + iw <= x || y + h <= iy || iy + ih <= y
            })
    };
    match want {
        Some(cell) => Some(cell).filter(free),
        None => (0..TRADE_ROOM_HEIGHT as u8)
            .flat_map(|y| (0..TRADE_ROOM_WIDTH as u8).map(move |x| (x, y)))
            .find(free),
    }
}

/// `trade_item <me|them> <item>`, with the item as in the bag lines.
fn item_line(side: &str, it: &ItemInstance) -> String {
    format!("trade_item {side} {}\n", it.protocol_fields(0))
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
        out.push_str(&item_line(side, it));
    }
    out.push_str(&format!("trade_cash {uid_side} {}\n", offer.cash));
    out
}

fn parse_cell(parts: &mut SplitWhitespace) -> Option<(u8, u8)> {
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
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

/// Return escrow items to a dropped role when the caller already holds `accounts`.
/// Lock order: caller holds `accounts`; this acquires `trades` (and `ground_items` if bag is full).
pub fn close_for_player_locked(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    account: &str,
    reason: &str,
) {
    let mut trades = world.trades.lock().expect("trades");
    loop {
        let Some(pos) = trades.sessions.iter().position(|s| side_of(s, account).is_some()) else {
            break;
        };
        let sess = trades.sessions.remove(pos);
        trades.failed += 1;
        let lines = format!("trade_closed {reason}\n");
        restore_side(world, accounts, &sess.requester, sess.offers[0].items.clone(), &lines);
        restore_side(world, accounts, &sess.target, sess.offers[1].items.clone(), &lines);
    }
}

/// Close any trade session where either participant is dead.
/// Lock order: caller holds `accounts`; this acquires `trades` (and `ground_items` if bag is full).
pub fn close_for_dead_players_locked(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    reason: &str,
) {
    let mut trades = world.trades.lock().expect("trades");
    let mut closed: Vec<TradeSession> = Vec::new();
    let mut i = 0;
    while i < trades.sessions.len() {
        let dead = {
            let s = &trades.sessions[i];
            let req_dead = accounts
                .get(&s.requester)
                .and_then(|a| a.role.as_ref())
                .is_some_and(|r| r.stats.is_dead());
            let tgt_dead = accounts
                .get(&s.target)
                .and_then(|a| a.role.as_ref())
                .is_some_and(|r| r.stats.is_dead());
            req_dead || tgt_dead
        };
        if dead {
            closed.push(trades.sessions.remove(i));
        } else {
            i += 1;
        }
    }
    for sess in closed {
        trades.failed += 1;
        let lines = format!("trade_closed {reason}\n");
        restore_side(world, accounts, &sess.requester, sess.offers[0].items.clone(), &lines);
        restore_side(world, accounts, &sess.target, sess.offers[1].items.clone(), &lines);
    }
}

/// Return escrow items to a dropped role (used when a player disconnects).
pub fn close_for_player(world: &World, account: &str, reason: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    close_for_player_locked(world, &mut accounts, account, reason);
}

fn expire_sessions(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    trades: &mut TradeManager,
    now: u64,
) {
    let mut expired: Vec<TradeSession> = Vec::new();
    trades.sessions.retain(|s| {
        // Original `KPlayer::c2sTradeReplyStart` (`0x080cbbb0`) / `TradeDecision` (`0x080cdcc0`)
        // have no timeout on an already-opened trade session; only pending invites expire.
        if !s.accepted && now.saturating_sub(s.created_tick) > INVITE_TTL_TICKS {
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
            let Some(idx) = trades
                .sessions
                .iter()
                .enumerate()
                .filter(|(_, s)| !s.accepted && side_of(s, name) == Some(1))
                .max_by_key(|(_, s)| s.id)
                .map(|(i, _)| i)
            else {
                return ("fail no_invite\n".to_string(), Vec::new());
            };
            let other_party = trades.sessions[idx].requester.clone();
            // `KPlayer::c2sTradeReplyStart` (`0x080cbbb0`): both players must be on the same map.
            let Some(other_world) = role_of(&other_party, &accounts).map(|r| r.world) else {
                return ("fail no_target\n".to_string(), Vec::new());
            };
            if other_world != my_world {
                return ("fail trade_too_far\n".to_string(), Vec::new());
            }
            // Stand up both players if sitting (`do_sit` == 8 -> `do_stand` == 1).
            for acct in [name, other_party.as_str()] {
                if let Some(r) = accounts.get_mut(acct).and_then(|a| a.role.as_mut()) {
                    if r.stats.move_state == crate::player::MoveState::Sit {
                        r.stats.move_state = crate::player::MoveState::Stand;
                        r.stat_dirty = true;
                    }
                }
            }
            let sess = &mut trades.sessions[idx];
            sess.accepted = true;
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
                return ("fail trade_offer <item_uid> [qty] [gx gy]\n".to_string(), Vec::new());
            };
            let qty = parts.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).max(1);
            let want = parse_cell(parts);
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
                let Some(cell) = room_cell(&trades.sessions[idx].offers[side].items, role.stats.bag[bi].dims(), want) else {
                    return ("msg Khung giao dịch (8x4) không đủ chỗ trống!\nfail offer_full\n".to_string(), Vec::new());
                };
                let mut taken = if role.stats.bag[bi].count > qty as u16 {
                    role.stats.bag[bi].count -= qty as u16;
                    let mut part = role.stats.bag[bi].clone();
                    part.uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                    part.count = qty as u16;
                    part
                } else {
                    role.stats.bag.remove(bi)
                };
                (taken.grid_x, taken.grid_y) = cell;
                taken
            };
            let entry = &mut trades.sessions[idx];
            entry.offers[side].items.push(taken.clone());
            entry.locked = [false, false];
            entry.confirmed = [false, false];
            let (line, other_line) = (item_line("me", &taken), item_line("them", &taken));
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
        // The offer stays the same, so nobody is unlocked.
        "trade_move" => {
            let (Some(uid), Some(want)) = (parts.next().and_then(|v| v.parse::<u32>().ok()), parse_cell(parts)) else {
                return ("fail trade_move <item_uid> <gx> <gy>\n".to_string(), Vec::new());
            };
            let Some(sess) = trades.sessions.iter_mut().find(|s| s.accepted && side_of(s, name).is_some()) else {
                return ("fail no_trade\n".to_string(), Vec::new());
            };
            let side = side_of(sess, name).unwrap();
            if sess.locked[side] {
                return ("msg Hãy mở khóa trước khi thay đổi vật phẩm giao dịch!\nfail trade_locked\n".to_string(), Vec::new());
            }
            let items = &mut sess.offers[side].items;
            let Some(ii) = items.iter().position(|i| i.uid == uid) else {
                return ("fail no_offer\n".to_string(), Vec::new());
            };
            let mut item = items.remove(ii);
            let cell = room_cell(items, item.dims(), Some(want));
            if let Some(cell) = cell {
                (item.grid_x, item.grid_y) = cell;
            }
            let (line, other_line) = (item_line("me", &item), item_line("them", &item));
            items.insert(ii, item);
            if cell.is_none() {
                return ("fail offer_full\n".to_string(), Vec::new());
            }
            let sess_id = sess.id;
            let other_party = if side == 0 { sess.target.clone() } else { sess.requester.clone() };
            send_to_player(&other_party, &mut accounts, &other_line);
            format!("{line}ok trade_move {sess_id}\n")
        }
        "trade_remove" => {
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return ("fail trade_remove <item_uid> [tab gx gy]\n".to_string(), Vec::new());
            };
            let tab = parts.next().and_then(|v| v.parse::<u8>().ok()).filter(|t| *t < BAG_TABS);
            let bag_cell = tab.zip(parse_cell(parts));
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
            let mut item = trades.sessions[idx].offers[side].items.remove(ii);
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            trades.sessions[idx].locked = [false, false];
            trades.sessions[idx].confirmed = [false, false];
            if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                let (w, h) = item.dims();
                let free = |&(tab, (x, y)): &(u8, (u8, u8))| {
                    grid_can_place(&r.stats.bag, tab, BAG_GRID_W, BAG_GRID_H, x as usize, y as usize, w, h, None)
                };
                if let Some((tab, (x, y))) = bag_cell.filter(free) {
                    (item.grid_tab, item.grid_x, item.grid_y) = (tab, x, y);
                    r.stats.bag.push(item);
                } else {
                    return_items(world, r, vec![item]);
                }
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
            let other_party = if other(side) == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };
            // `KPlayer::TradeDecision` (`0x080cdcc0`): both players must be on the same map.
            if role_of(&other_party, &accounts).map(|r| r.world) != Some(my_world) {
                return ("fail trade_too_far\n".to_string(), Vec::new());
            }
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
            let other_party = if other(side) == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };
            // `KPlayer::TradeDecision` (`0x080cdcc0`): both players must be on the same map.
            if role_of(&other_party, &accounts).map(|r| r.world) != Some(my_world) {
                return ("fail trade_too_far\n".to_string(), Vec::new());
            }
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
            req_vit: 0,
            req_eng: 0,
            req_series: None,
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
            ma_levels: [0; 6],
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
            last_chat_tick: None,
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

    fn placed(uid: u32, (x, y): (u8, u8), w: u8, h: u8) -> ItemInstance {
        ItemInstance { grid_x: x, grid_y: y, ..make_item(uid, w, h, 0) }
    }

    #[test]
    fn the_trade_room_has_8x4_cells() {
        let mut items = Vec::new();
        for uid in 1..=32 {
            let cell = room_cell(&items, (1, 1), None).expect("a free cell");
            items.push(placed(uid, cell, 1, 1));
        }
        assert_eq!((items[8].grid_x, items[8].grid_y), (0, 1), "row by row");
        assert_eq!(room_cell(&items, (1, 1), None), None);
    }

    #[test]
    fn an_item_takes_the_wanted_cell_of_the_trade_room_when_it_is_free() {
        let items = [placed(1, (2, 0), 2, 2)];
        assert_eq!(room_cell(&items, (2, 2), Some((4, 1))), Some((4, 1)));
        assert_eq!(room_cell(&items, (2, 2), Some((1, 1))), None, "on the other item");
        assert_eq!(room_cell(&items, (2, 2), Some((7, 0))), None, "over the right edge");
        assert_eq!(room_cell(&items, (1, 2), Some((0, 3))), None, "over the lower edge");
        assert_eq!(room_cell(&items, (2, 4), None), Some((0, 0)));
        assert_eq!(room_cell(&items, (3, 1), None), Some((4, 0)));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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

    /// Two players do the whole trade with the commands of the window.
    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn a_trade_keeps_the_cells_and_unlocks_after_a_change() {
        let Some(world) = crate::listen::tests::world_with_role("a") else { return };
        let Some(tables) = load_tables() else { return };
        {
            let mut accounts = world.accounts.lock().unwrap();
            let a = accounts.get_mut("a").unwrap().role.as_mut().unwrap();
            (a.world, a.x, a.y) = (53, 50000, 100000);
            a.stats.bag = vec![ItemInstance { count: 5, ..make_item(10, 1, 1, 1) }, placed(11, (3, 0), 2, 2)];
            a.stats.cash = 100;
            let b = Account { password: String::new(), role: Some(make_role("B", &tables)), active_session: None };
            accounts.insert("b".into(), b);
        }
        let run = |who: &str, line: &str| {
            let mut parts = line.split_whitespace();
            let verb = parts.next().unwrap();
            command(&world, who, verb, &mut parts).0
        };
        let events = |who: &str| {
            let mut accounts = world.accounts.lock().unwrap();
            std::mem::take(&mut accounts.get_mut(who).unwrap().role.as_mut().unwrap().pending_events)
        };
        assert!(run("a", &format!("trade {}", fnv1a("b"))).contains("ok trade"));
        assert!(run("b", "trade_accept").contains("trade_open"));
        events("b");

        assert!(run("a", "trade_offer 11 1 6 1").starts_with("trade_item me 11 "));
        let line = events("b").into_iter().find(|l| l.starts_with("trade_item them 11 ")).expect("the item line");
        assert!(line.contains(":2:2:6:1"), "size and cell: {line}");
        assert!(run("a", "trade_offer 10 2 7 2").contains("fail offer_full"), "on the other item");
        run("a", "trade_offer 10 2 0 0");
        run("b", "trade_lock");
        assert!(run("a", "trade_move 11 2 1").contains("ok trade_move"));
        assert!(world.trades.lock().unwrap().sessions[0].locked[1], "the offer is the same");
        assert!(run("a", "trade_cash 40").contains("trade_locked them 0"));
        assert!(!world.trades.lock().unwrap().sessions[0].locked[1], "the offer changed");

        run("a", "trade_remove 11 2 4 5");
        {
            let accounts = world.accounts.lock().unwrap();
            let bag = &accounts["a"].role.as_ref().unwrap().stats.bag;
            let it = bag.iter().find(|i| i.uid == 11).unwrap();
            assert_eq!((it.grid_tab, it.grid_x, it.grid_y), (2, 4, 5));
        }
        for (who, line) in [("a", "trade_lock"), ("b", "trade_lock"), ("a", "trade_confirm"), ("b", "trade_confirm")] {
            assert!(run(who, line).contains("ok trade"), "{who} {line}");
        }
        let accounts = world.accounts.lock().unwrap();
        let stats = |who: &str| &accounts[who].role.as_ref().unwrap().stats;
        assert_eq!(stats("a").cash, 60);
        assert_eq!(stats("a").bag.iter().find(|i| i.uid == 10).unwrap().count, 3);
        assert!(stats("b").bag.iter().any(|i| i.genre == 1 && i.count == 2));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn trade_rejects_diff_map_on_accept_lock_and_confirm_without_losing_items() {
        let Some(world) = crate::listen::tests::world_with_role("a") else { return };
        let Some(tables) = load_tables() else { return };
        {
            let mut accounts = world.accounts.lock().unwrap();
            let a = accounts.get_mut("a").unwrap().role.as_mut().unwrap();
            (a.world, a.x, a.y) = (53, 50000, 100000);
            a.stats.bag = vec![make_item(77, 1, 1, 1)];
            let b = Account { password: String::new(), role: Some(make_role("B", &tables)), active_session: None };
            accounts.insert("b".into(), b);
        }
        let run = |who: &str, line: &str| {
            let mut parts = line.split_whitespace();
            let verb = parts.next().unwrap();
            command(&world, who, verb, &mut parts).0
        };

        assert!(run("a", &format!("trade {}", fnv1a("b"))).contains("ok trade"));

        // Target changes map before accepting.
        world.accounts.lock().unwrap().get_mut("b").unwrap().role.as_mut().unwrap().world = 54;
        assert!(run("b", "trade_accept").contains("fail trade_too_far"));
        assert!(!world.trades.lock().unwrap().sessions[0].accepted);

        // Return to same map, accept, offer item, lock both.
        world.accounts.lock().unwrap().get_mut("b").unwrap().role.as_mut().unwrap().world = 53;
        assert!(run("b", "trade_accept").contains("ok trade_accept"));
        assert!(run("a", "trade_offer 77 1").contains("ok trade_offer"));
        assert!(run("a", "trade_lock").contains("ok trade_lock"));
        assert!(run("b", "trade_lock").contains("ok trade_lock"));

        // Target changes map before confirming: lock/confirm must reject without losing items.
        world.accounts.lock().unwrap().get_mut("b").unwrap().role.as_mut().unwrap().world = 54;
        assert!(run("a", "trade_confirm").contains("fail trade_too_far"));
        assert!(run("b", "trade_confirm").contains("fail trade_too_far"));
        assert!(run("b", "trade_lock").contains("fail trade_too_far"));
        assert!(world.accounts.lock().unwrap()["a"].role.as_ref().unwrap().stats.bag.is_empty());

        // Closing for map change returns the escrowed item to its owner.
        close_for_player(&world, "b", "map_change");
        assert!(world.trades.lock().unwrap().sessions.is_empty());
        assert!(world.accounts.lock().unwrap()["a"].role.as_ref().unwrap().stats.bag.iter().any(|i| i.uid == 77));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn open_trade_survives_past_120_seconds_while_invite_expires() {
        let Some(world) = crate::listen::tests::world_with_role("a") else { return };
        let Some(tables) = load_tables() else { return };
        {
            let mut accounts = world.accounts.lock().unwrap();
            let a = accounts.get_mut("a").unwrap().role.as_mut().unwrap();
            (a.world, a.x, a.y) = (53, 50000, 100000);
            a.stats.bag = vec![make_item(88, 1, 1, 1)];
            let b = Account { password: String::new(), role: Some(make_role("B", &tables)), active_session: None };
            accounts.insert("b".into(), b);
        }
        let run = |who: &str, line: &str| {
            let mut parts = line.split_whitespace();
            let verb = parts.next().unwrap();
            command(&world, who, verb, &mut parts).0
        };

        // 1) Unaccepted invite still expires after INVITE_TTL_TICKS.
        world.frames.store(0, Ordering::Relaxed);
        assert!(run("a", &format!("trade {}", fnv1a("b"))).contains("ok trade"));
        tick(&world, INVITE_TTL_TICKS + 1);
        assert!(world.trades.lock().unwrap().sessions.is_empty(), "pending invite must expire");

        // 2) Accepted trade stays open past 120s and still completes.
        world.frames.store(0, Ordering::Relaxed);
        assert!(run("a", &format!("trade {}", fnv1a("b"))).contains("ok trade"));
        assert!(run("b", "trade_accept").contains("ok trade_accept"));
        assert!(run("a", "trade_offer 88 1").contains("ok trade_offer"));
        tick(&world, 18 * 120 + 1000);
        assert_eq!(world.trades.lock().unwrap().sessions.len(), 1, "open trade must not time out at 120s");
        for (who, cmd) in [("a", "trade_lock"), ("b", "trade_lock"), ("a", "trade_confirm"), ("b", "trade_confirm")] {
            assert!(run(who, cmd).contains("ok trade"), "{who} {cmd}");
        }
        assert!(world.accounts.lock().unwrap()["b"].role.as_ref().unwrap().stats.bag.iter().any(|i| i.uid == 88));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn trade_accept_stands_up_seated_players() {
        let Some(world) = crate::listen::tests::world_with_role("a") else { return };
        let Some(tables) = load_tables() else { return };
        {
            let mut accounts = world.accounts.lock().unwrap();
            let a = accounts.get_mut("a").unwrap().role.as_mut().unwrap();
            (a.world, a.x, a.y) = (53, 50000, 100000);
            a.stats.move_state = crate::player::MoveState::Sit;
            a.stat_dirty = false;
            let mut rb = make_role("B", &tables);
            rb.stats.move_state = crate::player::MoveState::Sit;
            rb.stat_dirty = false;
            accounts.insert("b".into(), Account { password: String::new(), role: Some(rb), active_session: None });
        }
        let run = |who: &str, line: &str| {
            let mut parts = line.split_whitespace();
            let verb = parts.next().unwrap();
            command(&world, who, verb, &mut parts).0
        };
        assert!(run("a", &format!("trade {}", fnv1a("b"))).contains("ok trade"));
        assert!(run("b", "trade_accept").contains("ok trade_accept"));
        let accounts = world.accounts.lock().unwrap();
        let a = accounts["a"].role.as_ref().unwrap();
        let b = accounts["b"].role.as_ref().unwrap();
        assert_eq!(a.stats.move_state, crate::player::MoveState::Stand);
        assert_eq!(b.stats.move_state, crate::player::MoveState::Stand);
        assert!(a.stat_dirty);
        assert!(b.stat_dirty);
    }
}
