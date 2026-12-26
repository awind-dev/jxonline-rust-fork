use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use jx_data::DataRoot;
use jx_role::net::read_line_capped;
use jx_role::{
    ClientError, GoddessClient, GsToBishop, ItemData, LadderEntry, MagicLineData, QuickPotionRef, RoleData,
    SkillData, SkillStateData, EQUIP_SLOTS, LADDER_COUNT, SCHEMA_VERSION,
};

use crate::bishop_link::{spawn_bishop_link, PendingTicket};

use crate::combat::{
    apply_deadly_strike, build_npcs, damage_roll, scene_dist, tick_npcs, NpcDeathEvent,
    NpcGoldTemplateTable, NpcInstance, NpcState, NpcTemplateTable,
};
use crate::item::{
    GroundItem, GroundKind, ItemCatalog, ItemInstance, MagicLine, PotionTemplate,
    EQUIP_SLOT_COUNT, ITEM_GENRE_MAGIC, ITEM_GENRE_MEDICINE, ITEM_GENRE_TOWNPORTAL,
};
use crate::lua_vm::{LuaDialog, ScriptOutcome, ScriptPlayerView};
use crate::player::{
    AbradeKind, CharacterStats, MoveState, PlayerSkill, PlayerTables, SkillDef, SkillStateEntry, StatKind,
};
use crate::quest_guide::QuestGuideIndex;
use crate::region::LoadedMap;

const TICK: Duration = Duration::from_micros(1_000_000 / 18);

pub(crate) enum ActiveDialog {
    AdminCard(crate::admin_card::Dialog),
    AdminCardNumber(crate::admin_card::NumberPrompt),
    Talk {
        script: String,
        pages: Vec<String>,
        cursor: usize,
        callback: String,
    },
    Select {
        script: String,
        options: Vec<(String, String)>,
    },
    GiveItem {
        script: String,
        ok_cb: String,
    },
}

pub(crate) struct Role {
    pub name: String,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub stats: CharacterStats,
    pub stat_dirty: bool,
    pub inv_dirty: bool,
    pub last_combat_tick: u64,
    pub last_trap_id: u32,
    pub dialog: Option<ActiveDialog>,
    pub pending_events: Vec<String>,
    pub pending_msgs: Vec<String>,
    pub pending_warp: Option<(i32, i32, i32)>,
    /// Active StoreBox session opened via NPC/Object `OpenBox()` at `(world, x, y)`.
    pub open_box_at: Option<(i32, i32, i32)>,
    /// Active NPC Shop session opened via NPC `Sale()` at `(world, x, y)`.
    pub open_shop_at: Option<(i32, i32, i32)>,
    /// Active `shop_id` from `buysell.txt` for the currently open NPC shop (`0` if none).
    pub open_shop_id: i32,
    /// Active Kỳ Trân Các session (only allowed while `fight_state == 0`).
    pub open_ktc: bool,
    /// Active toggleable aura skill (`(skill_id, level)`) toggled via `cast <sid>` when `is_aura` is set in `Skills.txt`.
    pub active_aura: Option<(u16, i32)>,
    /// Shared combat status (curses, poison DoT, slow, stun) mirroring `NpcInstance`.
    pub status: crate::combat::CombatStatus,
    /// Anti-cheat timing for movement and attacks (server wall clock).
    pub last_move_at: Option<Instant>,
    pub last_attack_at: Option<Instant>,
    pub last_chat_tick: Option<u64>,
    /// Unix timestamp (seconds) when the player last switched from Luyện công (`0`) to PK (`1|2`).
    pub pk_switch_at: Option<u64>,
    /// Cừu sát (`KPlayerPK` enmity state). Not saved.
    pub revenge: Option<crate::pk::Revenge>,
    /// Facing direction (`0..=7`, matching client `dir8_from_screen`).
    pub dir: u8,
    /// Last pushed `status_flags` (bit 0 = poison, bit 1 = slow, bit 2 = stun).
    pub last_pushed_sflags: u8,
    /// Party id from `World.teams` (0 = no party). Set only by `team::apply`.
    pub team_id: u32,
}

pub(crate) fn role_status_flags(role: &Role, now: u64) -> u8 {
    let mut flags = 0u8;
    if role.status.poison_ticks > 0 {
        flags |= 1;
    }
    if now < role.status.slow_until {
        flags |= 2;
    }
    if now < role.status.stun_until {
        flags |= 4;
    }
    flags
}

pub(crate) fn active_visual_state_ids(role: &Role, tables: &PlayerTables, now: u64) -> Vec<u16> {
    let mut ids = role.status.active_curse_state_ids(now);
    // `Status50` (`\spr\skill\补充\mag_spe_眩晕.spr`, Head, Loop) — authentic stun graphic.
    if now < role.status.stun_until && !ids.contains(&50) {
        ids.push(50);
    }
    for s in &role.stats.skill_states {
        if s.remaining_frames <= 0 {
            continue;
        }
        if let Some(def) = tables.skill_def(s.skill_id) {
            if def.state_special_id > 0 && !ids.contains(&def.state_special_id) {
                ids.push(def.state_special_id);
            }
        }
    }
    if let Some((aura_sid, _)) = role.active_aura {
        if let Some(def) = tables.skill_def(aura_sid) {
            if def.state_special_id > 0 && !ids.contains(&def.state_special_id) {
                ids.push(def.state_special_id);
            }
        }
    }
    ids.sort_unstable();
    ids
}

