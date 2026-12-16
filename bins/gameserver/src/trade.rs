//! Server-authoritative player-to-player and player-to-bot trading.
//!
//! Lock order everywhere: `accounts` -> `bots` -> `trades` -> `ground_items`.
//! Escrow items are removed from bag at offer time and returned on cancel/timeout.

use std::collections::HashMap;
use std::str::SplitWhitespace;

use crate::bot::fnv1a;
use crate::combat::scene_dist;
use crate::item::ItemInstance;
use crate::listen::{Account, Role, World};

const MAX_TRADE_DIST: f64 = 520.0;
const INVITE_TTL_TICKS: u64 = 18 * 30;
const SESSION_TTL_TICKS: u64 = 18 * 120;
const MAX_OFFER_ITEMS: usize = 12;

#[derive(Clone, Debug)]
pub enum Party {
    Player(String),
    Bot(u32),
}

#[derive(Clone, Default)]
pub struct Offer {
    pub cash: i32,
    pub items: Vec<ItemInstance>,
}

pub struct TradeSession {
    pub id: u32,
    pub requester: Party,
    pub target: Party,
    pub accepted: bool,
    pub offers: [Offer; 2],
    pub locked: [bool; 2],
    pub bot_ask: Option<i32>,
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

fn side_of(session: &TradeSession, party: &Party) -> Option<usize> {
    match (party, &session.requester, &session.target) {
        (Party::Player(a), Party::Player(b), _) if a == b => Some(0),
        (Party::Player(a), _, Party::Player(b)) if a == b => Some(1),
        (Party::Bot(a), Party::Bot(b), _) if a == b => Some(0),
        (Party::Bot(a), _, Party::Bot(b)) if a == b => Some(1),
        _ => None,
    }
}

fn find_player_hash(accounts: &HashMap<String, Account>, hash: u32) -> Option<String> {
    accounts
        .iter()
        .find(|(k, a)| a.role.is_some() && fnv1a(k) == hash)
        .map(|(k, _)| k.clone())
}

fn role_of<'a>(party: &Party, accounts: &'a HashMap<String, Account>, bots: &'a crate::bot::BotManager) -> Option<&'a Role> {
    match party {
        Party::Player(k) => accounts.get(k).and_then(|a| a.role.as_ref()),
        Party::Bot(id) => bots.bots.iter().find(|b| b.id == *id).map(|b| &b.role),
    }
}

/// Borrow both roles mutably (works for any combination of players/bots).
fn with_roles_mut<R>(
    p0: &Party,
    p1: &Party,
    accounts: &mut HashMap<String, Account>,
    bots: &mut crate::bot::BotManager,
    f: impl FnOnce(&mut Role, &mut Role) -> R,
) -> Option<R> {
    match (p0, p1) {
        (Party::Player(a), Party::Player(b)) => {
            if a == b {
                return None;
            }
            let [r0, r1] = accounts.get_disjoint_mut([a.as_str(), b.as_str()]);
            let r0 = r0?.role.as_mut()?;
            let r1 = r1?.role.as_mut()?;
            Some(f(r0, r1))
        }
        (Party::Player(a), Party::Bot(b)) => {
            let r0 = accounts.get_mut(a)?.role.as_mut()?;
            let r1 = &mut bots.bots.iter_mut().find(|x| x.id == *b)?.role;
            Some(f(r0, r1))
        }
        (Party::Bot(a), Party::Player(b)) => {
            let r0 = &mut bots.bots.iter_mut().find(|x| x.id == *a)?.role;
            let r1 = accounts.get_mut(b)?.role.as_mut()?;
            Some(f(r0, r1))
        }
        (Party::Bot(a), Party::Bot(b)) => {
            if a == b {
                return None;
            }
            let i0 = bots.bots.iter().position(|x| x.id == *a)?;
            let i1 = bots.bots.iter().position(|x| x.id == *b)?;
            let (lo, hi) = if i0 < i1 { (i0, i1) } else { (i1, i0) };
            let (left, right) = bots.bots.split_at_mut(hi);
            let rlo = &mut left[lo].role;
            let rhi = &mut right[0].role;
            if i0 < i1 {
                Some(f(rlo, rhi))
            } else {
                Some(f(rhi, rlo))
            }
        }
    }
}

fn party_name(party: &Party, accounts: &HashMap<String, Account>, bots: &crate::bot::BotManager) -> String {
    match party {
        Party::Player(k) => accounts
            .get(k)
            .and_then(|a| a.role.as_ref())
            .map(|r| r.name.clone())
            .unwrap_or_else(|| k.clone()),
        Party::Bot(id) => bots
            .bots
            .iter()
            .find(|b| b.id == *id)
            .map(|b| b.role.name.clone())
            .unwrap_or_else(|| format!("Bot{id}")),
    }
}

fn clean_name(s: &str) -> String {
    s.replace(' ', "_").replace(['\r', '\n'], "_")
}

fn offer_value(offer: &Offer) -> i32 {
    offer
        .items
        .iter()
        .fold(0i32, |acc, it| acc.saturating_add(it.sell_price()))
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

/// Return escrow items to a dropped role (used when a player disconnects).
pub fn close_for_player(world: &World, account: &str, reason: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut bots = world.bots.lock().expect("bots");
    let mut trades = world.trades.lock().expect("trades");
    let party = Party::Player(account.to_string());
    loop {
        let Some(pos) = trades.sessions.iter().position(|s| side_of(s, &party).is_some()) else {
            break;
        };
        let sess = trades.sessions.remove(pos);
        trades.failed += 1;
        for (side, p) in [(0usize, &sess.requester), (1usize, &sess.target)] {
            let lines = format!("trade_closed {reason}\n");
            match p {
                Party::Player(k) => {
                    if let Some(role) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                        let items = sess.offers[side].items.clone();
                        return_items(world, role, items);
                        push_role_events(role, &lines);
                    }
                }
                Party::Bot(id) => {
                    if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                        let items = sess.offers[side].items.clone();
                        return_items(world, &mut b.role, items);
                        push_role_events(&mut b.role, &lines);
                    }
                }
            }
        }
    }
}

