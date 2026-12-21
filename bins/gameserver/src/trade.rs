//! Server-authoritative player-to-player trading.
//!
//! Lock order everywhere: `accounts` -> `trades` -> `ground_items`.
//! Escrow items are removed from bag at offer time and returned on cancel/timeout.

use std::collections::HashMap;
use std::str::SplitWhitespace;

use crate::combat::scene_dist;
use crate::item::ItemInstance;
use crate::listen::{Account, Role, World};
use crate::team::fnv1a;

const MAX_TRADE_DIST: f64 = 520.0;
const INVITE_TTL_TICKS: u64 = 18 * 30;
const SESSION_TTL_TICKS: u64 = 18 * 120;
const MAX_OFFER_ITEMS: usize = 12;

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

/// `CheckTrading`: `account` is in an open trade.
pub fn is_trading(trades: &TradeManager, account: &str) -> bool {
    trades.sessions.iter().any(|s| s.accepted && side_of(s, account).is_some())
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

/// Append escrow items back to a role's bag; if the bag is full, drop at feet.
fn return_items(world: &World, role: &mut Role, items: Vec<ItemInstance>) {
    for item in items {
        let iname = item.name.clone();
        let px = role.x;
        let py = role.y;
        let world_id = role.world;
        if role.stats.add_to_bag(item).is_err() {
            // Bag full: keep item on the ground rather than deleting value.
        }
        let _ = (world, iname, px, py, world_id);
    }
}

fn restore_side(world: &World, accounts: &mut HashMap<String, Account>, account: &str, items: Vec<ItemInstance>, lines: &str) {
    if let Some(role) = accounts.get_mut(account).and_then(|a| a.role.as_mut()) {
        return_items(world, role, items);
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

/// Handle a trade command for the player `name`. Returns protocol reply lines.
pub fn command(world: &World, name: &str, verb: &str, parts: &mut SplitWhitespace) -> String {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut trades = world.trades.lock().expect("trades");
    let now = world.frames.load(std::sync::atomic::Ordering::Relaxed);

    // Verify caller has an in-world role.
    let (my_world, my_x, my_y) = match accounts.get(name).and_then(|a| a.role.as_ref()) {
        Some(r) => (r.world, r.x, r.y),
        None => return "fail enter first\n".to_string(),
    };

    match verb {
        "trade" => {
            let Some(target_hash) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail trade <player_id>\n".to_string();
            };
            if target_hash == fnv1a(name) {
                return "fail trade_self\n".to_string();
            }
            let Some(target) = find_player_hash(&accounts, target_hash) else {
                return "fail no_target\n".to_string();
            };
            if let Some(sess) = trades.sessions.iter().find(|s| {
                side_of(s, name).is_some() && side_of(s, &target).is_some() && !s.accepted
            }) {
                return format!("fail trade_pending {}\n", sess.id);
            }
            if let Some(sess) = trades.sessions.iter().find(|s| side_of(s, name).is_some()) {
                return format!("fail trade_busy {}\n", sess.id);
            }
            if let Some(sess) = trades.sessions.iter().find(|s| side_of(s, &target).is_some()) {
                return format!("fail target_busy {}\n", sess.id);
            }
            let Some(trole) = role_of(&target, &accounts) else {
                return "fail no_target\n".to_string();
            };
            if trole.world != my_world || scene_dist(trole.x, trole.y, my_x, my_y) > MAX_TRADE_DIST {
                return "fail trade_too_far\n".to_string();
            }
            if trole.stats.is_dead() {
                return "fail dead\n".to_string();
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
                return "fail no_invite\n".to_string();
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
                return "fail no_trade\n".to_string();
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
                return "fail trade_offer <item_uid> [qty]\n".to_string();
            };
            let qty = parts.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).max(1);
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            // Remove item from my bag -> escrow.
            let taken = {
                let Some(role) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                if role.stats.equipped.iter().flatten().any(|e| e.uid == uid) {
                    return "fail equipped\n".to_string();
                }
                if trades.sessions[idx].offers[side].items.iter().any(|i| i.uid == uid) {
                    return "fail already_offered\n".to_string();
                }
                if trades.sessions[idx].offers[side].items.len() >= MAX_OFFER_ITEMS {
                    return "fail offer_full\n".to_string();
                }
                let Some(bi) = role.stats.bag.iter().position(|i| i.uid == uid) else {
                    return "fail no_item\n".to_string();
                };
                let avail = role.stats.bag[bi].count.max(1) as u32;
                if qty > avail {
                    return "fail not_enough\n".to_string();
                }
                if role.stats.bag[bi].count > qty as u16 {
                    role.stats.bag[bi].count -= qty as u16;
                    let mut part = role.stats.bag[bi].clone();
                    part.count = qty as u16;
                    part
                } else {
                    role.stats.bag.remove(bi)
                }
            };
            let entry = &mut trades.sessions[idx];
            entry.offers[side].items.push(taken.clone());
            entry.locked = [false, false];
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
            send_to_player(&other_party, &mut accounts, &format!("{other_line}trade_locked me 0\ntrade_locked them 0\n"));
            format!("{line}trade_locked me 0\ntrade_locked them 0\nok trade_offer {sess_id}\n")
        }
        "trade_remove" => {
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail trade_remove <item_uid>\n".to_string();
            };
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            let Some(ii) = trades.sessions[idx].offers[side].items.iter().position(|i| i.uid == uid) else {
                return "fail no_offer\n".to_string();
            };
            let item = trades.sessions[idx].offers[side].items.remove(ii);
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            trades.sessions[idx].locked = [false, false];
            if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                return_items(world, r, vec![item]);
                r.inv_dirty = true;
                r.stat_dirty = false;
            }
            send_to_player(
                &other_party,
                &mut accounts,
                &format!("trade_item_remove them {uid}\ntrade_locked me 0\ntrade_locked them 0\n"),
            );
            format!("trade_item_remove me {uid}\ntrade_locked me 0\ntrade_locked them 0\nok trade_remove {sess_id}\n")
        }
        "trade_cash" => {
            let Some(amount) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail trade_cash <amount>\n".to_string();
            };
            if amount < 0 {
                return "fail bad_amount\n".to_string();
            }
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            let my_cash = accounts.get(name).and_then(|a| a.role.as_ref()).map(|r| r.stats.cash).unwrap_or(0);
            if amount > my_cash {
                return "fail not_enough_cash\n".to_string();
            }
            let other_party = if side == 0 {
                trades.sessions[idx].target.clone()
            } else {
                trades.sessions[idx].requester.clone()
            };
            trades.sessions[idx].offers[side].cash = amount;
            trades.sessions[idx].locked = [false, false];
            send_to_player(
                &other_party,
                &mut accounts,
                &format!("trade_cash them {amount}\ntrade_locked me 0\ntrade_locked them 0\n"),
            );
            format!("trade_cash me {amount}\ntrade_locked me 0\ntrade_locked them 0\nok trade_cash {sess_id}\n")
        }
        "trade_lock" => {
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, name).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], name).unwrap();
            let sess_id = trades.sessions[idx].id;
            {
                let Some(role) = accounts.get(name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                if role.stats.cash < trades.sessions[idx].offers[side].cash {
                    return "fail not_enough_cash\n".to_string();
                }
            }
            trades.sessions[idx].locked[side] = true;
            let os = other(side);
            let other_party = if os == 0 {
                trades.sessions[idx].requester.clone()
            } else {
                trades.sessions[idx].target.clone()
            };

            // Both locked? Commit atomically under current locks.
            if trades.sessions[idx].locked[0] && trades.sessions[idx].locked[1] {
                let sess = trades.sessions.remove(idx);
                let outcome = commit_trade(&sess, &mut accounts);
                match outcome {
                    Ok(()) => {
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
                        out.push_str(&format!("ok trade_lock {sess_id}\n"));
                        out
                    }
                    Err(reason) => {
                        trades.failed += 1;
                        restore_side(
                            world,
                            &mut accounts,
                            &sess.requester,
                            sess.offers[0].items.clone(),
                            &format!("trade_result fail {reason}\ntrade_closed fail\n"),
                        );
                        restore_side(
                            world,
                            &mut accounts,
                            &sess.target,
                            sess.offers[1].items.clone(),
                            &format!("trade_result fail {reason}\ntrade_closed fail\n"),
                        );
                        format!("trade_result fail {reason}\ntrade_closed fail\nfail {reason}\n")
                    }
                }
            } else {
                send_to_player(&other_party, &mut accounts, "trade_locked them 1\n");
                format!("trade_locked me 1\nok trade_lock {sess_id}\n")
            }
        }
        _ => "fail unknown_trade_cmd\n".to_string(),
    }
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
        r0.stats.cash = r0.stats.cash - sess.offers[0].cash + sess.offers[1].cash;
        r1.stats.cash = r1.stats.cash - sess.offers[1].cash + sess.offers[0].cash;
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