pub(crate) fn format_curses_field(ids: &[u16]) -> String {
    if ids.is_empty() {
        "none".to_string()
    } else {
        ids.iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
}

pub(crate) fn push_to_account(world: &World, acct: &str, line: &str) {
    let session_id = {
        let accounts = world.accounts.lock().expect("accounts");
        accounts.get(acct).and_then(|a| a.active_session)
    };
    let Some(sid) = session_id else { return };
    let sender = {
        let txs = world.push_txs.lock().expect("push_txs");
        txs.get(&sid).cloned()
    };
    if let Some(tx) = sender {
        let _ = tx.send(line.to_string());
    }
}

pub(crate) fn broadcast_all_online(world: &World, line: &str) {
    let sids: Vec<u64> = {
        let accounts = world.accounts.lock().expect("accounts");
        let mut seen = HashSet::new();
        accounts
            .values()
            .filter_map(|a| a.active_session)
            .filter(|&sid| seen.insert(sid))
            .collect()
    };
    let senders: Vec<_> = {
        let txs = world.push_txs.lock().expect("push_txs");
        sids.into_iter().filter_map(|sid| txs.get(&sid).cloned()).collect()
    };
    for tx in senders {
        let _ = tx.send(line.to_string());
    }
}

/// Broadcasts a plain global news message via the `#275` `LuaAddGlobalNews` (`0x081325c0`) path:
/// capped at 300 UTF-8 bytes and delivered as `news 0 <msg>\n` to every online player.
pub(crate) fn broadcast_global_news(world: &World, msg: &str) {
    let cleaned = msg.replace(['\r', '\n'], " ");
    if cleaned.trim().is_empty() {
        return;
    }
    let capped = crate::lua_vm::truncate_utf8_bytes(&cleaned, 300);
    broadcast_all_online(world, &format!("news 0 {capped}\n"));
}

/// Forwards every `BroadcastOp` emitted by a Lua script to all online players.
pub(crate) fn broadcast_script_ops(world: &World, broadcasts: &[crate::lua_vm::BroadcastOp]) {
    for op in broadcasts {
        let line = match op {
            crate::lua_vm::BroadcastOp::SystemInfo { msg } => {
                format!("msg {}\n", msg.replace(['\r', '\n'], " "))
            }
            crate::lua_vm::BroadcastOp::GlobalNews { msg } => {
                format!("news 0 {}\n", msg.replace(['\r', '\n'], " "))
            }
            crate::lua_vm::BroadcastOp::GlobalCountNews { msg, count } => {
                format!("news 1 {count} {}\n", msg.replace(['\r', '\n'], " "))
            }
        };
        broadcast_all_online(world, &line);
    }
}

pub(crate) fn boss_spawn_news_msg(world: &World, world_id: i32, boss_name: &str) -> String {
    let map_name = world.quest_guide.world_label(world_id);
    format!("Boss {boss_name} đã xuất hiện tại {map_name}!")
}

pub(crate) fn boss_death_news_msg(
    world: &World,
    world_id: i32,
    killer_name: &str,
    boss_name: &str,
) -> String {
    let map_name = world.quest_guide.world_label(world_id);
    format!("Đại hiệp {killer_name} tại {map_name} đã tiêu diệt thành công {boss_name}!")
}

/// Lua attributes of `def` at `level`.
fn skill_attribs(world: &World, def: &SkillDef, level: i32) -> HashMap<String, (i32, i32, i32)> {
    let script = def.lvl_set_script.replace('/', "\\");
    let root = world.root.lock().expect("root");
    crate::lua_vm::eval_skill_script_attribs(&root, &script, &def.lvl_settings, level)
        .into_iter()
        .collect()
}

/// Re-evaluates persisted timed self-buffs (`skill_states`) via Lua on login/restart
/// so their stat bonuses in `aura_bonuses` take effect immediately.
fn restore_timed_buff_bonuses(world: &World, stats: &mut CharacterStats) {
    let active: Vec<(u16, i32)> = stats
        .skill_states
        .iter()
        .filter(|s| s.skill_id > 0 && s.level > 0 && s.remaining_frames > 0)
        .map(|s| (s.skill_id, s.level))
        .collect();
    let mut restored_any = false;
    for (skill_id, lv) in active {
        let Some(d) = world.player_tables.skill_def(skill_id) else {
            continue;
        };
        if d.skill_style != 2 || d.is_aura || d.lvl_set_script.is_empty() {
            continue;
        }
        let (bonus, _) = crate::aura::extract_timed_bonus_from_attrs(&skill_attribs(world, d, lv));
        if bonus != crate::player::AuraStateBonus::default() {
            stats.set_aura_bonus(skill_id, bonus);
            restored_any = true;
        }
    }
    if restored_any {
        stats.recalc_equip_bonuses(&world.player_tables);
    }
}

pub(crate) fn push_to_world_others(world: &World, exclude_acct: &str, role_world: i32, line: &str) {
    let session_ids: Vec<u64> = {
        let accounts = world.accounts.lock().expect("accounts");
        accounts
            .iter()
            .filter(|(acct, acc)| {
                acct.as_str() != exclude_acct
                    && acc.role.as_ref().is_some_and(|r| r.world == role_world)
            })
            .filter_map(|(_, acc)| acc.active_session)
            .collect()
    };
    if session_ids.is_empty() {
        return;
    }
    let senders: Vec<mpsc::Sender<String>> = {
        let txs = world.push_txs.lock().expect("push_txs");
        session_ids.iter().filter_map(|sid| txs.get(sid).cloned()).collect()
    };
    for tx in senders {
        let _ = tx.send(line.to_string());
    }
}

pub(crate) fn push_to_world_others_locked(
    accounts: &HashMap<String, Account>,
    world: &World,
    exclude_acct: &str,
    role_world: i32,
    line: &str,
) {
    let session_ids: Vec<u64> = accounts
        .iter()
        .filter(|(acct, acc)| {
            acct.as_str() != exclude_acct
                && acc.role.as_ref().is_some_and(|r| r.world == role_world)
        })
        .filter_map(|(_, acc)| acc.active_session)
        .collect();
    if session_ids.is_empty() {
        return;
    }
    let senders: Vec<mpsc::Sender<String>> = {
        let txs = world.push_txs.lock().expect("push_txs");
        session_ids.iter().filter_map(|sid| txs.get(sid).cloned()).collect()
    };
    for tx in senders {
        let _ = tx.send(line.to_string());
    }
}

fn dir8_from_delta(dx: f32, dy_screen: f32) -> u8 {
    let angle = (-dx).atan2(dy_screen).rem_euclid(std::f32::consts::TAU);
    (((angle / std::f32::consts::TAU) * 8.0).round() as usize % 8) as u8
}

fn action_kind_for_skill(tables: &PlayerTables, skill_id: u16) -> &'static str {
    if tables.skill_def(skill_id).is_some_and(|d| d.is_physical || d.is_melee) {
        "attack"
    } else {
        "magic"
    }
}

fn tick_life_replenish(role: &mut Role, now: u64) {
    let cell = crate::replenish::cell_of(role.world, role.x, role.y);
    let life = role.stats.life_replenish.tick(now, cell);
    if life > 0 && role.stats.life < role.stats.life_max {
        role.stats.life = (role.stats.life + life).min(role.stats.life_max);
        role.stat_dirty = true;
    }
}

pub(crate) fn clear_role_effects_on_death(role: &mut Role) {
    role.status.clear();
    role.stats.clear_potion_states();
    role.stats.life_replenish.clear();
    if !role.stats.skill_states.is_empty() {
        role.stats.skill_states.clear();
        role.stat_dirty = true;
    }
    role.active_aura = None;
}

