//! Server-side player-like bots ("SimCity"-style, native Rust).
//!
//! Bots are full synthetic `Role`s participating in the normal world:
//! - visible & attackable as `player ...` protocol records
//! - walk on the real obstacle grid, loot ground drops, sell/buy via town shops
//! - hunt monsters in wilderness maps, retaliate against PK attackers
//! - chat in Vietnamese and trade with real players via the TradeManager
//! - dynamically scaled per map by a director based on real player activity

use std::time::{SystemTime, UNIX_EPOCH};

use jx_role::starter_role_data;

use crate::combat::{damage_roll, scene_dist, NpcState};
use crate::item::{GroundKind, ItemInstance, ITEM_GENRE_EQUIP};
use crate::listen::{Role, World};

#[derive(Clone)]
pub struct MapSpec {
    pub world: i32,
    pub base: usize,
    pub min: usize,
    pub max: usize,
    pub level_min: i32,
    pub level_max: i32,
}

#[derive(Clone)]
pub struct BotConfigData {
    pub enabled: bool,
    pub move_interval: u64,
    pub chat_interval: u64,
    pub director_interval: u64,
    pub loot_enabled: bool,
    pub sell_enabled: bool,
    pub combat_enabled: bool,
    pub price_multiplier: i32,
    pub cash_start: i32,
    pub names: Vec<String>,
    pub chat: Vec<String>,
    pub maps: Vec<MapSpec>,
}

impl Default for BotConfigData {
    fn default() -> Self {
        Self {
            enabled: false,
            move_interval: 12,
            chat_interval: 360,
            director_interval: 90,
            loot_enabled: true,
            sell_enabled: true,
            combat_enabled: true,
            price_multiplier: 2,
            cash_start: 2000,
            names: Vec::new(),
            chat: Vec::new(),
            maps: Vec::new(),
        }
    }
}

pub struct Bot {
    pub id: u32,
    pub account_key: String,
    pub role: Role,
    pub price_multiplier: i32,
    pub home: (i32, i32),
    pub target: (i32, i32),
    pub next_chat_tick: u64,
    pub next_combat_tick: u64,
    pub next_loot_tick: u64,
    pub next_sell_tick: u64,
    pub next_heal_tick: u64,
    pub dead_until: u64,
    pub aggro_account: Option<String>,
    pub pending_sale_announce: Option<String>,
    /// A party bot does not walk back to the leader before this tick: it is fighting (R10).
    pub engaged_until: u64,
}

pub struct BotManager {
    pub bots: Vec<Bot>,
    pub cfg: BotConfigData,
    pub last_director_tick: u64,
    pub name_cursor: usize,
    pub serial: u32,
    pub director_spawns: u64,
    pub director_despawns: u64,
    pub rng: u64,
}

impl Default for BotManager {
    fn default() -> Self {
        Self {
            bots: Vec::new(),
            cfg: BotConfigData::default(),
            last_director_tick: 0,
            name_cursor: 0,
            serial: 0,
            director_spawns: 0,
            director_despawns: 0,
            rng: seed_rng(),
        }
    }
}

fn seed_rng() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    (nanos ^ ((std::process::id() as u64) << 32)) | 1
}

impl BotManager {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn range(&mut self, max: i32) -> i32 {
        if max <= 0 {
            return 0;
        }
        (self.next_u64() % max as u64) as i32
    }
    fn alloc_name(&mut self) -> String {
        let n = if self.cfg.names.is_empty() {
            let base = format!("HiệpKhách{}", self.serial + 1);
            return base;
        } else {
            let name = self.cfg.names[self.name_cursor % self.cfg.names.len()].clone();
            self.name_cursor += 1;
            name
        };
        if !self.bots.iter().any(|b| b.role.name == n) {
            return n;
        }
        let base = n;
        let mut suffix = 2;
        loop {
            let cand = format!("{base}{suffix}");
            if !self.bots.iter().any(|b| b.role.name == cand) {
                return cand;
            }
            suffix += 1;
        }
    }
}