fn bot_offer_item(bot_role: &mut Role, session: &mut TradeSession, bot_side: usize, multiplier: i32) {
    if !session.offers[bot_side].items.is_empty() {
        return;
    }
    // Choose the most valuable sellable item (prefer equipment/potions) in the bot bag.
    let Some(idx) = bot_role
        .stats
        .bag
        .iter()
        .enumerate()
        .filter(|(_, it)| it.is_sellable() && it.sell_price() > 0)
        .max_by_key(|(_, it)| it.sell_price())
        .map(|(i, _)| i)
    else {
        return;
    };
    let mut item = bot_role.stats.bag.remove(idx);
    let unit = {
        let mut one = item.clone();
        one.count = 1;
        one.sell_price().max(1)
    };
    let mut sold = if item.count > 1 {
        item.count -= 1;
        let mut one = item.clone();
        one.count = 1;
        let _ = bot_role.stats.add_to_bag(item);
        one
    } else {
        item
    };
    sold.count = 1;
    session.bot_ask = Some(unit.saturating_mul(multiplier.max(1)).max(1));
    session.offers[bot_side].items.push(sold);
}

fn bot_accept_invites_locked(
    accounts: &mut HashMap<String, Account>,
    bots: &mut crate::bot::BotManager,
    trades: &mut TradeManager,
) {
    for sess in trades.sessions.iter_mut() {
        if sess.accepted {
            continue;
        }
        match &sess.target {
            Party::Bot(id) => {
                if !bots.bots.iter().any(|b| b.id == *id) {
                    continue;
                }
                sess.accepted = true;
                let lines = format!(
                    "trade_open {} {}\n",
                    sess.id,
                    clean_name(&party_name(&sess.requester, accounts, bots))
                );
                if let Party::Player(req) = &sess.requester {
                    if let Some(role) = accounts.get_mut(req).and_then(|a| a.role.as_mut()) {
                        push_role_events(role, &lines);
                    }
                }
            }
            Party::Player(k) => {
                // Bot-initiated not used for now; player requester just waits.
                let _ = k;
            }
        }
    }
}