impl Role {
    pub(crate) fn is_near_open_box(&self) -> bool {
        let Some((w, x, y)) = self.open_box_at else {
            return false;
        };
        w == self.world && scene_dist(self.x, self.y, x, y) <= 220.0
    }

    pub(crate) fn is_near_open_shop(&self) -> bool {
        let Some((w, x, y)) = self.open_shop_at else {
            return false;
        };
        w == self.world && scene_dist(self.x, self.y, x, y) <= 420.0
    }

    pub(crate) fn can_buy_shop(&self) -> bool {
        self.is_near_open_shop() || (self.open_ktc && self.stats.fight_state == 0)
    }

    pub(crate) fn is_movement_locked(&self) -> bool {
        self.open_box_at.is_some()
            || self.open_shop_at.is_some()
            || self.open_ktc
            || self.dialog.is_some()
    }
}

fn item_to_data(it: &ItemInstance) -> ItemData {
    ItemData {
        uid: it.uid,
        name: it.name.clone(),
        genre: it.genre,
        count: it.count,
        detail: it.detail,
        particular: it.particular,
        series: it.series,
        level: it.level,
        req_level: it.req_level,
        req_sex: it.req_sex,
        req_str: it.req_str,
        req_dex: it.req_dex,
        req_vit: it.req_vit,
        req_eng: it.req_eng,
        req_series: it.req_series,
        req_faction: it.req_faction,
        quality: it.quality,
        price: it.price,
        icon: it.icon.clone(),
        obj_idx: it.obj_idx,
        min_dmg: it.min_dmg,
        max_dmg: it.max_dmg,
        defense: it.defense,
        attack_rating_pct: it.attack_rating_pct,
        durability: it.durability,
        max_durability: it.max_durability,
        width: it.width.max(1),
        height: it.height.max(1),
        grid_x: it.grid_x,
        grid_y: it.grid_y,
        grid_tab: it.grid_tab,
        gold_id: it.gold_id,
        ma_levels: it.ma_levels,
        gold_set_id: it.gold_set_id,
        gold_set_total: it.gold_set_total,
        magic_level_sum: it.magic_level_sum,
        base_price: it.base_price,
        magic: it
            .magic
            .iter()
            .map(|m| MagicLineData {
                attr_id: m.attr_id,
                val: m.val,
                param3: m.param3,
            })
            .collect(),
    }
}

fn item_from_data(d: &ItemData, catalog: &ItemCatalog) -> ItemInstance {
    let mut it = ItemInstance {
        uid: d.uid,
        name: d.name.clone(),
        genre: d.genre,
        count: d.count.max(1),
        detail: d.detail,
        particular: d.particular,
        series: d.series,
        level: d.level,
        req_level: d.req_level,
        req_sex: d.req_sex,
        req_str: d.req_str,
        req_dex: d.req_dex,
        req_vit: d.req_vit,
        req_eng: d.req_eng,
        req_series: d.req_series,
        req_faction: d.req_faction,
        quality: d.quality,
        price: d.price,
        icon: if d.genre == ITEM_GENRE_MAGIC
            && d.detail == 1
            && d.particular == 1266
            && (d.icon.is_empty()
                || d.icon.eq_ignore_ascii_case(r"\spr\item\special\Obj_TownPortal_l.spr"))
        {
            r"\spr\item\special\obj_townportal.spr".to_string()
        } else {
            d.icon.clone()
        },
        obj_idx: d.obj_idx,
        min_dmg: d.min_dmg,
        max_dmg: d.max_dmg,
        defense: d.defense,
        attack_rating_pct: d.attack_rating_pct,
        durability: d.durability,
        max_durability: d.max_durability,
        width: d.width.max(1),
        height: d.height.max(1),
        grid_x: d.grid_x,
        grid_y: d.grid_y,
        grid_tab: d.grid_tab,
        gold_id: d.gold_id,
        ma_levels: d.ma_levels,
        gold_set_id: d.gold_set_id,
        gold_set_total: d.gold_set_total,
        magic_level_sum: d.magic_level_sum,
        base_price: d.base_price,
        magic: d
            .magic
            .iter()
            .map(|m| MagicLine {
                attr_id: m.attr_id,
                val: m.val,
                param3: m.param3,
            })
            .collect(),
        magic_times: Vec::new(),
    };
    catalog.hydrate_item(&mut it);
    it
}

impl Role {
    pub(crate) fn to_role_data(&self, account: &str) -> RoleData {
        let mut equipped = [const { None }; EQUIP_SLOTS];
        for (dst, src) in equipped.iter_mut().zip(self.stats.equipped.iter()) {
            *dst = src.as_ref().map(item_to_data);
        }
        RoleData {
            version: SCHEMA_VERSION,
            name: self.name.clone(),
            account: account.to_ascii_lowercase(),
            world: self.world,
            x: self.x,
            y: self.y,
            rev_pos: self.stats.rev_pos,
            series: self.stats.series,
            sex: self.stats.sex,
            level: self.stats.level,
            exp: self.stats.exp,
            next_exp: self.stats.next_exp,
            life: self.stats.life,
            life_max: (self.stats.life_max - self.stats.equip_hp_bonus).max(1),
            mana: self.stats.mana,
            mana_max: (self.stats.mana_max - self.stats.equip_mp_bonus).max(1),
            stamina: self.stats.stamina,
            stamina_max: (self.stats.stamina_max - self.stats.equip_sp_bonus).max(1),
            strength: self.stats.strength,
            dexterity: self.stats.dexterity,
            vitality: self.stats.vitality,
            energy: self.stats.energy,
            attr_points: self.stats.attr_points,
            skill_points: self.stats.skill_points,
            faction: self.stats.faction.clone(),
            last_faction: self.stats.last_faction,
            camp: self.stats.camp,
            // A party changes cur_camp only while it lasts; parties are not saved (spec R7).
            cur_camp: if self.team_id != 0 { self.stats.camp } else { self.stats.cur_camp },
            rank: self.stats.rank,
            world_stat: self.stats.world_stat,
            cash: self.stats.cash,
            fight_state: self.stats.fight_state,
            pk_mode: self.stats.pk_mode,
            pk_value: self.stats.pk_value,
            horse: self.stats.horse,
            skills: self
                .stats
                .skills
                .iter()
                .map(|s| SkillData {
                    id: s.id,
                    level: s.level,
                    exp: s.exp,
                })
                .collect(),
            tasks: self
                .stats
                .tasks
                .iter()
                .map(|(&k, &v)| (k, v))
                .collect::<BTreeMap<_, _>>(),
            event_items: self
                .stats
                .event_items
                .iter()
                .map(|(k, &v)| (k.clone(), v))
                .collect::<BTreeMap<_, _>>(),
            notes: self.stats.notes.clone(),
            equipped,
            bag: self.stats.bag.iter().map(item_to_data).collect(),
            store_box: self.stats.store_box.iter().map(item_to_data).collect(),
            store_cash: self.stats.store_cash,
            portals: 0,
            quick_potions: self.stats.quick_potions,
            lead_level: self.stats.lead_level,
            lead_exp: self.stats.lead_exp,
            skill_states: self
                .stats
                .skill_states
                .iter()
                .filter(|s| s.remaining_frames > 0)
                .map(|s| SkillStateData {
                    skill_id: s.skill_id,
                    level: s.level,
                    remaining_frames: s.remaining_frames,
                })
                .collect(),
            stations: self.stats.stations.clone(),
            waypoints: self.stats.waypoints.clone(),
            timer_task_id: self.stats.timer_task_id,
            timer_rest_frames: self.stats.timer_rest_frames,
            saved_at_unix: 0,
        }
    }