pub fn fnv1a(s: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for b in s.as_bytes() {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

fn is_walkable(world: &World, w: i32, x: i32, y: i32) -> bool {
    let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(x, y);
    world
        .obstacles
        .get(&(w, rx, ry))
        .is_some_and(|g| !jx_data::is_blocked_at(g, cell, dx, dy))
}

fn find_open_near(world: &World, w: i32, cx: i32, cy: i32) -> (i32, i32) {
    for ring in 0..60 {
        let r = ring * 32;
        for (dx, dy) in [(-r, 0), (r, 0), (0, -r), (0, r), (-r, -r), (r, r), (-r, r), (r, -r)] {
            let x = cx + dx;
            let y = cy + dy;
            if is_walkable(world, w, x, y) {
                return (x, y);
            }
        }
    }
    (cx, cy)
}

fn random_gear_items(
    world: &World,
    level: i32,
    sex: i32,
    rng: &mut impl FnMut() -> u64,
) -> Vec<ItemInstance> {
    let sex_u8 = sex.clamp(0, 1) as u8;
    let mut out = Vec::new();
    // Slots 0..=9: helm, necklace, weapon, armor, belt, boots, ring, ring, pendant, cuff.
    for slot in 0..10usize {
        let mut cands: Vec<&crate::item::ItemTemplate> = world
            .item_catalog
            .templates
            .iter()
            .filter(|t| {
                crate::item::equip_slots_for_detail(t.detail as u16).contains(&slot)
                    && t.req_level <= level
                    && t.req_level >= 1
                    && t.req_sex.is_none_or(|s| s == sex_u8)
            })
            .collect();
        if cands.is_empty() {
            continue;
        }
        // Favour templates near the bot's level (like a real player's current gear).
        cands.sort_by_key(|t| ((t.level - level).abs() * 10 + (t.req_level - level).abs()));
        let top = cands.len().min(6);
        let pick = (rng() as usize) % top;
        let tpl = cands[pick];
        let uid = world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let max_dur = tpl.max_durability;
        let item = ItemInstance {
            uid,
            name: tpl.name.clone(),
            genre: crate::item::ITEM_GENRE_EQUIP,
            count: 1,
            detail: tpl.detail as u16,
            particular: tpl.particular as u16,
            series: (rng() % 5) as u8,
            level: tpl.level,
            req_level: tpl.req_level,
            req_sex: tpl.req_sex,
            quality: (rng() % 2) as u8, // ordinary white or blue, never Hoàng Kim
            price: tpl.price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: tpl.min_dmg,
            max_dmg: tpl.max_dmg,
            defense: tpl.defense,
            durability: if max_dur > 0 { max_dur } else { -1 },
            max_durability: max_dur,
            width: tpl.width,
            height: tpl.height,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            magic: Vec::new(),
            magic_times: Vec::new(),
        };
        out.push(item);
    }
    out
}

pub fn read_config(world: &World) -> Option<BotConfigData> {
    // Config is authored as UTF-8; DataRoot::read_text decodes legacy GBK, so read raw bytes.
    let text = {
        let root = world.root.lock().expect("root");
        root.read(r"\settings\bot_config.json")
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
    }?;
    let cfg = serde_json::from_str::<serde_json::Value>(&text).ok()?;
    let mut data = BotConfigData {
        enabled: cfg.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false),
        move_interval: cfg.get("move_interval_ticks").and_then(|v| v.as_u64()).unwrap_or(12).max(1),
        chat_interval: cfg.get("chat_interval_ticks").and_then(|v| v.as_u64()).unwrap_or(360).max(30),
        director_interval: cfg.get("director_interval_ticks").and_then(|v| v.as_u64()).unwrap_or(90).max(18),
        loot_enabled: cfg.get("loot_enabled").and_then(|v| v.as_bool()).unwrap_or(true),
        sell_enabled: cfg.get("sell_enabled").and_then(|v| v.as_bool()).unwrap_or(true),
        combat_enabled: cfg.get("combat_enabled").and_then(|v| v.as_bool()).unwrap_or(true),
        price_multiplier: cfg.get("price_multiplier").and_then(|v| v.as_i64()).unwrap_or(2).clamp(1, 10) as i32,
        cash_start: cfg.get("cash_start").and_then(|v| v.as_i64()).unwrap_or(2000).clamp(0, 10_000_000) as i32,
        ..BotConfigData::default()
    };
    data.chat = cfg
        .get("chat")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.replace(['\r', '\n'], " ").trim().to_string())
                .filter(|s| !s.is_empty() && s.chars().count() <= 160)
                .collect()
        })
        .unwrap_or_default();
    data.names = cfg
        .get("names")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.trim().replace(' ', ""))
                .filter(|s| !s.is_empty() && s.chars().count() <= 20 && !s.chars().any(|c| c.is_control()))
                .collect()
        })
        .unwrap_or_default();
    for m in cfg.get("maps").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
        let world_id = m.get("world").and_then(|v| v.as_i64()).unwrap_or(53) as i32;
        let base = m.get("count").and_then(|v| v.as_u64()).unwrap_or(4) as usize;
        let min = m.get("min").and_then(|v| v.as_u64()).unwrap_or(base as u64) as usize;
        let max = m.get("max").and_then(|v| v.as_u64()).unwrap_or(16) as usize;
        let level_min = m.get("level_min").and_then(|v| v.as_i64()).unwrap_or(1).clamp(1, 200) as i32;
        let level_max = m.get("level_max").and_then(|v| v.as_i64()).unwrap_or(15).clamp(level_min as i64, 200) as i32;
        data.maps.push(MapSpec {
            world: world_id,
            base,
            min,
            max: max.max(base).max(min).min(64),
            level_min,
            level_max,
        });
    }
    Some(data)
}