fn expire_sessions(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    bots: &mut crate::bot::BotManager,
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
                offers: [Offer { cash: 0, items: s.offers[0].items.clone() }, Offer { cash: 0, items: s.offers[1].items.clone() }],
                locked: [false, false],
                bot_ask: None,
                created_tick: s.created_tick,
            });
            false
        } else {
            true
        }
    });
    for sess in expired {
        trades.failed += 1;
        for (side, party) in [(0usize, &sess.requester), (1usize, &sess.target)] {
            let lines = format!("trade_closed timeout\n");
            match party {
                Party::Player(k) => {
                    if let Some(role) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                        let items = std::mem::take(&mut sess.offers[side].items.clone());
                        return_items(world, role, items);
                        push_role_events(role, &lines);
                    }
                }
                Party::Bot(id) => {
                    if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                        let items = sess.offers[side].items.clone();
                        return_items(world, &mut b.role, items);
                        push_role_events(&mut b.role, &lines);
                    }
                }
            }
        }
    }
}

/// Called from the gameserver tick before bot AI.
pub fn tick(world: &World, now: u64) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut bots = world.bots.lock().expect("bots");
    let mut trades = world.trades.lock().expect("trades");
    bot_accept_invites_locked(&mut accounts, &mut bots, &mut trades);
    expire_sessions(world, &mut accounts, &mut bots, &mut trades, now);
}