    pub(crate) fn from_role_data(
        data: &RoleData,
        tables: &PlayerTables,
        catalog: &ItemCatalog,
        obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
        default_spawn: (i32, i32, i32),
    ) -> Self {
        let mut equipped = [const { None }; EQUIP_SLOT_COUNT];
        for (dst, src) in equipped.iter_mut().zip(data.equipped.iter()) {
            *dst = src.as_ref().map(|it| item_from_data(it, catalog));
        }
        let mut stats = CharacterStats::new_wood(tables);
        stats.series = data.series.min(4);
        stats.sex = data.sex;
        stats.level = data.level.clamp(1, 200);
        // A death in PK can take EXP below 0 (`KPlayer::DirectAddExp`).
        stats.exp = data.exp;
        stats.next_exp = if data.next_exp > 0 {
            data.next_exp
        } else {
            tables.next_exp(stats.level)
        };
        stats.life_max = data.life_max.max(1);
        stats.mana_max = data.mana_max.max(1);
        stats.stamina_max = data.stamina_max.max(1);
        stats.strength = data.strength.max(1);
        stats.dexterity = data.dexterity.max(1);
        stats.vitality = data.vitality.max(1);
        stats.energy = data.energy.max(1);
        stats.attr_points = data.attr_points.max(0);
        stats.skill_points = data.skill_points.max(0);
        stats.faction = data.faction.clone();
        stats.last_faction = data.last_faction;
        stats.camp = data.camp;
        stats.cur_camp = data.cur_camp;
        if stats.camp == 0 && !stats.faction.is_empty() {
            let c = crate::player::faction_camp(&stats.faction);
            stats.camp = c;
            stats.cur_camp = c;
        }
        stats.rank = data.rank;
        stats.world_stat = data.world_stat.max(0);
        stats.cash = data.cash.max(0);
        stats.rev_pos = data.rev_pos;
        stats.death_rev_pos = None;
        stats.fight_state = data.fight_state;
        stats.pk_mode = data.pk_mode.min(2);
        stats.set_pk_value(data.pk_value);
        stats.disabled_use_town_p = (242..=248).contains(&data.world);
        stats.disabled_team = data.world == 208;
        stats.skills = data
            .skills
            .iter()
            .map(|s| PlayerSkill {
                id: s.id,
                level: s.level,
                exp: s.exp,
            })
            .collect();
        for &(basic, lv) in &[(53u16, 1), (1, 1), (2, 1)] {
            if !stats.skills.iter().any(|s| s.id == basic) {
                stats.skills.push(PlayerSkill { id: basic, level: lv, exp: 0 });
            }
        }
        stats.tasks = data.tasks.iter().map(|(&k, &v)| (k, v)).collect();
        stats.task_temps.clear();
        stats.event_items = data.event_items.iter().map(|(k, &v)| (k.clone(), v)).collect();
        stats.notes = data.notes.clone();
        stats.equipped = equipped;
        stats.horse = data.horse && stats.equipped[10].is_some();
        stats.bag = data.bag.iter().map(|it| item_from_data(it, catalog)).collect();
        stats.store_box = data.store_box.iter().map(|it| item_from_data(it, catalog)).collect();
        stats.ensure_grids_placed();
        stats.store_cash = data.store_cash.max(0);
        // Migrate legacy portal counter to actual TownPortal items in bag.
        if data.portals > 0 {
            let mut next_uid = stats
                .equipped
                .iter()
                .flatten()
                .chain(stats.bag.iter())
                .chain(stats.store_box.iter())
                .map(|i| i.uid)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            grant_town_portals(catalog, &mut stats, data.portals, || {
                let u = next_uid;
                next_uid = next_uid.saturating_add(1);
                u
            });
        }
        stats.stations = data.stations.clone();
        stats.waypoints = data.waypoints.clone();
        stats.lead_level = data.lead_level.clamp(1, crate::player::MAX_LEAD_LEVEL);
        stats.lead_exp = data.lead_exp.max(0);
        if data.quick_potions.iter().all(Option::is_none) {
            for d in 0..=2u8 {
                let lv = stats
                    .bag
                    .iter()
                    .find(|i| i.genre == ITEM_GENRE_MEDICINE && i.detail == d as u16 && i.count > 0)
                    .map(|i| i.level)
                    .unwrap_or(1);
                stats.quick_potions[d as usize] = Some(QuickPotionRef {
                    genre: ITEM_GENRE_MEDICINE,
                    detail: d as u16,
                    particular: 0,
                    level: lv,
                });
            }
        } else {
            stats.quick_potions = data.quick_potions;
        }
        stats.equip_hp_bonus = 0;
        stats.equip_mp_bonus = 0;
        stats.equip_sp_bonus = 0;
        stats.equip_ws_bonus = 0;
        stats.equip_speed_bonus = 0;
        stats.walk_speed = tables.walk_speed;
        stats.run_speed = tables.run_speed;
        stats.skill_states = data
            .skill_states
            .iter()
            .filter(|s| s.skill_id > 0 && s.level > 0 && s.remaining_frames > 0)
            .map(|s| SkillStateEntry {
                skill_id: s.skill_id,
                level: s.level,
                remaining_frames: s.remaining_frames,
            })
            .collect();
        stats.timer_task_id = data.timer_task_id;
        stats.timer_rest_frames = data.timer_rest_frames;
        stats.recalc_equip_bonuses(tables);

        let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(data.x, data.y);
        let pos_valid = (data.x != 0 || data.y != 0)
            && obstacles
                .get(&(data.world, rx, ry))
                .is_some_and(|g| !jx_data::is_blocked_at(g, cell, dx, dy));
        let (mut world_id, mut x, mut y) = if pos_valid {
            (data.world, data.x, data.y)
        } else {
            default_spawn
        };

        if data.life <= 0 {
            world_id = default_spawn.0;
            x = default_spawn.1;
            y = default_spawn.2;
            stats.life = stats.life_max;
            stats.mana = stats.mana_max;
            stats.stamina = stats.stamina_max;
        } else {
            stats.life = data.life.clamp(1, stats.life_max);
            stats.mana = data.mana.clamp(0, stats.mana_max);
            stats.stamina = data.stamina.clamp(0, stats.stamina_max);
        }

        Self {
            name: data.name.clone(),
            world: world_id,
            x,
            y,
            stats,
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
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
        }
    }
}