fn spawn_bot(world: &World, mgr: &mut BotManager, world_id: i32, level_min: i32, level_max: i32) -> bool {
    if mgr.bots.len() >= 200 || mgr.bots.iter().filter(|b| b.role.world == world_id).count() >= 64 {
        return false;
    }
    let Some(&(sx, sy)) = world.loaded_worlds.get(&world_id) else {
        return false;
    };
    // Town maps: spawn near the player entry/revive point so bot commerce is reachable.
    // Wilderness maps: spawn around a monster camp so bots actually hunt and loot.
    let hostile_map = !world.safe_zones.contains_key(&world_id);
    let (sx, sy) = if world_id == world.spawn_world && !hostile_map {
        world
            .default_revive
            .get(&world_id)
            .copied()
            .unwrap_or((world.spawn_x, world.spawn_y))
    } else if hostile_map {
        let camp = {
            let npcs = world.npcs.lock().expect("npcs");
            npcs.iter()
                .find(|n| n.world == world_id && n.kind == 0 && !n.state.is_dead())
                .map(|n| (n.spawn_x, n.spawn_y))
        };
        camp.unwrap_or((sx, sy))
    } else {
        (sx, sy)
    };
    let name = mgr.alloc_name();
    let account_key = format!("bot_{}_{}", world_id, mgr.serial + 1);
    let series = (mgr.range(5)).clamp(0, 4) as u8;
    let sex = (mgr.next_u64() % 2) as i32;
    let (bx, by) = find_open_near(world, world_id, sx + mgr.range(360) - 180, sy + mgr.range(360) - 180);
    let data = starter_role_data(&account_key, &name, series, sex, world_id);
    let target_level = level_min.max(1)
        + (mgr.next_u64() % (level_max.max(level_min) - level_min.max(1) + 1).max(1) as u64) as i32;
    let mut role = Role::from_role_data(
        &data,
        &world.player_tables,
        &world.item_catalog,
        &world.obstacles,
        (world.spawn_world, world.spawn_x, world.spawn_y),
    );
    role.world = world_id;
    role.x = bx;
    role.y = by;
    role.stats.cash = mgr.cfg.cash_start;
    role.stats.fight_state = if world.safe_zones.contains_key(&world_id) { 0 } else { 1 };
    // Level the bot like a player, spend attribute points and learn a fighting skill.
    while role.stats.level < target_level {
        let need = role.stats.next_exp.max(1);
        role.stats.add_exp(need, &world.player_tables);
    }
    while role.stats.attr_points > 0 {
        let kind = match mgr.range(4) {
            0 => crate::player::StatKind::Strength,
            1 => crate::player::StatKind::Dexterity,
            2 => crate::player::StatKind::Vitality,
            _ => crate::player::StatKind::Energy,
        };
        let _ = role.stats.add_stat(kind, 1, &world.player_tables);
    }
    // Sect / alignment for name colour (Chính phái / Tà phái / Trung lập).
    let faction_pairs = [
        ["少林派", "天王帮"],
        ["唐门", "五毒教"],
        ["峨嵋派", "翠烟门"],
        ["丐帮", "天忍教"],
        ["武当派", "昆仑派"],
    ];
    let s_idx = role.stats.series.min(4) as usize;
    let faction = faction_pairs[s_idx][(mgr.range(2) as usize).min(1)];
    role.stats.faction = faction.to_string();
    let camp = crate::player::faction_camp(faction);
    role.stats.camp = camp;
    role.stats.cur_camp = camp;
    // Random ordinary (white/blue) equipment matching the bot's level, not gold gear.
    let gear = {
        let mut rng = || mgr.next_u64();
        random_gear_items(world, target_level, role.stats.sex, &mut rng)
    };
    for item in gear {
        let uid = item.uid;
        let slot_hint = crate::item::equip_slots_for_detail(item.detail).first().copied();
        if role.stats.add_to_bag(item).is_ok() {
            if role.stats.equip_from_bag_slot(uid, slot_hint, &world.player_tables).is_err() {
                let _ = role.stats.equip_from_bag_slot(uid, None, &world.player_tables);
            }
        }
    }
    // Starter potions.
    let _ = role.stats.add_potion(
        &world.item_catalog,
        0,
        1,
        10,
        &mut || world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
    );
    let _ = role.stats.add_potion(
        &world.item_catalog,
        1,
        1,
        5,
        &mut || world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
    );
    role.stats.life = role.stats.life_max;
    role.stats.mana = role.stats.mana_max;
    role.stats.move_state = crate::player::MoveState::Stand;
    if mgr.next_u64() % 3 == 0 {
        role.stats.horse = true;
    }
    let hash = fnv1a(&account_key);
    if mgr.bots.iter().any(|b| b.id == hash) {
        return false;
    }
    let next_chat_tick = mgr.next_u64() % mgr.cfg.chat_interval.max(1);
    let price_multiplier = mgr.cfg.price_multiplier;
    mgr.serial += 1;
    mgr.bots.push(Bot {
        id: hash,
        account_key,
        role,
        price_multiplier,
        home: (bx, by),
        target: (bx, by),
        next_chat_tick,
        next_combat_tick: next_chat_tick % 11,
        next_loot_tick: next_chat_tick % 13,
        next_sell_tick: next_chat_tick % 47,
        next_heal_tick: next_chat_tick % 7,
        dead_until: 0,
        aggro_account: None,
        pending_sale_announce: None,
        engaged_until: 0,
    });
    true
}

/// Read `settings/bot_config.json` from the data root and (re)spawn bots.
pub fn init(world: &World) {
    let Some(cfg) = read_config(world) else {
        eprintln!("bot: no settings/bot_config.json (bots disabled)");
        return;
    };
    let mut mgr = BotManager {
        bots: Vec::new(),
        cfg,
        last_director_tick: 0,
        name_cursor: 0,
        serial: 0,
        director_spawns: 0,
        director_despawns: 0,
        rng: seed_rng(),
    };
    if mgr.cfg.enabled {
        let specs = mgr.cfg.maps.clone();
        for spec in &specs {
            for _ in 0..spec.base {
                if !spawn_bot(world, &mut mgr, spec.world, spec.level_min, spec.level_max) {
                    break;
                }
            }
        }
    }
    let total = mgr.bots.len();
    let chat_lines = mgr.cfg.chat.len();
    let enabled = mgr.cfg.enabled;
    *world.bots.lock().expect("bots") = mgr;
    if enabled {
        println!("bot: spawned {total} player-like bots (Vietnamese chat lines: {chat_lines})");
    } else {
        println!("bot: disabled in config");
    }
}

fn move_toward(role: &mut Role, world: &World, gx: i32, gy: i32, step: f64, home: (i32, i32), target: &mut (i32, i32)) -> bool {
    let dx = gx - role.x;
    let dy = gy - role.y;
    let dist = ((dx * dx + dy * dy) as f64).sqrt();
    if dist <= 4.0 {
        role.stats.move_state = crate::player::MoveState::Stand;
        return false;
    }
    let s = step.min(dist);
    let nx = role.x + ((dx as f64 / dist) * s).round() as i32;
    let ny = role.y + ((dy as f64 / dist) * s).round() as i32;
    if is_walkable(world, role.world, nx, ny) {
        role.x = nx;
        role.y = ny;
        role.stats.move_state = crate::player::MoveState::Walk;
        true
    } else {
        *target = home;
        false
    }
}