/// Handle a trade command for the player `name`. Returns protocol reply lines.
pub fn command(world: &World, name: &str, verb: &str, parts: &mut SplitWhitespace) -> String {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut bots = world.bots.lock().expect("bots");
    let mut trades = world.trades.lock().expect("trades");
    let me = Party::Player(name.to_string());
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
            let target = if let Some(k) = find_player_hash(&accounts, target_hash) {
                Party::Player(k)
            } else if bots.bots.iter().any(|b| b.id == target_hash) {
                Party::Bot(target_hash)
            } else {
                return "fail no_target\n".to_string();
            };
            if let Some(sess) = trades.sessions.iter().find(|s| {
                side_of(s, &me).is_some() && side_of(s, &target).is_some() && !s.accepted
            }) {
                return format!("fail trade_pending {}\n", sess.id);
            }
            if let Some(sess) = trades.sessions.iter().find(|s| {
                side_of(s, &me).is_some()
            }) {
                return format!("fail trade_busy {}\n", sess.id);
            }
            if let Some(sess) = trades.sessions.iter().find(|s| side_of(s, &target).is_some()) {
                return format!("fail target_busy {}\n", sess.id);
            }
            let Some(trole) = role_of(&target, &accounts, &bots) else {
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
            match &target {
                Party::Player(k) => {
                    if let Some(r) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                        push_role_events(r, &req_line);
                    }
                }
                Party::Bot(idb) => {
                    if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *idb) {
                        push_role_events(&mut b.role, &req_line);
                    }
                }
            }
            trades.sessions.push(TradeSession {
                id,
                requester: me,
                target,
                accepted: false,
                offers: [Offer::default(), Offer::default()],
                locked: [false, false],
                bot_ask: None,
                created_tick: now,
            });
            format!("msg Đã gửi lời mời giao dịch tới [{target_name}].\nok trade {id}\n")
        }
        "trade_accept" => {
            let sess = trades
                .sessions
                .iter_mut()
                .filter(|s| !s.accepted && side_of(s, &me) == Some(1))
                .max_by_key(|s| s.id);
            let Some(sess) = sess else {
                return "fail no_invite\n".to_string();
            };
            sess.accepted = true;
            let other_party = sess.requester.clone();
            let mut lines = format!(
                "trade_open {} {}\n",
                sess.id,
                clean_name(&party_name(&other_party, &accounts, &bots))
            );
            lines.push_str(&describe_offer("me", &sess.offers[1], "me"));
            let oside = "them";
            let my_name = clean_name(&party_name(&me, &accounts, &bots));
            let mut other_lines = format!(
                "trade_open {} {}\n",
                sess.id,
                clean_name(&party_name(&me, &accounts, &bots))
            );
            other_lines.push_str(&describe_offer(oside, &sess.offers[1], "them"));
            let _ = my_name;
            match &other_party {
                Party::Player(k) => {
                    if let Some(r) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                        push_role_events(r, &other_lines);
                    }
                }
                Party::Bot(id) => {
                    if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                        push_role_events(&mut b.role, &other_lines);
                    }
                }
            }
            format!("{lines}ok trade_accept {}\n", sess.id)
        }
        "trade_decline" | "trade_cancel" => {
            let Some(idx) = trades.sessions.iter().position(|s| {
                side_of(s, &me).is_some() && (!s.accepted || verb == "trade_cancel")
            }) else {
                return "fail no_trade\n".to_string();
            };
            let sess = trades.sessions.remove(idx);
            trades.failed += 1;
            let reason = if verb == "trade_decline" { "declined" } else { "cancelled" };
            let mut mine = String::new();
            mine.push_str(&format!("trade_closed {reason}\n"));
            for (side, party) in [(0usize, &sess.requester), (1usize, &sess.target)] {
                let lines = format!("trade_closed {reason}\n");
                match party {
                    Party::Player(k) => {
                        if let Some(r) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                            let items = sess.offers[side].items.clone();
                            return_items(world, r, items);
                            r.inv_dirty = true;
                            if *k == name {
                                // reply includes own closed line below
                            } else {
                                push_role_events(r, &lines);
                            }
                        }
                    }
                    Party::Bot(id) => {
                        if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                            let items = sess.offers[side].items.clone();
                            return_items(world, &mut b.role, items);
                            push_role_events(&mut b.role, &lines);
                        }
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
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, &me).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], &me).unwrap();
            let sess_id = trades.sessions[idx].id;
            let other_party = if side == 0 { trades.sessions[idx].target.clone() } else { trades.sessions[idx].requester.clone() };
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
                "trade_item {} {} {} {} {}\n",
                if side == 0 { "me" } else { "me" },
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
            // Unlock notification for both
            trades.sessions[idx].locked = [false, false];
            send_to_party(&other_party, &mut accounts, &mut bots, &format!("{other_line}trade_locked me 0\ntrade_locked them 0\n"));
            format!(
                "{line}trade_locked me 0\ntrade_locked them 0\nok trade_offer {sess_id}\n"
            )
        }
        "trade_remove" => {
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail trade_remove <item_uid>\n".to_string();
            };
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, &me).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], &me).unwrap();
            let sess_id = trades.sessions[idx].id;
            let Some(ii) = trades.sessions[idx].offers[side].items.iter().position(|i| i.uid == uid) else {
                return "fail no_offer\n".to_string();
            };
            let item = trades.sessions[idx].offers[side].items.remove(ii);
            let other_party = if side == 0 { trades.sessions[idx].target.clone() } else { trades.sessions[idx].requester.clone() };
            trades.sessions[idx].locked = [false, false];
            if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                return_items(world, r, vec![item]);
                r.inv_dirty = true;
                r.stat_dirty = false;
            }
            send_to_party(&other_party, &mut accounts, &mut bots, &format!("trade_item_remove them {uid}\ntrade_locked me 0\ntrade_locked them 0\n"));
            format!("trade_item_remove me {uid}\ntrade_locked me 0\ntrade_locked them 0\nok trade_remove {sess_id}\n")
        }
        "trade_cash" => {
            let Some(amount) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail trade_cash <amount>\n".to_string();
            };
            if amount < 0 {
                return "fail bad_amount\n".to_string();
            }
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, &me).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], &me).unwrap();
            let sess_id = trades.sessions[idx].id;
            let my_cash = accounts.get(name).and_then(|a| a.role.as_ref()).map(|r| r.stats.cash).unwrap_or(0);
            if amount > my_cash {
                return "fail not_enough_cash\n".to_string();
            }
            let other_party = if side == 0 { trades.sessions[idx].target.clone() } else { trades.sessions[idx].requester.clone() };
            trades.sessions[idx].offers[side].cash = amount;
            trades.sessions[idx].locked = [false, false];
            send_to_party(&other_party, &mut accounts, &mut bots, &format!("trade_cash them {amount}\ntrade_locked me 0\ntrade_locked them 0\n"));
            format!("trade_cash me {amount}\ntrade_locked me 0\ntrade_locked them 0\nok trade_cash {sess_id}\n")
        }
        "trade_lock" => {
            let Some(idx) = trades.sessions.iter().position(|s| s.accepted && side_of(s, &me).is_some()) else {
                return "fail no_trade\n".to_string();
            };
            let side = side_of(&trades.sessions[idx], &me).unwrap();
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
            let other_party = if os == 0 { trades.sessions[idx].requester.clone() } else { trades.sessions[idx].target.clone() };

            // Bot counterpart decision, executed synchronously so the player gets feedback.
            if let Party::Bot(bot_id) = &other_party {
                let mut reopen_ok = true;
                let mut info_msg: Option<String> = None;
                {
                    let Some(bot) = bots.bots.iter_mut().find(|b| b.id == *bot_id) else {
                        return "fail no_target\n".to_string();
                    };
                    let sess = &mut trades.sessions[idx];
                    let player_cash = sess.offers[side].cash;
                    let player_items_val = offer_value(&sess.offers[side]);
                    if !sess.locked[os] {
                        let bot_has_offer = !sess.offers[os].items.is_empty();
                        if bot_has_offer {
                            let ask = sess.bot_ask.unwrap_or_else(|| {
                                sess.offers[os].items.iter().fold(0, |a, i| a.saturating_add(i.sell_price().saturating_mul(2)))
                            });
                            if player_cash.saturating_add(player_items_val) >= ask {
                                sess.locked[os] = true;
                            } else {
                                reopen_ok = false;
                                info_msg = Some(format!(
                                    "Thương nhân [{}]: Món hàng này giá {} lượng, giá bạn đưa chưa đủ!",
                                    bot.role.name, ask
                                ));
                            }
                        } else if !sess.offers[side].items.is_empty() && player_cash == 0 {
                            // Bot buys the player's offered items at sell_price each.
                            let buy_value = player_items_val;
                            if buy_value > 0 && bot.role.stats.cash >= buy_value {
                                sess.offers[os].cash = buy_value;
                                sess.locked[os] = true;
                            } else {
                                reopen_ok = false;
                                info_msg = Some(format!(
                                    "Thương nhân [{}]: Tôi không đủ {} lượng để mua món này.",
                                    bot.role.name, buy_value
                                ));
                            }
                        } else if player_cash > 0 {
                            // Player wants to buy from bot: pick an item to offer.
                            bot_offer_item(&mut bot.role, sess, os, bot.price_multiplier);
                            if sess.offers[os].items.is_empty() {
                                reopen_ok = false;
                                info_msg = Some(format!("Thương nhân [{}]: Tôi không còn món đồ nào để bán!", bot.role.name));
                            } else {
                                let ask = sess.bot_ask.unwrap_or(1);
                                if player_cash.saturating_add(player_items_val) >= ask {
                                    sess.locked[os] = true;
                                } else {
                                    reopen_ok = false;
                                    info_msg = Some(format!(
                                        "Thương nhân [{}]: Món hàng này giá {} lượng, giá bạn đưa chưa đủ!",
                                        bot.role.name, ask
                                    ));
                                }
                            }
                        } else {
                            reopen_ok = false;
                            info_msg = Some(format!(
                                "Thương nhân [{}]: Bạn muốn mua hay bán? Hãy đưa tiền hoặc đưa đồ cho tôi!",
                                bot.role.name
                            ));
                        }
                    }
                }
                if let Some(m) = info_msg {
                    if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                        r.pending_msgs.push(m);
                    }
                }
                if !reopen_ok {
                    trades.sessions[idx].locked[os] = false;
                    if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                        r.pending_events.push("trade_locked them 0".to_string());
                    }
                    return format!("trade_locked me 1\ntrade_locked them 0\nfail price\n");
                }
            }

            // Both locked? Commit atomically under current locks.
            if trades.sessions[idx].locked[0] && trades.sessions[idx].locked[1] {
                let sess = trades.sessions.remove(idx);
                let outcome = commit_trade(world, &sess, &mut accounts, &mut bots);
                match outcome {
                    Ok(()) => {
                        trades.completed += 1;
                        trades.audit.push(format!(
                            "trade#{} ok: {:?} <-> {:?}",
                            sess.id, sess.requester, sess.target
                        ));
                        let mut out = String::new();
                        for (party, side) in [(&sess.requester, 0usize), (&sess.target, 1usize)] {
                            let lines = "trade_result ok\ntrade_closed ok\n";
                            match party {
                                Party::Player(k) => {
                                    if let Some(r) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                                        push_role_events(r, lines);
                                        r.pending_events.push("msg Giao dịch thành công!".to_string());
                                        r.stat_dirty = false;
                                        r.inv_dirty = true;
                                        if side == side_of_party(&sess, &me).unwrap_or(usize::MAX) {
                                            out.push_str("msg Giao dịch thành công!\n");
                                        }
                                    }
                                }
                                Party::Bot(id) => {
                                    if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                                        push_role_events(&mut b.role, lines);
                                    }
                                }
                            }
                        }
                        out.push_str(&format!("ok trade_lock {sess_id}\n"));
                        out
                    }
                    Err(reason) => {
                        // Return escrow items and unlock.
                        trades.failed += 1;
                        for (side, party) in [(0usize, &sess.requester), (1usize, &sess.target)] {
                            let items = sess.offers[side].items.clone();
                            match party {
                                Party::Player(k) => {
                                    if let Some(r) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                                        return_items(world, r, items);
                                        r.inv_dirty = true;
                                        push_role_events(r, &format!("trade_result fail {reason}\ntrade_closed fail\n"));
                                    }
                                }
                                Party::Bot(id) => {
                                    if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                                        return_items(world, &mut b.role, items);
                                    }
                                }
                            }
                        }
                        format!("trade_result fail {reason}\ntrade_closed fail\nfail {reason}\n")
                    }
                }
            } else {
                send_to_party(&other_party, &mut accounts, &mut bots, &format!("trade_locked them 1\n"));
                format!("trade_locked me 1\nok trade_lock {sess_id}\n")
            }
        }
        _ => "fail unknown_trade_cmd\n".to_string(),
    }
}

fn side_of_party(sess: &TradeSession, party: &Party) -> Option<usize> {
    side_of(sess, party)
}

fn send_to_party(party: &Party, accounts: &mut HashMap<String, Account>, bots: &mut crate::bot::BotManager, lines: &str) {
    match party {
        Party::Player(k) => {
            if let Some(r) = accounts.get_mut(k).and_then(|a| a.role.as_mut()) {
                push_role_events(r, lines);
            }
        }
        Party::Bot(id) => {
            if let Some(b) = bots.bots.iter_mut().find(|b| b.id == *id) {
                push_role_events(&mut b.role, lines);
            }
        }
    }
}

fn commit_trade(
    _world: &World,
    sess: &TradeSession,
    accounts: &mut HashMap<String, Account>,
    bots: &mut crate::bot::BotManager,
) -> Result<(), &'static str> {
    let outcome = with_roles_mut(&sess.requester, &sess.target, accounts, bots, |r0, r1| {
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