pub(crate) struct Account {
    pub password: String,
    pub role: Option<Role>,
    pub active_session: Option<u64>,
}

struct SaveJob {
    data: RoleData,
    unlock: bool,
    reply: Option<mpsc::SyncSender<Result<(), String>>>,
}


mod combat_tick;
pub(crate) use combat_tick::{apply_curse_ar_snapshot, apply_curse_phys_dmg};
mod commands;
mod world_data;
use combat_tick::*;
pub(crate) use combat_tick::hit_deadly_pct;
use commands::*;
use world_data::*;

pub(crate) struct World {
    pub(crate) accounts: Mutex<HashMap<String, Account>>,
    pub(crate) admin_card_accounts: HashSet<String>,
    pub(crate) spawn_world: i32,
    pub(crate) spawn_x: i32,
    pub(crate) spawn_y: i32,
    pub(crate) frames: AtomicU64,
    next_session: AtomicU64,
    pub(crate) push_txs: Mutex<HashMap<u64, mpsc::Sender<String>>>,
    goddess: Option<Arc<GoddessClient>>,
    /// Copy of the ranking boards of Goddess (`KLadder`); the board with ID `n` is at `n - 1`.
    ladder: Ladder,
    save_tx: Option<mpsc::Sender<SaveJob>>,
    tickets: Arc<Mutex<HashMap<String, PendingTicket>>>,
    online_count: Arc<AtomicU32>,
    bishop_tx: Option<mpsc::Sender<GsToBishop>>,
    pub(crate) root: Mutex<DataRoot>,
    pub(crate) player_tables: PlayerTables,
    pub(crate) loaded_worlds: HashMap<i32, (i32, i32)>,
    indoor_worlds: HashSet<i32>,
    /// (world, rev_id) -> (x, y) from `\settings\RevivePos.ini`
    revive_positions: HashMap<(i32, i32), (i32, i32)>,
    /// world -> first (x, y) entry in `\settings\RevivePos.ini`
    pub(crate) default_revive: HashMap<i32, (i32, i32)>,
    /// Strictly lock `accounts` BEFORE `npcs` BEFORE `ground_items`.
    pub(crate) npcs: Mutex<Vec<NpcInstance>>,
    map_objs: Vec<MapObjInstance>,
    pub(crate) gold_templates: NpcGoldTemplateTable,
    pub(crate) npc_templates: NpcTemplateTable,
    pub(crate) item_catalog: ItemCatalog,
    /// `[Repair]` scaling parameters loaded from `settings/item/ABradeRate.ini`.
    pub(crate) repair_params: crate::item::RepairParams,
    pub(crate) ground_items: Mutex<Vec<GroundItem>>,
    pub(crate) next_uid: AtomicU32,
    /// (world, region x, region y) -> obstacle kinds
    pub(crate) obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles>,
    /// Server-authoritative player trade sessions.
    pub(crate) trades: Mutex<crate::trade::TradeManager>,
    /// In-memory parties. Lock order: accounts -> trades -> teams -> ground_items.
    pub(crate) teams: Mutex<crate::team::TeamManager>,
    /// Active map missions & TimerTask/Mission script tables (`KMission`, `KTimerTaskFun`).
    pub(crate) missions: Mutex<crate::mission::MissionManager>,
    /// In-flight ranged/thrown projectiles awaiting impact at `impact_tick` (18 FPS).
    pub(crate) projectiles: Mutex<Vec<PendingProjectile>>,
    /// Active tick-by-tick simulated missiles (radial rings, etc., 18 FPS).
    pub(crate) missiles: Mutex<Vec<ActiveMissile>>,
    /// Scheduled child-skill strikes for `SkillStyle == 1` melee skills (`CastMeleeSkill` `0x0809bfa0`).
    pub(crate) pending_melee: Mutex<Vec<PendingMeleeStrike>>,
    /// Scheduled targeted skill casts awaiting `IsReachFrame(60)` (`KNpc::OnSkill` `0x0809bdb0`).
    pub(crate) pending_casts: Mutex<Vec<PendingSkillCast>>,
    /// Traps on the ground by missile id, for players who come to the map later.
    pub(crate) laid_traps: Mutex<HashMap<u32, LaidTrap>>,
    /// (world, cell gx, cell gy) -> trap script ID
    traps: HashMap<(i32, i32, i32), u32>,
    /// Pak-style filename hash -> virtual Lua script path
    trap_scripts: HashMap<u32, String>,
    /// Towns/sects with gate-bounded non-combat safe zones: world_id -> walkable safe cells (gx, gy)
    pub(crate) safe_zones: HashMap<i32, HashSet<(i32, i32)>>,
    /// Trap IDs whose scripts toggle SetFightState(0 <-> 1)
    toggle_gate_tids: HashSet<u32>,
    /// Live NPC & doorway coordinate index for the F12 Quest Guide
    quest_guide: QuestGuideIndex,
}