/// A party bot stands still this near the leader (R10).
const FOLLOW_NEAR: f64 = 150.0;
/// Farther than this from the leader, a party bot moves to an open cell next to the leader.
const FOLLOW_JUMP: f64 = 1200.0;
/// A party bot attacks only monsters this near the leader.
const FOLLOW_FIGHT: f64 = 600.0;
/// Follow step per AI tick. Bot AI runs on about 2 of 3 server ticks; a running player moves 10.
const FOLLOW_STEP: f64 = 15.0;

#[derive(Debug, PartialEq, Eq)]
enum Follow {
    Stay,
    Walk,
    Jump,
}

/// What a party bot at `bot` does about its leader at `leader` (same map).
fn follow_move(bot: (i32, i32), leader: (i32, i32)) -> Follow {
    let d = scene_dist(bot.0, bot.1, leader.0, leader.1);
    if d > FOLLOW_JUMP {
        Follow::Jump
    } else if d > FOLLOW_NEAR {
        Follow::Walk
    } else {
        Follow::Stay
    }
}

/// A monster at `npc` (world, x, y) is a target: always with no leader on the map, else only near it.
fn may_fight(npc: (i32, i32, i32), leader: Option<(i32, i32, i32)>) -> bool {
    match leader {
        None => true,
        Some((w, x, y)) => npc.0 == w && scene_dist(npc.1, npc.2, x, y) <= FOLLOW_FIGHT,
    }
}

/// The director may remove a bot of map `spec_world` only when it is not in a party or a trade.
fn can_despawn(bot_world: i32, team_id: u32, in_trade: bool, spec_world: i32) -> bool {
    bot_world == spec_world && team_id == 0 && !in_trade
}

/// Move a party bot to an open cell next to its leader.
fn jump_to(b: &mut Bot, world: &World, leader: (i32, i32, i32)) {
    let (x, y) = find_open_near(world, leader.0, leader.1, leader.2);
    b.role.x = x;
    b.role.y = y;
    b.target = (x, y);
    b.role.stats.move_state = crate::player::MoveState::Stand;
}