pub fn serve(
    port: u16,
    root: DataRoot,
    maps: &[LoadedMap],
    player_tables: PlayerTables,
    goddess_addr: Option<String>,
    bishop_addr: Option<String>,
    public_host: String,
) -> std::io::Result<()> {
    let (spawn_world, spawn_x, spawn_y) = spawn_of(maps);
    let templates = NpcTemplateTable::load(&root);
    let gold_templates = NpcGoldTemplateTable::load(&root);
    let item_catalog = ItemCatalog::load(&root);
    let mut npc_instances = build_npcs(&root, maps, &templates);
    for npc in &mut npc_instances {
        crate::combat::apply_npc_passive_skill(npc, &root, &player_tables);
    }
    let map_objs = build_map_objs(&root, maps);
    let loaded_worlds: HashMap<i32, (i32, i32)> = maps.iter().map(|m| (m.id, (m.spawn_x, m.spawn_y))).collect();
    let (revive_positions, default_revive) = load_revive_positions(&root);
    let trap_scripts = index_trap_scripts(&root);
    let (safe_zones, toggle_gate_tids) = build_safe_zones(&root, maps, &trap_scripts);
    let quest_guide = QuestGuideIndex::build(&root, maps, &npc_instances, &trap_scripts);
    let traps: HashMap<(i32, i32, i32), u32> = maps
        .iter()
        .flat_map(|m| m.traps.iter().map(move |(&(gx, gy), &tid)| ((m.id, gx, gy), tid)))
        .collect();
    println!(
        "initialized {} npcs, {} items, {} traps ({} scripts indexed), computed safe zones for {} town maps",
        npc_instances.len(),
        item_catalog.templates.len(),
        traps.len(),
        trap_scripts.len(),
        safe_zones.len()
    );

    let (goddess, save_tx) = if let Some(addr) = goddess_addr {
        let owner_id = format!("gs-{port}-{}", std::process::id());
        let client = Arc::new(GoddessClient::new(&addr, owner_id));
        match client.ping() {
            Ok((roles, accts, locked)) => {
                let _ = client.unlock_all();
                println!("goddess: connected to {addr} ({accts} accounts, {roles} roles, {locked} locked)");
            }
            Err(err) => {
                eprintln!("goddess: not reachable at {addr} ({err}); will retry on demand and fallback to RAM if needed");
            }
        }
        let (tx, rx) = mpsc::channel::<SaveJob>();
        let bg_client = Arc::clone(&client);
        thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                let res = bg_client
                    .save_role(job.data, job.unlock)
                    .map_err(|e| e.to_string());
                if let Some(reply) = job.reply {
                    let _ = reply.send(res);
                } else if let Err(err) = res {
                    eprintln!("goddess autosave failed: {err}");
                }
            }
        });
        (Some(client), Some(tx))
    } else {
        println!("goddess: disabled (running with RAM-only accounts)");
        (None, None)
    };

    let ladder = Ladder::default();
    if let Some(client) = &goddess {
        spawn_ladder_updates(Arc::clone(client), Arc::clone(&ladder));
    }

    let tickets: Arc<Mutex<HashMap<String, PendingTicket>>> = Arc::new(Mutex::new(HashMap::new()));
    let online_count = Arc::new(AtomicU32::new(0));
    let bishop_tx = bishop_addr.map(|addr| {
        let mut map_ids: Vec<i32> = loaded_worlds.keys().copied().collect();
        map_ids.sort_unstable();
        spawn_bishop_link(
            addr,
            format!("gs-{port}"),
            public_host,
            port,
            map_ids,
            500,
            Arc::clone(&tickets),
            Arc::clone(&online_count),
        )
    });
    if bishop_tx.is_none() {
        println!("bishop: disabled");
    }

    let mut root = root;
    let repair_params = crate::item::RepairParams::load(&root);
    let mission_mgr = crate::mission::MissionManager::load(&mut root);
    let world = Arc::new(World {
        accounts: Mutex::new(HashMap::new()),
        admin_card_accounts: crate::admin_card::configured_accounts(),
        spawn_world,
        spawn_x,
        spawn_y,
        frames: AtomicU64::new(0),
        next_session: AtomicU64::new(1),
        push_txs: Mutex::new(HashMap::new()),
        goddess,
        ladder,
        save_tx,
        tickets,
        online_count,
        bishop_tx,
        root: Mutex::new(root),
        player_tables,
        loaded_worlds,
        indoor_worlds: maps.iter().filter(|m| m.indoor).map(|m| m.id).collect(),
        revive_positions,
        default_revive,
        obstacles: maps
            .iter()
            .flat_map(|m| m.obstacles.iter().map(move |(k, g)| ((m.id, k.0, k.1), g.clone())))
            .collect(),
        traps,
        trap_scripts,
        safe_zones,
        toggle_gate_tids,
        quest_guide,
        npcs: Mutex::new(npc_instances),
        map_objs,
        gold_templates,
        npc_templates: templates,
        item_catalog,
        repair_params,
        ground_items: Mutex::new(Vec::new()),
        next_uid: AtomicU32::new(1),
        trades: Mutex::new(crate::trade::TradeManager::default()),
        teams: Mutex::new(crate::team::TeamManager::default()),
        missions: Mutex::new(mission_mgr),
        projectiles: Mutex::new(Vec::new()),
        missiles: Mutex::new(Vec::new()),
        pending_melee: Mutex::new(Vec::new()),
        pending_casts: Mutex::new(Vec::new()),
        laid_traps: Default::default(),
    });
    #[cfg(unix)]
    crate::admin::spawn(Arc::clone(&world));
    let listen_host = std::env::var("JX_GS_LISTEN_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let listener = TcpListener::bind((listen_host.as_str(), port))?;
    listener.set_nonblocking(true)?;
    println!("listening {listen_host}:{port}");
    println!("entry:  token <handoff-token> (login via bishop gateway only)");
    println!("spawn world {spawn_world} at {spawn_x},{spawn_y}");

    let max_conns: usize = std::env::var("JX_MAX_CONNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(512)
        .max(1);
    let active_conns = Arc::new(AtomicU32::new(0));
    let started = Instant::now();
    let mut next_tick = started;
    let mut npc_projectiles: Vec<crate::combat::PendingNpcProjectile> = Vec::new();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                if active_conns.fetch_add(1, Ordering::Relaxed) as usize >= max_conns {
                    active_conns.fetch_sub(1, Ordering::Relaxed);
                    drop(stream);
                } else {
                    let world = Arc::clone(&world);
                    let guard = Arc::clone(&active_conns);
                    thread::spawn(move || {
                        if let Err(err) = client(stream, world) {
                            eprintln!("client: {err}");
                        }
                        guard.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(err) => return Err(err),
        }
        {
            let now = world.frames.fetch_add(1, Ordering::Relaxed) + 1;
            let mut autosave_batch: Vec<RoleData> = Vec::new();
            let mut accounts = world.accounts.lock().expect("accounts");
            let mut dot_caster_hits: Vec<(String, String)> = Vec::new();
            // `(victim, killer)` of this tick.
            let mut pk_kills: Vec<(String, String)> = Vec::new();
            for (acct, acc) in accounts.iter_mut() {
                if let Some(role) = acc.role.as_mut() {
                    if role.stats.tick_potions() {
                        role.stat_dirty = true;
                    }
                    if role.stats.tick_skill_states() {
                        role.stats.recalc_equip_bonuses(&world.player_tables);
                        role.stat_dirty = true;
                    }
                    if role.stats.refresh_passives(&world.player_tables, || world.root.lock().expect("root")) {
                        role.stat_dirty = true;
                    }
                    if role.stats.is_dead() {
                        clear_role_effects_on_death(role);
                    } else {
                        tick_life_replenish(role, now);
                        role.status.prune_curses(now);
                        if role.status.poison_ticks > 0 && now >= role.status.next_poison_tick {
                            let (_, _, _, _, base_rpois) =
                                role.stats.resistances(&world.player_tables);
                            let eff_rpois = (base_rpois
                                + role.status.curse_res_delta(
                                    now,
                                    Some(crate::player::SkillElement::Poison),
                                ))
                            .clamp(-100, 90);
                            // Only players poison players, so the PK rate always applies.
                            let pdmg = world
                                .player_tables
                                .pk
                                .scale(role.status.poison_dmg * (100 - eff_rpois) / 100);
                            role.status.poison_ticks -= 1;
                            let iv = if role.status.poison_interval > 0 {
                                role.status.poison_interval
                            } else {
                                18
                            };
                            role.status.next_poison_tick = now + iv;
                            let caster = role.status.poison_caster.clone().unwrap_or_default();
                            let caster_hash = crate::team::fnv1a(&caster);
                            if role.status.poison_ticks == 0 {
                                role.status.poison_dmg = 0;
                                role.status.poison_interval = 0;
                                role.status.poison_caster = None;
                            }
                            let min_hp = if role.stats.fight_state == 0 { 1 } else { 0 };
                            role.stats.life = (role.stats.life - pdmg).max(min_hp);
                            role.stat_dirty = true;
                            role.pending_events
                                .push(format!("phit {caster_hash} {pdmg}"));
                            if !caster.is_empty() && caster != *acct {
                                dot_caster_hits.push((
                                    caster.clone(),
                                    format!(
                                        "hit {} {pdmg} {} {}",
                                        crate::team::fnv1a(acct),
                                        role.stats.life,
                                        role.stats.life_max
                                    ),
                                ));
                            }
                            if role.stats.life <= 0 {
                                pk_kills.push((acct.clone(), caster));
                            }
                        }
                    }
                }
            }
            for (caster_acct, hit_line) in dot_caster_hits {
                if let Some(crole) = accounts.get_mut(&caster_acct).and_then(|a| a.role.as_mut()) {
                    crole.pending_events.push(hit_line);
                }
            }
            if now % 10 == 0 {
                for acc in accounts.values_mut() {
                    if let Some(role) = acc.role.as_mut() {
                        let prev = (role.stats.life, role.stats.mana, role.stats.stamina, role.stats.move_state);
                        role.stats.tick_update();
                        let changed = role.stats.tick_regen(false);
                        let curse_hp = role.status.curse_life_replenish_v(now);
                        if curse_hp != 0 && !role.stats.is_dead() {
                            let next = (role.stats.life + curse_hp).clamp(1, role.stats.life_max);
                            if next != role.stats.life {
                                role.stats.life = next;
                                role.stat_dirty = true;
                            }
                        }
                        if changed || (role.stats.life, role.stats.mana, role.stats.stamina, role.stats.move_state) != prev {
                            role.stat_dirty = true;
                        }
                    }
                }
            }
            if now % (18 * 30) == 0 && world.save_tx.is_some() {
                for (acct_name, acc) in accounts.iter() {
                    if let Some(role) = acc.role.as_ref() {
                        autosave_batch.push(role.to_role_data(acct_name));
                    }
                }
            }
            let team_leaders = {
                let teams = world.teams.lock().expect("teams");
                teams.leader_map()
            };
            let poison_deaths = {
                let mut npcs = world.npcs.lock().expect("npcs");
                let mut ground = world.ground_items.lock().expect("ground_items");
                let deaths = {
                    let root = world.root.lock().expect("root");
                    let mut d = crate::aura::tick_auras(
                        now,
                        &root,
                        &world.player_tables,
                        &world.safe_zones,
                        &mut accounts,
                        &mut npcs,
                        &mut pk_kills,
                        &team_leaders,
                    );
                    d.extend(crate::combat::tick_npc_projectiles(
                        now,
                        &mut npc_projectiles,
                        &mut accounts,
                        &mut npcs,
                        &world.player_tables,
                        &mut ground,
                        &world.next_uid,
                        &team_leaders,
                    ));
                    d.extend(crate::combat::tick_npcs_with_skills(
                        now,
                        Some(&root),
                        &mut npc_projectiles,
                        &mut accounts,
                        &mut npcs,
                        &world.gold_templates,
                        &world.player_tables,
                        &mut ground,
                        &world.next_uid,
                        &world.obstacles,
                        &world.safe_zones,
                        &team_leaders,
                    ));
                    d
                };
                deaths
            };
            for (victim, killer) in &pk_kills {
                crate::pk::settle_death(&world, &mut accounts, victim, killer, now);
                if world.save_tx.is_some() {
                    for acct in [victim, killer] {
                        if let Some(role) = accounts.get(acct).and_then(|a| a.role.as_ref()) {
                            autosave_batch.push(role.to_role_data(acct));
                        }
                    }
                }
            }
            crate::trade::close_for_dead_players_locked(&world, &mut accounts, "dead");
            crate::pk::tick(&mut accounts, now);
            let mut sflag_pushes: Vec<(i32, String)> = Vec::new();
            for (acct_name, acc) in accounts.iter_mut() {
                if let Some(role) = acc.role.as_mut() {
                    let flags = role_status_flags(role, now);
                    if flags != role.last_pushed_sflags {
                        role.last_pushed_sflags = flags;
                        let h = crate::team::fnv1a(acct_name);
                        sflag_pushes.push((role.world, format!("pstatus {h} {flags}\n")));
                    }
                }
            }
            drop(accounts);
            for (sw, sline) in sflag_pushes {
                push_to_world_others(&world, "", sw, &sline);
            }
            for ev in &poison_deaths {
                finalize_background_npc_death(&world, now, ev);
            }
            tick_projectiles(&world, now);
            tick_pending_melee(&world, now);
            tick_pending_casts(&world, now);
            tick_missiles(&world, now);
            crate::trade::tick(&world, now);
            crate::team::tick(&world, now);
            tick_player_timers_and_missions(&world, now);
            for data in autosave_batch {
                queue_save_data(&world, data);
            }
            if now % 90 == 0 {
                let mut ground = world.ground_items.lock().expect("ground_items");
                for g in ground.iter_mut() {
                    if g.owner.is_some() && now >= g.belong_until {
                        g.owner = None;
                        g.belong_until = 0;
                    }
                }
                ground.retain(|g| now.saturating_sub(g.spawned_tick) < g.life_ticks);
            }
            if now % (18 * 30) == 0 {
                println!("tick {}  up {}s", now, started.elapsed().as_secs());
            }
        }
        next_tick += TICK;
        let now_inst = Instant::now();
        if next_tick > now_inst {
            thread::sleep(next_tick - now_inst);
        } else {
            // Avoid burst catch-up if a tick stalled longer than one frame.
            next_tick = now_inst;
        }
    }
}

fn spawn_of(maps: &[LoadedMap]) -> (i32, i32, i32) {
    if let Some(map) = maps.iter().find(|map| map.id == 53) {
        return (map.id, map.spawn_x, map.spawn_y);
    }
    if let Some(map) = maps.first() {
        return (map.id, map.spawn_x, map.spawn_y);
    }
    (0, 0, 0)
}

fn queue_save_data(world: &World, data: RoleData) {
    if let Some(tx) = &world.save_tx {
        let _ = tx.send(SaveJob {
            data,
            unlock: false,
            reply: None,
        });
    }
}

fn save_role_sync(world: &World, data: RoleData, unlock: bool) -> Result<(), String> {
    let Some(tx) = &world.save_tx else {
        return Err("goddess disabled".into());
    };
    let (rtx, rrx) = mpsc::sync_channel(1);
    tx.send(SaveJob {
        data,
        unlock,
        reply: Some(rtx),
    })
    .map_err(|_| "saver thread stopped".to_string())?;
    rrx.recv().map_err(|_| "saver worker dropped reply".to_string())?
}

fn save_account_snapshot(world: &World, acct_name: &str) {
    if world.save_tx.is_none() {
        return;
    }
    let data = {
        let accounts = world.accounts.lock().expect("accounts");
        accounts
            .get(acct_name)
            .and_then(|a| a.role.as_ref())
            .map(|r| r.to_role_data(acct_name))
    };
    if let Some(mut data) = data {
        // Include items currently held in trade escrow so a crash never deletes them.
        let escrowed = crate::trade::escrowed_items_for(world, acct_name);
        if !escrowed.is_empty() {
            data.bag.extend(escrowed.iter().map(item_to_data));
        }
        queue_save_data(world, data);
    }
}


fn disconnect_session(world: &World, account: Option<&str>, session_id: u64) {
    world.push_txs.lock().expect("push_txs").remove(&session_id);
    let Some(acct_name) = account else { return };
    {
        let accounts = world.accounts.lock().expect("accounts");
        let active = accounts
            .get(acct_name)
            .is_some_and(|a| a.active_session == Some(session_id));
        if !active {
            return;
        }
    }
    crate::trade::close_for_player(world, acct_name, "disconnected");
    crate::team::leave_party(world, acct_name);
    world
        .missions
        .lock()
        .expect("missions")
        .remove_player_everywhere(acct_name);
    let (data, online) = {
        let mut accounts = world.accounts.lock().expect("accounts");
        let Some(acc) = accounts.get_mut(acct_name) else {
            return;
        };
        if acc.active_session != Some(session_id) {
            return;
        }
        acc.active_session = None;
        let data = acc.role.take().map(|r| r.to_role_data(acct_name));
        let online = accounts.values().filter(|a| a.role.is_some()).count() as u32;
        (data, online)
    };
    world.online_count.store(online, Ordering::Relaxed);
    if let Some(data) = data {
        let hash = crate::team::fnv1a(acct_name);
        push_to_world_others(world, acct_name, data.world, &format!("pleave {hash}\n"));
        if let Some(btx) = &world.bishop_tx {
            let _ = btx.send(GsToBishop::PlayerState {
                account: acct_name.to_string(),
                role: data.name.clone(),
                online: false,
            });
        }
        if world.save_tx.is_some() {
            if let Err(err) = save_role_sync(world, data, true) {
                eprintln!("goddess save+unlock on disconnect failed: {err}");
            }
        }
    }
}

fn client(stream: TcpStream, world: Arc<World>) -> std::io::Result<()> {
    // On macOS/BSD, accepted sockets inherit O_NONBLOCK from the nonblocking listener.
    stream.set_nonblocking(false)?;
    let _ = stream.set_nodelay(true);
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;
    let session_id = world.next_session.fetch_add(1, Ordering::Relaxed);
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let (push_tx, push_rx) = mpsc::channel::<String>();
    world.push_txs.lock().expect("push_txs").insert(session_id, push_tx.clone());
    let writer_handle = thread::spawn(move || {
        while let Ok(chunk) = push_rx.recv() {
            if writer.write_all(chunk.as_bytes()).is_err() {
                break;
            }
            // Coalesce queued push lines before flushing for minimal syscalls.
            while let Ok(more) = push_rx.try_recv() {
                if writer.write_all(more.as_bytes()).is_err() {
                    return;
                }
            }
            if writer.flush().is_err() {
                break;
            }
        }
    });
    let mut account: Option<String> = None;
    let mut traps_shown: Option<i32> = None;
    const MAX_LINE: usize = 4096;
    let res = loop {
        let line = match read_line_capped(&mut reader, MAX_LINE) {
            Ok(Some(l)) => l,
            Ok(None) => break Ok(()),
            Err(err) => break Err(err),
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let first = trimmed.split_whitespace().next().unwrap_or("");
        if matches!(first, "login" | "enter") {
            if push_tx.send("fail use_gateway\n".to_string()).is_err() {
                break Ok(());
            }
            continue;
        }
        let mut reply = command(trimmed, &mut account, session_id, &world);
        if reply != "bye\n" {
            reply.push_str(&missed_traps(&world, account.as_deref(), &mut traps_shown));
        }
        if reply.is_empty() {
            continue;
        }
        if reply == "bye\n" {
            disconnect_session(&world, account.as_deref(), session_id);
        }
        if push_tx.send(reply.clone()).is_err() {
            break Ok(());
        }
        if reply == "bye\n" {
            break Ok(());
        }
    };
    drop(push_tx);
    disconnect_session(&world, account.as_deref(), session_id);
    let _ = writer_handle.join();
    res
}


#[cfg(test)]
pub(crate) mod tests;