/// Advance all bots by one server tick (18 Hz).
pub fn tick(world: &World, now: u64) {
    // Count real players per world first (accounts -> bots order harmless as we drop guard).
    let mut real_players: Vec<(String, i32, i32, i32)> = Vec::new();
    {
        let accounts = world.accounts.lock().expect("accounts");
        for (k, a) in accounts.iter() {
            if let Some(r) = a.role.as_ref() {
                real_players.push((k.clone(), r.world, r.x, r.y));
            }
        }
    }

    let mut accounts = world.accounts.lock().expect("accounts");
    let mut mgr = world.bots.lock().expect("bots");
    if !mgr.cfg.enabled && mgr.bots.is_empty() {
        return;
    }

    // Leader position per party, for party bots (R10). Lock order: accounts -> bots -> teams.
    let leaders: std::collections::HashMap<u32, (i32, i32, i32)> = if mgr.bots.iter().any(|b| b.role.team_id != 0) {
        let teams = world.teams.lock().expect("teams");
        teams
            .teams
            .iter()
            .filter_map(|t| {
                let r = accounts.get(&t.leader)?.role.as_ref()?;
                Some((t.id, (r.world, r.x, r.y)))
            })
            .collect()
    } else {
        Default::default()
    };
    let mut party_kills: Vec<(String, i32, i32, (i32, i32, i32))> = Vec::new();

    // ---- Director: keep population lively and proportionate to map activity ----
    if mgr.cfg.enabled && now.saturating_sub(mgr.last_director_tick) >= mgr.cfg.director_interval {
        mgr.last_director_tick = now;
        let specs = mgr.cfg.maps.clone();
        for spec in specs {
            let players = real_players.iter().filter(|(_, w, _, _)| *w == spec.world).count();
            let target = (spec.base + players * 2).clamp(spec.min, spec.max);
            let mut current = mgr.bots.iter().filter(|b| b.role.world == spec.world).count();
            while current < target {
                if !spawn_bot(world, &mut mgr, spec.world, spec.level_min, spec.level_max) {
                    break;
                }
                mgr.director_spawns += 1;
                current += 1;
            }
            while current > target && current > spec.min {
                // Despawn a bot that is not involved in an active trade.
                let trades = world.trades.lock().expect("trades");
                let idx = mgr.bots.iter().position(|b| {
                    let in_trade = trades.sessions.iter().any(|s| {
                        matches!(&s.requester, crate::trade::Party::Bot(id) if *id == b.id)
                            || matches!(&s.target, crate::trade::Party::Bot(id) if *id == b.id)
                    });
                    can_despawn(b.role.world, b.role.team_id, in_trade, spec.world)
                });
                drop(trades);
                match idx {
                    Some(i) => {
                        mgr.bots.remove(i);
                        mgr.director_despawns += 1;
                        current -= 1;
                    }
                    None => break,
                }
            }
        }
    }

    let cfg = mgr.cfg.clone();

    // ---- Per-bot AI ----
    for idx in 0..mgr.bots.len() {
        let stagger = (idx as u64) % 3;
        if now % 3 != stagger && now % 2 != 0 {
            continue;
        }
        // Respawn / dead state
        if mgr.bots[idx].dead_until != 0 {
            if now >= mgr.bots[idx].dead_until {
                let home = mgr.bots[idx].home;
                let b = &mut mgr.bots[idx];
                b.dead_until = 0;
                b.aggro_account = None;
                b.role.x = home.0;
                b.role.y = home.1;
                b.target = home;
                b.role.stats.life = b.role.stats.life_max;
                b.role.stats.mana = b.role.stats.mana_max;
                b.role.stats.move_state = crate::player::MoveState::Stand;
            } else {
                continue;
            }
        }

        // Party leader on this map: the bot follows it instead of wandering and looting (R10).
        let lead = leaders
            .get(&mgr.bots[idx].role.team_id)
            .copied()
            .filter(|l| mgr.bots[idx].role.team_id != 0 && l.0 == mgr.bots[idx].role.world);

        // Passive regeneration out of combat
        {
            let b = &mut mgr.bots[idx];
            if now.saturating_sub(b.role.last_combat_tick) > 54 && b.role.stats.life > 0 {
                let heal = (b.role.stats.life_max / 50).max(1);
                b.role.stats.life = (b.role.stats.life + heal).min(b.role.stats.life_max);
                let mp = (b.role.stats.mana_max / 40).max(1);
                b.role.stats.mana = (b.role.stats.mana + mp).min(b.role.stats.mana_max);
            }
        }

        // Heal with potion when low
        if now >= mgr.bots[idx].next_heal_tick {
            let did = {
                let b = &mut mgr.bots[idx];
                b.next_heal_tick = now + 12 + (now % 7);
                if b.role.stats.life * 100 < b.role.stats.life_max * 45 {
                    let detail = if b.role.stats.life * 100 < b.role.stats.life_max * 20 { 2u8 } else { 0u8 };
                    let lv = b
                        .role
                        .stats
                        .bag
                        .iter()
                        .filter(|i| i.genre == crate::item::ITEM_GENRE_MEDICINE && i.detail == detail as u16 && i.count > 0)
                        .map(|i| i.level)
                        .min()
                        .unwrap_or(1);
                    if b.role.stats.consume_potion(detail, lv) {
                        if let Some(tpl) = world.item_catalog.potion(detail, lv) {
                            let _ = b.role.stats.apply_potion_template(tpl);
                            b.role.inv_dirty = true;
                        }
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            // If no potion left in dangerous map, buy later via shop logic.
            let _ = did;
        }

        // Loot ground drops (yield to real players within 180 units; only items older than 2s)
        if lead.is_none() && cfg.loot_enabled && now >= mgr.bots[idx].next_loot_tick {
            let stagger_ms = 6 + (idx as u64 % 9);
            mgr.bots[idx].next_loot_tick = now + stagger_ms;
            let bw = mgr.bots[idx].role.world;
            let bx = mgr.bots[idx].role.x;
            let by = mgr.bots[idx].role.y;
            let mut picked: Option<(GroundKind, i32, i32)> = None;
            let mut walk_to: Option<(i32, i32)> = None;
            {
                let mut ground = world.ground_items.lock().expect("ground_items");
                let mut best: Option<(usize, f64)> = None;
                for (gi, g) in ground.iter().enumerate() {
                    if g.world != bw || now < g.spawned_tick + 36 {
                        continue;
                    }
                    let d = scene_dist(g.x, g.y, bx, by);
                    if d > 320.0 {
                        continue;
                    }
                    let player_near = real_players.iter().any(|(_, pw, px, py)| {
                        *pw == bw && scene_dist(*px, *py, g.x, g.y) < 190.0
                    });
                    if player_near {
                        continue;
                    }
                    if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                        best = Some((gi, d));
                    }
                }
                if let Some((gi, d)) = best {
                    if d > 140.0 {
                        walk_to = Some((ground[gi].x, ground[gi].y));
                    } else {
                        let g = ground.remove(gi);
                        picked = Some((g.kind, g.x, g.y));
                    }
                }
            }
            if let Some((wx, wy)) = walk_to {
                mgr.bots[idx].target = (wx, wy);
            }
            if let Some((kind, gx, gy)) = picked {
                let b = &mut mgr.bots[idx];
                // Walk toward the drop first if not close enough, else pick.
                if scene_dist(b.role.x, b.role.y, gx, gy) > 140.0 {
                    b.target = (gx, gy);
                } else {
                    match kind {
                        GroundKind::Money(amt) => {
                            b.role.stats.cash = b.role.stats.cash.saturating_add(amt);
                        }
                        GroundKind::Item(item) => {
                            let iname = item.name.clone();
                            let sell = item.sell_price();
                            if b.role.stats.add_to_bag(item).is_ok() {
                                b.role.inv_dirty = true;
                                if sell >= 100 && b.pending_sale_announce.is_none() {
                                    b.pending_sale_announce = Some(format!(
                                        "Vừa nhặt được [{iname}], ai cần mua thì ghé giao dịch nhé!"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        // Combat with nearby monsters in wilderness maps
        if cfg.combat_enabled && now >= mgr.bots[idx].next_combat_tick {
            mgr.bots[idx].next_combat_tick = now + 6 + (idx as u64 % 5);
            let b = &mgr.bots[idx];
            let bw = b.role.world;
            let bx = b.role.x;
            let by = b.role.y;
            let safe = world.safe_zones.contains_key(&bw) || b.role.stats.fight_state == 0;
            if !safe {
                let mut target_npc: Option<(u32, i32, i32, bool)> = None;
                {
                    let mut npcs = world.npcs.lock().expect("npcs");
                    let mut best = f64::MAX;
                    for npc in npcs.iter_mut() {
                        if npc.world != bw || npc.kind != 0 || npc.state.is_dead() || npc.hp <= 0 {
                            continue;
                        }
                        if !may_fight((npc.world, npc.x, npc.y), lead) {
                            continue;
                        }
                        let d = scene_dist(npc.x, npc.y, bx, by);
                        if d < 1600.0 && d < best {
                            best = d;
                            target_npc = Some((npc.id, npc.x, npc.y, d <= 130.0));
                        }
                        if d <= 130.0 && best <= 130.0 {
                            // attack this one right now
                            let seed = now ^ ((npc.id as u64) << 19) ^ (idx as u64);
                            let dmg = damage_roll(b.role.stats.damage_min(), b.role.stats.damage_max(), seed).max(1);
                            npc.hp = (npc.hp - dmg).max(0);
                            npc.state = NpcState::Hurt { until: now + 8 };
                            if npc.hp <= 0 {
                                npc.state = NpcState::Dead { death_tick: now, revive_at: now + npc.revive_ticks.max(90) };
                                if b.role.team_id != 0 {
                                    // Party EXP for the bot's kill (R10 -> R6), shared after the AI loop.
                                    party_kills.push((
                                        b.account_key.clone(),
                                        npc.exp,
                                        npc.level as i32,
                                        (npc.world, npc.x, npc.y),
                                    ));
                                }
                                // Small real drop to keep the world economy natural.
                                let money = if npc.has_drops { world.item_catalog.roll_money_drop_from_file((!npc.drop_rate_file.is_empty()).then_some(npc.drop_rate_file.as_str()), npc.level, seed ^ 0xBEEF) } else { 0 };
                                let drop_uid = world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                let df = (!npc.drop_rate_file.is_empty()).then_some(npc.drop_rate_file.as_str());
                                let equip_drop = if npc.has_drops {
                                    world
                                        .item_catalog
                                        .roll_equip_drop_from_file(df, npc.level, drop_uid, seed ^ 0x9933)
                                } else {
                                    None
                                };
                                let mut ground = world.ground_items.lock().expect("ground_items");
                                if money > 0 {
                                    ground.push(crate::item::GroundItem {
                                        id: world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                                        world: npc.world,
                                        x: npc.x + 16,
                                        y: npc.y + 12,
                                        spawned_tick: now,
                                        kind: GroundKind::Money(money),
                                    });
                                }
                                if let Some(item) = equip_drop {
                                    ground.push(crate::item::GroundItem {
                                        id: world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                                        world: npc.world,
                                        x: npc.x - 12,
                                        y: npc.y + 16,
                                        spawned_tick: now,
                                        kind: GroundKind::Item(item),
                                    });
                                }
                            }
                            target_npc = Some((npc.id, npc.x, npc.y, true));
                            break;
                        }
                    }
                }
                if let Some((_, nx, ny, in_range)) = target_npc {
                    mgr.bots[idx].engaged_until = now + 18;
                    let home = mgr.bots[idx].home;
                    if in_range {
                        mgr.bots[idx].role.last_combat_tick = now;
                        if mgr.bots[idx].role.stats.mana > 5 {
                            mgr.bots[idx].role.stats.mana -= 1;
                        }
                    } else if is_walkable(world, bw, nx, ny) {
                        let b = &mut mgr.bots[idx];
                        let mut tgt = b.target;
                        move_toward(&mut b.role, world, nx, ny, 9.0, home, &mut tgt);
                        b.target = (nx, ny);
                    }
                }
            }
        }

        // Town routines: sell white gear, buy potions
        if cfg.sell_enabled && now >= mgr.bots[idx].next_sell_tick {
            mgr.bots[idx].next_sell_tick = now + 90 + (idx as u64 % 60);
            let bw = mgr.bots[idx].role.world;
            let bx = mgr.bots[idx].role.x;
            let by = mgr.bots[idx].role.y;
            let in_safe = world.safe_zones.contains_key(&bw);
            if in_safe {
                let near_town_npc = {
                    let npcs = world.npcs.lock().expect("npcs");
                    npcs.iter().any(|n| {
                        n.world == bw && n.kind == 3 && !n.state.is_dead() && scene_dist(n.x, n.y, bx, by) <= 380.0
                    })
                };
                if near_town_npc {
                    let b = &mut mgr.bots[idx];
                    let mut sold = 0i32;
                    b.role.stats.bag.retain(|it| {
                        if it.genre == ITEM_GENRE_EQUIP && it.quality == 0 && it.is_sellable() {
                            sold = sold.saturating_add(it.sell_price());
                            false
                        } else {
                            true
                        }
                    });
                    if sold > 0 {
                        b.role.stats.cash = b.role.stats.cash.saturating_add(sold);
                        b.role.inv_dirty = true;
                    }
                    // Buy HP potions when low.
                    let hp_count: i32 = b
                        .role
                        .stats
                        .bag
                        .iter()
                        .filter(|i| i.genre == crate::item::ITEM_GENRE_MEDICINE && i.detail == 0)
                        .map(|i| i.count as i32)
                        .sum();
                    if hp_count < 6 {
                        if let Some(tpl) = world.item_catalog.potion(0, 1) {
                            let qty = 5u16;
                            let cost = tpl.price.saturating_mul(qty as i32);
                            if b.role.stats.cash >= cost {
                                let mut uid_alloc = || world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                if b.role.stats.add_potion(&world.item_catalog, 0, 1, qty, &mut uid_alloc).is_ok() {
                                    b.role.stats.cash -= cost;
                                    b.role.inv_dirty = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Follow the party leader (R10).
        if let Some(l) = lead {
            let b = &mut mgr.bots[idx];
            match follow_move((b.role.x, b.role.y), (l.1, l.2)) {
                Follow::Jump => jump_to(b, world, l),
                Follow::Walk if now >= b.engaged_until => {
                    let home = b.home;
                    let mut tgt = b.target;
                    if !move_toward(&mut b.role, world, l.1, l.2, FOLLOW_STEP, home, &mut tgt) {
                        // The way is blocked.
                        jump_to(b, world, l);
                    } else {
                        b.target = (l.1, l.2);
                    }
                }
                Follow::Walk => {}
                Follow::Stay => {
                    if now >= b.engaged_until {
                        b.target = (b.role.x, b.role.y);
                        b.role.stats.move_state = crate::player::MoveState::Stand;
                    }
                }
            }
            continue;
        }

        // Wander (or follow loot/combat targets set above)
        let interval = cfg.move_interval.max(1);
        if idx == 0 || (idx as u64) % interval == now % interval {
            let wander_dx = (mgr.next_u64() % 440) as i32 - 220;
            let wander_dy = (mgr.next_u64() % 440) as i32 - 220;
            let b = &mut mgr.bots[idx];
            let (w, x, y, tx, ty, home) = (b.role.world, b.role.x, b.role.y, b.target.0, b.target.1, b.home);
            if (x - tx).abs() < 16 && (y - ty).abs() < 16 {
                let mut gx = home.0 + wander_dx;
                let mut gy = home.1 + wander_dy;
                if !is_walkable(world, w, gx, gy) {
                    gx = home.0;
                    gy = home.1;
                }
                b.target = (gx, gy);
            }
            let (tx, ty) = b.target;
            let mut tgt = b.target;
            move_toward(&mut b.role, world, tx, ty, 6.0, home, &mut tgt);
            b.target = tgt;
        }
    }

    // ---- Party EXP of bot kills (R10) ----
    if !party_kills.is_empty() {
        let teams = world.teams.lock().expect("teams");
        let mut people = crate::team::People::new(&mut accounts, &mut mgr);
        for (key, exp, npc_level, pos) in party_kills {
            crate::team::share_kill_exp(&mut people, &teams, &world.player_tables, &key, exp, npc_level, pos);
        }
    }

    // ---- Bot → player retaliation (PK) ----
    let mut bot_hits: Vec<(usize, String, i32, bool)> = Vec::new();
    for idx in 0..mgr.bots.len() {
        let Some(acct) = mgr.bots[idx].aggro_account.clone() else {
            continue;
        };
        let bw = mgr.bots[idx].role.world;
        let bx = mgr.bots[idx].role.x;
        let by = mgr.bots[idx].role.y;
        let now_locked = now >= mgr.bots[idx].next_combat_tick;
        let Some(other) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) else {
            mgr.bots[idx].aggro_account = None;
            continue;
        };
        if other.world != bw
            || other.stats.is_dead()
            || other.stats.fight_state == 0
            || world.safe_zones.contains_key(&bw)
            || now.saturating_sub(other.last_combat_tick) > 180
        {
            mgr.bots[idx].aggro_account = None;
            continue;
        }
        let d = scene_dist(other.x, other.y, bx, by);
        if d > 160.0 {
            continue;
        }
        if now_locked {
            mgr.bots[idx].next_combat_tick = now + 20;
            let seed = now ^ (idx as u64) << 7 ^ 0x504B;
            let dmg = damage_roll(mgr.bots[idx].role.stats.damage_min(), mgr.bots[idx].role.stats.damage_max(), seed).max(1);
            let dmg = (dmg - other.stats.defense() / 4).max(1);
            other.stats.life = (other.stats.life - dmg).max(0);
            other.last_combat_tick = now;
            other.pending_events.push(format!("phit {} {dmg}", mgr.bots[idx].id));
            let mut died = false;
            if other.stats.life <= 0 {
                died = true;
                other.stats.clear_potion_states();
                let (lost_exp, lost_money, dropped_money) = other.stats.apply_npc_death_punish();
                other.stats.move_state = crate::player::MoveState::Stand;
                other.dialog = None;
                if dropped_money > 0 {
                    let mut ground = world.ground_items.lock().expect("ground_items");
                    ground.push(crate::item::GroundItem {
                        id: world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                        world: other.world,
                        x: other.x,
                        y: other.y,
                        spawned_tick: now,
                        kind: GroundKind::Money(dropped_money),
                    });
                }
                other.pending_events.push(format!("pdead {lost_exp} {lost_money} {dropped_money}"));
            }
            bot_hits.push((idx, acct, dmg, died));
        }
    }
    // If the victim died, drop the bot's aggro.
    for (idx, _, _, died) in &bot_hits {
        if *died {
            mgr.bots[*idx].aggro_account = None;
        }
    }

    // ---- Chat (Vietnamese), including dynamic sale announcements ----
    let chat_interval = cfg.chat_interval.max(30);
    let mut broadcasts: Vec<(i32, i32, i32, String, String)> = Vec::new();
    for idx in 0..mgr.bots.len() {
        if now < mgr.bots[idx].next_chat_tick {
            continue;
        }
        let pi = (mgr.next_u64() as usize) % cfg.chat.len().max(1);
        let jitter = mgr.next_u64() % chat_interval;
        let b = &mut mgr.bots[idx];
        let text = if let Some(s) = b.pending_sale_announce.take() {
            s
        } else if !cfg.chat.is_empty() {
            cfg.chat[pi].clone()
        } else {
            b.next_chat_tick = now + chat_interval;
            continue;
        };
        b.next_chat_tick = now + chat_interval + jitter;
        broadcasts.push((b.role.world, b.role.x, b.role.y, b.role.name.clone(), text));
    }
    for (w, bx, by, bname, text) in broadcasts {
        let line = format!("chat all {bname} {text}");
        for acc in accounts.values_mut() {
            if let Some(other) = acc.role.as_mut() {
                if other.world == w && (other.x - bx).abs() <= 1800 && (other.y - by).abs() <= 2400 {
                    other.pending_events.push(line.clone());
                }
            }
        }
    }
}

/// Protocol line for a bot using the exact `player ...` wire format.
pub fn player_line(hash: u32, other: &Role) -> String {
    let mstate = match other.stats.move_state {
        crate::player::MoveState::Run => "run",
        crate::player::MoveState::Walk => "walk",
        crate::player::MoveState::Sit => "sit",
        crate::player::MoveState::Stand => "stand",
    };
    let (hp_p, hp_lv) = other.stats.equipped[0]
        .as_ref()
        .map(|i| (i.particular as i32, i.level))
        .unwrap_or((-1, 0));
    let (ar_p, ar_lv) = other.stats.equipped[3]
        .as_ref()
        .map(|i| (i.particular as i32, i.level))
        .unwrap_or((-1, 0));
    let (wp_d, wp_p, wp_lv) = other.stats.equipped[2]
        .as_ref()
        .map(|i| (i.detail as i32, i.particular as i32, i.level))
        .unwrap_or((-1, -1, 0));
    let eff_rs = other.stats.run_speed + if other.stats.horse { 6 } else { 0 };
    let has_gold = other
        .stats
        .equipped
        .iter()
        .flatten()
        .any(|i| i.quality >= 2 && i.detail != 10);
    let camp = if other.stats.cur_camp != 0 {
        other.stats.cur_camp
    } else if other.stats.camp != 0 {
        other.stats.camp
    } else {
        crate::player::faction_camp(&other.stats.faction)
    };
    format!(
        "player {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
        hash,
        other.x,
        other.y,
        other.stats.life,
        other.stats.life_max,
        other.stats.level,
        if other.stats.horse { 1 } else { 0 },
        mstate,
        eff_rs,
        hp_p,
        hp_lv,
        ar_p,
        ar_lv,
        wp_d,
        wp_p,
        wp_lv,
        other.name.replace(' ', "_"),
        other.stats.sex,
        if has_gold { 1 } else { 0 },
        camp
    )
}

/// Attack a bot. `attacker_account` records PK aggro for retaliation.
pub fn damage_bot(
    world: &World,
    target_id: u32,
    attacker_account: &str,
    attacker_world: i32,
    attacker_x: i32,
    attacker_y: i32,
    max_range: f64,
    dmg: i32,
    now: u64,
) -> Result<(i32, i32, bool), &'static str> {
    let mut mgr = world.bots.lock().expect("bots");
    let Some(b) = mgr.bots.iter_mut().find(|b| b.id == target_id) else {
        return Err("no_target");
    };
    if b.role.world != attacker_world {
        return Err("no_target");
    }
    if b.role.stats.is_dead() || b.dead_until != 0 {
        return Err("dead");
    }
    let dist = scene_dist(b.role.x, b.role.y, attacker_x, attacker_y);
    if dist > max_range {
        return Err("too_far");
    }
    let dmg = dmg.max(1);
    b.role.stats.life = (b.role.stats.life - dmg).max(0);
    b.role.last_combat_tick = now;
    let mut died = false;
    if !world.safe_zones.contains_key(&b.role.world) {
        b.aggro_account = Some(attacker_account.to_string());
    }
    if b.role.stats.life <= 0 {
        died = true;
        b.dead_until = now + 18 * 8;
        b.role.stats.life = 0;
        b.role.stats.move_state = crate::player::MoveState::Stand;
        b.aggro_account = None;
        b.target = b.home;
    }
    Ok((b.id as i32, b.role.stats.life, died))
}

pub fn contains_hash(world: &World, id: u32) -> bool {
    world
        .bots
        .lock()
        .expect("bots")
        .bots
        .iter()
        .any(|b| b.id == id)
}

/// Human-readable status block for the local admin socket.
pub fn status_text(world: &World) -> String {
    let mgr = world.bots.lock().expect("bots");
    let mut out = String::new();
    out.push_str(&format!(
        "bot_enabled={} bots={} director_spawns={} director_despawns={} trade_multiplier={}\n",
        mgr.cfg.enabled,
        mgr.bots.len(),
        mgr.director_spawns,
        mgr.director_despawns,
        mgr.cfg.price_multiplier
    ));
    for b in mgr.bots.iter().take(50) {
        let bag_qty: i32 = b.role.stats.bag.iter().map(|i| i.count as i32).sum();
        out.push_str(&format!(
            "{} {} {} {} {} {:.0} {} {} cash={} bag={} bag_qty={} dead={}\n",
            b.id,
            b.role.name,
            b.role.world,
            b.role.x,
            b.role.y,
            b.role.stats.life,
            b.role.stats.life_max,
            b.role.stats.level,
            b.role.stats.cash,
            b.role.stats.bag.len(),
            bag_qty,
            b.dead_until != 0,
        ));
    }
    out
}

#[cfg(test)]
mod party_tests {
    use super::*;

    #[test]
    fn follow_stays_near_walks_mid_and_jumps_far() {
        let leader = (1000, 1000);
        assert_eq!(follow_move((1100, 1000), leader), Follow::Stay);
        assert_eq!(follow_move((1150, 1000), leader), Follow::Stay);
        assert_eq!(follow_move((1151, 1000), leader), Follow::Walk);
        assert_eq!(follow_move((2200, 1000), leader), Follow::Walk);
        assert_eq!(follow_move((2201, 1000), leader), Follow::Jump);
    }

    #[test]
    fn director_keeps_bots_in_a_party_or_a_trade() {
        assert!(can_despawn(53, 0, false, 53));
        assert!(!can_despawn(53, 7, false, 53), "a party bot stays (R10)");
        assert!(!can_despawn(53, 0, true, 53), "a trading bot stays");
        assert!(!can_despawn(20, 0, false, 53), "other map");
    }

    #[test]
    fn party_bot_fights_only_near_the_leader() {
        let leader = Some((53, 1000, 1000));
        assert!(may_fight((53, 1500, 1000), leader));
        assert!(!may_fight((53, 1700, 1000), leader));
        assert!(may_fight((53, 9000, 9000), None), "no party leader on the map: normal AI");
    }
}
