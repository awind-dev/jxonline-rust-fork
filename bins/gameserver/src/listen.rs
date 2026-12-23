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
    apply_deadly_strike, build_npcs, check_hit_target, damage_roll, scene_dist, tick_npcs, NpcDeathEvent,
    NpcGoldTemplateTable, NpcInstance, NpcState, NpcTemplateTable,
};
use crate::item::{
    GroundItem, GroundKind, ItemCatalog, ItemInstance, MagicLine, PotionTemplate,
    EQUIP_SLOT_COUNT, ITEM_GENRE_MAGIC, ITEM_GENRE_MEDICINE, ITEM_GENRE_TOWNPORTAL,
};
use crate::lua_vm::{LuaDialog, ScriptOutcome, ScriptPlayerView};
use crate::player::{
    AbradeKind, CharacterStats, MoveState, PlayerSkill, PlayerTables, SkillStateEntry, StatKind,
};
use crate::quest_guide::QuestGuideIndex;
use crate::region::LoadedMap;

const TICK: Duration = Duration::from_millis(1000 / 18);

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
        let norm = d.lvl_set_script.replace('/', "\\");
        let attrs: HashMap<String, (i32, i32, i32)> = {
            let root = world.root.lock().expect("root");
            crate::lua_vm::eval_skill_script_attribs(&root, &norm, &d.lvl_settings, lv)
                .into_iter()
                .collect()
        };
        let (bonus, _) = crate::aura::extract_timed_bonus_from_attrs(&attrs);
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

pub(crate) fn clear_role_effects_on_death(role: &mut Role) {
    role.status.clear();
    role.stats.clear_potion_states();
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
        req_faction: d.req_faction,
        quality: d.quality,
        price: d.price,
        icon: d.icon.clone(),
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
            task_temps: self
                .stats
                .task_temps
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
        stats.fight_state = data.fight_state;
        stats.pk_mode = data.pk_mode.min(2);
        stats.set_pk_value(data.pk_value);
        stats.disabled_use_town_p = (242..=248).contains(&data.world);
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
        stats.task_temps = data.task_temps.iter().map(|(&k, &v)| (k, v)).collect();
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
                stats.quick_potions[d as usize] = Some(QuickPotionRef { genre: ITEM_GENRE_MEDICINE, detail: d, level: lv });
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

#[derive(Debug, Clone)]
pub struct MapObjInstance {
    pub id: u32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub data_id: i32,
    pub dir: i16,
    pub name: String,
    pub script: String,
}

fn build_map_objs(root: &DataRoot, maps: &[LoadedMap]) -> Vec<MapObjInstance> {
    let mut obj_names: HashMap<i32, String> = HashMap::new();
    if let Ok(txt) = root.read_text(r"\settings\obj\ObjData.txt") {
        let mut lines = txt.lines();
        if let Some(hdr_line) = lines.next() {
            let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
            let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
            if let (Some(c_id), Some(c_name)) = (col("DataID"), col("Name")) {
                for line in lines {
                    let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                    let Ok(id) = cols.get(c_id).map(|s| s.trim()).unwrap_or("").parse::<i32>() else {
                        continue;
                    };
                    let nm = cols.get(c_name).map(|s| s.trim()).unwrap_or("");
                    if !nm.is_empty() {
                        obj_names.insert(id, nm.to_string());
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut next_id = 1u32;
    for m in maps {
        for o in &m.objs {
            if o.script.trim().is_empty() {
                continue;
            }
            let name = obj_names
                .get(&o.data_id)
                .cloned()
                .unwrap_or_default();
            out.push(MapObjInstance {
                id: next_id,
                world: m.id,
                x: o.x,
                y: o.y,
                data_id: o.data_id,
                dir: o.dir,
                name,
                script: o.script.clone(),
            });
            next_id += 1;
        }
    }
    out
}

type Ladder = Arc<Mutex<Vec<Vec<LadderEntry>>>>;

/// Time between two reads of the ranking boards (`defMAX_STAT_QUERY_TIME`).
const LADDER_INTERVAL: Duration = Duration::from_secs(5 * 3600);
const LADDER_RETRY: Duration = Duration::from_secs(60);

/// Keeps the copy of the ranking boards fresh, outside of the game loop. The old copy stays when
/// Goddess does not answer.
fn spawn_ladder_updates(goddess: Arc<GoddessClient>, ladder: Ladder) {
    thread::spawn(move || loop {
        let wait = match goddess.get_ladder() {
            Ok(boards) => {
                *ladder.lock().expect("ladder") = boards;
                LADDER_INTERVAL
            }
            Err(err) => {
                eprintln!("goddess ladder: {err}");
                LADDER_RETRY
            }
        };
        thread::sleep(wait);
    });
}

/// Reply to a query of one ranking board (`KProtocolProcess::LadderQuery`). The name is last,
/// because it can hold any character.
fn ladder_lines(boards: &[Vec<LadderEntry>], id: usize) -> String {
    let board = id.checked_sub(1).and_then(|i| boards.get(i)).map_or(&[][..], Vec::as_slice);
    let lines: String = board.iter().map(|e| format!("ladder {id}|{}|{}\n", e.value, e.name)).collect();
    format!("{lines}ladder_end {id}\n")
}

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

#[derive(Clone, Debug)]
pub(crate) struct PendingProjectile {
    pub acct: String,
    pub world_id: i32,
    pub npc_id: u32,
    pub skill_lv: i32,
    pub impact_tick: u64,
    pub player_ar: i32,
    pub seed: u64,
    pub aoe_radius: f64,
    pub uses_ar: bool,
    pub phys_base: i32,
    pub elem_base: i32,
    pub elem: Option<crate::player::SkillElement>,
    pub eval_dmg: crate::player::EvaluatedSkillDamage,
    pub prev_temps: [i32; 3],
}

/// Active missile simulated tick-by-tick at 18 FPS (mirrors `KMissle::Activate` / `CheckCollision`).
#[derive(Clone, Debug)]
pub(crate) struct ActiveMissile {
    pub acct: String,
    pub world_id: i32,
    pub skill_id: u16,
    pub skill_lv: i32,
    pub launcher_x: i32,
    pub launcher_y: i32,
    pub center_x: f64,
    pub center_y: f64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub speed: f64,
    pub move_kind: i32,
    pub angle: f64,
    pub orbit_radius: f64,
    pub rolled_back: bool,
    pub target_npc_id: Option<u32>,
    pub stop_when_move: i32,
    pub start_life_time: u32,
    pub age: u32,
    pub life_time: u32,
    pub life_left: u32,
    pub collid_radius: f64,
    pub dmg_radius: f64,
    pub dmg_interval: u32,
    pub next_dmg_tick: u64,
    pub is_range_dmg: bool,
    pub col_vanish: bool,
    pub col_follow_target: bool,
    pub auto_explode: bool,
    pub fly_event_time: u32,
    pub client_send: bool,
    pub by_missle: bool,
    pub event_depth: u8,
    pub hit_ids: Vec<u32>,
    pub player_ar: i32,
    pub seed: u64,
    pub uses_ar: bool,
    pub phys_base: i32,
    pub elem_base: i32,
    pub elem: Option<crate::player::SkillElement>,
    pub eval_dmg: crate::player::EvaluatedSkillDamage,
    pub prev_temps: [i32; 3],
}

fn load_revive_positions(root: &DataRoot) -> (HashMap<(i32, i32), (i32, i32)>, HashMap<i32, (i32, i32)>) {
    let mut exact = HashMap::new();
    let mut defaults = HashMap::new();
    let Ok(txt) = root.read_text(r"\settings\RevivePos.ini") else {
        return (exact, defaults);
    };
    let mut cur_world: Option<i32> = None;
    for raw in txt.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with("//") {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            cur_world = line[1..line.len() - 1].trim().parse::<i32>().ok();
            continue;
        }
        let Some(wid) = cur_world else { continue };
        let Some((k, v)) = line.split_once('=') else { continue };
        let Ok(rev_id) = k.trim().parse::<i32>() else { continue };
        let mut nums = v.split(',').filter_map(|p| p.trim().parse::<i32>().ok());
        let (Some(x), Some(y)) = (nums.next(), nums.next()) else { continue };
        exact.insert((wid, rev_id), (x, y));
        defaults.entry(wid).or_insert((x, y));
    }
    (exact, defaults)
}

impl World {
    fn validate_revive_candidate(&self, w: i32, x: i32, y: i32) -> Option<(i32, i32, i32)> {
        if !self.loaded_worlds.contains_key(&w) {
            return None;
        }
        let min_cells = if self.indoor_worlds.contains(&w) {
            1
        } else {
            MIN_OUTDOOR_OPEN_CELLS
        };
        find_nearest_open_walkable(&self.obstacles, w, x, y, min_cells, 64)
            .map(|(nx, ny)| (w, nx, ny))
    }

    fn resolve_revive_pos(&self, rev_world: i32, rev_id: i32, cur_world: i32) -> (i32, i32, i32) {
        if let Some(&(x, y)) = self.revive_positions.get(&(rev_world, rev_id)) {
            if let Some(pos) = self.validate_revive_candidate(rev_world, x, y) {
                return pos;
            }
        }
        if let Some(&(x, y)) = self.default_revive.get(&rev_world) {
            if let Some(pos) = self.validate_revive_candidate(rev_world, x, y) {
                return pos;
            }
        }
        if let Some(&(x, y)) = self.default_revive.get(&cur_world) {
            if let Some(pos) = self.validate_revive_candidate(cur_world, x, y) {
                return pos;
            }
        }
        if let Some(&(x, y)) = self.loaded_worlds.get(&rev_world) {
            if let Some(pos) = self.validate_revive_candidate(rev_world, x, y) {
                return pos;
            }
        }
        if let Some(&(x, y)) = self.loaded_worlds.get(&cur_world) {
            if let Some(pos) = self.validate_revive_candidate(cur_world, x, y) {
                return pos;
            }
        }
        (self.spawn_world, self.spawn_x, self.spawn_y)
    }
}

fn index_trap_scripts(root: &DataRoot) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for rel in root.list_under("/script") {
        if !rel.to_ascii_lowercase().ends_with(".lua") {
            continue;
        }
        let vpath = format!("\\{}", rel.trim_start_matches('/').replace('/', "\\"));
        let gbk = jx_data::encode_gbk(&vpath);
        let id = jx_pak::file_name_to_id(&gbk);
        map.entry(id).or_insert(vpath);
    }
    map
}

fn parse_set_pos_args(code_line: &str) -> Option<(i32, i32)> {
    let idx = code_line.find("SetPos")?;
    let rest = &code_line[idx + "SetPos".len()..];
    let open = rest.find('(')?;
    let close = rest[open + 1..].find(')')?;
    let inner = &rest[open + 1..open + 1 + close];
    let (a, b) = inner.split_once(',')?;
    let x = a.trim().parse::<i32>().ok()?;
    let y = b.trim().parse::<i32>().ok()?;
    Some((x, y))
}

fn build_safe_zones(
    root: &DataRoot,
    maps: &[LoadedMap],
    trap_scripts: &HashMap<u32, String>,
) -> (HashMap<i32, HashSet<(i32, i32)>>, HashSet<u32>) {
    let mut toggle_in_seeds: HashMap<u32, Option<(i32, i32)>> = HashMap::new();
    for (&tid, vpath) in trap_scripts {
        let Ok(txt) = root.read_text(vpath) else { continue };
        let mut has_fight_0 = false;
        let mut has_fight_1 = false;
        let mut last_pos: Option<(i32, i32)> = None;
        let mut in_seed: Option<(i32, i32)> = None;
        for raw in txt.lines() {
            let code = raw.split("--").next().unwrap_or("");
            if let Some(pt) = parse_set_pos_args(code) {
                last_pos = Some(pt);
            }
            let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
            if compact.contains("SetFightState(0)") {
                has_fight_0 = true;
                if in_seed.is_none() {
                    in_seed = last_pos;
                }
            }
            if compact.contains("SetFightState(1)") {
                has_fight_1 = true;
            }
        }
        if has_fight_0 && has_fight_1 {
            toggle_in_seeds.insert(tid, in_seed);
        }
    }

    let toggle_gate_tids: HashSet<u32> = toggle_in_seeds.keys().copied().collect();
    let mut safe_zones = HashMap::new();

    for map in maps {
        let gate_cells: HashSet<(i32, i32)> = map
            .traps
            .iter()
            .filter(|(_, tid)| toggle_gate_tids.contains(tid))
            .map(|(&cell, _)| cell)
            .collect();
        if gate_cells.is_empty() {
            if let Some((cx, cy, radius)) = crate::map_spawns::dynamic_town_safe_zone(map.id) {
                let r_cells = (radius / 32).max(1);
                let gcx = cx.div_euclid(32);
                let gcy = cy.div_euclid(32);
                let r2 = (radius as i64) * (radius as i64);
                let mut safe = HashSet::new();
                for gy in (gcy - r_cells)..=(gcy + r_cells) {
                    for gx in (gcx - r_cells)..=(gcx + r_cells) {
                        let dx = (gx * 32 + 16 - cx) as i64;
                        let dy = (gy * 32 + 16 - cy) as i64;
                        if dx * dx + dy * dy <= r2 {
                            safe.insert((gx, gy));
                        }
                    }
                }
                if !safe.is_empty() {
                    safe_zones.insert(map.id, safe);
                }
            }
            continue;
        }

        let cell_raw = |gx: i32, gy: i32| -> Option<u8> {
            let rx = gx.div_euclid(16);
            let ry = gy.div_euclid(32);
            let cx = gx.rem_euclid(16) as usize;
            let cy = gy.rem_euclid(32) as usize;
            map.obstacles
                .get(&(rx, ry))
                .map(|g| jx_data::obstacle_raw(g, cx * 32 + cy))
        };
        let walk_s = |gx: i32, gy: i32| -> bool {
            cell_raw(gx, gy)
                .is_some_and(|raw| jx_data::raw_obstacle_kind(raw) == jx_data::OBSTACLE_NULL)
        };
        let edge_open = |raw: u8, dx: i32, dy: i32| -> bool {
            if jx_data::raw_obstacle_kind(raw) == jx_data::OBSTACLE_NULL {
                return true;
            }
            match jx_data::raw_obstacle_type(raw) {
                jx_data::OBSTACLE_TYPE_LT => matches!((dx, dy), (1, 0) | (0, 1)),
                jx_data::OBSTACLE_TYPE_RT => matches!((dx, dy), (-1, 0) | (0, 1)),
                jx_data::OBSTACLE_TYPE_LB => matches!((dx, dy), (1, 0) | (0, -1)),
                jx_data::OBSTACLE_TYPE_RB => matches!((dx, dy), (-1, 0) | (0, -1)),
                _ => false,
            }
        };
        let can_step = |ux: i32, uy: i32, dx: i32, dy: i32| -> bool {
            let (Some(ru), Some(rv)) = (cell_raw(ux, uy), cell_raw(ux + dx, uy + dy)) else {
                return false;
            };
            edge_open(ru, dx, dy) && edge_open(rv, -dx, -dy)
        };

        let mut barrier = HashSet::with_capacity(gate_cells.len() * 9);
        for &(gx, gy) in &gate_cells {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    barrier.insert((gx + dx, gy + dy));
                }
            }
        }

        let mut seeds = Vec::new();
        let present_tids: HashSet<u32> = map
            .traps
            .values()
            .copied()
            .filter(|tid| toggle_gate_tids.contains(tid))
            .collect();
        for tid in present_tids {
            if let Some(Some(pt)) = toggle_in_seeds.get(&tid) {
                if walk_s(pt.0, pt.1) {
                    if !barrier.contains(pt) {
                        seeds.push(*pt);
                    } else {
                        'ring: for r in 1..=3 {
                            for dx in -r..=r {
                                for dy in -r..=r {
                                    let c = (pt.0 + dx, pt.1 + dy);
                                    if walk_s(c.0, c.1) && !barrier.contains(&c) {
                                        seeds.push(c);
                                        break 'ring;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if seeds.is_empty() {
            let sp = (map.spawn_x.div_euclid(32), map.spawn_y.div_euclid(32));
            if walk_s(sp.0, sp.1) && !barrier.contains(&sp) {
                seeds.push(sp);
            }
        }

        let mut safe: HashSet<(i32, i32)> = seeds.iter().copied().collect();
        let mut q: VecDeque<(i32, i32)> = seeds.into_iter().collect();
        while let Some((ux, uy)) = q.pop_front() {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let v = (ux + dx, uy + dy);
                if safe.contains(&v) || barrier.contains(&v) || !can_step(ux, uy, dx, dy) {
                    continue;
                }
                safe.insert(v);
                q.push_back(v);
            }
        }

        let halo_in: Vec<(i32, i32)> = barrier
            .difference(&gate_cells)
            .copied()
            .filter(|&(x, y)| {
                [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|&(dx, dy)| {
                        safe.contains(&(x + dx, y + dy)) && can_step(x + dx, y + dy, -dx, -dy)
                    })
            })
            .collect();
        safe.extend(halo_in);

        if !safe.is_empty() {
            safe_zones.insert(map.id, safe);
        }
    }

    (safe_zones, toggle_gate_tids)
}

fn sync_zone_fight_state(
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    role: &mut Role,
) -> Option<&'static str> {
    let safe = safe_zones.get(&role.world)?;
    let cell = (role.x.div_euclid(32), role.y.div_euclid(32));
    let want = if safe.contains(&cell) { 0 } else { 1 };
    if role.stats.fight_state == want {
        return None;
    }
    role.stats.set_fight_state(want);
    role.stat_dirty = true;
    Some(if want != 0 {
        "Bạn đã rời khu an toàn trong thành (Chiến đấu — chạy sẽ tiêu hao thể lực)."
    } else {
        "Bạn đã vào khu an toàn trong thành (Phi chiến đấu — không thể chiến đấu, chạy không tốn thể lực)."
    })
}

/// General fight-state rule across map/script/warp transitions:
/// - When `role.world` has a `safe_zones` table, delegate to `sync_zone_fight_state`.
/// - When `role.world` has no `safe_zones` table (wilderness/cave maps like 195 Nhạn Đãng Sơn)
///   and the player moved from another map (`prev_world != role.world`) while previously in
///   non-combat state (`prev_fight_state == 0`) without the script explicitly enabling safe/peace
///   mode (`role.stats.fight_state == 0`), default to combat mode (`fight_state = 1`).
fn sync_world_transition_fight_state(
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    prev_world: i32,
    prev_fight_state: i32,
    role: &mut Role,
) -> Option<&'static str> {
    if safe_zones.contains_key(&role.world) {
        return sync_zone_fight_state(safe_zones, role);
    }
    if prev_world != role.world && prev_fight_state == 0 && role.stats.fight_state == 0 {
        role.stats.set_fight_state(1);
        role.stat_dirty = true;
    }
    None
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
    let npc_instances = build_npcs(&root, maps, &templates);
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
        item_catalog,
        repair_params,
        ground_items: Mutex::new(Vec::new()),
        next_uid: AtomicU32::new(1),
        trades: Mutex::new(crate::trade::TradeManager::default()),
        teams: Mutex::new(crate::team::TeamManager::default()),
        missions: Mutex::new(mission_mgr),
        projectiles: Mutex::new(Vec::new()),
        missiles: Mutex::new(Vec::new()),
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
                    if role.stats.is_dead() {
                        clear_role_effects_on_death(role);
                    } else {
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
                        role.stats.tick_update();
                        role.stat_dirty = true;
                    }
                }
            }
            if now % 10 == 0 {
                for acc in accounts.values_mut() {
                    if let Some(role) = acc.role.as_mut() {
                        let in_combat = now < role.last_combat_tick.saturating_add(54);
                        if role.stats.tick_regen(in_combat) {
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
                let mut deaths = {
                    let root = world.root.lock().expect("root");
                    crate::aura::tick_auras(
                        now,
                        &root,
                        &world.player_tables,
                        &world.safe_zones,
                        &mut accounts,
                        &mut npcs,
                        &mut pk_kills,
                        &team_leaders,
                    )
                };
                deaths.extend(tick_npcs(
                    now,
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
        thread::sleep(TICK);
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

/// Runs the NPC's `OnDeath` Lua script (if any) without holding `accounts` or `npcs` locks,
/// commits the resulting `stats` snapshot back to the killer's role, and returns any
/// death messages plus whether learned skills changed.
fn run_ondeath_script(world: &World, ev: &NpcDeathEvent) -> (Vec<String>, bool) {
    if ev.script.is_empty() {
        return (Vec::new(), false);
    }
    let Ok((outcome, snap)) = run_role_script(world, &ev.acct, &ev.script, "OnDeath") else {
        return (Vec::new(), false);
    };
    let mut death_msgs = outcome.messages;
    let death_skills_changed = outcome.skills_changed;
    let mut accounts = world.accounts.lock().expect("accounts");
    if let Some(role) = accounts.get_mut(&ev.acct).and_then(|a| a.role.as_mut()) {
        role.stats = snap.stats;
        for (idx, (tid, label)) in [(28, "Mộc Cọc"), (29, "Bao Cát"), (30, "Mộc Nhân")]
            .iter()
            .enumerate()
        {
            let cur = role.stats.task_temps.get(tid).copied().unwrap_or(0);
            if cur > ev.prev_temps[idx] {
                if cur >= 50 {
                    let suffix = if *tid == 30 { " để học Khinh Công!" } else { "." };
                    death_msgs.push(format!(
                        "Đã hoàn thành 50/50 {label}! Hãy quay lại gặp Võ Sư{suffix}"
                    ));
                } else {
                    death_msgs.push(format!("Luyện công {label}: {cur}/50"));
                }
            }
        }
    }
    (death_msgs, death_skills_changed)
}

/// Result of `KNpcDeathCalcExp::CalcExp` distribution when an NPC dies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DeathExpResult {
    /// EXP and levels gained by the last-hit killer (`ev.acct`), used for the `kill` line.
    pub killer_exp: (i32, i32),
    /// Drop owner for #64: party with the highest damage within `SHARE_EXP_DISTANCE`
    /// (for a team, the member nearest to the NPC).
    pub drop_owner: Option<String>,
}

/// Returns the `KNpcDeathCalcExp::AddDamage` slot key for `acct`:
/// the team leader's account if `acct` belongs to a party, otherwise `acct`.
fn party_key(world: &World, acct: &str) -> String {
    let teams = world.teams.lock().expect("teams");
    teams
        .team_of(acct)
        .map(|t| t.leader.clone())
        .unwrap_or_else(|| acct.to_string())
}

/// Unified post-death rewards for any kill path (direct hit, AOE splash, or Poison DoT):
/// awards combat EXP + level-ups, Dã Tẩu progress, money/equip drops, `OnDeath` messages,
/// updated skill list, and F12 quest guide lines. Caller holds `accounts` lock (`npcs` unlocked).
fn apply_npc_death_rewards(
    world: &World,
    now: u64,
    role: &mut Role,
    ev: &NpcDeathEvent,
    exp_res: &DeathExpResult,
    death_msgs: Vec<String>,
    death_skills_changed: bool,
    out: &mut String,
) {
    let (gained, levels) = exp_res.killer_exp;
    let _drop_owner = exp_res.drop_owner.as_deref();
    out.push_str(&format!("kill {} {gained} {levels}\n", ev.npc_id));
    if gained > 0 {
        let display_npc = {
            let root = world.root.lock().expect("root");
            crate::combat::translate_npc_name_vi(&root, &ev.npc_name)
        };
        out.push_str(&format!(
            "msg Đánh bại {display_npc}, nhận được {gained} điểm kinh nghiệm!\n"
        ));
    }
    if levels > 0 {
        out.push_str(&format!(
            "msg Chúc mừng bạn đã lên cấp {}!\n",
            role.stats.level
        ));
    }
    datau_on_kill(role, out);
    // Verified against `jx_linux_y::KNpc::DeathPunish` (`0x08098140`):
    // loop `m_CurrentTreasure` times; each iteration rolls money OR item.
    if ev.has_drops && ev.treasure > 0 {
        let base_seed = now ^ ((ev.npc_id as u64) << 16) ^ (ev.npc_x as u64);
        let df = (!ev.drop_rate_file.is_empty()).then_some(ev.drop_rate_file.as_str());
        let (money_rate, _) = world
            .item_catalog
            .money_drop_params_for_world(ev.npc_world, df);
        let rolls = ev.treasure.clamp(0, 32) as u64;
        let belong_until = now.saturating_add(crate::item::OBJ_BELONG_TIME_TICKS);
        let mut drops_to_spawn = Vec::new();
        let mut total_money = 0i32;
        let mut dropped_names: Vec<String> = Vec::new();
        let luck = role.stats.lucky();
        for i in 0..rolls {
            let iter_seed = base_seed.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let roll_pct = ((iter_seed ^ (iter_seed >> 30)) % 100) as i32;
            let scatter_angle = (i as f64) * 2.399963229728653;
            let scatter_r = if i == 0 { 0.0 } else { 24.0 + ((i % 3) as f64) * 14.0 };
            let cand_x = ev.npc_x + (scatter_r * scatter_angle.cos()) as i32;
            let cand_y = ev.npc_y + (scatter_r * scatter_angle.sin()) as i32;
            let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(cand_x, cand_y);
            let offset_ok = world
                .obstacles
                .get(&(ev.npc_world, rx, ry))
                .is_some_and(|g| !jx_data::is_blocked_at(g, cell, dx, dy));
            let (gx, gy) = if offset_ok { (cand_x, cand_y) } else { (ev.npc_x, ev.npc_y) };

            if roll_pct < money_rate {
                let money_amt = world
                    .item_catalog
                    .roll_money_amount_for_world(ev.npc_world, df, ev.exp);
                if money_amt > 0 {
                    let money_id = world.next_uid.fetch_add(1, Ordering::Relaxed);
                    let mut g = GroundItem {
                        id: money_id,
                        world: ev.npc_world,
                        x: gx,
                        y: gy,
                        spawned_tick: now,
                        owner: Some(ev.acct.clone()),
                        belong_until,
                        life_ticks: crate::item::DEFAULT_GROUND_LIFE_TICKS,
                        kind: GroundKind::Money(money_amt),
                    };
                    g.life_ticks = world.item_catalog.obj_lifetime(g.obj_idx());
                    drops_to_spawn.push(g);
                    total_money = total_money.saturating_add(money_amt);
                }
            } else {
                let item_uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                if let Some(item) = world
                    .item_catalog
                    .roll_equip_drop_for_world_with_luck_and_series(
                        ev.npc_world,
                        df,
                        ev.npc_level,
                        ev.series,
                        luck,
                        item_uid,
                        iter_seed ^ 0x9933,
                    )
                {
                    let life_ticks = world.item_catalog.obj_lifetime(item.obj_idx);
                    dropped_names.push(format!("[{}]", item.name));
                    drops_to_spawn.push(GroundItem {
                        id: item_uid,
                        world: ev.npc_world,
                        x: gx,
                        y: gy,
                        spawned_tick: now,
                        owner: Some(ev.acct.clone()),
                        belong_until,
                        life_ticks,
                        kind: GroundKind::Item(item),
                    });
                }
            }
        }
        if !drops_to_spawn.is_empty() {
            let mut parts = Vec::new();
            if total_money > 0 {
                parts.push(format!("{total_money} lượng bạc"));
            }
            if dropped_names.len() <= 3 {
                parts.extend(dropped_names);
            } else {
                parts.push(format!("{} vật phẩm", dropped_names.len()));
            }
            let drop_notice = format!("Rơi {}", parts.join(", "));
            {
                let mut ground = world.ground_items.lock().expect("ground_items");
                ground.extend(drops_to_spawn);
            }
            out.push_str(&format!(
                "msg {drop_notice} — bấm chuột vào vật phẩm để nhặt!\n"
            ));
        }
    }
    for m in death_msgs {
        out.push_str(&format!("msg {}\n", clean_line(&m)));
    }
    if death_skills_changed {
        out.push_str(&role.stats.skill_lines(&world.player_tables));
        out.push_str("skills_end\n");
    }
    out.push_str(&world.quest_guide.protocol_lines(role.world, &role.stats));
    role.stat_dirty = true;
}

/// Distributes NPC death EXP across all recorded attacking parties (`KNpcDeathCalcExp::CalcExp`)
/// and returns both the last-hit killer's EXP gain and the drop owner for #64.
/// Caller holds `accounts`; this takes `teams` (strict lock order: `accounts -> teams`).
fn distribute_npc_death_exp(
    world: &World,
    accounts: &mut HashMap<String, Account>,
    ev: &NpcDeathEvent,
) -> DeathExpResult {
    if ev.hp_max <= 0 || ev.damage_records.is_empty() {
        return DeathExpResult::default();
    }
    let npc_pos = (ev.npc_world, ev.npc_x, ev.npc_y);
    let teams = world.teams.lock().expect("teams");
    let mut killer_exp = (0, 0);
    let mut max_damage = 0i64;
    let mut drop_owner: Option<String> = None;
    for (party_acct, total_dmg) in &ev.damage_records {
        if *total_dmg <= 0 {
            continue;
        }
        let share_exp = (total_dmg.saturating_mul(ev.exp.max(0) as i64) / ev.hp_max as i64) as i32;
        if let Some((kres, anchor)) = crate::team::share_team_exp(
            &mut crate::team::People::new(accounts),
            &teams,
            &world.player_tables,
            party_acct,
            &ev.acct,
            share_exp,
            ev.npc_level as i32,
            npc_pos,
        ) {
            if let Some(anchor_acct) = anchor {
                if *total_dmg > max_damage {
                    max_damage = *total_dmg;
                    drop_owner = Some(anchor_acct);
                }
                killer_exp = (killer_exp.0 + kres.0, killer_exp.1 + kres.1);
            }
            continue;
        }
        let Some(role) = accounts.get_mut(party_acct).and_then(|a| a.role.as_mut()) else {
            continue;
        };
        if !crate::team::in_share_range(npc_pos, (role.world, role.x, role.y)) {
            continue;
        }
        if *total_dmg > max_damage {
            max_damage = *total_dmg;
            drop_owner = Some(party_acct.clone());
        }
        if role.stats.is_dead() || share_exp <= 0 {
            continue;
        }
        let exp_mult = role.stats.exp_multiplier();
        let exp_pct = role.stats.exp_bonus_pct();
        let boosted = (share_exp.saturating_mul(exp_mult) as i64 * (100 + exp_pct) as i64 / 100) as i32;
        let (gained, levels) = role.stats.add_combat_exp(boosted, ev.npc_level as i32, &world.player_tables);
        role.stat_dirty = true;
        if party_acct == &ev.acct {
            killer_exp = (killer_exp.0 + gained, killer_exp.1 + levels);
        } else {
            if gained > 0 {
                role.pending_events
                    .push(format!("msg Nhận được {gained} điểm kinh nghiệm."));
            }
            if levels > 0 {
                let lv = role.stats.level;
                role.pending_events
                    .push(format!("msg Chúc mừng bạn đã lên cấp {lv}!"));
            }
        }
    }
    DeathExpResult {
        killer_exp,
        drop_owner,
    }
}

/// Completes a background kill (Poison DoT tick, AOE splash kill, or delayed projectile kill)
/// with NO locks held, queueing all protocol lines onto `role.pending_events` and persisting the snapshot.
fn finalize_background_npc_death(world: &World, now: u64, ev: &NpcDeathEvent) {
    let (death_msgs, death_skills_changed) = run_ondeath_script(world, ev);
    let mut buf = String::new();
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        let exp_res = distribute_npc_death_exp(world, &mut accounts, ev);
        if let Some(role) = accounts.get_mut(&ev.acct).and_then(|a| a.role.as_mut()) {
            apply_npc_death_rewards(
                world,
                now,
                role,
                ev,
                &exp_res,
                death_msgs,
                death_skills_changed,
                &mut buf,
            );
            for line in buf.lines() {
                role.pending_events.push(line.to_string());
            }
        }
    }
    save_account_snapshot(world, &ev.acct);
}

/// Applies the skill's own element effect, then the equipment elemental channels
/// (`KNpcAttribModify::AddFire/Cold/Lighting/PoisonDamageV`) snapshotted at cast time.
fn apply_skill_element_effect(
    target: &mut crate::combat::NpcInstance,
    now: u64,
    caster_acct: &str,
    skill_lv: i32,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    elem: Option<crate::player::SkillElement>,
    base: i32,
) -> i32 {
    let skill_dmg = apply_skill_element_effect_inner(target, now, caster_acct, skill_lv, eval_dmg, elem, base);
    skill_dmg + apply_equip_elem_effect(target, now, caster_acct, eval_dmg)
}

/// Each equipment channel is resisted separately (`KNpc::CalcDamage` per `DAMAGE_TYPE`).
/// Cold slows for `defNORMAL_COLD_TIME` (60) frames; poison deals per-tick damage for
/// `defPOISON_DAMAGE_TIME` (60) frames every `defPOISON_DAMAGE_INTERVAL` (10) frames and is mixed
/// with any existing poison (`KNpcAttribModify::MixPoisonDamage`).
fn apply_equip_elem_effect(
    target: &mut crate::combat::NpcInstance,
    now: u64,
    caster_acct: &str,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
) -> i32 {
    use crate::player::SkillElement;
    const COLD_TIME: u64 = 60;
    const POISON_TIME: u64 = 60;
    const POISON_INTERVAL: u64 = 10;
    let mut extra = 0;
    if eval_dmg.eq_fire > 0 {
        extra += target.apply_resist(eval_dmg.eq_fire, Some(SkillElement::Fire));
    }
    if eval_dmg.eq_light > 0 {
        extra += target.apply_resist(eval_dmg.eq_light, Some(SkillElement::Light));
    }
    if eval_dmg.eq_cold > 0 {
        extra += target.apply_resist(eval_dmg.eq_cold, Some(SkillElement::Cold));
        let cold_dur = target.scale_freeze_time(COLD_TIME, now);
        target.slow_until = target.slow_until.max(now + cold_dur);
    }
    if eval_dmg.eq_poison > 0 {
        let d2 = target.apply_resist(eval_dmg.eq_poison, Some(SkillElement::Poison)) as u64;
        let c2 = (POISON_INTERVAL * (100 - eval_dmg.poison_enh.clamp(0, 99)) as u64 / 100).max(1);
        let t2 = POISON_TIME;
        // Mirrors `KNpc::ReceiveDamage` (`KNpc.cpp:2413-2435`): mix raw incoming poison first,
        // THEN apply `(100 - m_CurrentPoisonTimeReducePercent) / 100` to the combined `nTime`
        // on every hit (authentic VLTK 1 Vạn Độc Thực Tâm exponential duration stacking).
        let (final_d, raw_t, final_c) = if target.poison_ticks > 0 && target.poison_dmg > 0 {
            let d1 = target.poison_dmg as u64;
            let c1 = (if target.poison_interval > 0 { target.poison_interval } else { 18 }).clamp(1, 120);
            let t1 = (target.poison_ticks as u64).saturating_mul(c1).max(c1);
            let mixed_d = (((c1 + c2) * d1 / c1) + ((c1 + c2) * d2 / c2)) / 2;
            let mixed_t = (t1 * d1 * c2 + t2 * d2 * c1) / (d1 * c2 + d2 * c1).max(1);
            let mixed_c = ((c1 + c2) / 2).max(1);
            (mixed_d, mixed_t, mixed_c)
        } else {
            (d2.max(1), t2, c2)
        };
        let scaled_t = target.scale_poison_time(raw_t, now);
        target.poison_dmg = final_d.clamp(1, i32::MAX as u64) as i32;
        target.poison_ticks = scaled_t.div_ceil(final_c).clamp(1, 2000) as u16;
        target.poison_interval = final_c;
        target.next_poison_tick = if target.next_poison_tick > now {
            target.next_poison_tick.min(now + final_c)
        } else {
            now + final_c
        };
        target.poison_caster = Some(caster_acct.to_string());
    }
    extra
}

pub(crate) fn hit_deadly_pct(stats: &CharacterStats, eval: &crate::player::EvaluatedSkillDamage) -> i32 {
    if !eval.is_outer {
        return 0;
    }
    eval.deadly_pct + stats.compute_equip_bonuses().deadly_strike
}

/// Applies per-channel resistance + `seriesdamage_p` counter reduction, rolls deadly strike
/// ONLY on the physical channel (`jx_linux_y::KNpc::ReceiveDamage`), and applies element effects.
#[allow(clippy::too_many_arguments)]
fn compute_npc_hit_damage(
    npc: &mut crate::combat::NpcInstance,
    now: u64,
    caster_acct: &str,
    skill_lv: i32,
    stats: &CharacterStats,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    phys_base: i32,
    elem_base: i32,
    elem: Option<crate::player::SkillElement>,
    seed: u64,
) -> i32 {
    let (m_phys, m_elem) = npc.apply_split_resist_channels(
        phys_base,
        elem_base,
        elem,
        eval_dmg.series,
        eval_dmg.series_damage_p,
    );
    let crit_phys = apply_deadly_strike(m_phys, hit_deadly_pct(stats, eval_dmg), seed);
    let total = (crit_phys + m_elem).max(1);
    apply_skill_element_effect(npc, now, caster_acct, skill_lv, eval_dmg, elem, total).max(1)
}

fn apply_skill_element_effect_inner(
    target: &mut crate::combat::NpcInstance,
    now: u64,
    caster_acct: &str,
    skill_lv: i32,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    elem: Option<crate::player::SkillElement>,
    base: i32,
) -> i32 {
    match elem {
        Some(crate::player::SkillElement::Cold) => {
            let raw_dur = if eval_dmg.slow_frames > 0 { eval_dmg.slow_frames } else { 54 };
            let dur = target.scale_freeze_time(raw_dur, now);
            target.slow_until = target.slow_until.max(now + dur);
            base
        }
        Some(crate::player::SkillElement::Poison) => {
            let new_ticks = if eval_dmg.poison_ticks > 0 { eval_dmg.poison_ticks } else { 4 };
            let d2 = if eval_dmg.poison_dmg > 0 {
                eval_dmg.poison_dmg
            } else {
                (15 + skill_lv * 3).max(10)
            };
            let c2 = (if eval_dmg.poison_interval > 0 { eval_dmg.poison_interval } else { 18 }).max(1);
            let t2 = (new_ticks as u64).saturating_mul(c2).max(c2);
            // Mirrors `KNpc::ReceiveDamage` (`KNpc.cpp:2413-2435`): mix raw incoming poison first,
            // THEN multiply the combined `nTime` by `(100 - m_CurrentPoisonTimeReducePercent) / 100`
            // on every hit so Vạn Độc Thực Tâm stacks duration exponentially across consecutive hits.
            let (final_d, raw_t, final_c) = if target.poison_ticks > 0 && target.poison_dmg > 0 {
                let d1 = target.poison_dmg as u64;
                let c1 = (if target.poison_interval > 0 { target.poison_interval } else { 18 }).clamp(1, 120);
                let t1 = (target.poison_ticks as u64).saturating_mul(c1).max(c1);
                let d2u = d2 as u64;
                let mixed_d = (((c1 + c2) * d1 / c1) + ((c1 + c2) * d2u / c2)) / 2;
                let denom = (d1 * c2 + d2u * c1).max(1);
                let mixed_t = (t1 * d1 * c2 + t2 * d2u * c1) / denom;
                let mixed_c = ((c1 + c2) / 2).max(1);
                (mixed_d, mixed_t, mixed_c)
            } else {
                (d2.max(1) as u64, t2, c2)
            };
            let scaled_t = target.scale_poison_time(raw_t, now);
            target.poison_dmg = final_d.clamp(1, i32::MAX as u64) as i32;
            target.poison_ticks = scaled_t.div_ceil(final_c).clamp(1, 2000) as u16;
            target.poison_interval = final_c;
            target.next_poison_tick = if target.next_poison_tick > now {
                target.next_poison_tick.min(now + final_c)
            } else {
                now + final_c
            };
            target.poison_caster = Some(caster_acct.to_string());
            base
        }
        Some(crate::player::SkillElement::Light) => {
            let raw_dur = if eval_dmg.stun_frames > 0 { eval_dmg.stun_frames } else { 22 };
            let dur = target.scale_stun_time(raw_dur, now);
            target.stun_until = target.stun_until.max(now + dur);
            base
        }
        Some(crate::player::SkillElement::Fire) => base,
        None => base,
    }
}

/// Resolves in-flight ranged/thrown projectiles whose `impact_tick <= now`.
fn tick_projectiles(world: &World, now: u64) {
    let due: Vec<PendingProjectile> = {
        let mut projs = world.projectiles.lock().expect("projectiles");
        if projs.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut i = 0;
        while i < projs.len() {
            if projs[i].impact_tick <= now {
                ready.push(projs.swap_remove(i));
            } else {
                i += 1;
            }
        }
        ready
    };

    for proj in due {
        let mut deaths: Vec<NpcDeathEvent> = Vec::new();
        {
            let proj_key = party_key(world, &proj.acct);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&proj.acct).and_then(|a| a.role.as_mut()) else {
                continue;
            };
            let mut npcs = world.npcs.lock().expect("npcs");
            let Some(primary_idx) = npcs
                .iter()
                .position(|n| n.id == proj.npc_id && n.world == proj.world_id)
            else {
                continue;
            };
            if npcs[primary_idx].kind != 0 || npcs[primary_idx].state.is_dead() {
                continue;
            }
            let (tx, ty, tworld) = (
                npcs[primary_idx].x,
                npcs[primary_idx].y,
                npcs[primary_idx].world,
            );
            let mut primary_dmg: Option<i32> = None;
            {
                let npc = &mut npcs[primary_idx];
                let was_unaggroed = npc.aggro.is_none();
                if !proj.uses_ar || check_hit_target(proj.player_ar, npc.def, proj.eval_dmg.ignore_def, proj.seed) {
                    let dmg = compute_npc_hit_damage(
                        npc,
                        now,
                        &proj.acct,
                        proj.skill_lv,
                        &role.stats,
                        &proj.eval_dmg,
                        proj.phys_base,
                        proj.elem_base,
                        proj.elem,
                        proj.seed ^ 0xC817,
                    );
                    primary_dmg = Some(dmg);
                    npc.record_damage(&proj_key, dmg);
                    npc.hp = (npc.hp - dmg).max(0);
                    if npc.hp <= 0 {
                        npc.state = NpcState::Dead {
                            death_tick: now,
                            revive_at: now + npc.revive_ticks,
                        };
                        npc.aggro = None;
                        let hp_max = npc.hp_max;
                        let damage_records = npc.death_calc_exp.take_entries();
                        deaths.push(NpcDeathEvent {
                            acct: proj.acct.clone(),
                            npc_id: npc.id,
                            exp: npc.exp,
                            hp_max,
                            npc_level: npc.level,
                            npc_elite: npc.elite,
                            npc_name: npc.name.clone(),
                            npc_world: npc.world,
                            npc_x: npc.x,
                            npc_y: npc.y,
                            has_drops: npc.has_drops,
                            drop_rate_file: npc.drop_rate_file.clone(),
                            treasure: npc.treasure,
                            series: npc.series,
                            script: npc.script.clone(),
                            prev_temps: proj.prev_temps,
                            damage_records,
                        });
                        npc.recover_gold_data();
                        role.pending_events
                            .push(format!("hit {} {} 0 {}", proj.npc_id, dmg, hp_max));
                    } else {
                        if !matches!(npc.state, NpcState::Attack { .. }) {
                            npc.try_do_hurt(now, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                        }
                        if was_unaggroed {
                            npc.next_attack_tick = now + 8;
                        }
                        npc.aggro = Some(proj.acct.clone());
                        role.pending_events.push(format!(
                            "hit {} {} {} {}",
                            proj.npc_id, dmg, npc.hp, npc.hp_max
                        ));
                    }
                } else {
                    if was_unaggroed {
                        npc.next_attack_tick = now + 8;
                    }
                    npc.aggro = Some(proj.acct.clone());
                    role.pending_events.push(format!("miss {}", proj.npc_id));
                }
            }

            if let Some(dmg) = primary_dmg {
                role.stats
                    .apply_steal(dmg, proj.eval_dmg.steal_life, proj.eval_dmg.steal_mana);
                role.stat_dirty = true;
            }

            if proj.aoe_radius > 0.0 {
                let mut splash_count = 0usize;
                let splash_phys = ((proj.phys_base * 75) / 100).max(0);
                let splash_elem = ((proj.elem_base * 75) / 100).max(0);
                for (idx, other) in npcs.iter_mut().enumerate() {
                    if idx == primary_idx
                        || other.world != tworld
                        || other.kind != 0
                        || other.state.is_dead()
                    {
                        continue;
                    }
                    if scene_dist(other.x, other.y, tx, ty) > proj.aoe_radius {
                        continue;
                    }
                    let sdmg = compute_npc_hit_damage(
                        other,
                        now,
                        &proj.acct,
                        proj.skill_lv,
                        &role.stats,
                        &proj.eval_dmg,
                        splash_phys,
                        splash_elem,
                        proj.elem,
                        proj.seed ^ 0xC817 ^ (other.id as u64),
                    );
                    other.record_damage(&proj_key, sdmg);
                    other.hp = (other.hp - sdmg).max(0);
                    role.stats
                        .apply_steal(sdmg, proj.eval_dmg.steal_life, proj.eval_dmg.steal_mana);
                    if other.hp <= 0 {
                        other.state = NpcState::Dead {
                            death_tick: now,
                            revive_at: now + other.revive_ticks,
                        };
                        other.aggro = None;
                        let hp_max = other.hp_max;
                        let damage_records = other.death_calc_exp.take_entries();
                        deaths.push(NpcDeathEvent {
                            acct: proj.acct.clone(),
                            npc_id: other.id,
                            exp: other.exp,
                            hp_max,
                            npc_level: other.level,
                            npc_elite: other.elite,
                            npc_name: other.name.clone(),
                            npc_world: other.world,
                            npc_x: other.x,
                            npc_y: other.y,
                            has_drops: other.has_drops,
                            drop_rate_file: other.drop_rate_file.clone(),
                            treasure: other.treasure,
                            series: other.series,
                            script: other.script.clone(),
                            prev_temps: proj.prev_temps,
                            damage_records,
                        });
                        other.recover_gold_data();
                        role.pending_events
                            .push(format!("hit {} {} 0 {}", other.id, sdmg, hp_max));
                    } else {
                        if !matches!(other.state, NpcState::Attack { .. }) {
                            other.try_do_hurt(now, now ^ ((other.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                        }
                        if other.aggro.is_none() {
                            other.next_attack_tick = now + 10;
                        }
                        other.aggro = Some(proj.acct.clone());
                        role.pending_events.push(format!(
                            "hit {} {} {} {}",
                            other.id, sdmg, other.hp, other.hp_max
                        ));
                    }
                    splash_count += 1;
                    if splash_count >= 6 {
                        break;
                    }
                }
            }
        }
        for ev in &deaths {
            finalize_background_npc_death(world, now, ev);
        }
    }
}

/// General `KSkill::CastMissles` spawner supporting all `MisslesForm` layouts (`0..=7`),
/// `WaitTime`, `MslsGenerate`, `Param1`/`Param2`, and child-skill event chains (`event_depth <= 2`).
#[allow(clippy::too_many_arguments)]
fn spawn_skill_missiles(
    world: &World,
    acct: &str,
    world_id: i32,
    skill_id: u16,
    launcher_x: i32,
    launcher_y: i32,
    origin_x: i32,
    origin_y: i32,
    aim_x: i32,
    aim_y: i32,
    target_npc_id: Option<u32>,
    skill_lv: i32,
    sdef: &crate::player::SkillDef,
    player_ar: i32,
    seed: u64,
    uses_ar: bool,
    phys_base: i32,
    elem_base: i32,
    elem: Option<crate::player::SkillElement>,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    prev_temps: [i32; 3],
    event_depth: u8,
    now: u64,
) {
    let count = sdef.child_skill_num.max(1) as usize;
    let speed = sdef.missle_speed.max(0) as f64;
    let base_life = sdef.missle_life_time.max(1) as u32;
    // In `jx_linux_y`, `Param2 == 65537` (`0x0001_0001`) encodes two 16-bit flags for
    // `CastWall`/`CastLine` (launch from caster, aim toward target), not a 65537px step.
    let first_step = if sdef.param2 > 0 && sdef.param2 < 10_000 {
        sdef.param2 as f64
    } else {
        0.0
    };
    let dx = (aim_x - origin_x) as f64;
    let dy = (aim_y - origin_y) as f64;
    let base_angle = if dx != 0.0 || dy != 0.0 {
        dy.atan2(dx)
    } else {
        0.0
    };
    let collid_radius = (sdef.missle_collid_range.max(1) as f64 * 0.5 * 32.0).max(24.0);
    let dmg_radius = (sdef.missle_dmg_range.max(1) as f64 * 0.5 * 32.0).max(collid_radius);
    let dmg_interval = sdef.missle_dmg_interval;
    let mut missiles = world.missiles.lock().expect("missiles");
    for i in 0..count {
        let mseed = seed ^ (i as u64).wrapping_mul(0x9E37_79B9);
        let start_life_time = sdef.missle_generate_time(i, mseed);
        let total_life = base_life.saturating_add(start_life_time);
        let (sx, sy, angle, cx, cy, orbit_r) = match sdef.missles_form {
            // 0: SKILL_MF_Wall — perpendicular wall across aim direction
            0 => {
                let perp = base_angle + std::f64::consts::FRAC_PI_2;
                let step = (sdef.param1.abs().max(24)) as f64;
                let offset = (i as f64 - (count as f64 - 1.0) * 0.5) * step;
                let px = origin_x as f64 + perp.cos() * offset;
                let py = origin_y as f64 + perp.sin() * offset;
                (px, py, base_angle, px, py, 0.0)
            }
            // 1: SKILL_MF_Line — parallel/staggered along aim direction
            1 => {
                let step = (sdef.param1.abs().max(0)) as f64;
                let px = origin_x as f64 + base_angle.cos() * (first_step + step * i as f64);
                let py = origin_y as f64 + base_angle.sin() * (first_step + step * i as f64);
                (px, py, base_angle, origin_x as f64, origin_y as f64, 0.0)
            }
            // 2: SKILL_MF_Spread — fan spread around aim direction
            2 => {
                let step_rad = if sdef.param1 > 0 {
                    (sdef.param1 as f64).to_radians().clamp(0.08, 0.45)
                } else {
                    12.0_f64.to_radians()
                };
                let offset = (i as f64 - (count as f64 - 1.0) * 0.5) * step_rad;
                let ang = base_angle + offset;
                let px = origin_x as f64 + ang.cos() * first_step;
                let py = origin_y as f64 + ang.sin() * first_step;
                (px, py, ang, origin_x as f64, origin_y as f64, 0.0)
            }
            // 3: SKILL_MF_Circle — 360° ring around caster (or target if param1 != 0)
            3 => {
                let (rx, ry) = if sdef.param1 != 0 {
                    (aim_x as f64, aim_y as f64)
                } else {
                    (origin_x as f64, origin_y as f64)
                };
                let ang = std::f64::consts::TAU * (i as f64 / count as f64);
                let (sa, ca) = ang.sin_cos();
                let r = if sdef.missle_move_kind == 3 {
                    first_step.max(48.0)
                } else {
                    first_step
                };
                (rx + ca * r, ry + sa * r, ang, rx, ry, r)
            }
            // 4: SKILL_MF_Random — scattered around target
            4 => {
                let spread = (sdef.param1.abs().max(48)) as f64;
                let ang = ((mseed & 0xFFFF) as f64 / 65535.0) * std::f64::consts::TAU;
                let r = (((mseed >> 16) & 0xFF) as f64 / 255.0) * spread;
                let px = aim_x as f64 + ang.cos() * r;
                let py = aim_y as f64 + ang.sin() * r;
                (px, py, ang, aim_x as f64, aim_y as f64, r)
            }
            // 5: SKILL_MF_Zone / 6: SKILL_MF_AtTarget — anchored around target
            5 | 6 => {
                let r = if i == 0 || count == 1 {
                    0.0
                } else {
                    (sdef.param1.abs().max(32)) as f64
                };
                let ang = if i == 0 {
                    0.0
                } else {
                    std::f64::consts::TAU * ((i - 1) as f64 / (count - 1).max(1) as f64)
                };
                let px = aim_x as f64 + ang.cos() * r;
                let py = aim_y as f64 + ang.sin() * r;
                (px, py, ang, aim_x as f64, aim_y as f64, r)
            }
            // 7: SKILL_MF_AtFirer — anchored at caster
            7 => (
                origin_x as f64,
                origin_y as f64,
                base_angle,
                origin_x as f64,
                origin_y as f64,
                first_step,
            ),
            _ => (
                origin_x as f64 + base_angle.cos() * first_step,
                origin_y as f64 + base_angle.sin() * first_step,
                base_angle,
                origin_x as f64,
                origin_y as f64,
                first_step,
            ),
        };
        let (sa, ca) = angle.sin_cos();
        missiles.push(ActiveMissile {
            acct: acct.to_string(),
            world_id,
            skill_id,
            skill_lv,
            launcher_x,
            launcher_y,
            center_x: cx,
            center_y: cy,
            x: sx,
            y: sy,
            vx: ca * speed,
            vy: sa * speed,
            speed,
            move_kind: sdef.missle_move_kind,
            angle,
            orbit_radius: orbit_r,
            rolled_back: false,
            target_npc_id,
            stop_when_move: sdef.stop_when_move,
            start_life_time,
            age: 0,
            life_time: total_life,
            life_left: total_life,
            collid_radius,
            dmg_radius,
            dmg_interval,
            next_dmg_tick: if dmg_interval > 0 { now } else { u64::MAX },
            is_range_dmg: sdef.missle_is_range_dmg,
            col_vanish: sdef.missle_col_vanish,
            col_follow_target: sdef.missle_col_follow_target,
            auto_explode: sdef.missle_auto_explode,
            fly_event_time: sdef.fly_event_time.max(0) as u32,
            client_send: sdef.client_send,
            by_missle: sdef.by_missle,
            event_depth,
            hit_ids: Vec::new(),
            player_ar,
            seed: mseed,
            uses_ar,
            phys_base,
            elem_base,
            elem,
            eval_dmg: eval_dmg.clone(),
            prev_temps,
        });
    }
}

/// Spawns radial ring (`MisslesForm == 3`, `KSkill::CastCircle`) active missiles
/// simulated tick-by-tick at 18 FPS for any sect/skill.
#[allow(clippy::too_many_arguments)]
fn spawn_ring_missiles(
    world: &World,
    acct: &str,
    world_id: i32,
    skill_id: u16,
    cx: i32,
    cy: i32,
    skill_lv: i32,
    sdef: &crate::player::SkillDef,
    player_ar: i32,
    seed: u64,
    uses_ar: bool,
    phys_base: i32,
    elem_base: i32,
    elem: Option<crate::player::SkillElement>,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    prev_temps: [i32; 3],
    now: u64,
) {
    spawn_skill_missiles(
        world,
        acct,
        world_id,
        skill_id,
        cx,
        cy,
        cx,
        cy,
        cx,
        cy,
        None,
        skill_lv,
        sdef,
        player_ar,
        seed,
        uses_ar,
        phys_base,
        elem_base,
        elem,
        eval_dmg,
        prev_temps,
        0,
        now,
    );
}

#[derive(Clone)]
struct PendingMissleEvent {
    acct: String,
    world_id: i32,
    event_skill_id: u16,
    event_skill_lv: i32,
    launcher_x: i32,
    launcher_y: i32,
    origin_x: i32,
    origin_y: i32,
    target_npc_id: Option<u32>,
    player_ar: i32,
    seed: u64,
    prev_temps: [i32; 3],
    event_depth: u8,
}

/// Advances active missiles by 1 tick (18 FPS) and resolves movement, barriers,
/// periodic `DmgInterval`, collisions, and child-skill events (`Start`/`Fly`/`Collide`/`Vanish`).
fn tick_missiles(world: &World, now: u64) {
    let mut missiles = {
        let mut guard = world.missiles.lock().expect("missiles");
        if guard.is_empty() {
            return;
        }
        std::mem::take(&mut *guard)
    };
    let mut survivors: Vec<ActiveMissile> = Vec::with_capacity(missiles.len());
    let mut deaths: Vec<NpcDeathEvent> = Vec::new();
    let team_leaders = {
        let teams = world.teams.lock().expect("teams");
        teams.leader_map()
    };
    let mut hit_fx: Vec<(i32, String)> = Vec::new();
    let mut caster_pushes: Vec<(String, String)> = Vec::new();
    let mut events: Vec<PendingMissleEvent> = Vec::new();
    let queue_event = |events: &mut Vec<PendingMissleEvent>,
                       m: &ActiveMissile,
                       kind: crate::player::MissleEventKind,
                       mx: i32,
                       my: i32,
                       hit_npc: Option<u32>,
                       role_x: i32,
                       role_y: i32| {
        if m.event_depth >= 2 {
            return;
        }
        let Some(sdef) = world.player_tables.skill_def(m.skill_id) else {
            return;
        };
        let Some((esid, elv)) = sdef.event_skill_for(kind, m.skill_lv) else {
            return;
        };
        let (ox, oy) = if m.by_missle {
            (mx, my)
        } else {
            (role_x, role_y)
        };
        events.push(PendingMissleEvent {
            acct: m.acct.clone(),
            world_id: m.world_id,
            event_skill_id: esid,
            event_skill_lv: elv,
            launcher_x: role_x,
            launcher_y: role_y,
            origin_x: ox,
            origin_y: oy,
            target_npc_id: hit_npc.or(m.target_npc_id),
            player_ar: m.player_ar,
            seed: m.seed ^ ((esid as u64) << 8) ^ now,
            prev_temps: m.prev_temps,
            event_depth: m.event_depth + 1,
        });
    };
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        let mut npcs = world.npcs.lock().expect("npcs");
        for mut m in missiles.drain(..) {
            m.age = m.age.saturating_add(1);
            m.life_left = m.life_left.saturating_sub(1);

            let Some(role) = accounts.get_mut(&m.acct).and_then(|a| a.role.as_mut()) else {
                continue;
            };
            let (role_x, role_y) = (role.x, role.y);

            // `InteruptTypeWhenMove` / `StopWhenMove`: end missile life if caster moved.
            if m.stop_when_move != 0
                && scene_dist(role_x, role_y, m.launcher_x, m.launcher_y) > 8.0
            {
                let mx = m.x.round() as i32;
                let my = m.y.round() as i32;
                queue_event(
                    &mut events,
                    &m,
                    crate::player::MissleEventKind::Vanish,
                    mx,
                    my,
                    None,
                    role_x,
                    role_y,
                );
                continue;
            }

            // `WaitTime` / `StartLifeTime`: wait before activating movement & collision.
            if m.age < m.start_life_time {
                if m.life_left > 0 {
                    survivors.push(m);
                }
                continue;
            }
            if m.age == m.start_life_time {
                let mx = m.x.round() as i32;
                let my = m.y.round() as i32;
                queue_event(
                    &mut events,
                    &m,
                    crate::player::MissleEventKind::Start,
                    mx,
                    my,
                    None,
                    role_x,
                    role_y,
                );
            }

            let prev_x = m.x;
            let prev_y = m.y;

            // `MoveKind` trajectory step (mirrors `KMissle::OnFly`).
            match m.move_kind {
                // 0: Stand (stationary zone/pillar/trap)
                0 => {}
                // 3: Circle orbit around `(center_x, center_y)`
                3 => {
                    let angular = if m.orbit_radius > 1.0 {
                        (m.speed.max(1.0) / m.orbit_radius).min(0.45)
                    } else {
                        0.20
                    };
                    m.angle += angular;
                    let (sa, ca) = m.angle.sin_cos();
                    m.x = m.center_x + ca * m.orbit_radius;
                    m.y = m.center_y + sa * m.orbit_radius;
                }
                // 5: Follow / homing toward `target_npc_id`
                5 => {
                    if let Some(tid) = m.target_npc_id {
                        if let Some(tn) = npcs
                            .iter()
                            .find(|n| n.id == tid && n.world == m.world_id && !n.state.is_dead())
                        {
                            let dx = tn.x as f64 - m.x;
                            let dy = tn.y as f64 - m.y;
                            let d = (dx * dx + dy * dy).sqrt();
                            if d > 1.0 && m.speed > 0.0 {
                                m.vx = (dx / d) * m.speed;
                                m.vy = (dy / d) * m.speed;
                            }
                        } else if m.col_follow_target {
                            m.target_npc_id = None;
                        }
                    }
                    m.x += m.vx;
                    m.y += m.vy;
                }
                // 7: RollBack — reverse direction at midpoint
                7 => {
                    let mid = (m.start_life_time + m.life_time) / 2;
                    if !m.rolled_back && m.age >= mid {
                        m.vx = -m.vx;
                        m.vy = -m.vy;
                        m.rolled_back = true;
                        m.hit_ids.clear();
                    }
                    m.x += m.vx;
                    m.y += m.vy;
                }
                // 1: Line, 6: Parabola, default: straight motion
                _ => {
                    m.x += m.vx;
                    m.y += m.vy;
                }
            }

            let mx = m.x.round() as i32;
            let my = m.y.round() as i32;
            let mut vanished = false;

            // `TestBarrier`: moving non-orbit missiles stop on map obstacles.
            if matches!(m.move_kind, 1 | 5 | 7)
                && m.speed > 0.0
                && !is_walkable_pos(&world.obstacles, m.world_id, mx, my)
            {
                vanished = true;
            }

            // `m_ulDamageInterval`: allow periodic DoT zones / fire walls to re-hit.
            if m.dmg_interval > 0 && now >= m.next_dmg_tick {
                m.hit_ids.clear();
                m.next_dmg_tick = now + m.dmg_interval as u64;
            }

            // Periodic `FlyEvent` every `FlyEventTime` ticks after `start_life_time`.
            if !vanished
                && m.fly_event_time > 0
                && m.age > m.start_life_time
                && (m.age - m.start_life_time) % m.fly_event_time == 0
            {
                queue_event(
                    &mut events,
                    &m,
                    crate::player::MissleEventKind::Fly,
                    mx,
                    my,
                    None,
                    role_x,
                    role_y,
                );
            }

            let mut collided_npc: Option<u32> = None;
            // Mirrors `KMissle::ProcessCollision()` (`0x0808ca10`): only resolve server collision
            // when `m_byClientSend == 0`.
            if !vanished && !m.client_send {
                for npc in npcs.iter_mut() {
                    if npc.world != m.world_id || npc.kind != 0 || npc.state.is_dead() {
                        continue;
                    }
                    if m.hit_ids.contains(&npc.id) {
                        continue;
                    }
                    // Swept segment distance `(prev_x, prev_y) -> (m.x, m.y)` prevents tunneling.
                    let seg_dx = m.x - prev_x;
                    let seg_dy = m.y - prev_y;
                    let seg_len_sq = seg_dx * seg_dx + seg_dy * seg_dy;
                    let t = if seg_len_sq > 0.001 {
                        (((npc.x as f64 - prev_x) * seg_dx + (npc.y as f64 - prev_y) * seg_dy)
                            / seg_len_sq)
                            .clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let cx_pt = prev_x + seg_dx * t;
                    let cy_pt = prev_y + seg_dy * t;
                    let dist_sq = (npc.x as f64 - cx_pt).powi(2) + (npc.y as f64 - cy_pt).powi(2);
                    if dist_sq > m.collid_radius * m.collid_radius {
                        continue;
                    }
                    m.hit_ids.push(npc.id);
                    collided_npc = Some(npc.id);
                    let tseed = m.seed ^ 0xC817 ^ (npc.id as u64);
                    if !m.uses_ar
                        || check_hit_target(m.player_ar, npc.def, m.eval_dmg.ignore_def, tseed)
                    {
                        let dmg = compute_npc_hit_damage(
                            npc,
                            now,
                            &m.acct,
                            m.skill_lv,
                            &role.stats,
                            &m.eval_dmg,
                            m.phys_base,
                            m.elem_base,
                            m.elem,
                            tseed,
                        );
                        if let Some(msdef) = world.player_tables.skill_def(m.skill_id) {
                            let (exp_gain, leveled) = {
                                let root = world.root.lock().expect("root");
                                let gain = msdef.skill_exp_gain_at_level(&root, m.skill_lv);
                                (
                                    gain,
                                    role.stats.add_skill_exp_with_root(
                                        m.skill_id,
                                        gain,
                                        &world.player_tables,
                                        &root,
                                    ),
                                )
                            };
                            let _ = exp_gain;
                            if let Some((new_lv, true)) = leveled {
                                role.pending_msgs
                                    .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
                                role.stat_dirty = true;
                            }
                        }
                        npc.record_damage(crate::combat::party_key_from(&team_leaders, &m.acct), dmg);
                        npc.hp = (npc.hp - dmg).max(0);
                        hit_fx.push((
                            m.world_id,
                            format!("mhit {} {} {}\n", m.skill_id, npc.x, npc.y),
                        ));
                        role.stats
                            .apply_steal(dmg, m.eval_dmg.steal_life, m.eval_dmg.steal_mana);
                        if npc.hp <= 0 {
                            npc.state = NpcState::Dead {
                                death_tick: now,
                                revive_at: now + npc.revive_ticks,
                            };
                            npc.aggro = None;
                            let hp_max = npc.hp_max;
                            let damage_records = npc.death_calc_exp.take_entries();
                            deaths.push(NpcDeathEvent {
                                acct: m.acct.clone(),
                                npc_id: npc.id,
                                exp: npc.exp,
                                hp_max,
                                npc_level: npc.level,
                                npc_elite: npc.elite,
                                npc_name: npc.name.clone(),
                                npc_world: npc.world,
                                npc_x: npc.x,
                                npc_y: npc.y,
                                has_drops: npc.has_drops,
                                drop_rate_file: npc.drop_rate_file.clone(),
                                treasure: npc.treasure,
                                series: npc.series,
                                script: npc.script.clone(),
                                prev_temps: m.prev_temps,
                                damage_records,
                            });
                            npc.recover_gold_data();
                            caster_pushes.push((
                                m.acct.clone(),
                                format!("hit {} {} 0 {}\n", npc.id, dmg, hp_max),
                            ));
                        } else {
                            if !matches!(npc.state, NpcState::Attack { .. }) {
                                npc.try_do_hurt(now, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                            }
                            if npc.aggro.is_none() {
                                npc.next_attack_tick = now + 10;
                            }
                            npc.aggro = Some(m.acct.clone());
                            caster_pushes.push((
                                m.acct.clone(),
                                format!("hit {} {} {} {}\n", npc.id, dmg, npc.hp, npc.hp_max),
                            ));
                        }
                        role.stat_dirty = true;
                    } else {
                        if npc.aggro.is_none() {
                            npc.next_attack_tick = now + 10;
                        }
                        npc.aggro = Some(m.acct.clone());
                        caster_pushes.push((m.acct.clone(), format!("miss {}\n", npc.id)));
                    }
                    if m.col_vanish {
                        vanished = true;
                        break;
                    }
                }
            }

            if let Some(hid) = collided_npc {
                queue_event(
                    &mut events,
                    &m,
                    crate::player::MissleEventKind::Collide,
                    mx,
                    my,
                    Some(hid),
                    role_x,
                    role_y,
                );
            }

            // On vanish or expiry, optionally trigger range/explosion damage around `(mx, my)`.
            if (vanished && m.is_range_dmg) || (!vanished && m.life_left == 0 && m.auto_explode) {
                for npc in npcs.iter_mut() {
                    if npc.world != m.world_id || npc.kind != 0 || npc.state.is_dead() {
                        continue;
                    }
                    if m.hit_ids.contains(&npc.id) {
                        continue;
                    }
                    if scene_dist(npc.x, npc.y, mx, my) > m.dmg_radius {
                        continue;
                    }
                    m.hit_ids.push(npc.id);
                    let tseed = m.seed ^ 0xD1B5 ^ (npc.id as u64);
                    if !m.uses_ar
                        || check_hit_target(m.player_ar, npc.def, m.eval_dmg.ignore_def, tseed)
                    {
                        let dmg = compute_npc_hit_damage(
                            npc,
                            now,
                            &m.acct,
                            m.skill_lv,
                            &role.stats,
                            &m.eval_dmg,
                            m.phys_base,
                            m.elem_base,
                            m.elem,
                            tseed,
                        );
                        if let Some(msdef) = world.player_tables.skill_def(m.skill_id) {
                            let (exp_gain, leveled) = {
                                let root = world.root.lock().expect("root");
                                let gain = msdef.skill_exp_gain_at_level(&root, m.skill_lv);
                                (
                                    gain,
                                    role.stats.add_skill_exp_with_root(
                                        m.skill_id,
                                        gain,
                                        &world.player_tables,
                                        &root,
                                    ),
                                )
                            };
                            let _ = exp_gain;
                            if let Some((new_lv, true)) = leveled {
                                role.pending_msgs
                                    .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
                                role.stat_dirty = true;
                            }
                        }
                        npc.record_damage(crate::combat::party_key_from(&team_leaders, &m.acct), dmg);
                        npc.hp = (npc.hp - dmg).max(0);
                        hit_fx.push((
                            m.world_id,
                            format!("mhit {} {} {}\n", m.skill_id, npc.x, npc.y),
                        ));
                        role.stats
                            .apply_steal(dmg, m.eval_dmg.steal_life, m.eval_dmg.steal_mana);
                        if npc.hp <= 0 {
                            npc.state = NpcState::Dead {
                                death_tick: now,
                                revive_at: now + npc.revive_ticks,
                            };
                            npc.aggro = None;
                            let hp_max = npc.hp_max;
                            let damage_records = npc.death_calc_exp.take_entries();
                            deaths.push(NpcDeathEvent {
                                acct: m.acct.clone(),
                                npc_id: npc.id,
                                exp: npc.exp,
                                hp_max,
                                npc_level: npc.level,
                                npc_elite: npc.elite,
                                npc_name: npc.name.clone(),
                                npc_world: npc.world,
                                npc_x: npc.x,
                                npc_y: npc.y,
                                has_drops: npc.has_drops,
                                drop_rate_file: npc.drop_rate_file.clone(),
                                treasure: npc.treasure,
                                series: npc.series,
                                script: npc.script.clone(),
                                prev_temps: m.prev_temps,
                                damage_records,
                            });
                            npc.recover_gold_data();
                            role.pending_events
                                .push(format!("hit {} {} 0 {}", npc.id, dmg, hp_max));
                        } else {
                            if !matches!(npc.state, NpcState::Attack { .. }) {
                                npc.try_do_hurt(now, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                            }
                            if npc.aggro.is_none() {
                                npc.next_attack_tick = now + 10;
                            }
                            npc.aggro = Some(m.acct.clone());
                            role.pending_events.push(format!(
                                "hit {} {} {} {}",
                                npc.id, dmg, npc.hp, npc.hp_max
                            ));
                        }
                        role.stat_dirty = true;
                    } else {
                        role.pending_events.push(format!("miss {}", npc.id));
                    }
                }
            }

            if vanished || m.life_left == 0 {
                queue_event(
                    &mut events,
                    &m,
                    crate::player::MissleEventKind::Vanish,
                    mx,
                    my,
                    None,
                    role_x,
                    role_y,
                );
            } else {
                survivors.push(m);
            }
        }
    }
    if !survivors.is_empty() {
        let mut guard = world.missiles.lock().expect("missiles");
        guard.extend(survivors);
    }
    for (acct, line) in &caster_pushes {
        push_to_account(world, acct, line);
    }
    // Spawn queued child-skill events (`StartEvent`/`FlyEvent`/`CollideEvent`/`VanishedEvent`).
    for ev in events {
        let Some(esdef) = world.player_tables.skill_def(ev.event_skill_id) else {
            continue;
        };
        let eval_dmg = {
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&ev.acct).and_then(|a| a.role.as_ref()) else {
                continue;
            };
            let base_dmg = damage_roll(
                role.stats.damage_min(),
                role.stats.damage_max(),
                ev.seed ^ 0xA55A,
            );
            let root = world.root.lock().expect("root");
            let boosted = role.stats.skills_with_equip_bonus(&world.player_tables);
            let mut dmg = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_energy(
                &root,
                Some(&world.player_tables),
                &boosted,
                Some(esdef),
                ev.event_skill_id,
                base_dmg,
                ev.event_skill_lv,
                role.stats.energy,
                ev.seed ^ 0x5A5A,
            );
            role.stats.snapshot_equip_elem_damage(&mut dmg);
            dmg
        };
        spawn_skill_missiles(
            world,
            &ev.acct,
            ev.world_id,
            ev.event_skill_id,
            ev.launcher_x,
            ev.launcher_y,
            ev.origin_x,
            ev.origin_y,
            ev.origin_x,
            ev.origin_y,
            ev.target_npc_id,
            ev.event_skill_lv,
            esdef,
            ev.player_ar,
            ev.seed,
            esdef.is_use_ar,
            eval_dmg.phys_dmg,
            eval_dmg.elem_dmg,
            eval_dmg.elem,
            &eval_dmg,
            ev.prev_temps,
            ev.event_depth,
            now,
        );
    }
    for (wid, line) in &hit_fx {
        push_to_world_others(world, "", *wid, line);
    }
    for ev in &deaths {
        finalize_background_npc_death(world, now, ev);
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
        let reply = command(trimmed, &mut account, session_id, &world);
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

fn clean_line(s: &str) -> String {
    s.replace('\r', "").replace('\n', " ")
}

fn escape_dlg_text(s: &str) -> String {
    s.replace('\r', "").replace('\n', "\\n")
}

/// Kích thước một region gốc (KSubWorld.cpp:40-41: 512x1024).
const SYNC_REGION_WIDTH: i32 = 512;
const SYNC_REGION_HEIGHT: i32 = 1024;

/// Kiểm tra tọa độ (ax, ay) có nằm trong vùng 3x3 region quanh (bx, by) hay không (KRegion::m_nConnectRegion[8]).
fn in_sync_region(ax: i32, ay: i32, bx: i32, by: i32) -> bool {
    (ax.div_euclid(SYNC_REGION_WIDTH) - bx.div_euclid(SYNC_REGION_WIDTH)).abs() <= 1
        && (ay.div_euclid(SYNC_REGION_HEIGHT) - by.div_euclid(SYNC_REGION_HEIGHT)).abs() <= 1
}

fn make_town_portal_item(
    catalog: &ItemCatalog,
    uid: u32,
) -> Option<crate::item::ItemInstance> {
    catalog
        .make_lua_item(ITEM_GENRE_TOWNPORTAL, 0, 0, 1, 0, uid)
        .or_else(|| catalog.make_good_instance(446, uid).map(|(it, _)| it))
}

fn grant_town_portals(
    catalog: &ItemCatalog,
    stats: &mut CharacterStats,
    count: i32,
    mut next_uid: impl FnMut() -> u32,
) -> i32 {
    let mut granted = 0;
    for _ in 0..count.max(0) {
        let Some(item) = make_town_portal_item(catalog, next_uid()) else {
            break;
        };
        if stats.add_to_bag(item).is_ok() {
            granted += 1;
        } else {
            break;
        }
    }
    granted
}

/// Đường xử lý duy nhất cho Thổ Địa Phù (`use_portal`, `usepotion`, `useitem`).
/// Khớp gốc `KItemList::EatMecidine` (KItemList.cpp:1041-1080) & `KPlayer::UseTownPortal` (KPlayer.cpp:4460):
/// - Chỉ dùng được khi còn sống, đang ở trạng thái chiến đấu (`fight_state != 0`), và không bị `DisabledUseTownP`.
/// - Trừ vật phẩm Thổ Địa Phù trong hành trang.
/// - Nếu đang ngồi (`MoveState::Sit`), tự động đứng dậy (`MoveState::Stand`).
fn try_use_town_portal(
    world: &World,
    name: &str,
    role: &mut Role,
    consume: impl FnOnce(&mut CharacterStats) -> bool,
    no_item_reply: &str,
    ok_line: impl FnOnce(i32) -> String,
) -> Result<String, String> {
    if role.stats.is_dead() {
        return Err("fail player_dead\n".to_string());
    }
    if role.stats.fight_state == 0 {
        return Err(
            "msg Không thể sử dụng Thổ Địa Phù ngoài khu vực chiến đấu!\nfail not_in_combat\n"
                .to_string(),
        );
    }
    if role.stats.disabled_use_town_p {
        return Err(
            "msg Tại khu vực này không thể sử dụng Thổ Địa Phù!\nfail town_portal_disabled\n"
                .to_string(),
        );
    }
    if !consume(&mut role.stats) {
        return Err(no_item_reply.to_string());
    }
    if role.stats.move_state == MoveState::Sit {
        role.stats.move_state = MoveState::Stand;
    }
    let target_town = if world.revive_positions.contains_key(&role.stats.rev_pos)
        || world.default_revive.contains_key(&role.stats.rev_pos.0)
    {
        role.stats.rev_pos.0
    } else {
        53
    };
    let (rw, rx, ry) = world.resolve_revive_pos(target_town, role.stats.rev_pos.1, 53);
    // Preserve `portal_pos` for `ReturnFromPortal` (PR #86 / `KPlayer::UseTownPortal` `0x080c6c20`).
    role.stats.portal_pos = Some(crate::player::PortalPos {
        world: role.world,
        x: role.x,
        y: role.y,
        remaining_frames: crate::player::TOWN_PORTAL_TIME_FRAMES,
    });
    role.world = rw;
    role.x = rx;
    role.y = ry;
    role.stats.set_fight_state(0);
    role.last_trap_id = 0;
    role.open_box_at = None;
    role.open_shop_at = None;
    role.open_shop_id = 0;
    role.open_ktc = false;
    role.dialog = None;
    role.stat_dirty = false;
    {
        let mut npcs = world.npcs.lock().expect("npcs");
        for npc in npcs.iter_mut() {
            if npc.aggro.as_deref() == Some(name) {
                npc.aggro = None;
            }
        }
    }
    let rem = role.stats.bag_genre_count(ITEM_GENRE_TOWNPORTAL);
    Ok(format!(
        "warp {rw} {rx} {ry}\nmsg Sử dụng Thổ Địa Phù hồi thành an toàn! (Còn {rem} lá)\n{}{}{}",
        role.stats.stat_line(&world.player_tables),
        role.stats.inv_lines(),
        ok_line(rw),
    ))
}

fn flush_pending(role: &mut Role, tables: &PlayerTables, out: &mut String) {
    for ev in role.pending_events.drain(..) {
        out.push_str(&format!("{ev}\n"));
    }
    for msg in role.pending_msgs.drain(..) {
        out.push_str(&format!("msg {}\n", clean_line(&msg)));
    }
    if let Some((w, x, y)) = role.pending_warp.take() {
        out.push_str(&format!("warp {w} {x} {y}\n"));
    }
    if role.inv_dirty {
        role.inv_dirty = false;
        role.stats.recalc_equip_bonuses(tables);
        role.stat_dirty = true;
        out.push_str(&role.stats.inv_lines());
    }
    if role.stat_dirty {
        role.stat_dirty = false;
        out.push_str(&role.stats.stat_line(tables));
    }
}

const DATAU_TASK_STREAK: i32 = 9001;
const DATAU_TASK_KIND: i32 = 9002;
const DATAU_TASK_TARGET: i32 = 9003;
const DATAU_TASK_NEED: i32 = 9004;
const DATAU_TASK_DONE: i32 = 9005;
const DATAU_TASK_REWARD_READY: i32 = 9006;

/// Tail of the reply to a move: the item that made room. The client puts it on the mouse.
fn exchanged(other: Option<u32>) -> String {
    other.map(|uid| format!(" {uid}")).unwrap_or_default()
}

fn emit_store_box_lines(role: &Role, out: &mut String) {
    out.push_str("box_open\n");
    out.push_str(&format!("box_cash {}\n", role.stats.store_cash));
    for it in &role.stats.store_box {
        out.push_str(&format!("box_item {}\n", it.protocol_fields(0)));
    }
    out.push_str("box_end\n");
}

fn emit_datau_lines(role: &Role, open_ui: bool, out: &mut String) {
    let streak = role.stats.tasks.get(&DATAU_TASK_STREAK).copied().unwrap_or(0);
    let kind = role.stats.tasks.get(&DATAU_TASK_KIND).copied().unwrap_or(0);
    let target = role.stats.tasks.get(&DATAU_TASK_TARGET).copied().unwrap_or(0);
    let need = role.stats.tasks.get(&DATAU_TASK_NEED).copied().unwrap_or(0);
    let done = role.stats.tasks.get(&DATAU_TASK_DONE).copied().unwrap_or(0);
    let ready = role.stats.tasks.get(&DATAU_TASK_REWARD_READY).copied().unwrap_or(0);
    if open_ui {
        out.push_str("datau_open\n");
    }
    out.push_str(&format!("datau {streak} {kind} {target} {need} {done} {ready}\n"));
}

fn datau_on_kill(role: &mut Role, out: &mut String) {
    let kind = role.stats.tasks.get(&DATAU_TASK_KIND).copied().unwrap_or(0);
    let ready = role.stats.tasks.get(&DATAU_TASK_REWARD_READY).copied().unwrap_or(0);
    if kind != 1 || ready != 0 {
        return;
    }
    let need = role.stats.tasks.get(&DATAU_TASK_NEED).copied().unwrap_or(10).max(1);
    let done = role.stats.tasks.get(&DATAU_TASK_DONE).copied().unwrap_or(0);
    if done >= need {
        return;
    }
    let new_done = (done + 1).min(need);
    role.stats.tasks.insert(DATAU_TASK_DONE, new_done);
    if new_done >= need {
        out.push_str("msg Dã Tẩu: Đã hoàn thành nhiệm vụ diệt quái! Bấm [U] hoặc gặp Dã Tẩu để chọn thưởng.\n");
    } else if new_done == need / 2 || new_done % 5 == 0 || new_done == 1 {
        out.push_str(&format!("msg Dã Tẩu: Tiến độ diệt quái ({new_done}/{need}).\n"));
    }
    emit_datau_lines(role, false, out);
}

fn datau_on_enter_world(role: &mut Role, out: &mut String) {
    let kind = role.stats.tasks.get(&DATAU_TASK_KIND).copied().unwrap_or(0);
    let ready = role.stats.tasks.get(&DATAU_TASK_REWARD_READY).copied().unwrap_or(0);
    if kind != 3 || ready != 0 {
        return;
    }
    let target_w = role.stats.tasks.get(&DATAU_TASK_TARGET).copied().unwrap_or(0);
    let done = role.stats.tasks.get(&DATAU_TASK_DONE).copied().unwrap_or(0);
    if target_w > 0 && role.world == target_w && done == 0 {
        role.stats.tasks.insert(DATAU_TASK_DONE, 1);
        out.push_str("msg Dã Tẩu: Đã thăm dò thành công bản đồ chỉ định! Bấm [U] hoặc gặp Dã Tẩu để chọn thưởng.\n");
        emit_datau_lines(role, false, out);
    }
}

fn emit_script_outcome(
    script: String,
    outcome: ScriptOutcome,
    role: &mut Role,
    tables: &PlayerTables,
    quest_guide: &QuestGuideIndex,
    item_catalog: &ItemCatalog,
    next_uid: &AtomicU32,
    out: &mut String,
) {
    for m in &outcome.messages {
        out.push_str(&format!("msg {}\n", clean_line(m)));
    }
    let mut inv_changed = false;
    for &gold_id in &outcome.gold_items {
        if gold_id <= 0 {
            continue;
        }
        let uid = next_uid.fetch_add(1, Ordering::Relaxed);
        let seed = (uid as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ ((gold_id as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        if let Some(item) = item_catalog.make_gold_equip_by_id(gold_id, uid, seed) {
            let iname = item.name.clone();
            if role.stats.add_to_bag(item).is_ok() {
                inv_changed = true;
            } else {
                out.push_str(&format!(
                    "msg Hành trang không đủ chỗ trống để nhận [{}]!\n",
                    clean_line(&iname)
                ));
            }
        } else {
            eprintln!("[lua] AddGoldItem: unknown gold_id={gold_id}");
        }
    }
    for spec in &outcome.added_items {
        let uid = next_uid.fetch_add(1, Ordering::Relaxed);
        if let Some(item) = item_catalog.make_lua_item_with_levels(
            spec.genre,
            spec.detail,
            spec.particular,
            spec.level,
            spec.series,
            spec.luck,
            spec.magic_levels,
            uid,
        ) {
            let iname = item.name.clone();
            if role.stats.add_to_bag(item).is_ok() {
                inv_changed = true;
            } else {
                out.push_str(&format!(
                    "msg Hành trang đã đầy, không thể nhận [{iname}]!\n"
                ));
            }
        }
    }
    for &(genre, detail, particular, count) in &outcome.ver_items {
        let mut added = false;
        let g = genre.clamp(0, 255) as u8;
        let d = detail.clamp(0, u16::MAX as i32) as u16;
        let p = particular.clamp(0, u16::MAX as i32) as u16;
        for _ in 0..count.max(1) {
            let uid = next_uid.fetch_add(1, Ordering::Relaxed);
            let item = item_catalog
                .make_lua_item(g, d, p, 1, 0, uid)
                .unwrap_or_else(|| crate::item::ItemInstance {
                    uid,
                    name: format!("Vật phẩm [{genre}:{detail}:{particular}]"),
                    genre: g,
                    count: 1,
                    detail: d,
                    particular: p,
                    series: 0,
                    level: 1,
                    req_level: 1,
                    req_sex: None,
                    req_str: 0,
                    req_dex: 0,
                    req_faction: None,
                    quality: 0,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    attack_rating_pct: 0,
                    durability: -1,
                    max_durability: 0,
                    width: 1,
                    height: 1,
                    grid_x: u8::MAX,
                    grid_y: u8::MAX,
                    grid_tab: 0,
                    gold_id: 0,
                    gold_set_id: 0,
                    gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                    price: 0,
                    obj_idx: 0,
                    icon: String::new(),
                    magic: Vec::new(),
                    magic_times: Vec::new(),
                });
            if role.stats.add_to_bag(item).is_ok() {
                added = true;
                inv_changed = true;
            }
        }
        if !added {
            out.push_str(&format!(
                "msg Hành trang đã đầy, không thể nhận vật phẩm ({genre}/{detail}/{particular})!\n"
            ));
        }
    }
    for &(uid, dur) in &outcome.durability_updates {
        if let Some(it) = role.stats.bag.iter_mut().find(|it| it.uid == uid as u32) {
            it.durability = dur;
            inv_changed = true;
        }
    }
    for &(skill_id, level, frames) in &outcome.skill_states {
        if skill_id > 0 && skill_id <= u16::MAX as i32 {
            role.stats.apply_skill_state(skill_id as u16, level, frames);
        }
    }
    if inv_changed {
        out.push_str(&role.stats.inv_lines());
    }
    out.push_str(&role.stats.stat_line(tables));
    role.stat_dirty = false;
    if outcome.skills_changed {
        out.push_str(&role.stats.skill_lines(tables));
        out.push_str("skills_end\n");
    }
    if let Some((w, x, y)) = outcome.warped {
        role.open_box_at = None;
        role.open_shop_at = None;
        role.open_shop_id = 0;
        role.open_ktc = false;
        out.push_str(&format!("warp {w} {x} {y}\n"));
        datau_on_enter_world(role, out);
    }
    if let Some(shop_id) = outcome.open_shop {
        role.open_shop_at = Some((role.world, role.x, role.y));
        role.open_shop_id = shop_id;
        role.open_ktc = false;
        out.push_str(&format!("shop_open {shop_id}\n"));
    }
    if outcome.open_box {
        role.open_box_at = Some((role.world, role.x, role.y));
        role.stats.ensure_grids_placed();
        emit_store_box_lines(role, out);
    }
    if outcome.open_datau {
        emit_datau_lines(role, true, out);
    }
    for (obj_id, w, x, y, label) in &outcome.minimap_objs {
        out.push_str(&format!("minimap_obj {obj_id} {w} {x} {y} {}\n", clean_line(label)));
    }
    if let Some((title, prompt, cb)) = &outcome.give_item_ui {
        out.push_str(&format!(
            "give_item_ui {}|{}|{}\n",
            clean_line(title),
            clean_line(prompt),
            clean_line(cb)
        ));
    }
    out.push_str(&quest_guide.protocol_lines(role.world, &role.stats));
    match outcome.dialog {
        Some(LuaDialog::Talk { pages, callback }) => {
            if let Some(first) = pages.first().cloned() {
                let opt_label = if pages.len() == 1 && callback.is_empty() {
                    "Xác nhận"
                } else {
                    "Tiếp tục đối thoại"
                };
                role.dialog = Some(ActiveDialog::Talk {
                    script,
                    pages,
                    cursor: 0,
                    callback,
                });
                out.push_str(&format!("dlg_text {}\n", escape_dlg_text(&first)));
                out.push_str(&format!("dlg_opt 0 {opt_label}\n"));
                out.push_str("dlg_end\n");
            } else {
                role.dialog = None;
                out.push_str("dlg_close\n");
            }
        }
        Some(LuaDialog::Select { text, options }) => {
            let opts = if options.is_empty() {
                vec![("Xác nhận".to_string(), String::new())]
            } else {
                options
            };
            role.dialog = Some(ActiveDialog::Select {
                script,
                options: opts.clone(),
            });
            out.push_str(&format!("dlg_text {}\n", escape_dlg_text(&text)));
            for (i, (label, _)) in opts.iter().enumerate() {
                out.push_str(&format!("dlg_opt {i} {}\n", clean_line(label)));
            }
            out.push_str("dlg_end\n");
        }
        None => {
            role.dialog = None;
            out.push_str("dlg_close\n");
        }
    }
}

fn run_role_script(
    world: &World,
    acct_name: &str,
    script: &str,
    func: &str,
) -> Result<(ScriptOutcome, RoleSnapshot), String> {
    run_role_script_arg(world, acct_name, script, func, 0)
}

fn run_role_script_arg(
    world: &World,
    acct_name: &str,
    script: &str,
    func: &str,
    arg_idx: i64,
) -> Result<(ScriptOutcome, RoleSnapshot), String> {
    let mut pv = {
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get(acct_name)
            .and_then(|a| a.role.as_ref())
            .ok_or_else(|| "enter first".to_string())?;
        // Lock order: accounts -> teams.
        let team = world
            .teams
            .lock()
            .expect("teams")
            .team_of(acct_name)
            .map(|t| crate::lua_vm::ScriptTeamView {
                id: t.id,
                is_leader: t.leader == acct_name,
                members: t.people().iter().map(|p| crate::team::fnv1a(p)).collect(),
            })
            .unwrap_or_default();
        ScriptPlayerView {
            team,
            world: role.world,
            x: role.x,
            y: role.y,
            stats: role.stats.clone(),
        }
    };
    let world_snap = build_lua_world_snapshot(world, acct_name);
    let outcome = {
        let _snap_guard = crate::lua_vm::push_world_snapshot(world_snap);
        let root = world.root.lock().expect("root");
        crate::lua_vm::run_script_with_arg(
            &root,
            &world.player_tables,
            &world.loaded_worlds,
            script,
            func,
            arg_idx,
            &mut pv,
        )?
    };
    if outcome.leave_team {
        crate::team::leave_party(world, acct_name);
    }
    apply_mission_and_npc_ops(world, acct_name, &outcome, world.frames.load(Ordering::Relaxed));
    Ok((outcome, RoleSnapshot { world: pv.world, x: pv.x, y: pv.y, stats: pv.stats }))
}

fn build_lua_world_snapshot(world: &World, acct_name: &str) -> crate::lua_vm::LuaWorldSnapshot {
    let player_count = world.online_count.load(Ordering::Relaxed) as usize;
    let server_name = std::env::var("JX_SERVER_NAME").unwrap_or_else(|_| "JXOnline".to_string());
    let self_player_id = if acct_name.is_empty() {
        0
    } else {
        crate::team::fnv1a(acct_name)
    };
    let (missions, world_mission_values, world_mission_strings) = {
        let mgr = world.missions.lock().expect("missions");
        let missions = mgr
            .active
            .iter()
            .map(|(&key, m)| {
                let members = m
                    .members
                    .iter()
                    .enumerate()
                    .filter_map(|(i, slot)| {
                        let mem = slot.as_ref()?;
                        let pid = mem
                            .participant
                            .as_player()
                            .map(crate::team::fnv1a)
                            .unwrap_or(0);
                        Some((i + 1, pid, mem.group))
                    })
                    .collect();
                let timers = m
                    .timers
                    .iter()
                    .flatten()
                    .map(|t| (t.timer_id, t.rest_frames))
                    .collect();
                (
                    key,
                    crate::lua_vm::MissionSnapshot {
                        mission_id: m.mission_id,
                        values: m.values.to_vec(),
                        strings: m.strings.clone(),
                        members,
                        timers,
                    },
                )
            })
            .collect();
        let world_mission_values = mgr
            .world_values
            .iter()
            .map(|(&w, arr)| (w, arr.to_vec()))
            .collect();
        let world_mission_strings = mgr.world_strings.clone();
        (missions, world_mission_values, world_mission_strings)
    };
    crate::lua_vm::LuaWorldSnapshot {
        player_count,
        server_name,
        self_player_id,
        missions,
        world_mission_values,
        world_mission_strings,
    }
}

fn apply_mission_and_npc_ops(
    world: &World,
    acct_name: &str,
    outcome: &crate::lua_vm::ScriptOutcome,
    now: u64,
) {
    apply_mission_and_npc_ops_depth(world, acct_name, outcome, now, 0);
}

fn run_mission_script_hook(
    world: &World,
    world_id: i32,
    script: &str,
    func: &str,
    now: u64,
    depth: u8,
) {
    if depth >= 3 || script.is_empty() {
        return;
    }
    let mut pv = ScriptPlayerView {
        team: Default::default(),
        world: world_id,
        x: 0,
        y: 0,
        stats: CharacterStats::new_wood(&world.player_tables),
    };
    let world_snap = build_lua_world_snapshot(world, "");
    let outcome = {
        let _snap_guard = crate::lua_vm::push_world_snapshot(world_snap);
        let root = world.root.lock().expect("root");
        crate::lua_vm::run_script_with_arg(
            &root,
            &world.player_tables,
            &world.loaded_worlds,
            script,
            func,
            0,
            &mut pv,
        )
    };
    if let Ok(out) = outcome {
        apply_mission_and_npc_ops_depth(world, "", &out, now, depth + 1);
    }
}

fn apply_mission_and_npc_ops_depth(
    world: &World,
    acct_name: &str,
    outcome: &crate::lua_vm::ScriptOutcome,
    now: u64,
    depth: u8,
) {
    if !outcome.mission_ops.is_empty() {
        let mut msgs: Vec<(String, String)> = Vec::new();
        let mut close_after_hook: Vec<(i32, u32)> = Vec::new();
        let mut hooks: Vec<(i32, String, &'static str, Option<(i32, u32)>)> = Vec::new();
        {
            let mut mgr = world.missions.lock().expect("missions");
            for op in &outcome.mission_ops {
                match op {
                    crate::lua_vm::MissionOp::Open { world_id, mission_id } => {
                        if mgr.open(*world_id, *mission_id) {
                            if let Some(script) = mgr.mission_scripts.get(mission_id).cloned() {
                                hooks.push((*world_id, script, "InitMission", None));
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::Close { world_id, mission_id } => {
                        if mgr.get(*world_id, *mission_id).is_some() {
                            if let Some(script) = mgr.mission_scripts.get(mission_id).cloned() {
                                hooks.push((
                                    *world_id,
                                    script,
                                    "EndMission",
                                    Some((*world_id, *mission_id)),
                                ));
                            } else {
                                close_after_hook.push((*world_id, *mission_id));
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::Run { world_id, mission_id } => {
                        if mgr.get(*world_id, *mission_id).is_some() {
                            if let Some(script) = mgr.mission_scripts.get(mission_id).cloned() {
                                hooks.push((*world_id, script, "RunMission", None));
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::StartTimer {
                        world_id,
                        mission_id,
                        timer_id,
                        interval_frames,
                    } => {
                        if let Some(m) = mgr.get_mut(*world_id, *mission_id) {
                            m.start_timer(*timer_id, *interval_frames);
                        }
                    }
                    crate::lua_vm::MissionOp::StopTimer {
                        world_id,
                        mission_id,
                        timer_id,
                    } => {
                        if let Some(m) = mgr.get_mut(*world_id, *mission_id) {
                            m.stop_timer(*timer_id);
                        }
                    }
                    crate::lua_vm::MissionOp::SetV {
                        world_id,
                        mission_id,
                        idx,
                        val,
                    } => {
                        mgr.set_world_value(*world_id, *idx, *val);
                        let key = if *mission_id > 0 {
                            Some((*world_id, *mission_id))
                        } else {
                            mgr.active.keys().find(|(w, _)| w == world_id).copied()
                        };
                        if let Some(k) = key {
                            if let Some(m) = mgr.active.get_mut(&k) {
                                m.set_value(*idx, *val);
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::SetS {
                        world_id,
                        mission_id,
                        idx,
                        val,
                    } => {
                        mgr.set_world_string(*world_id, *idx, val.clone());
                        if *mission_id > 0 {
                            if let Some(m) = mgr.active.get_mut(&(*world_id, *mission_id)) {
                                m.set_string(*idx, val.clone());
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::AddPlayer {
                        world_id,
                        mission_id,
                        group,
                    } => {
                        if !acct_name.is_empty() {
                            if let Some(m) = mgr.get_mut(*world_id, *mission_id) {
                                m.add_member(
                                    crate::mission::ParticipantId::Player(acct_name.to_string()),
                                    *group,
                                    now,
                                );
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::DelPlayer {
                        world_id,
                        mission_id,
                        group: _,
                    } => {
                        if !acct_name.is_empty() {
                            if let Some(m) = mgr.get_mut(*world_id, *mission_id) {
                                m.remove_member(&crate::mission::ParticipantId::Player(
                                    acct_name.to_string(),
                                ));
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::MsgAll {
                        world_id,
                        mission_id,
                        msg,
                    } => {
                        if let Some(m) = mgr.get(*world_id, *mission_id) {
                            for p in m.members_in_group(0) {
                                if let Some(a) = p.as_player() {
                                    msgs.push((a.to_string(), format!("msg {msg}\n")));
                                }
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::MsgGroup {
                        world_id,
                        mission_id,
                        group,
                        msg,
                    } => {
                        if let Some(m) = mgr.get(*world_id, *mission_id) {
                            for p in m.members_in_group(*group) {
                                if let Some(a) = p.as_player() {
                                    msgs.push((a.to_string(), format!("msg {msg}\n")));
                                }
                            }
                        }
                    }
                    crate::lua_vm::MissionOp::MsgPlayer {
                        world_id: _,
                        mission_id: _,
                        msg,
                    } => {
                        if !acct_name.is_empty() {
                            msgs.push((acct_name.to_string(), format!("msg {msg}\n")));
                        }
                    }
                }
            }
            for (wid, mid) in close_after_hook {
                mgr.close(wid, mid);
            }
        }
        for (target, line) in msgs {
            push_to_account(world, &target, &line);
        }
        for (wid, script, func, close_key) in hooks {
            run_mission_script_hook(world, wid, &script, func, now, depth);
            if let Some((cw, cm)) = close_key {
                world.missions.lock().expect("missions").close(cw, cm);
            }
        }
    }

    if !outcome.npc_ops.is_empty() {
        let mut npcs = world.npcs.lock().expect("npcs");
        for op in &outcome.npc_ops {
            match op {
                crate::lua_vm::NpcOp::Del { npc_id } => {
                    npcs.retain(|n| n.id != *npc_id);
                }
                crate::lua_vm::NpcOp::RevivalAll { world_id } => {
                    for n in npcs.iter_mut() {
                        if n.world == *world_id && n.state.is_dead() {
                            n.hp = n.hp_max;
                            n.x = n.spawn_x;
                            n.y = n.spawn_y;
                            n.state = NpcState::Stand;
                            n.aggro = None;
                        }
                    }
                }
                crate::lua_vm::NpcOp::SetCurCamp { npc_id, camp } => {
                    if let Some(n) = npcs.iter_mut().find(|n| n.id == *npc_id) {
                        n.cur_camp = Some(*camp);
                    }
                }
                crate::lua_vm::NpcOp::SetScript { npc_id, script } => {
                    if let Some(n) = npcs.iter_mut().find(|n| n.id == *npc_id) {
                        n.script = script.clone();
                    }
                }
                crate::lua_vm::NpcOp::Add {
                    template_id,
                    level,
                    world_id,
                    mps_x,
                    mps_y,
                    is_boss,
                    name,
                } => {
                    let next_id = npcs.iter().map(|n| n.id).max().unwrap_or(0).saturating_add(1);
                    let lv = (*level).clamp(1, i16::MAX as i32) as i16;
                    let proto = npcs
                        .iter()
                        .find(|n| n.template == *template_id)
                        .cloned();
                    let mut spawned = proto.unwrap_or_else(|| NpcInstance {
                        id: next_id,
                        world: *world_id,
                        template: *template_id,
                        name: name.clone(),
                        base_name: name.clone(),
                        script: String::new(),
                        kind: 0,
                        level: lv,
                        elite: if *is_boss != 0 { 1 } else { 0 },
                        can_be_gold: false,
                        gold_type: None,
                        series: 0,
                        treasure: 0,
                        base_treasure: 0,
                        cur_frame: 0,
                        spawn_x: *mps_x,
                        spawn_y: *mps_y,
                        x: *mps_x,
                        y: *mps_y,
                        hp: (lv as i32).saturating_mul(100).max(100),
                        hp_max: (lv as i32).saturating_mul(100).max(100),
                        exp: (lv as i32).saturating_mul(10),
                        ar: 100,
                        def: 20,
                        min_dmg: 10,
                        max_dmg: 20,
                        walk_speed: 6,
                        attack_frame: 18,
                        ai_mode: 1,
                        vision_radius: 256,
                        active_radius: 512,
                        phys_res: 0,
                        fire_res: 0,
                        cold_res: 0,
                        light_res: 0,
                        poison_res: 0,
                        phys_res_max: 0,
                        fire_res_max: 0,
                        cold_res_max: 0,
                        light_res_max: 0,
                        poison_res_max: 0,
                        life_replenish: 0,
                        hit_recover: 0,
                        hurt_frame: 10,
                        base_hp_max: (lv as i32).saturating_mul(100).max(100),
                        base_exp: (lv as i32).saturating_mul(10),
                        base_ar: 100,
                        base_def: 20,
                        base_min_dmg: 10,
                        base_max_dmg: 20,
                        base_walk_speed: 6,
                        base_has_drops: false,
                        base_phys_res: 0,
                        base_fire_res: 0,
                        base_cold_res: 0,
                        base_light_res: 0,
                        base_poison_res: 0,
                        base_phys_res_max: 0,
                        base_fire_res_max: 0,
                        base_cold_res_max: 0,
                        base_light_res_max: 0,
                        base_poison_res_max: 0,
                        base_life_replenish: 0,
                        revive_ticks: 0,
                        has_drops: false,
                        drop_rate_file: String::new(),
                        state: NpcState::Stand,
                        aggro: None,
                        next_attack_tick: 0,
                        patrol_target: None,
                        next_patrol_tick: now + 18,
                        slow_until: 0,
                        stun_until: 0,
                        poison_ticks: 0,
                        poison_dmg: 0,
                        next_poison_tick: 0,
                        poison_interval: 10,
                        poison_caster: None,
                        curses: Vec::new(),
                        cur_camp: None,
                        death_calc_exp: Default::default(),
                    });
                    spawned.id = next_id;
                    spawned.world = *world_id;
                    spawned.template = *template_id;
                    spawned.level = lv;
                    if !name.is_empty() {
                        spawned.name = name.clone();
                        spawned.base_name = name.clone();
                    }
                    spawned.spawn_x = *mps_x;
                    spawned.spawn_y = *mps_y;
                    spawned.x = *mps_x;
                    spawned.y = *mps_y;
                    spawned.hp = spawned.hp_max;
                    spawned.state = NpcState::Stand;
                    spawned.aggro = None;
                    spawned.elite = if *is_boss != 0 { 1 } else { 0 };
                    npcs.push(spawned);
                }
            }
        }
    }
}

fn tick_player_timers_and_missions(world: &World, now: u64) {
    // 1. Advance player `KTimerTaskFun` timers (18 FPS).
    let mut fired_players: Vec<(String, u32, ScriptPlayerView)> = Vec::new();
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        for (acct, acc) in accounts.iter_mut() {
            let Some(role) = acc.role.as_mut() else {
                continue;
            };
            if role.stats.timer_task_id == 0 || role.stats.timer_rest_frames == 0 {
                continue;
            }
            role.stats.timer_rest_frames -= 1;
            if role.stats.timer_rest_frames == 0 {
                fired_players.push((
                    acct.clone(),
                    role.stats.timer_task_id,
                    ScriptPlayerView {
                        team: Default::default(),
                        world: role.world,
                        x: role.x,
                        y: role.y,
                        stats: role.stats.clone(),
                    },
                ));
            }
        }
    }
    for (acct, timer_id, mut pv) in fired_players {
        let script_opt = {
            let mgr = world.missions.lock().expect("missions");
            mgr.timer_scripts.get(&timer_id).cloned()
        };
        let Some(script) = script_opt else {
            continue;
        };
        let world_snap = build_lua_world_snapshot(world, &acct);
        let outcome = {
            let _snap_guard = crate::lua_vm::push_world_snapshot(world_snap);
            let root = world.root.lock().expect("root");
            crate::lua_vm::run_script_with_arg(
                &root,
                &world.player_tables,
                &world.loaded_worlds,
                &script,
                "OnTimer",
                0,
                &mut pv,
            )
        };
        if let Ok(outcome) = outcome {
            let mut pushes: Vec<String> = Vec::new();
            {
                let mut accounts = world.accounts.lock().expect("accounts");
                if let Some(role) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) {
                    role.stats = pv.stats;
                    role.world = pv.world;
                    role.x = pv.x;
                    role.y = pv.y;
                    role.stat_dirty = true;
                    for msg in &outcome.messages {
                        pushes.push(format!("msg {msg}\n"));
                    }
                    pushes.push(role.stats.stat_line(&world.player_tables));
                }
            }
            for line in pushes {
                push_to_account(world, &acct, &line);
            }
            apply_mission_and_npc_ops(world, &acct, &outcome, now);
        }
    }

    // 2. Advance mission timers (up to 3 per mission).
    let fired_missions = {
        let mut mgr = world.missions.lock().expect("missions");
        mgr.tick()
    };
    for fire in fired_missions {
        let script_opt = {
            let mgr = world.missions.lock().expect("missions");
            mgr.timer_scripts.get(&fire.timer_id).cloned()
        };
        let Some(script) = script_opt else {
            continue;
        };
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: fire.world_id,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&world.player_tables),
        };
        let world_snap = build_lua_world_snapshot(world, "");
        let outcome = {
            let _snap_guard = crate::lua_vm::push_world_snapshot(world_snap);
            let root = world.root.lock().expect("root");
            crate::lua_vm::run_script_with_arg(
                &root,
                &world.player_tables,
                &world.loaded_worlds,
                &script,
                "OnTimer",
                0,
                &mut pv,
            )
        };
        if let Ok(outcome) = outcome {
            apply_mission_and_npc_ops(world, "", &outcome, now);
        }
    }
}

struct RoleSnapshot {
    world: i32,
    x: i32,
    y: i32,
    stats: CharacterStats,
}

fn compute_jump_pos(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    traps: &HashMap<(i32, i32, i32), u32>,
    toggle_gate_tids: &HashSet<u32>,
    world_id: i32,
    x0: i32,
    y0: i32,
    tx: i32,
    ty: i32,
) -> Option<(i32, i32)> {
    const MAX_DIST: f64 = 400.0;
    const JUMP_STEP: f64 = 12.0;

    let dx = (tx - x0) as f64;
    let dy = (ty - y0) as f64;
    let raw_dist = (dx * dx + dy * dy).sqrt();
    if raw_dist < 16.0 {
        return None;
    }
    let steps = (raw_dist.min(MAX_DIST) / JUMP_STEP).floor() as i32;
    if steps < 1 {
        return None;
    }
    let ux = dx / raw_dist;
    let uy = dy / raw_dist;
    let mut last_valid = None;

    for i in 1..=steps {
        let sx = x0 + (ux * JUMP_STEP * i as f64).round() as i32;
        let sy = y0 + (uy * JUMP_STEP * i as f64).round() as i32;
        let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(sx, sy);
        let Some(grid) = obstacles.get(&(world_id, rx, ry)) else {
            break;
        };
        if traps
            .get(&(world_id, sx.div_euclid(32), sy.div_euclid(32)))
            .is_some_and(|tid| !toggle_gate_tids.contains(tid))
        {
            break;
        }
        match jx_data::obstacle_kind_at(grid, cell, dx, dy) {
            jx_data::OBSTACLE_NULL => last_valid = Some((sx, sy)),
            jx_data::OBSTACLE_NORMAL | jx_data::OBSTACLE_FLY => break,
            _ => {} // OBSTACLE_JUMP | OBSTACLE_JUMP_FLY: leap over
        }
    }

    last_valid.filter(|&(lx, ly)| scene_dist(x0, y0, lx, ly) >= 16.0)
}

fn is_walkable_pos(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    world_id: i32,
    x: i32,
    y: i32,
) -> bool {
    let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(x, y);
    obstacles
        .get(&(world_id, rx, ry))
        .is_some_and(|g| !jx_data::is_blocked_at(g, cell, dx, dy))
}

const MIN_OUTDOOR_OPEN_CELLS: usize = 64;

/// Checks that `(x, y)` is walkable and connected to at least `min_cells` walkable cells
/// so isolated obstacle pockets (such as `.wor` midpoint pockets) are rejected.
fn is_open_walkable_pos(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    world_id: i32,
    x: i32,
    y: i32,
    min_cells: usize,
) -> bool {
    if !is_walkable_pos(obstacles, world_id, x, y) {
        return false;
    }
    if min_cells <= 1 {
        return true;
    }
    let start = (x.div_euclid(32), y.div_euclid(32));
    let mut visited = HashSet::with_capacity(min_cells);
    let mut queue = VecDeque::new();
    visited.insert(start);
    queue.push_back(start);
    while let Some((gx, gy)) = queue.pop_front() {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let nx = gx + dx;
            let ny = gy + dy;
            if visited.contains(&(nx, ny)) {
                continue;
            }
            if is_walkable_pos(obstacles, world_id, nx * 32 + 16, ny * 32 + 16) {
                visited.insert((nx, ny));
                if visited.len() >= min_cells {
                    return true;
                }
                queue.push_back((nx, ny));
            }
        }
    }
    false
}

fn find_nearest_open_walkable(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    world_id: i32,
    x: i32,
    y: i32,
    min_cells: usize,
    max_radius: i32,
) -> Option<(i32, i32)> {
    if is_open_walkable_pos(obstacles, world_id, x, y, min_cells) {
        return Some((x, y));
    }
    let gx = x.div_euclid(32);
    let gy = y.div_euclid(32);
    for r in 1..=max_radius {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let cx = (gx + dx) * 32 + 16;
                let cy = (gy + dy) * 32 + 16;
                if is_open_walkable_pos(obstacles, world_id, cx, cy, min_cells) {
                    return Some((cx, cy));
                }
            }
        }
    }
    None
}

fn resolve_starter_spawn(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    revive_positions: &HashMap<(i32, i32), (i32, i32)>,
    default_revive: &HashMap<i32, (i32, i32)>,
    fallback: (i32, i32, i32),
    target_world: i32,
) -> (i32, i32, i32) {
    if target_world > 0 && loaded_worlds.contains_key(&target_world) {
        if let Some(&(rx, ry)) = default_revive.get(&target_world) {
            if is_open_walkable_pos(obstacles, target_world, rx, ry, MIN_OUTDOOR_OPEN_CELLS) {
                return (target_world, rx, ry);
            }
        }
        let mut candidates: Vec<(i32, i32, i32)> = revive_positions
            .iter()
            .filter_map(|(&(w, id), &(rx, ry))| (w == target_world).then_some((id, rx, ry)))
            .collect();
        candidates.sort_by_key(|c| c.0);
        for (_, rx, ry) in candidates {
            if is_open_walkable_pos(obstacles, target_world, rx, ry, MIN_OUTDOOR_OPEN_CELLS) {
                return (target_world, rx, ry);
            }
        }
        if let Some(&(wx, wy)) = loaded_worlds.get(&target_world) {
            if let Some((nx, ny)) = find_nearest_open_walkable(
                obstacles,
                target_world,
                wx,
                wy,
                MIN_OUTDOOR_OPEN_CELLS,
                40,
            ) {
                return (target_world, nx, ny);
            }
        }
    }
    fallback
}

fn enter_role(world: &World, acct_name: &str, role_name: &str, session_id: u64) -> String {
    let mut cached_reply: Option<(String, bool)> = None;
    // Switching to another role of this account leaves the party (spec R5).
    let switching = world
        .accounts
        .lock()
        .expect("accounts")
        .get(acct_name)
        .and_then(|a| a.role.as_ref())
        .is_some_and(|r| r.name != role_name);
    if switching {
        crate::team::leave_party(world, acct_name);
    }
    // If switching away from a different loaded role on this account, flush + unlock the old role first.
    let old_role_data = {
        let mut accounts = world.accounts.lock().expect("accounts");
        let record = accounts
            .entry(acct_name.to_string())
            .or_insert_with(|| Account {
                password: String::new(),
                role: None,
                active_session: Some(session_id),
            });
        if let Some(existing) = record.role.as_mut() {
            if existing.name == role_name {
                record.active_session = Some(session_id);
                let min_cells = if world.indoor_worlds.contains(&existing.world) {
                    1
                } else {
                    MIN_OUTDOOR_OPEN_CELLS
                };
                let mut relocated = false;
                if !is_open_walkable_pos(&world.obstacles, existing.world, existing.x, existing.y, min_cells) {
                    let safe = world.resolve_revive_pos(
                        existing.stats.rev_pos.0,
                        existing.stats.rev_pos.1,
                        existing.world,
                    );
                    existing.world = safe.0;
                    existing.x = safe.1;
                    existing.y = safe.2;
                    existing.last_trap_id = 0;
                    let _ = sync_zone_fight_state(&world.safe_zones, existing);
                    existing.pending_msgs.push(
                        "Hệ thống phát hiện vị trí bị kẹt và đã đưa bạn về điểm hồi sinh an toàn."
                            .into(),
                    );
                    relocated = true;
                }
                if matches!(existing.dialog, Some(ActiveDialog::AdminCard(_) | ActiveDialog::AdminCardNumber(_))) {
                    existing.dialog = None;
                }
                let issued = crate::admin_card::issue(existing, world, acct_name);
                cached_reply = Some((
                    format!("ok {} {} {} {}\n", existing.name, existing.world, existing.x, existing.y),
                    relocated || issued,
                ));
                None
            } else {
                record.role.take().map(|r| r.to_role_data(acct_name))
            }
        } else {
            None
        }
    };
    if let Some((reply, needs_save)) = cached_reply {
        if needs_save {
            save_account_snapshot(world, acct_name);
        }
        // The role stays in its party; the new client has no party data yet.
        crate::team::on_enter_same_role(world, acct_name);
        let mut accounts = world.accounts.lock().expect("accounts");
        let line = crate::pk::revenge_line(&accounts, acct_name);
        if let Some(role) = accounts.get_mut(acct_name).and_then(|a| a.role.as_mut()) {
            role.pending_events.push(line);
        }
        drop(accounts);
        return reply;
    }
    if let Some(old_data) = old_role_data {
        if world.save_tx.is_some() {
            let _ = save_role_sync(world, old_data, true);
        }
    }

    let apply_vip_if_needed = |s: &mut CharacterStats| {
        let lower = acct_name.to_ascii_lowercase();
        let is_female = matches!(
            lower.as_str(),
            "nu" | "ngami" | "thuyyen" | "gm_nu" | "vip_nu" | "girl" | "female"
        ) || lower.ends_with("_nu") || lower.ends_with("_f");
        if is_female {
            s.sex = 1;
        }
        let is_vip = matches!(
            lower.as_str(),
            "gm" | "vip" | "duongmon" | "thieulam" | "thienvuong" | "ngudoc" | "nu" | "ngami"
                | "thuyyen" | "caibang" | "thiennhan" | "vodang" | "conlon" | "gm_nu" | "vip_nu"
        );
        let vip_faction = match lower.as_str() {
            "thieulam" => "少林派",
            "thienvuong" => "天王帮",
            "ngudoc" => "五毒教",
            "nu" | "ngami" | "gm_nu" | "vip_nu" => "峨嵋派",
            "thuyyen" => "翠烟门",
            "caibang" => "丐帮",
            "thiennhan" => "天忍教",
            "vodang" => "武当派",
            "conlon" => "昆仑派",
            _ => if is_female { "峨嵋派" } else { "唐门" },
        };
        let vip_series: u8 = match vip_faction {
            "少林派" | "天王帮" => 0,
            "唐门" | "五毒教" => 1,
            "峨嵋派" | "翠烟门" => 2,
            "丐帮" | "天忍教" => 3,
            "武当派" | "昆仑派" => 4,
            _ => s.series,
        };
        let required_weapon_codes: &[i32] = match vip_faction {
            "唐门" => &[100, 101, 102],
            "少林派" => &[1, 2],
            "天王帮" => &[1, 3, 4],
            "五毒教" => &[1],
            "翠烟门" => &[1, 5],
            "丐帮" => &[2],
            "天忍教" => &[3],
            "昆仑派" => &[0, 1],
            _ => &[0],
        };
        let canonical = crate::player::sect_skill_list(vip_faction);
        let has_canonical_skills = canonical.iter().all(|&sid| s.have_magic(sid) >= 1)
            && !s.skills.iter().any(|sk| sk.id >= 1000);
        let has_gold = s
            .equipped
            .iter()
            .flatten()
            .any(|i| i.quality >= 2 && i.detail != 10);
        let needs_sect_weapons = !required_weapon_codes.iter().all(|&wc| {
            s.equipped[2].as_ref().is_some_and(|w| (w.detail as i32) * 100 + w.particular as i32 == wc)
                || s.bag.iter().any(|it| it.quality >= 2 && (it.detail as i32) * 100 + it.particular as i32 == wc)
        });
        let needs_vip_stats = s.strength < 150 || s.dexterity < 150 || s.vitality < 150 || s.energy < 100 || s.equipped[10].is_none();
        if is_vip && (s.level < 150 || s.series != vip_series || !has_gold || !has_canonical_skills || needs_sect_weapons || needs_vip_stats) {
            s.series = vip_series;
            while s.level < 150 {
                let need = s.next_exp.max(1);
                s.add_exp(need, &world.player_tables);
            }
            let needed_pts = (150 - s.strength).max(0)
                + (150 - s.dexterity).max(0)
                + (150 - s.vitality).max(0)
                + (100 - s.energy).max(0);
            if s.attr_points < needed_pts + 295 {
                s.attr_points = needed_pts + 295;
            }
            if s.skill_points < 149 {
                s.skill_points = 149;
            }
            if s.strength < 150 {
                let _ = s.add_stat(StatKind::Strength, 150 - s.strength, &world.player_tables);
            }
            if s.dexterity < 150 {
                let _ = s.add_stat(StatKind::Dexterity, 150 - s.dexterity, &world.player_tables);
            }
            if s.vitality < 150 {
                let _ = s.add_stat(StatKind::Vitality, 150 - s.vitality, &world.player_tables);
            }
            if s.energy < 100 {
                let _ = s.add_stat(StatKind::Energy, 100 - s.energy, &world.player_tables);
            }
            s.cash = s.cash.max(100_000_000);
            for detail in 0..=2u8 {
                let have = s.potion_count(detail, 5);
                if have < 50 {
                    let _ = s.add_potion(&world.item_catalog, detail, 5, (50 - have) as u16, &mut || {
                        world.next_uid.fetch_add(1, Ordering::Relaxed)
                    });
                }
                s.quick_potions[detail as usize] = Some(QuickPotionRef { genre: ITEM_GENRE_MEDICINE, detail, level: 5 });
            }
            s.faction = vip_faction.to_string();
            let camp = crate::player::faction_camp(&s.faction);
            if s.camp == 0 {
                s.camp = camp;
            }
            s.cur_camp = camp;
            // Place exact canonical sect skillbook first (matching VLTK 1 F5 grid order), then basic attacks
            let basics: Vec<_> = s
                .skills
                .iter()
                .filter(|sk| CharacterStats::is_basic_attack(sk.id))
                .cloned()
                .collect();
            s.skills.clear();
            for &sid in canonical {
                let lv = if sid == 210 { 10 } else { 20 };
                s.learn_magic(sid, lv);
            }
            for b in basics {
                s.skills.push(b);
            }
            s.recalc_equip_bonuses(&world.player_tables);
            if s.equipped[10].is_none() {
                let horse_uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                let horse_item = crate::item::ItemCatalog::make_horse(
                    horse_uid,
                    "照夜玉狮子",
                    80,
                    r"\spr\item\equip\horse\horse012.spr",
                );
                if s.add_to_bag(horse_item).is_ok() {
                    let _ = s.equip_from_bag(horse_uid, &world.player_tables);
                }
            }
            if !has_gold {
                let gold_set = crate::item::ItemCatalog::make_gold_set(s.sex as u8, &mut || {
                    world.next_uid.fetch_add(1, Ordering::Relaxed)
                });
                for it in gold_set {
                    let uid = it.uid;
                    if s.add_to_bag(it).is_ok() {
                        let _ = s.equip_from_bag(uid, &world.player_tables);
                    }
                }
            }
            // Ensure sect-specific Hoàng Kim weapons (e.g. Phi Đao + Nỏ + Phi Tiêu for Đường Môn)
            let sect_wps = crate::item::ItemCatalog::make_sect_gold_weapons(vip_faction, &mut || {
                world.next_uid.fetch_add(1, Ordering::Relaxed)
            });
            for (idx, wp) in sect_wps.into_iter().enumerate() {
                let wc = (wp.detail as i32) * 100 + wp.particular as i32;
                let already = s.equipped[2]
                    .as_ref()
                    .is_some_and(|w| (w.detail as i32) * 100 + w.particular as i32 == wc)
                    || s.bag
                        .iter()
                        .any(|it| it.quality >= 2 && (it.detail as i32) * 100 + it.particular as i32 == wc);
                if !already {
                    let uid = wp.uid;
                    if s.add_to_bag(wp).is_ok() && idx == 0 {
                        let _ = s.equip_from_bag(uid, &world.player_tables);
                    }
                }
            }
            s.life = s.life_max;
            s.mana = s.mana_max;
            s.stamina = s.stamina_max;
            true
        } else {
            false
        }
    };

    let grant_starter_potions = |s: &mut CharacterStats| {
        for &(detail, level, qty) in &[(0u8, 1i32, 5u16), (1, 1, 5), (2, 1, 2)] {
            let _ = s.add_potion(&world.item_catalog, detail, level, qty, &mut || {
                world.next_uid.fetch_add(1, Ordering::Relaxed)
            });
        }
    };

    let make_starter = || {
        let mut s = CharacterStats::new_wood(&world.player_tables);
        if !apply_vip_if_needed(&mut s) {
            s.cash = 500;
            grant_starter_potions(&mut s);
        }
        let mut r = Role {
            name: role_name.to_string(),
            world: world.spawn_world,
            x: world.spawn_x,
            y: world.spawn_y,
            stats: s,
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
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
        };
        let _ = sync_zone_fight_state(&world.safe_zones, &mut r);
        r.stat_dirty = false;
        r
    };

    let (mut loaded_role, rescued) = if let Some(goddess) = &world.goddess {
        match goddess.load_role(role_name) {
            Ok(data) => {
                if !data.account.eq_ignore_ascii_case(acct_name) {
                    let _ = goddess.unlock_role(role_name);
                    return "fail role_taken\n".to_string();
                }
                world
                    .next_uid
                    .fetch_max(data.max_item_uid().saturating_add(1), Ordering::Relaxed);
                let default_spawn = if data.x == 0 && data.y == 0 {
                    resolve_starter_spawn(
                        &world.obstacles,
                        &world.loaded_worlds,
                        &world.revive_positions,
                        &world.default_revive,
                        (world.spawn_world, world.spawn_x, world.spawn_y),
                        data.world,
                    )
                } else {
                    world.resolve_revive_pos(data.rev_pos.0, data.rev_pos.1, data.world)
                };
                let is_brand_new = data.x == 0 && data.y == 0 && data.bag.is_empty();
                let mut r = Role::from_role_data(
                    &data,
                    &world.player_tables,
                    &world.item_catalog,
                    &world.obstacles,
                    default_spawn,
                );
                restore_timed_buff_bonuses(world, &mut r.stats);
                let vip_upgraded = apply_vip_if_needed(&mut r.stats);
                if is_brand_new && !vip_upgraded {
                    grant_starter_potions(&mut r.stats);
                }
                let min_cells = if world.indoor_worlds.contains(&r.world) {
                    1
                } else {
                    MIN_OUTDOOR_OPEN_CELLS
                };
                let rescued = if !is_open_walkable_pos(&world.obstacles, r.world, r.x, r.y, min_cells) {
                    r.world = default_spawn.0;
                    r.x = default_spawn.1;
                    r.y = default_spawn.2;
                    r.last_trap_id = 0;
                    r.pending_msgs.push(
                        "Hệ thống phát hiện vị trí bị kẹt và đã đưa bạn về điểm hồi sinh an toàn."
                            .into(),
                    );
                    true
                } else {
                    is_brand_new || vip_upgraded || r.world != data.world || r.x != data.x || r.y != data.y
                };
                let _ = sync_zone_fight_state(&world.safe_zones, &mut r);
                r.stat_dirty = false;
                (r, rescued)
            }
            Err(ClientError::Remote { code, .. }) if code == "not_found" => {
                let starter = make_starter();
                let init_data = starter.to_role_data(acct_name);
                if let Err(err) = goddess.create_role(init_data) {
                    match err.remote_code() {
                        Some(rc) => return format!("fail {rc}\n"),
                        None => {
                            eprintln!("goddess create fallback to RAM ({err})");
                        }
                    }
                } else if let Err(err) = goddess.load_role(role_name) {
                    if let Some(rc) = err.remote_code() {
                        return format!("fail {rc}\n");
                    }
                }
                (starter, false)
            }
            Err(ClientError::Remote { code, .. }) => {
                return format!("fail {code}\n");
            }
            Err(ClientError::Transport(err)) => {
                eprintln!("goddess enter fallback to RAM ({err})");
                (make_starter(), false)
            }
        }
    } else {
        (make_starter(), false)
    };

    let issued = crate::admin_card::issue(&mut loaded_role, world, acct_name);
    let (reply, role_out, online) = {
        let mut accounts = world.accounts.lock().expect("accounts");
        let record = accounts
            .entry(acct_name.to_string())
            .or_insert_with(|| Account {
                password: String::new(),
                role: None,
                active_session: Some(session_id),
            });
        record.active_session = Some(session_id);
        let role_out = loaded_role.name.clone();
        let reply = format!(
            "ok {} {} {} {}\n",
            loaded_role.name, loaded_role.world, loaded_role.x, loaded_role.y
        );
        record.role = Some(loaded_role);
        let online = accounts.values().filter(|a| a.role.is_some()).count() as u32;
        (reply, role_out, online)
    };
    if rescued || issued {
        save_account_snapshot(world, acct_name);
    }
    world.online_count.store(online, Ordering::Relaxed);
    if let Some(btx) = &world.bishop_tx {
        let _ = btx.send(GsToBishop::PlayerState {
            account: acct_name.to_string(),
            role: role_out,
            online: true,
        });
    }
    reply
}

/// 1-based quick slot number from a command argument.
fn parse_quick_slot(arg: &str) -> Option<usize> {
    arg.parse().ok().filter(|n| (1..=jx_role::QUICK_SLOTS).contains(n))
}

fn format_potion_use_msg(tpl: &PotionTemplate) -> String {
    let mut parts = Vec::new();
    for eff in &tpl.effects {
        let secs = eff.frames as f32 / 18.0;
        match eff.attr_id {
            153 => parts.push(format!("+{} Sinh lực/0.56s trong {secs:.1}s", eff.rate)),
            154 => parts.push(format!("+{} Nội lực/0.56s trong {secs:.1}s", eff.rate)),
            95 => parts.push(format!("+{} Thể lực/0.56s trong {secs:.1}s", eff.rate)),
            109 => parts.push("Giải độc".to_string()),
            _ => {}
        }
    }
    if parts.is_empty() {
        format!("Đã dùng [{}].", tpl.name)
    } else {
        format!("Đã dùng [{}] ({}).", tpl.name, parts.join(", "))
    }
}

fn attack_player_target(world: &World, attacker_name: &str, target_hash: u32, skill_id: u16, now: u64) -> String {
    let mut accounts = world.accounts.lock().expect("accounts");
    let Some(target_key) = accounts
        .iter()
        .find(|(k, a)| a.role.is_some() && crate::team::fnv1a(k) == target_hash)
        .map(|(k, _)| k.clone())
    else {
        return "fail no_npc\n".to_string();
    };
    if target_key == attacker_name {
        return "fail no_self\n".to_string();
    }
    let [racc, tacc] = accounts.get_disjoint_mut([attacker_name, target_key.as_str()]);
    let (Some(racc), Some(tacc)) = (racc, tacc) else {
        return "fail no_npc\n".to_string();
    };
    let Some(attacker) = racc.role.as_mut() else {
        return "fail enter first\n".to_string();
    };
    let Some(target) = tacc.role.as_mut() else {
        return "fail no_npc\n".to_string();
    };
    if attacker.stats.is_dead() {
        return "fail player_dead\n".to_string();
    }
    if attacker.stats.fight_state == 0 {
        return "fail safe_zone\n".to_string();
    }
    if target.stats.is_dead() {
        return "fail target_dead\n".to_string();
    }
    if target.stats.fight_state == 0 {
        return "fail target_safe\n".to_string();
    }
    if target.world != attacker.world {
        return "fail no_npc\n".to_string();
    }
    if let Err(msg) = crate::pk::can_attack(attacker, target, &target_key) {
        return format!("msg {msg}\nfail pk_blocked\n");
    }
    let now_instant = Instant::now();
    let min_interval_ms = (attacker
        .stats
        .attack_interval_ms(&world.player_tables, skill_id)
        * 85
        / 100)
        .max(150);
    if let Some(last) = attacker.last_attack_at {
        if now_instant.duration_since(last).as_millis() < min_interval_ms {
            return "fail too_fast\n".to_string();
        }
    }
    let skill_lv = if CharacterStats::is_basic_attack(skill_id) {
        1
    } else {
        if attacker.stats.have_magic(skill_id) < 1 {
            return "fail skill_not_learned\n".to_string();
        }
        let lv = attacker.stats.effective_skill_level(skill_id, &world.player_tables);
        lv
    };
    let sdef = world.player_tables.skill_def(skill_id);
    if !CharacterStats::is_basic_attack(skill_id) {
        if let Some(d) = sdef {
            if d.skill_style == 3 {
                return "msg Kỹ năng bị động chỉ hỗ trợ cộng điểm, không thể trực tiếp thi triển.\nfail passive_skill\n".to_string();
            }
            if d.is_aura {
                return "msg Kỹ năng vòng sáng chỉ hỗ trợ, không thể dùng để tấn công trực tiếp.\nfail aura_skill\n".to_string();
            }
            if let Err(err_msg) = d.check_horse(attacker.stats.horse) {
                return format!("msg {err_msg}\nfail horse_limit\n");
            }
            if let Err(req_wp) = d.check_weapon(attacker.stats.equipped_weapon_code()) {
                return format!(
                    "msg Kỹ năng này yêu cầu vũ khí: {req_wp}! Hãy mở Hành trang [I] để đổi vũ khí.\nfail wrong_weapon\n"
                );
            }
        }
    }
    let mana_cost = if CharacterStats::is_basic_attack(skill_id) {
        0
    } else {
        let root = world.root.lock().expect("root");
        sdef.map(|d| d.mana_cost_at_level(&root, skill_lv)).unwrap_or(4)
    };
    if attacker.stats.mana < mana_cost {
        return "fail no_mana\n".to_string();
    }
    let max_range = {
        let root = world.root.lock().expect("root");
        world.player_tables.skill_range_at_level(&root, skill_id, skill_lv) as f64 + 64.0
    };
    if scene_dist(target.x, target.y, attacker.x, attacker.y) > max_range {
        return "fail too_far\n".to_string();
    }
    attacker.last_attack_at = Some(now_instant);
    attacker.stats.mana -= mana_cost;
    if attacker.stats.move_state == MoveState::Sit {
        attacker.stats.move_state = MoveState::Stand;
    }
    attacker.last_combat_tick = now;
    let seed = now ^ (target_hash as u64) << 13 ^ (attacker.x as u64);
    let raw = damage_roll(attacker.stats.damage_min(), attacker.stats.damage_max(), seed ^ 0xA55A).max(1);
    // Also avoid running snapshot_equip_elem_damage on pure curses (they must not attach gear poison/elements).
    let eval = {
        let root = world.root.lock().expect("root");
        let sdef = world.player_tables.skill_def(skill_id);
        if sdef.is_some_and(|d| d.is_curse()) {
            crate::player::EvaluatedSkillDamage::default()
        } else {
            let boosted = attacker.stats.skills_with_equip_bonus(&world.player_tables);
            let mut ev = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_energy(
                &root,
                Some(&world.player_tables),
                &boosted,
                sdef,
                skill_id,
                raw,
                skill_lv,
                attacker.stats.energy,
                seed ^ 0x5A5A,
            );
            attacker.stats.snapshot_equip_elem_damage(&mut ev);
            ev
        }
    };
    // Apply curse/debuff BEFORE the damage so res-reduction curses take effect immediately.
    let is_curse_skill = sdef.is_some_and(|d| d.is_curse());
    if let Some(d) = sdef.filter(|d| d.is_curse()) {
        let root = world.root.lock().expect("root");
        let curse = d.evaluate_curse(&root, skill_id, skill_lv);
        target.status.apply_curse(now, &curse);
        target
            .stats
            .apply_skill_state(skill_id, skill_lv, curse.duration_frames.max(18) as i32);
        target.stat_dirty = true;
    }
    let is_pure_curse =
        is_curse_skill && eval.phys_dmg <= 0 && eval.elem_dmg <= 0 && eval.poison_dmg <= 0;
    let is_basic = CharacterStats::is_basic_attack(skill_id);
    let blow = crate::pk::Blow {
        eval: &eval,
        is_melee: if is_basic { skill_id != 2 } else { sdef.map(|d| d.is_melee).unwrap_or(true) },
        // `KNpc::ReceiveDamage`: only `IsUseAR` of the skill decides if the hit is rolled.
        uses_ar: is_basic || sdef.is_some_and(|d| d.is_use_ar),
        now,
        seed,
    };
    let struck = if is_pure_curse {
        target.last_combat_tick = now;
        Some(0)
    } else {
        crate::pk::strike(&world.player_tables, attacker, attacker_name, target, &target_key, &blow)
    };
    let dmg = struck.unwrap_or(0);
    if struck.is_some() && !is_pure_curse {
        let leveled = sdef.and_then(|d| {
            let root = world.root.lock().expect("root");
            let gain = d.skill_exp_gain_at_level(&root, skill_lv);
            attacker.stats.add_skill_exp_with_root(skill_id, gain, &world.player_tables, &root)
        });
        if let Some((new_lv, true)) = leveled {
            attacker
                .pending_msgs
                .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
            attacker.stat_dirty = true;
        }
    }
    let (worn, notices) = attacker.stats.abrade_equipped(AbradeKind::Attack, seed ^ 0x4142_5241);
    if worn {
        attacker.inv_dirty = true;
        attacker.pending_msgs.extend(notices);
    }
    let attacker_hash = crate::team::fnv1a(attacker_name);
    let tname = target.name.clone();
    let thp = target.stats.life;
    let thp_max = target.stats.life_max;
    let t_world = target.world;
    let a_world = attacker.world;
    let t_dead = target.stats.life <= 0;
    let (a_x, a_y, t_x, t_y) = (attacker.x, attacker.y, target.x, target.y);
    let a_dir = if t_x != a_x || t_y != a_y {
        dir8_from_delta((t_x - a_x) as f32, (t_y - a_y) as f32 * 0.5)
    } else {
        attacker.dir
    };
    attacker.dir = a_dir;
    let a_dur_ms = attacker
        .stats
        .attack_interval_ms(&world.player_tables, skill_id)
        .clamp(180, 1200) as u32;
    let a_act = action_kind_for_skill(&world.player_tables, skill_id);
    let t_dir = target.dir;
    let t_hurt = !t_dead && dmg > 0;
    let t_curses_push = if !t_dead {
        let ids = active_visual_state_ids(target, &world.player_tables, now);
        Some(format!("pcurse {target_hash} {}\n", format_curses_field(&ids)))
    } else {
        None
    };
    let splashed = if is_curse_skill || is_basic {
        Vec::new()
    } else {
        let radius = sdef.map(|d| d.aoe_radius()).unwrap_or(0.0);
        crate::pk::splash(&world.player_tables, &mut accounts, attacker_name, &target_key, radius, &blow)
    };
    let is_dead = |accounts: &HashMap<String, Account>, acct: &str| {
        accounts.get(acct).and_then(|a| a.role.as_ref()).is_some_and(|r| r.stats.is_dead())
    };
    // Damage that comes back kills the attacker before the target dies (`KNpc::CalcDamage`).
    let a_dead = is_dead(&accounts, attacker_name);
    if a_dead {
        crate::pk::settle_death(world, &mut accounts, attacker_name, &target_key, now);
    }
    let mut dead = vec![];
    for acct in std::iter::once(&target_key).chain(&splashed) {
        if is_dead(&accounts, acct) {
            crate::pk::settle_death(world, &mut accounts, acct, attacker_name, now);
            dead.push(acct);
        }
    }
    drop(accounts);
    if a_dead || !dead.is_empty() {
        for acct in dead.iter().map(|a| a.as_str()).chain([attacker_name, target_key.as_str()]) {
            save_account_snapshot(world, acct);
        }
    }
    push_to_world_others(
        world,
        "",
        a_world,
        &format!("pcast {attacker_hash} {a_act} {a_dir} {skill_id} {a_dur_ms} {a_x} {a_y} {t_x} {t_y}\n"),
    );
    if t_hurt {
        push_to_world_others(
            world,
            "",
            t_world,
            &format!("pcast {target_hash} hurt {t_dir} 0 260 {t_x} {t_y} {t_x} {t_y}\n"),
        );
    }
    for acct in &dead {
        push_to_world_others(world, "", t_world, &format!("pleave {}\n", crate::team::fnv1a(acct)));
    }
    if let Some(line) = t_curses_push {
        push_to_world_others(world, "", t_world, &line);
    }
    if a_dead {
        push_to_world_others(world, "", a_world, &format!("pleave {attacker_hash}\n"));
    }
    if is_pure_curse {
        format!(
            "msg Bạn đã thi triển bùa chú lên [{tname}]!\nok attack {target_hash}\n"
        )
    } else if struck.is_none() {
        format!("miss {target_hash}\nok attack {target_hash}\n")
    } else {
        format!(
            "hit {target_hash} {dmg} {thp} {thp_max}\nmsg Bạn đã tấn công [{tname}] gây {dmg} sát thương!\nok attack {target_hash}\n"
        )
    }
}

fn command(line: &str, account: &mut Option<String>, session_id: u64, world: &World) -> String {
    let mut parts = line.split_whitespace();
    let Some(verb) = parts.next() else {
        return "fail empty\n".to_string();
    };
    match verb {
        "login" => {
            let Some(name) = parts.next() else {
                return "fail login <account> <password>\n".to_string();
            };
            let Some(password) = parts.next() else {
                return "fail login <account> <password>\n".to_string();
            };
            let acct_key = name.trim().to_ascii_lowercase();
            if acct_key.is_empty() {
                return "fail login <account> <password>\n".to_string();
            }

            if let Some(goddess) = &world.goddess {
                match goddess.auth_account(&acct_key, password) {
                    Ok((created, _roles)) => {
                        let mut accounts = world.accounts.lock().expect("accounts");
                        let entry = accounts.entry(acct_key.clone()).or_insert_with(|| Account {
                            password: password.to_string(),
                            role: None,
                            active_session: Some(session_id),
                        });
                        entry.password = password.to_string();
                        entry.active_session = Some(session_id);
                        *account = Some(acct_key);
                        return if created { "ok new\n".to_string() } else { "ok\n".to_string() };
                    }
                    Err(ClientError::Remote { code, .. }) => {
                        return format!("fail {code}\n");
                    }
                    Err(ClientError::Transport(err)) => {
                        eprintln!("goddess auth fallback to RAM ({err})");
                    }
                }
            }

            let mut accounts = world.accounts.lock().expect("accounts");
            match accounts.get_mut(&acct_key) {
                Some(existing) if existing.password != password => "fail password\n".to_string(),
                Some(existing) => {
                    existing.active_session = Some(session_id);
                    *account = Some(acct_key);
                    "ok\n".to_string()
                }
                None => {
                    accounts.insert(
                        acct_key.clone(),
                        Account {
                            password: password.to_string(),
                            role: None,
                            active_session: Some(session_id),
                        },
                    );
                    *account = Some(acct_key);
                    "ok new\n".to_string()
                }
            }
        }
        "roles" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if let Some(goddess) = &world.goddess {
                if let Ok(list) = goddess.get_role_list(&name) {
                    let mut out = String::new();
                    for r in &list {
                        let fac = if r.faction.is_empty() {
                            "none".to_string()
                        } else {
                            r.faction.replace(' ', "_")
                        };
                        out.push_str(&format!(
                            "role {} {} {} {} {}\n",
                            r.name, r.series, r.level, r.world, fac
                        ));
                    }
                    out.push_str(&format!("ok roles {}\n", list.len()));
                    return out;
                }
            }
            let accounts = world.accounts.lock().expect("accounts");
            if let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) {
                let fac = if role.stats.faction.is_empty() {
                    "none".to_string()
                } else {
                    role.stats.faction.replace(' ', "_")
                };
                format!(
                    "role {} {} {} {} {}\nok roles 1\n",
                    role.name, role.stats.series, role.stats.level, role.world, fac
                )
            } else {
                "ok roles 0\n".to_string()
            }
        }
        "token" => {
            let Some(ticket) = parts.next() else {
                return "fail invalid_token\n".to_string();
            };
            let pending = {
                let mut tickets = world.tickets.lock().expect("tickets");
                let now = Instant::now();
                tickets.retain(|_, t| t.expires_at > now);
                tickets.remove(ticket)
            };
            let Some(pending) = pending else {
                return "fail invalid_token\n".to_string();
            };
            let acct_key = pending.account.trim().to_ascii_lowercase();
            let reply = enter_role(world, &acct_key, &pending.role, session_id);
            if reply.starts_with("ok ") {
                *account = Some(acct_key);
            }
            reply
        }
        "enter" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(role_name) = parts.next() else {
                return "fail enter <role name>\n".to_string();
            };
            enter_role(world, &name, role_name, session_id)
        }
        "save" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if world.save_tx.is_none() {
                return "fail goddess_offline\n".to_string();
            }
            let data = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                role.to_role_data(&name)
            };
            match save_role_sync(world, data, false) {
                Ok(()) => "msg Đã lưu dữ liệu nhân vật!\nok save\n".to_string(),
                Err(err) => format!("fail save {}\n", clean_line(&err)),
            }
        }
        // move <x> <y> [stand|walk|run]
        "move" => {
            let (Some(name), Some(x), Some(y)) = (
                account.clone(),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
            ) else {
                return "fail move <x> <y> [stand|walk|run]\n".to_string();
            };
            let req_state = parts.next().map(MoveState::parse).unwrap_or(MoveState::Stand);
            let req_dir = parts.next().and_then(|v| v.parse::<u8>().ok()).map(|d| d.min(7));
            let (prev_fight, trap_vpath): (i32, Option<String>) = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                if role.is_movement_locked() {
                    // The client still reports its position while a window is open.
                    role.stats.move_state = MoveState::Stand;
                    let reply = if (x, y) == (role.x, role.y) { "ok move" } else { "fail blocked" };
                    return format!("{reply} {} {}\n", role.x, role.y);
                }
                // Anti-cheat: cap effective movement speed by wall-clock time budget.
                // Uses scene units (screen Y scaled by 0.5). Generous slack preserves
                // legitimate client interpolation/jump packets.
                let now_instant = Instant::now();
                let budget_ms = role
                    .last_move_at
                    .map(|t| now_instant.duration_since(t).as_millis().min(5000) as f64)
                    .unwrap_or(1000.0);
                let dist_scene = scene_dist(role.x, role.y, x, y);
                let max_scene = 260.0 + 0.42 * budget_ms;
                if dist_scene > max_scene {
                    role.last_move_at = Some(now_instant);
                    return format!("fail speed_hack {} {}\n", role.x, role.y);
                }
                role.last_move_at = Some(now_instant);
                let prev_fight = role.stats.fight_state;
                role.stats.move_state =
                    if req_state == MoveState::Run && role.stats.fight_state != 0 && role.stats.stamina <= 0 {
                        MoveState::Walk
                    } else {
                        req_state
                    };
                // A region with no file is empty: treat it as blocked. Inside
                // a loaded region check both obstacle kind and half-diagonal shape.
                let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(x, y);
                let free = world
                    .obstacles
                    .get(&(role.world, rx, ry))
                    .is_some_and(|g| !jx_data::is_blocked_at(g, cell, dx, dy));
                if !free || (x - role.x).abs() > 1200 || (y - role.y).abs() > 2400 {
                    return format!("fail blocked {} {}\n", role.x, role.y);
                }
                let old_x = role.x;
                let old_y = role.y;
                role.x = x;
                role.y = y;
                if let Some(d) = req_dir {
                    role.dir = d;
                } else if x != old_x || y != old_y {
                    role.dir = dir8_from_delta((x - old_x) as f32, (y - old_y) as f32 * 0.5);
                }

                let has_safe_zone = world.safe_zones.contains_key(&role.world);
                let steps = ((x - old_x).abs().max((y - old_y).abs()) / 16).max(1);
                let mut hit_trap: Option<u32> = None;
                for i in 0..=steps {
                    let sx = old_x + (x - old_x) * i / steps;
                    let sy = old_y + (y - old_y) * i / steps;
                    if let Some(&tid) = world.traps.get(&(role.world, sx.div_euclid(32), sy.div_euclid(32))) {
                        if has_safe_zone && world.toggle_gate_tids.contains(&tid) {
                            continue;
                        }
                        hit_trap = Some(tid);
                        break;
                    }
                }
                // Many indoor doorway traps (e.g. Wudu Zongzhai, Shaolin halls) sit on
                // obstacle-blocked threshold cells; trigger them when the player walks up adjacent.
                if hit_trap.is_none() && (x != old_x || y != old_y) {
                    let gx = x.div_euclid(32);
                    let gy = y.div_euclid(32);
                    'adj: for (dx, dy) in [
                        (-1, 0), (1, 0), (0, -1), (0, 1),
                        (-1, -1), (1, -1), (-1, 1), (1, 1),
                    ] {
                        let nx = gx + dx;
                        let ny = gy + dy;
                        let Some(&tid) = world.traps.get(&(role.world, nx, ny)) else {
                            continue;
                        };
                        if has_safe_zone && world.toggle_gate_tids.contains(&tid) {
                            continue;
                        }
                        let ((nrx, nry), ncell) = jx_data::locate(nx * 32 + 16, ny * 32 + 16);
                        let is_blocked_trap = world
                            .obstacles
                            .get(&(role.world, nrx, nry))
                            .is_none_or(|g| jx_data::is_blocked(g, ncell));
                        if is_blocked_trap {
                            hit_trap = Some(tid);
                            break 'adj;
                        }
                    }
                }
                let vpath = if let Some(tid) = hit_trap {
                    if tid != role.last_trap_id {
                        role.last_trap_id = tid;
                        world.trap_scripts.get(&tid).cloned()
                    } else {
                        None
                    }
                } else {
                    role.last_trap_id = 0;
                    None
                };
                (prev_fight, vpath)
            };

            let trap_result = trap_vpath
                .as_ref()
                .and_then(|vp| run_role_script(world, &name, vp, "main").ok());

            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            let mut tr_prev_world = role.world;
            let mut tr_prev_fight = role.stats.fight_state;
            if let Some((outcome, snap)) = trap_result {
                tr_prev_world = role.world;
                tr_prev_fight = role.stats.fight_state;
                let keep_move = role.stats.move_state;
                role.world = snap.world;
                role.x = snap.x;
                role.y = snap.y;
                role.stats = snap.stats;
                role.stats.move_state = keep_move;
                if outcome.warped.is_some() {
                    role.last_trap_id = 0;
                }
                for m in outcome.messages {
                    out.push_str(&format!("msg {}\n", clean_line(&m)));
                }
                if let Some((w, mut wx, mut wy)) = outcome.warped {
                    if wx == 0 && wy == 0 {
                        let (rw, rx, ry) = world.resolve_revive_pos(w, role.stats.rev_pos.1, 53);
                        role.world = rw;
                        role.x = rx;
                        role.y = ry;
                        wx = rx;
                        wy = ry;
                    }
                    out.push_str(&format!("warp {w} {wx} {wy}\n"));
                    out.push_str(&world.quest_guide.protocol_lines(role.world, &role.stats));
                }
            }
            let _ = sync_world_transition_fight_state(&world.safe_zones, tr_prev_world, tr_prev_fight, role);
            if role.stats.fight_state != 0 {
                role.open_ktc = false;
            }
            if role.open_box_at.is_some() && !role.is_near_open_box() {
                role.open_box_at = None;
            }
            if role.open_shop_at.is_some() && !role.is_near_open_shop() {
                role.open_shop_at = None;
                role.open_shop_id = 0;
            }
            if role.stats.fight_state != prev_fight {
                if role.stats.fight_state != 0 {
                    out.push_str("msg Bạn đã rời khu an toàn trong thành (Chiến đấu — chạy sẽ tiêu hao thể lực).\n");
                } else {
                    out.push_str("msg Bạn đã vào khu an toàn trong thành (Phi chiến đấu — không thể chiến đấu, chạy không tốn thể lực).\n");
                }
            }
            let fx = role.x;
            let fy = role.y;
            let fworld = role.world;
            let fdir = role.dir;
            let fstate = match role.stats.move_state {
                MoveState::Run => "run",
                MoveState::Walk => "walk",
                MoveState::Sit => "sit",
                MoveState::Stand => "stand",
            };
            let feff_rs = role.stats.run_speed + if role.stats.horse { 6 } else { 0 };
            out.push_str(&role.stats.stat_line(&world.player_tables));
            role.stat_dirty = false;
            flush_pending(role, &world.player_tables, &mut out);
            out.push_str(&format!("ok move {fx} {fy}\n"));
            let self_hash = crate::team::fnv1a(&name);
            let push_line = format!("pmove {self_hash} {fx} {fy} {fstate} {feff_rs} {fdir}\n");
            let mut accounts = accounts;
            let _ = &mut accounts;
            push_to_world_others_locked(&accounts, world, &name, fworld, &push_line);
            out
        }
        "stats" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            role.stat_dirty = false;
            format!(
                "{}{}ok stats\n",
                role.stats.stat_line(&world.player_tables),
                role.stats.lead_line(&world.player_tables)
            )
        }
        "skills" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            format!("{}ok skills\n", role.stats.skill_lines(&world.player_tables))
        }
        "quests" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            format!(
                "{}ok quests\n",
                world.quest_guide.protocol_lines(role.world, &role.stats)
            )
        }
        "ladder" => {
            if account.is_none() {
                return "fail login first\n".to_string();
            }
            let Some(id) = parts.next().and_then(|v| v.parse().ok()).filter(|id| (1..=LADDER_COUNT).contains(id)) else {
                return "fail ladder <id>\n".to_string();
            };
            format!("{}ok ladder\n", ladder_lines(&world.ladder.lock().expect("ladder"), id))
        }
        "addstat" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(kind) = parts.next().and_then(StatKind::parse) else {
                return "fail addstat <str|dex|vit|eng> [amount]\n".to_string();
            };
            let amount = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(1);
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                match role.stats.add_stat(kind, amount, &world.player_tables) {
                    Ok(()) => format!("{}ok addstat\n", role.stats.stat_line(&world.player_tables)),
                    Err(reason) => return format!("fail {reason}\n"),
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "addskill" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(skill_id) = parts.next().and_then(|v| v.parse::<u16>().ok()) else {
                return "fail addskill <id>\n".to_string();
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                match role.stats.add_skill(skill_id, &world.player_tables) {
                    Ok(_) => format!(
                        "{}{}ok addskill {skill_id}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.skill_lines(&world.player_tables)
                    ),
                    Err(reason) => return format!("fail {reason}\n"),
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "pk" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let arg = parts.next().and_then(|v| v.parse::<u8>().ok());
            let now_secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let (out, pworld, pnext) = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let cur = role.stats.pk_mode;
                let next = match arg {
                    Some(m) if m <= 2 => m,
                    _ => (cur + 1) % 3,
                };
                if cur != 0 && next == 0 && role.stats.fight_state != 0 {
                    if let Some(switched_at) = role.pk_switch_at {
                        let elapsed = now_secs.saturating_sub(switched_at);
                        if elapsed < 180 {
                            let remain = 180 - elapsed;
                            return format!(
                                "msg Cần chờ thêm {remain} giây nữa mới có thể chuyển về Luyện công ở khu vực chiến đấu!\nfail pk_cooldown {remain}\n"
                            );
                        }
                    }
                }
                if cur == 0 && next != 0 {
                    role.pk_switch_at = Some(now_secs);
                } else if next == 0 {
                    role.pk_switch_at = None;
                }
                role.stats.pk_mode = next;
                role.stat_dirty = false;
                let label = match next {
                    0 => "Luyện công",
                    1 => "Chiến đấu",
                    _ => "Đồ sát",
                };
                (
                    format!(
                        "msg Đã chuyển sang chế độ {label}.\n{}ok pk {next}\n",
                        role.stats.stat_line(&world.player_tables)
                    ),
                    role.world,
                    next,
                )
            };
            let self_hash = crate::team::fnv1a(&name);
            push_to_world_others(world, &name, pworld, &format!("ppk {self_hash} {pnext}\n"));
            save_account_snapshot(world, &name);
            out
        }
        "pk_revenge" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(hash) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail pk_revenge <player_id>\n".to_string();
            };
            let now = world.frames.load(Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            let aim = accounts
                .iter()
                .find(|(k, a)| a.role.is_some() && crate::team::fnv1a(k) == hash)
                .map(|(k, _)| k.clone())
                .unwrap_or_default();
            if let Err(msg) = crate::pk::open_revenge(&mut accounts, &name, &aim, now) {
                return format!("msg {msg}\nfail pk_revenge\n");
            }
            let mut out = String::new();
            if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                flush_pending(role, &world.player_tables, &mut out);
            }
            out.push_str("ok pk_revenge\n");
            out
        }
        "addexp" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let amount = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(100);
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                role.stats.cash = role.stats.cash.saturating_add(50);
                let levels = role.stats.add_exp(amount, &world.player_tables);
                format!(
                    "{}{}ok addexp {levels}\n",
                    role.stats.stat_line(&world.player_tables),
                    world.quest_guide.protocol_lines(role.world, &role.stats)
                )
            };
            save_account_snapshot(world, &name);
            reply
        }
        // jump <tx> <ty> [skill_id]  (210 Khinh Công, 710 Mê Ảnh Tung, 40 Đoạn Hồn Thích)
        "jump" => {
            let (Some(name), Some(tx), Some(ty)) = (
                account.clone(),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
            ) else {
                return "fail jump <tx> <ty>\n".to_string();
            };
            let skill_id = parts
                .next()
                .and_then(|v| v.parse::<u16>().ok())
                .filter(|&id| matches!(id, 210 | 710 | 40))
                .unwrap_or(210);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if role.stats.is_dead() {
                return "fail player_dead\n".to_string();
            }
            if role.is_movement_locked() {
                return format!("fail blocked {} {}\n", role.x, role.y);
            }
            if role.stats.have_magic(skill_id) < 1 {
                return "fail skill_not_learned\n".to_string();
            }
            if let Some(d) = world.player_tables.skill_def(skill_id) {
                if let Err(err_msg) = d.check_horse(role.stats.horse) {
                    return format!("msg {err_msg}\nfail horse_limit\n");
                }
            }
            let mana_cost = match skill_id {
                710 => 18,
                40 => 12,
                _ => 1,
            };
            if role.stats.mana < mana_cost {
                return "fail no_mana\n".to_string();
            }
            let Some((lx, ly)) = compute_jump_pos(
                &world.obstacles,
                &world.traps,
                &world.toggle_gate_tids,
                role.world,
                role.x,
                role.y,
                tx,
                ty,
            ) else {
                return format!("fail blocked {} {}\n", role.x, role.y);
            };
            let sx = role.x;
            let sy = role.y;
            let fworld = role.world;
            role.stats.mana -= mana_cost;
            if role.stats.move_state == MoveState::Sit {
                role.stats.move_state = MoveState::Stand;
            }
            role.x = lx;
            role.y = ly;
            let dx = (lx - sx) as f32;
            let dy_s = (ly - sy) as f32 * 0.5;
            let dist = ((lx - sx) as f32).hypot((ly - sy) as f32);
            let dir = dir8_from_delta(dx, dy_s);
            role.dir = dir;
            let (dur_ms, peak_h) = if skill_id == 710 {
                (((dist / 2600.0).clamp(0.08, 0.14) * 1000.0) as u32, 0)
            } else {
                (
                    ((dist / (12.0 * 18.0)).clamp(0.28, 0.72) * 1000.0) as u32,
                    (dist * 0.24).clamp(26.0, 92.0) as i32,
                )
            };
            let mut out = String::new();
            if let Some(zone_msg) = sync_zone_fight_state(&world.safe_zones, role) {
                out.push_str(&format!("msg {zone_msg}\n"));
            }
            out.push_str(&role.stats.stat_line(&world.player_tables));
            role.stat_dirty = false;
            flush_pending(role, &world.player_tables, &mut out);
            out.push_str(&format!("ok jump {lx} {ly}\n"));
            let self_hash = crate::team::fnv1a(&name);
            let push_line = format!("pjump {self_hash} {sx} {sy} {lx} {ly} {dur_ms} {peak_h} {dir}\n");
            push_to_world_others_locked(&accounts, world, &name, fworld, &push_line);
            out
        }
        // talk <npc_id>
        "talk" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(npc_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail talk <npc_id>\n".to_string();
            };
            let script = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                let npcs = world.npcs.lock().expect("npcs");
                let Some(npc) = npcs.iter().find(|n| n.id == npc_id && n.world == role.world) else {
                    return "fail no_npc\n".to_string();
                };
                if npc.kind != 3 {
                    return "fail not_talker\n".to_string();
                }
                if scene_dist(npc.x, npc.y, role.x, role.y) > 400.0 {
                    return "fail too_far\n".to_string();
                }
                if npc.script.is_empty() {
                    let greeting = format!("{} : Xin chào thiếu hiệp! Chúc hành tẩu giang hồ bình an.", npc.name);
                    return format!(
                        "dlg_text {}\ndlg_opt 0 Xác nhận\ndlg_end\nok talk\n",
                        escape_dlg_text(&greeting)
                    );
                }
                npc.script.clone()
            };
            let (outcome, snap) = match run_role_script(world, &name, &script, "main") {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let prev_world = role.world;
                let prev_fight = role.stats.fight_state;
                role.world = snap.world;
                role.x = snap.x;
                role.y = snap.y;
                role.stats = snap.stats;
                let _ = sync_world_transition_fight_state(&world.safe_zones, prev_world, prev_fight, role);
                let mut out = String::new();
                emit_script_outcome(
                    script,
                    outcome,
                    role,
                    &world.player_tables,
                    &world.quest_guide,
                    &world.item_catalog,
                    &world.next_uid,
                    &mut out,
                );
                out.push_str("ok talk\n");
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        // useobj <obj_id>
        "useobj" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(obj_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail useobj <obj_id>\n".to_string();
            };
            let script = {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                let Some(obj) = world.map_objs.iter().find(|o| o.id == obj_id && o.world == role.world) else {
                    return "fail no_obj\n".to_string();
                };
                if scene_dist(obj.x, obj.y, role.x, role.y) > 400.0 {
                    return "fail too_far\n".to_string();
                }
                if obj.script.is_empty() {
                    return "ok useobj\n".to_string();
                }
                obj.script.clone()
            };
            let (outcome, snap) = match run_role_script(world, &name, &script, "main") {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let prev_world = role.world;
                let prev_fight = role.stats.fight_state;
                role.world = snap.world;
                role.x = snap.x;
                role.y = snap.y;
                role.stats = snap.stats;
                let _ = sync_world_transition_fight_state(&world.safe_zones, prev_world, prev_fight, role);
                let mut out = String::new();
                emit_script_outcome(
                    script,
                    outcome,
                    role,
                    &world.player_tables,
                    &world.quest_guide,
                    &world.item_catalog,
                    &world.next_uid,
                    &mut out,
                );
                out.push_str("ok useobj\n");
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        // choose <idx>
        "choose" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(idx) = parts.next().and_then(|v| v.parse::<usize>().ok()) else {
                return "fail choose <idx>\n".to_string();
            };
            let action = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(record) = accounts.get_mut(&name) else {
                    return "fail enter first\n".to_string();
                };
                let active = record.active_session == Some(session_id);
                let Some(role) = record.role.as_mut() else {
                    return "fail enter first\n".to_string();
                };
                match role.dialog.take() {
                    None | Some(ActiveDialog::AdminCardNumber(_)) => return "dlg_close\nok choose\n".to_string(),
                    Some(ActiveDialog::AdminCard(dialog)) => {
                        if !active {
                            role.dialog = Some(ActiveDialog::AdminCard(dialog));
                            return "dlg_close\nfail admin_card_denied\n".into();
                        }
                        let (reply, changed) = crate::admin_card::choose(role, world, &name, dialog, idx);
                        drop(accounts);
                        if changed {
                            save_account_snapshot(world, &name);
                        }
                        return reply;
                    }
                    Some(ActiveDialog::Talk {
                        script,
                        pages,
                        cursor,
                        callback,
                    }) => {
                        if cursor + 1 < pages.len() {
                            let next_cur = cursor + 1;
                            let text = pages[next_cur].clone();
                            let opt_label = if next_cur + 1 >= pages.len() && callback.is_empty() {
                                "Xác nhận"
                            } else {
                                "Tiếp tục đối thoại"
                            };
                            role.dialog = Some(ActiveDialog::Talk {
                                script,
                                pages,
                                cursor: next_cur,
                                callback,
                            });
                            return format!(
                                "dlg_text {}\ndlg_opt 0 {opt_label}\ndlg_end\nok choose\n",
                                escape_dlg_text(&text)
                            );
                        } else if !callback.is_empty() {
                            Some((script, callback))
                        } else {
                            None
                        }
                    }
                    Some(ActiveDialog::Select { script, options }) => {
                        if let Some((_, cb)) = options.get(idx) {
                            if !cb.is_empty() {
                                Some((script, cb.clone()))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    }
                }
            };
            let Some((script, cb)) = action else {
                return "dlg_close\nok choose\n".to_string();
            };
            let (outcome, snap) = match run_role_script_arg(world, &name, &script, &cb, idx as i64) {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let prev_world = role.world;
                let prev_fight = role.stats.fight_state;
                role.world = snap.world;
                role.x = snap.x;
                role.y = snap.y;
                role.stats = snap.stats;
                let _ = sync_world_transition_fight_state(&world.safe_zones, prev_world, prev_fight, role);
                let mut out = String::new();
                emit_script_outcome(
                    script,
                    outcome,
                    role,
                    &world.player_tables,
                    &world.quest_guide,
                    &world.item_catalog,
                    &world.next_uid,
                    &mut out,
                );
                out.push_str("ok choose\n");
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        // attack <npc_id> [skill_id]
        "cast" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(skill_id) = parts.next().and_then(|v| v.parse::<u16>().ok()) else {
                return "fail cast <skill_id>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if role.stats.is_dead() {
                return "fail player_dead\n".to_string();
            }
            if role.stats.have_magic(skill_id) < 1 {
                return "fail skill_not_learned\n".to_string();
            }
            let lv = role.stats.effective_skill_level(skill_id, &world.player_tables);
            let sdef = world.player_tables.skill_def(skill_id);
            if let Some(d) = sdef {
                if let Err(err_msg) = d.check_horse(role.stats.horse) {
                    return format!("msg {err_msg}\nfail horse_limit\n");
                }
                if let Err(req_wp) = d.check_weapon(role.stats.equipped_weapon_code()) {
                    return format!(
                        "msg Kỹ năng này yêu cầu vũ khí: {req_wp}! Hãy mở Hành trang [I] để đổi vũ khí.\nfail wrong_weapon\n"
                    );
                }
            }
            let mana_cost = sdef.map(|d| d.mana_cost(lv)).unwrap_or(6);
            if role.stats.mana < mana_cost {
                return "fail no_mana\n".to_string();
            }
            let is_aura = sdef.is_some_and(|d| d.is_aura);
            let is_ring_aoe = !is_aura && sdef.is_some_and(|d| d.missles_form == 3 && d.target_enemy);
            if is_ring_aoe {
                let d = sdef.unwrap();
                let now_instant = Instant::now();
                let min_interval_ms = (role
                    .stats
                    .attack_interval_ms(&world.player_tables, skill_id)
                    * 85
                    / 100)
                    .max(150);
                if let Some(last) = role.last_attack_at {
                    if now_instant.duration_since(last).as_millis() < min_interval_ms {
                        return "fail too_fast\n".to_string();
                    }
                }
                role.last_attack_at = Some(now_instant);
                let now = world.frames.load(Ordering::Relaxed);
                let prev_temps = [
                    role.stats.task_temps.get(&28).copied().unwrap_or(0),
                    role.stats.task_temps.get(&29).copied().unwrap_or(0),
                    role.stats.task_temps.get(&30).copied().unwrap_or(0),
                ];
                let (cx, cy, cworld, cdir) = (role.x, role.y, role.world, role.dir);
                let cdur = role
                    .stats
                    .attack_interval_ms(&world.player_tables, skill_id)
                    .clamp(180, 1200) as u32;
                let player_ar = role.stats.attack_rating();
                let seed = now ^ ((skill_id as u64) << 12) ^ (cx as u64);
                let base_dmg = damage_roll(role.stats.damage_min(), role.stats.damage_max(), seed ^ 0xA55A);
                let eval_dmg = {
                    let root = world.root.lock().expect("root");
                    let boosted = role.stats.skills_with_equip_bonus(&world.player_tables);
                    let mut ev = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_energy(
                        &root,
                        Some(&world.player_tables),
                        &boosted,
                        sdef,
                        skill_id,
                        base_dmg,
                        lv,
                        role.stats.energy,
                        seed ^ 0x5A5A,
                    );
                    role.stats.snapshot_equip_elem_damage(&mut ev);
                    ev
                };
                let phys_base = eval_dmg.phys_dmg;
                let elem_base = eval_dmg.elem_dmg;
                let elem = eval_dmg.elem;
                let uses_ar = d.is_use_ar;

                role.stats.mana -= mana_cost;
                if role.stats.move_state == MoveState::Sit {
                    role.stats.move_state = MoveState::Stand;
                }
                role.last_combat_tick = now;
                role.stat_dirty = true;

                spawn_ring_missiles(
                    world,
                    &name,
                    cworld,
                    skill_id,
                    cx,
                    cy,
                    lv,
                    d,
                    player_ar,
                    seed,
                    uses_ar,
                    phys_base,
                    elem_base,
                    elem,
                    &eval_dmg,
                    prev_temps,
                    now,
                );

                let mut out = String::new();
                flush_pending(role, &world.player_tables, &mut out);
                out.push_str(&format!(
                    "{}ok cast {skill_id}\n",
                    role.stats.stat_line(&world.player_tables)
                ));
                let caster_hash = crate::team::fnv1a(&name);
                let aact = action_kind_for_skill(&world.player_tables, skill_id);
                let cast_line =
                    format!("pcast {caster_hash} {aact} {cdir} {skill_id} {cdur} {cx} {cy} {cx} {cy}\n");
                push_to_world_others_locked(&accounts, world, "", cworld, &cast_line);
                drop(accounts);
                return out;
            }
            let msg = if is_aura {
                if role.active_aura.is_some_and(|(aid, _)| aid == skill_id) {
                    role.active_aura = Some((skill_id, lv));
                    "Vòng sáng hỗ trợ đang bật!".to_string()
                } else {
                    role.stats.mana -= mana_cost;
                if let Some((new_lv, true)) = role.stats.add_skill_exp(skill_id, 1, &world.player_tables) {
                    role.pending_msgs
                        .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
                    role.stat_dirty = true;
                }
                    role.active_aura = Some((skill_id, lv));
                    "Đã bật vòng sáng hỗ trợ!".to_string()
                }
            } else {
                role.stats.mana -= mana_cost;
                if let Some((new_lv, true)) = role.stats.add_skill_exp(skill_id, 1, &world.player_tables) {
                    role.pending_msgs
                        .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
                    role.stat_dirty = true;
                }
                match skill_id {
                    // Heal / Restore HP+MP (Từ Hàng Phổ Độ, Băng Tâm Thiện Duyên, Phổ Độ Chúng Sinh, Mộng Điệp, Bế Nguyệt Phất Trần)
                    93 | 269 | 332 | 712 => {
                        let heal = (role.stats.life_max * (20 + lv).min(55)) / 100;
                        role.stats.life = (role.stats.life + heal).min(role.stats.life_max);
                        format!("Thi triển võ công hồi phục +{heal} Sinh lực!")
                    }
                    89 => {
                        let mp_gain = (role.stats.mana_max * (20 + lv).min(50)) / 100;
                        role.stats.mana = (role.stats.mana + mp_gain).min(role.stats.mana_max);
                        format!("Thi triển Mộng Điệp hồi phục +{mp_gain} Nội lực!")
                    }
                    _ => {
                        let applied_lua_buff = if let Some(d) = sdef {
                            if d.skill_style == 2 && !d.lvl_set_script.is_empty() {
                                let norm = d.lvl_set_script.replace('/', "\\");
                                let root = world.root.lock().expect("root");
                                let attrs: HashMap<String, (i32, i32, i32)> =
                                    crate::lua_vm::eval_skill_script_attribs(
                                        &root,
                                        &norm,
                                        &d.lvl_settings,
                                        lv,
                                    )
                                    .into_iter()
                                    .collect();
                                let (bonus, frames) =
                                    crate::aura::extract_timed_bonus_from_attrs(&attrs);
                                if frames > 0 {
                                    role.stats.apply_skill_state(skill_id, lv, frames);
                                    if bonus != crate::player::AuraStateBonus::default() {
                                        role.stats.set_aura_bonus(skill_id, bonus);
                                        role.stats.recalc_equip_bonuses(&world.player_tables);
                                    }
                                    role.stat_dirty = true;
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if applied_lua_buff {
                            "Kích hoạt võ công hỗ trợ thành công!".to_string()
                        } else {
                            let hp_gain = (role.stats.life_max / 10).max(40);
                            role.stats.life = (role.stats.life + hp_gain).min(role.stats.life_max);
                            role.stats.stamina = role.stats.stamina_max;
                            "Kích hoạt võ công hỗ trợ thành công!".to_string()
                        }
                    }
                }
            };
            let (cx, cy, cworld, cdir, cdur) = (
                role.x,
                role.y,
                role.world,
                role.dir,
                role.stats
                    .attack_interval_ms(&world.player_tables, skill_id)
                    .clamp(220, 1200) as u32,
            );
            let out = format!(
                "msg {msg}\n{}ok cast {skill_id}\n",
                role.stats.stat_line(&world.player_tables)
            );
            let caster_hash = crate::team::fnv1a(&name);
            let cast_line = format!("pcast {caster_hash} magic {cdir} {skill_id} {cdur} {cx} {cy} {cx} {cy}\n");
            push_to_world_others_locked(&accounts, world, "", cworld, &cast_line);
            out
        }
        "aura" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let skill_id = parts.next().and_then(|v| v.parse::<u16>().ok()).unwrap_or(0);
            let now = world.frames.load(Ordering::Relaxed);
            let self_hash = crate::team::fnv1a(&name);
            let (reply, aworld, curse_line) = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if skill_id == 0 {
                    role.active_aura = None;
                    let ids = active_visual_state_ids(role, &world.player_tables, now);
                    ("ok aura 0\n".to_string(), role.world, format!("pcurse {self_hash} {}\n", format_curses_field(&ids)))
                } else if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                } else if role.stats.have_magic(skill_id) < 1 {
                    return "fail skill_not_learned\n".to_string();
                } else {
                    let sdef = world.player_tables.skill_def(skill_id);
                    if !sdef.is_some_and(|d| d.is_aura) {
                        role.active_aura = None;
                        let ids = active_visual_state_ids(role, &world.player_tables, now);
                        ("ok aura 0\n".to_string(), role.world, format!("pcurse {self_hash} {}\n", format_curses_field(&ids)))
                    } else {
                        let lv = role.stats.effective_skill_level(skill_id, &world.player_tables);
                        role.active_aura = Some((skill_id, lv));
                        let role_world = role.world;
                        let ids = active_visual_state_ids(role, &world.player_tables, now);
                        let _ = role;
                        {
                            let root = world.root.lock().expect("root");
                            crate::aura::apply_aura_buff_now(
                                &root,
                                &world.player_tables,
                                &mut accounts,
                                &name,
                                skill_id,
                                lv,
                            );
                        }
                        let stat_line = accounts
                            .get(&name)
                            .and_then(|a| a.role.as_ref())
                            .map(|r| r.stats.stat_line(&world.player_tables))
                            .unwrap_or_default();
                        (
                            format!("ok aura {skill_id}\n{stat_line}"),
                            role_world,
                            format!("pcurse {self_hash} {}\n", format_curses_field(&ids)),
                        )
                    }
                }
            };
            push_to_world_others(world, &name, aworld, &curse_line);
            reply
        }
        "attack" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(npc_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail attack <npc_id> [skill_id]\n".to_string();
            };
            let skill_id = parts.next().and_then(|v| v.parse::<u16>().ok()).unwrap_or(53);
            if skill_id == 210 {
                return "fail not_attack_skill\n".to_string();
            }
            let now = world.frames.load(Ordering::Relaxed);
            let is_npc = world
                .npcs
                .lock()
                .expect("npcs")
                .iter()
                .any(|n| n.id == npc_id);
            if !is_npc {
                return attack_player_target(world, &name, npc_id, skill_id, now);
            }

            enum CombatStep {
                Hit { dmg: i32, hp: i32, hp_max: i32 },
                Kill {
                    dmg: i32,
                    hp_max: i32,
                    ev: NpcDeathEvent,
                },
                Miss,
            }

            let mut splash_deaths: Vec<NpcDeathEvent> = Vec::new();
            let mut pending_cast_push: Option<(i32, String)> = None;
            let step = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                if role.stats.fight_state == 0 {
                    return "fail safe_zone\n".to_string();
                }
                // Anti-cheat: enforce JX1 AttackFrame/CastFrame cadence with 15% network jitter margin.
                let now_instant = Instant::now();
                let min_interval_ms = (role
                    .stats
                    .attack_interval_ms(&world.player_tables, skill_id)
                    * 85
                    / 100)
                    .max(150);
                if let Some(last) = role.last_attack_at {
                    if now_instant.duration_since(last).as_millis() < min_interval_ms {
                        return "fail too_fast\n".to_string();
                    }
                }
                role.last_attack_at = Some(now_instant);
                let prev_temps = [
                    role.stats.task_temps.get(&28).copied().unwrap_or(0),
                    role.stats.task_temps.get(&29).copied().unwrap_or(0),
                    role.stats.task_temps.get(&30).copied().unwrap_or(0),
                ];
                let skill_lv = if CharacterStats::is_basic_attack(skill_id) {
                    1
                } else {
                    if role.stats.have_magic(skill_id) < 1 {
                        return "fail skill_not_learned\n".to_string();
                    }
                    role.stats.effective_skill_level(skill_id, &world.player_tables)
                };
                let sdef = world.player_tables.skill_def(skill_id);
                if !CharacterStats::is_basic_attack(skill_id) {
                    if let Some(d) = sdef {
                        if d.skill_style == 3 {
                            return "msg Kỹ năng bị động chỉ hỗ trợ cộng điểm, không thể trực tiếp thi triển.\nfail passive_skill\n".to_string();
                        }
                        if d.is_aura {
                            return "msg Kỹ năng vòng sáng chỉ hỗ trợ, không thể dùng để tấn công trực tiếp.\nfail aura_skill\n".to_string();
                        }
                        if let Err(err_msg) = d.check_horse(role.stats.horse) {
                            return format!("msg {err_msg}\nfail horse_limit\n");
                        }
                        if let Err(req_wp) = d.check_weapon(role.stats.equipped_weapon_code()) {
                            return format!(
                                "msg Kỹ năng này yêu cầu vũ khí: {req_wp}! Hãy mở Hành trang [I] để đổi vũ khí.\nfail wrong_weapon\n"
                            );
                        }
                    }
                }
                let mana_cost = if CharacterStats::is_basic_attack(skill_id) {
                    0
                } else {
                    let root = world.root.lock().expect("root");
                    sdef.map(|d| d.mana_cost_at_level(&root, skill_lv)).unwrap_or(4)
                };
                if role.stats.mana < mana_cost {
                    return "fail no_mana\n".to_string();
                }
                let max_range = {
        let root = world.root.lock().expect("root");
        world.player_tables.skill_range_at_level(&root, skill_id, skill_lv) as f64 + 64.0
    };
                let aoe_radius = if CharacterStats::is_basic_attack(skill_id) {
                    0.0
                } else {
                    sdef.map(|d| d.aoe_radius()).unwrap_or(0.0)
                };
                let player_ar = role.stats.attack_rating();
                let seed = now ^ ((npc_id as u64) << 12) ^ (role.x as u64);
                let base_dmg = damage_roll(role.stats.damage_min(), role.stats.damage_max(), seed ^ 0xA55A);
                let eval_dmg = {
                    let root = world.root.lock().expect("root");
                    let boosted = role.stats.skills_with_equip_bonus(&world.player_tables);
                    let mut ev = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_energy(
                        &root,
                        Some(&world.player_tables),
                        &boosted,
                        sdef,
                        skill_id,
                        base_dmg,
                        skill_lv,
                        role.stats.energy,
                        seed ^ 0x5A5A,
                    );
                    role.stats.snapshot_equip_elem_damage(&mut ev);
                    ev
                };
                let phys_base = eval_dmg.phys_dmg;
                let elem_base = eval_dmg.elem_dmg;
                let elem = eval_dmg.elem;

                let mut npcs = world.npcs.lock().expect("npcs");
                let primary_idx = match npcs.iter().position(|n| n.id == npc_id && n.world == role.world) {
                    Some(idx) => idx,
                    None => {
                        drop(npcs);
                        return "fail no_npc\n".to_string();
                    }
                };
                if npcs[primary_idx].kind != 0 {
                    return "fail not_hostile\n".to_string();
                }
                if npcs[primary_idx].state.is_dead() {
                    return "fail dead\n".to_string();
                }
                let (tx, ty, tworld) = (npcs[primary_idx].x, npcs[primary_idx].y, npcs[primary_idx].world);
                let dist = scene_dist(tx, ty, role.x, role.y);
                if dist > max_range {
                    return "fail too_far\n".to_string();
                }
                let (ax, ay) = (role.x, role.y);
                let adir = if tx != ax || ty != ay {
                    dir8_from_delta((tx - ax) as f32, (ty - ay) as f32 * 0.5)
                } else {
                    role.dir
                };
                role.dir = adir;
                let adur_ms = role
                    .stats
                    .attack_interval_ms(&world.player_tables, skill_id)
                    .clamp(180, 1200) as u32;
                let aact = action_kind_for_skill(&world.player_tables, skill_id);
                let caster_hash = crate::team::fnv1a(&name);
                pending_cast_push = Some((
                    tworld,
                    format!("pcast {caster_hash} {aact} {adir} {skill_id} {adur_ms} {ax} {ay} {tx} {ty}\n"),
                ));

                role.stats.mana -= mana_cost;
                if role.stats.move_state == MoveState::Sit {
                    role.stats.move_state = MoveState::Stand;
                }
                role.last_combat_tick = now;

                // Target curse/debuff skills (bùa chú Ngũ Độc / Thiên Nhẫn / Côn Lôn):
                // Apply persistent timed debuffs in AOE around the target without direct damage or AR miss.
                if let Some(d) = sdef.filter(|d| d.is_curse()) {
                    let curse = {
                        let root = world.root.lock().expect("root");
                        d.evaluate_curse(&root, skill_id, skill_lv)
                    };
                    let curse_radius = aoe_radius.max(170.0);
                    {
                        let primary = &mut npcs[primary_idx];
                        primary.apply_curse(now, &curse);
                        if primary.aggro.is_none() {
                            primary.next_attack_tick = now + 8;
                            primary.aggro = Some(name.clone());
                        }
                    }
                    let mut affected = 0usize;
                    for (idx, other) in npcs.iter_mut().enumerate() {
                        if idx == primary_idx
                            || other.world != tworld
                            || other.kind != 0
                            || other.state.is_dead()
                        {
                            continue;
                        }
                        if scene_dist(other.x, other.y, tx, ty) > curse_radius {
                            continue;
                        }
                        other.apply_curse(now, &curse);
                        if other.aggro.is_none() {
                            other.next_attack_tick = now + 10;
                            other.aggro = Some(name.clone());
                        }
                        affected += 1;
                        if affected >= 12 {
                            break;
                        }
                    }
                    drop(npcs);
                    role.stat_dirty = true;
                    let mut out = String::new();
                    flush_pending(role, &world.player_tables, &mut out);
                    out.push_str(&format!("ok attack {npc_id}\n"));
                    drop(accounts);
                    if let Some((pw, pline)) = pending_cast_push {
                        push_to_world_others(world, "", pw, &pline);
                    }
                    return out;
                }

                // Mirrors `jx_linux_y`: only roll AttackRating when basic attack or `IsUseAR == 1`.
                let uses_ar = CharacterStats::is_basic_attack(skill_id)
                    || sdef.is_some_and(|d| d.is_use_ar);

                // Route moving missile skills (e.g. 357 Phi Long Tại Thiên, 359 Thiên Hạ Vô Cẩu)
                // through `spawn_skill_missiles` so every missile flies, homes, collides, and
                // triggers `CollideEvent` (e.g. 389 Long Chiến Ư Dã) independently.
                if let Some(d) = sdef.filter(|d| {
                    !CharacterStats::is_basic_attack(skill_id)
                        && d.child_skill_id > 0
                        && d.missle_move_kind != 0
                        && !d.client_send
                }) {
                    drop(npcs);
                    let resolved = {
                        let root = world.root.lock().expect("root");
                        d.resolved_at_level(&root, skill_lv)
                    };
                    let abrade_seed = now ^ ((npc_id as u64) << 12) ^ (role.x as u64) ^ 0x4142_5241;
                    let (abraded, notices) = role.stats.abrade_equipped(AbradeKind::Attack, abrade_seed);
                    if abraded {
                        role.inv_dirty = true;
                        role.pending_msgs.extend(notices);
                    }
                    role.stat_dirty = true;
                    let mut out = String::new();
                    flush_pending(role, &world.player_tables, &mut out);
                    out.push_str(&format!("ok attack {npc_id}\n"));
                    drop(accounts);
                    if let Some((pw, pline)) = pending_cast_push {
                        push_to_world_others(world, "", pw, &pline);
                    }
                    spawn_skill_missiles(
                        world,
                        &name,
                        tworld,
                        skill_id,
                        ax,
                        ay,
                        ax,
                        ay,
                        tx,
                        ty,
                        Some(npc_id),
                        skill_lv,
                        &resolved,
                        player_ar,
                        seed,
                        uses_ar,
                        phys_base,
                        elem_base,
                        elem,
                        &eval_dmg,
                        prev_temps,
                        0,
                        now,
                    );
                    return out;
                }

                let flight_frames = sdef
                    .map(|d| d.projectile_flight_frames(skill_id, dist))
                    .unwrap_or(0);
                if flight_frames > 0 {
                    drop(npcs);
                    let abrade_seed = now ^ ((npc_id as u64) << 12) ^ (role.x as u64) ^ 0x4142_5241;
                    let (abraded, notices) = role.stats.abrade_equipped(AbradeKind::Attack, abrade_seed);
                    if abraded {
                        role.inv_dirty = true;
                        role.pending_msgs.extend(notices);
                    }
                    role.stat_dirty = true;
                    let mut out = String::new();
                    flush_pending(role, &world.player_tables, &mut out);
                    out.push_str(&format!("ok attack {npc_id}\n"));
                    drop(accounts);
                    if let Some((pw, pline)) = pending_cast_push {
                        push_to_world_others(world, "", pw, &pline);
                    }
                    world.projectiles.lock().expect("projectiles").push(PendingProjectile {
                        acct: name,
                        world_id: tworld,
                        npc_id,
                        skill_lv,
                        impact_tick: now + flight_frames,
                        player_ar,
                        seed,
                        aoe_radius,
                        uses_ar,
                        phys_base,
                        elem_base,
                        elem,
                        eval_dmg,
                        prev_temps,
                    });
                    return out;
                }

                let _apply_elem = |target: &mut crate::combat::NpcInstance, base: i32| -> i32 {
                    apply_skill_element_effect(target, now, &name, skill_lv, &eval_dmg, elem, base)
                };

                let atk_key = crate::combat::party_key_from(
                    &world.teams.lock().expect("teams").leader_map(),
                    &name,
                )
                .to_string();
                let primary_step = {
                    let npc = &mut npcs[primary_idx];
                    let was_unaggroed = npc.aggro.is_none();
                    if !uses_ar || check_hit_target(player_ar, npc.def, eval_dmg.ignore_def, seed) {
                        let dmg = compute_npc_hit_damage(
                            npc,
                            now,
                            &name,
                            skill_lv,
                            &role.stats,
                            &eval_dmg,
                            phys_base,
                            elem_base,
                            elem,
                            seed ^ 0xC817,
                        );
                        if let Some(dsdef) = sdef {
                            let leveled = {
                                let root = world.root.lock().expect("root");
                                let gain = dsdef.skill_exp_gain_at_level(&root, skill_lv);
                                role.stats.add_skill_exp_with_root(
                                    skill_id,
                                    gain,
                                    &world.player_tables,
                                    &root,
                                )
                            };
                            if let Some((new_lv, true)) = leveled {
                                role.pending_msgs
                                    .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
                                role.stat_dirty = true;
                            }
                        }
                        npc.record_damage(&atk_key, dmg);
                        npc.hp = (npc.hp - dmg).max(0);
                        if npc.hp <= 0 {
                            npc.state = NpcState::Dead {
                                death_tick: now,
                                revive_at: now + npc.revive_ticks,
                            };
                            npc.aggro = None;
                            let damage_records = npc.death_calc_exp.take_entries();
                            let kill_step = CombatStep::Kill {
                                dmg,
                                hp_max: npc.hp_max,
                                ev: NpcDeathEvent {
                                    acct: name.clone(),
                                    npc_id: npc.id,
                                    exp: npc.exp,
                                    hp_max: npc.hp_max,
                                    npc_level: npc.level,
                                    npc_elite: npc.elite,
                                    npc_name: npc.name.clone(),
                                    npc_world: npc.world,
                                    npc_x: npc.x,
                                    npc_y: npc.y,
                                    has_drops: npc.has_drops,
                                    drop_rate_file: npc.drop_rate_file.clone(),
                                    treasure: npc.treasure,
                                    series: npc.series,
                                    script: npc.script.clone(),
                                    prev_temps,
                                    damage_records,
                                },
                            };
                            // Mirrors KNpc.cpp:1076 (`m_cGold.RecoverBackData()` on death)
                            npc.recover_gold_data();
                            kill_step
                        } else {
                            if !matches!(npc.state, NpcState::Attack { .. }) {
                                npc.try_do_hurt(now, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                            }
                            if was_unaggroed {
                                npc.next_attack_tick = now + 8;
                            }
                            npc.aggro = Some(name.clone());
                            CombatStep::Hit {
                                dmg,
                                hp: npc.hp,
                                hp_max: npc.hp_max,
                            }
                        }
                    } else {
                        if was_unaggroed {
                            npc.next_attack_tick = now + 8;
                        }
                        npc.aggro = Some(name.clone());
                        CombatStep::Miss
                    }
                };

                // AOE multi-target splash for area/multi-missile skills.
                // For radial ring skills (`MisslesForm == 3`), center the ring on the caster `(ax, ay)`
                // instead of the target `(tx, ty)`.
                if aoe_radius > 0.0 {
                    let is_ring = sdef.is_some_and(|d| d.missles_form == 3);
                    let (cx_aoe, cy_aoe) = if is_ring { (ax, ay) } else { (tx, ty) };
                    let max_splash = if is_ring { 16 } else { 6 };
                    let mut splash_count = 0usize;
                    let splash_phys = ((phys_base * 75) / 100).max(0);
                    let splash_elem = ((elem_base * 75) / 100).max(0);
                    for (idx, other) in npcs.iter_mut().enumerate() {
                        if idx == primary_idx
                            || other.world != tworld
                            || other.kind != 0
                            || other.state.is_dead()
                        {
                            continue;
                        }
                        if scene_dist(other.x, other.y, cx_aoe, cy_aoe) > aoe_radius {
                            continue;
                        }
                        let sdmg = compute_npc_hit_damage(
                            other,
                            now,
                            &name,
                            skill_lv,
                            &role.stats,
                            &eval_dmg,
                            splash_phys,
                            splash_elem,
                            elem,
                            seed ^ 0xC817 ^ (other.id as u64),
                        );
                        other.record_damage(&atk_key, sdmg);
                        other.hp = (other.hp - sdmg).max(0);
                        role.stats
                            .apply_steal(sdmg, eval_dmg.steal_life, eval_dmg.steal_mana);
                        if other.hp <= 0 {
                            other.state = NpcState::Dead {
                                death_tick: now,
                                revive_at: now + other.revive_ticks,
                            };
                            other.aggro = None;
                            let hp_max = other.hp_max;
                            let damage_records = other.death_calc_exp.take_entries();
                            splash_deaths.push(NpcDeathEvent {
                                acct: name.clone(),
                                npc_id: other.id,
                                exp: other.exp,
                                hp_max,
                                npc_level: other.level,
                                npc_elite: other.elite,
                                npc_name: other.name.clone(),
                                npc_world: other.world,
                                npc_x: other.x,
                                npc_y: other.y,
                                has_drops: other.has_drops,
                                drop_rate_file: other.drop_rate_file.clone(),
                                treasure: other.treasure,
                                series: other.series,
                                script: other.script.clone(),
                                prev_temps,
                                damage_records,
                            });
                            other.recover_gold_data();
                            role.pending_events
                                .push(format!("hit {} {} 0 {}", other.id, sdmg, hp_max));
                        } else {
                            if !matches!(other.state, NpcState::Attack { .. }) {
                                other.try_do_hurt(now, now ^ ((other.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                            }
                            if other.aggro.is_none() {
                                other.next_attack_tick = now + 10;
                            }
                            other.aggro = Some(name.clone());
                            role.pending_events.push(format!(
                                "hit {} {} {} {}",
                                other.id, sdmg, other.hp, other.hp_max
                            ));
                        }
                        splash_count += 1;
                        if splash_count >= max_splash {
                            break;
                        }
                    }
                }
                match &primary_step {
                    CombatStep::Hit { dmg, .. } | CombatStep::Kill { dmg, .. } => {
                        role.stats
                            .apply_steal(*dmg, eval_dmg.steal_life, eval_dmg.steal_mana);
                    }
                    CombatStep::Miss => {}
                }
                primary_step
            };

            if let Some((pw, pline)) = pending_cast_push {
                push_to_world_others(world, "", pw, &pline);
            }

            for sev in &splash_deaths {
                finalize_background_npc_death(world, now, sev);
            }

            let (death_msgs, death_skills_changed) = if let CombatStep::Kill { ref ev, .. } = step {
                run_ondeath_script(world, ev)
            } else {
                (Vec::new(), false)
            };

            let was_kill = matches!(step, CombatStep::Kill { .. });
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let exp_res = match &step {
                    CombatStep::Kill { ev, .. } => distribute_npc_death_exp(world, &mut accounts, ev),
                    _ => DeathExpResult::default(),
                };
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let mut out = String::new();
                match step {
                    CombatStep::Miss => {
                        out.push_str(&format!("miss {npc_id}\n"));
                    }
                    CombatStep::Hit { dmg, hp, hp_max } => {
                        out.push_str(&format!("hit {npc_id} {dmg} {hp} {hp_max}\n"));
                    }
                    CombatStep::Kill { dmg, hp_max, ev } => {
                        out.push_str(&format!("hit {npc_id} {dmg} 0 {hp_max}\n"));
                        apply_npc_death_rewards(
                            world,
                            now,
                            role,
                            &ev,
                            &exp_res,
                            death_msgs,
                            death_skills_changed,
                            &mut out,
                        );
                    }
                }
                let abrade_seed = now ^ ((npc_id as u64) << 12) ^ (role.x as u64) ^ 0x4142_5241;
                let (abraded, notices) = role.stats.abrade_equipped(AbradeKind::Attack, abrade_seed);
                if abraded {
                    role.inv_dirty = true;
                    role.pending_msgs.extend(notices);
                }
                role.stat_dirty = true;
                flush_pending(role, &world.player_tables, &mut out);
                out.push_str(&format!("ok attack {npc_id}\n"));
                out
            };
            if was_kill {
                save_account_snapshot(world, &name);
            }
            out
        }
        // npcs [x y rx [ry]]: server-authoritative 3x3 region sync (512x1024 per region, KSubWorld/KRegion).
        // Client-supplied coordinates and radius are ignored to prevent map-hack snooping.
        "npcs" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let now = world.frames.load(Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            flush_pending(role, &world.player_tables, &mut out);
            let role_world = role.world;
            let (cx, cy) = (role.x, role.y);
            let mut n = 0;
            {
                let npcs = world.npcs.lock().expect("npcs");
                for npc in npcs.iter() {
                    if npc.world == role_world
                        && npc.visible_at(now)
                        && in_sync_region(npc.x, npc.y, cx, cy)
                    {
                        let mut status_flags: u8 = 0;
                        if npc.poison_ticks > 0 {
                            status_flags |= 1;
                        }
                        if now < npc.slow_until {
                            status_flags |= 2;
                        }
                        if now < npc.stun_until {
                            status_flags |= 4;
                        }
                        let curse_ids = npc.active_curse_state_ids(now);
                        let status_field = if curse_ids.is_empty() {
                            status_flags.to_string()
                        } else {
                            let list = curse_ids
                                .iter()
                                .map(|id| id.to_string())
                                .collect::<Vec<_>>()
                                .join(",");
                            format!("{status_flags}:{list}")
                        };
                        out.push_str(&format!(
                            "npc {} {} {} {} {} {} {} {} {} {} {} {}\n",
                            npc.id,
                            npc.x,
                            npc.y,
                            npc.template,
                            npc.cur_frame,
                            npc.kind,
                            npc.level,
                            npc.hp,
                            npc.hp_max,
                            npc.state.protocol_name(),
                            status_field,
                            npc.name.replace(' ', "_")
                        ));
                        n += 1;
                    }
                }
            }
            {
                let ground = world.ground_items.lock().expect("ground_items");
                for g in ground.iter() {
                    if g.world == role_world && in_sync_region(g.x, g.y, cx, cy) {
                        out.push_str(&g.protocol_line());
                    }
                }
            }
            out.push_str("drops_end\n");
            for obj in &world.map_objs {
                if obj.world == role_world && in_sync_region(obj.x, obj.y, cx, cy) {
                    out.push_str(&format!(
                        "mapobj {} {} {} {} {} {}\n",
                        obj.id,
                        obj.x,
                        obj.y,
                        obj.data_id,
                        obj.dir,
                        obj.name.replace(' ', "_")
                    ));
                }
            }
            out.push_str("mapobjs_end\n");
            for (acct_name, acct) in accounts.iter() {
                if acct_name == &name {
                    continue;
                }
                let Some(other) = acct.role.as_ref() else {
                    continue;
                };
                if other.world != role_world
                    || other.stats.is_dead()
                    || !in_sync_region(other.x, other.y, cx, cy)
                {
                    continue;
                }
                let mut hash: u32 = 2166136261;
                for b in acct_name.as_bytes() {
                    hash ^= *b as u32;
                    hash = hash.wrapping_mul(16777619);
                }
                let mstate = if other.stats.is_dead() {
                    "dead"
                } else {
                    match other.stats.move_state {
                        MoveState::Run => "run",
                        MoveState::Walk => "walk",
                        MoveState::Sit => "sit",
                        MoveState::Stand => "stand",
                    }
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
                let hp_gold = other.stats.equipped[0].as_ref().map(|i| i.gold_id).unwrap_or(0);
                let ar_gold = other.stats.equipped[3].as_ref().map(|i| i.gold_id).unwrap_or(0);
                let wp_gold = other.stats.equipped[2].as_ref().map(|i| i.gold_id).unwrap_or(0);
                let eff_rs = other.stats.run_speed + if other.stats.horse { 6 } else { 0 };
                let has_gold = other
                    .stats
                    .equipped
                    .iter()
                    .flatten()
                    .any(|i| i.quality >= 2 && i.detail != 10);
                let camp = crate::pk::base_camp(&other.stats);
                let curse_ids = active_visual_state_ids(other, &world.player_tables, now);
                let curses_field = format_curses_field(&curse_ids);
                let sflags = role_status_flags(other, now);
                out.push_str(&format!(
                    "player {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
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
                    camp,
                    curses_field,
                    other.dir,
                    other.stats.pk_mode,
                    sflags,
                    hp_gold,
                    ar_gold,
                    wp_gold
                ));
            }
            out.push_str("players_end\n");
            out.push_str(&format!("ok npcs {n}\n"));
            out
        }
        "inv" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            format!("{}ok inv\n", role.stats.inv_lines())
        }
        "team_invite" | "team_reply" | "team_leave" | "team_dismiss" | "team_kick" | "team_captain"
        | "team_nearby" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            crate::team::command(world, &name, verb, &mut parts)
        }
        "trade" | "trade_accept" | "trade_decline" | "trade_offer" | "trade_remove"
        | "trade_cash" | "trade_lock" | "trade_unlock" | "trade_confirm" | "trade_unconfirm"
        | "trade_cancel" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let (reply, save_accts) = crate::trade::command(world, &name, verb, &mut parts);
            for acct in save_accts {
                save_account_snapshot(world, &acct);
            }
            reply
        }
        "pickup" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Không thể nhặt vật phẩm khi đang giao dịch!\nfail trading\n".to_string();
            }
            let Some(drop_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail pickup <drop_id>\n".to_string();
            };
            enum PickupStep {
                Done(String),
                RunScript {
                    picked_meta: (u32, i32, i32, i32, u64, Option<String>, u64, u64),
                    item: crate::item::ItemInstance,
                    script: String,
                },
            }
            let now = world.frames.load(Ordering::Relaxed);
            let step = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let picker_team = accounts
                    .get(&name)
                    .and_then(|a| a.role.as_ref())
                    .map(|r| r.team_id)
                    .unwrap_or(0);
                let (picker_world, picker_x, picker_y, picker_dead) = {
                    let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                        return "fail enter first\n".to_string();
                    };
                    (role.world, role.x, role.y, role.stats.is_dead())
                };
                if picker_dead {
                    return "fail player_dead\n".to_string();
                }
                let mut ground = world.ground_items.lock().expect("ground_items");
                let Some(pos) = ground.iter().position(|g| g.id == drop_id && g.world == picker_world) else {
                    return "fail no_drop\n".to_string();
                };
                // Verified against `jx_linux_y::KPlayer::ServerPickUpItem` (`0x080d1110`):
                // max pickup distance squared is 40000 (radius 200).
                let dx = (ground[pos].x - picker_x) as i64;
                let dy = (ground[pos].y - picker_y) as i64;
                if dx * dx + dy * dy > 40_000 {
                    return "fail too_far\n".to_string();
                }
                // Ownership protection window (`OBJ_BELONG_TIME = 600` frames):
                // only owner (and teammates, except for quest items) may pick up.
                if let Some(owner) = ground[pos].owner.as_deref() {
                    if now < ground[pos].belong_until && owner != name {
                        let is_quest = matches!(
                            &ground[pos].kind,
                            GroundKind::Item(it) if it.genre == crate::item::ITEM_GENRE_QUEST
                        );
                        let same_team = !is_quest
                            && picker_team > 0
                            && accounts
                                .get(owner)
                                .and_then(|a| a.role.as_ref())
                                .is_some_and(|r| r.team_id == picker_team);
                        if !same_team {
                            return "msg Vật phẩm này đang được bảo vệ cho chủ sở hữu!\nfail not_owner\n".to_string();
                        }
                    }
                }
                let role = accounts.get_mut(&name).and_then(|a| a.role.as_mut()).unwrap();
                let picked = ground.remove(pos);
                let mut out = String::new();
                match picked.kind {
                    GroundKind::Money(amt) => {
                        let Some(next_cash) = crate::trade::checked_add_cash(role.stats.cash, amt) else {
                            ground.insert(pos, picked);
                            return "msg Ngân lượng mang theo đã đầy!\nfail cash_overflow\n".to_string();
                        };
                        role.stats.cash = next_cash;
                        out.push_str(&format!("msg Nhặt được {amt} lượng bạc!\n"));
                        out.push_str(&role.stats.stat_line(&world.player_tables));
                        role.stat_dirty = false;
                        out.push_str(&format!("ok pickup {drop_id}\n"));
                        PickupStep::Done(out)
                    }
                    GroundKind::Item(item) => {
                        if let Some(script_vpath) = world
                            .item_catalog
                            .item_script(item.genre, item.detail, item.particular)
                        {
                            PickupStep::RunScript {
                                picked_meta: (
                                    picked.id,
                                    picked.world,
                                    picked.x,
                                    picked.y,
                                    picked.spawned_tick,
                                    picked.owner,
                                    picked.belong_until,
                                    picked.life_ticks,
                                ),
                                item,
                                script: script_vpath.to_string(),
                            }
                        } else {
                            let iname = item.name.clone();
                            match role.stats.add_to_bag(item) {
                                Ok(_) => {
                                    out.push_str(&format!("msg Nhặt được trang bị [{iname}]!\n"));
                                    out.push_str(&role.stats.inv_lines());
                                    out.push_str(&format!("ok pickup {drop_id}\n"));
                                    PickupStep::Done(out)
                                }
                                Err(item) => {
                                    ground.insert(
                                        pos,
                                        GroundItem {
                                            id: picked.id,
                                            world: picked.world,
                                            x: picked.x,
                                            y: picked.y,
                                            spawned_tick: picked.spawned_tick,
                                            owner: picked.owner,
                                            belong_until: picked.belong_until,
                                            life_ticks: picked.life_ticks,
                                            kind: GroundKind::Item(item),
                                        },
                                    );
                                    return "msg Hành trang không đủ chỗ trống!\nfail bag_full\n".to_string();
                                }
                            }
                        }
                    }
                }
            };
            let out = match step {
                PickupStep::Done(out) => out,
                PickupStep::RunScript {
                    picked_meta: (gid, gworld, gx, gy, gtick, gowner, gbelong, glife),
                    item,
                    script,
                } => {
                    let script_res = run_role_script_arg(world, &name, &script, "PickUp", item.uid as i64);
                    let mut out = String::new();
                    let (consumed, updated_stats) = match script_res {
                        Ok((outcome, snap)) => {
                            for m in &outcome.messages {
                                out.push_str(&format!("msg {}\n", clean_line(m)));
                            }
                            (outcome.return_int == Some(0), Some(snap.stats))
                        }
                        Err(_) => (false, None),
                    };
                    let mut accounts = world.accounts.lock().expect("accounts");
                    let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                        return "fail enter first\n".to_string();
                    };
                    if let Some(new_stats) = updated_stats {
                        role.stats = new_stats;
                    }
                    if consumed {
                        out.push_str(&format!("msg Nhặt được [{}]!\n", item.name));
                        out.push_str(&role.stats.stat_line(&world.player_tables));
                        role.stat_dirty = false;
                        out.push_str(&world.quest_guide.protocol_lines(role.world, &role.stats));
                    } else {
                        let iname = item.name.clone();
                        match role.stats.add_to_bag(item) {
                            Ok(_) => {
                                out.push_str(&format!("msg Nhặt được [{iname}]!\n"));
                                out.push_str(&role.stats.inv_lines());
                            }
                            Err(item) => {
                                let mut ground = world.ground_items.lock().expect("ground_items");
                                ground.push(GroundItem {
                                    id: gid,
                                    world: gworld,
                                    x: gx,
                                    y: gy,
                                    spawned_tick: gtick,
                                    owner: gowner,
                                    belong_until: gbelong,
                                    life_ticks: glife,
                                    kind: GroundKind::Item(item),
                                });
                                return "msg Hành trang không đủ chỗ trống!\nfail bag_full\n".to_string();
                            }
                        }
                    }
                    out.push_str(&format!("ok pickup {drop_id}\n"));
                    out
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "equip" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail equip <uid> [slot]\n".to_string();
            };
            let target_slot = parts.next().and_then(|v| v.parse::<usize>().ok());
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                match role.stats.equip_from_bag_slot(uid, target_slot, &world.player_tables) {
                    Ok(iname) => {
                        role.stat_dirty = false;
                        format!(
                            "msg Đã trang bị [{iname}]!\n{}{}ok equip {uid}\n",
                            role.stats.stat_line(&world.player_tables),
                            role.stats.inv_lines()
                        )
                    }
                    Err(reason) => return format!("fail {reason}\n"),
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "unequip" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(slot) = parts.next().and_then(|v| v.parse::<usize>().ok()) else {
                return "fail unequip <slot> [tab gx gy]\n".to_string();
            };
            let target = match parts.map(str::parse::<u8>).collect::<Result<Vec<_>, _>>().as_deref() {
                Ok([]) => None,
                Ok(&[tab, gx, gy]) => Some((tab, gx, gy)),
                _ => return "fail unequip <slot> [tab gx gy]\n".to_string(),
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                match role.stats.unequip_slot_to(slot, target, &world.player_tables) {
                    Ok(iname) => {
                        role.stat_dirty = false;
                        format!(
                            "msg Đã tháo [{iname}] về hành trang!\n{}{}ok unequip {slot}\n",
                            role.stats.stat_line(&world.player_tables),
                            role.stats.inv_lines()
                        )
                    }
                    Err("bag_no_space") => return "msg Vị trí trong Hành trang đã bị chiếm hoặc không đủ ô!\nfail bag_no_space\n".to_string(),
                    Err(reason) => return format!("fail {reason}\n"),
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "dropitem" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Không thể vứt vật phẩm khi đang giao dịch!\nfail trading\n".to_string();
            }
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail dropitem <uid>\n".to_string();
            };
            let now = world.frames.load(Ordering::Relaxed);
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                let Some(item) = role.stats.remove_from_bag(uid) else {
                    return "fail no_item\n".to_string();
                };
                let iname = item.name.clone();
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
                        life_ticks: world.item_catalog.obj_lifetime(item.obj_idx),
                        kind: GroundKind::Item(item),
                    });
                }
                format!("msg Đã vứt bỏ [{iname}]!\n{}ok dropitem {uid}\n", role.stats.inv_lines())
            };
            save_account_snapshot(world, &name);
            reply
        }
        // revive: "Về thành dưỡng sức" (KPlayer::Revive(REMOTE_REVIVE_TYPE))
        "revive" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.stats.is_dead() {
                    return "fail not_dead\n".to_string();
                }
                let (rw, rx, ry) = world.resolve_revive_pos(role.stats.rev_pos.0, role.stats.rev_pos.1, role.world);
                role.world = rw;
                role.x = rx;
                role.y = ry;
                role.last_trap_id = 0;
                role.dialog = None;
                role.open_box_at = None;
                role.open_shop_at = None;
                role.open_shop_id = 0;
                role.open_ktc = false;
                role.stats.set_fight_state(0);
                role.stats.move_state = MoveState::Stand;
                role.stats.clear_potion_states();
                role.stats.life = role.stats.life_max;
                role.stats.mana = role.stats.mana_max;
                role.stats.stamina = role.stats.stamina_max;
                role.stat_dirty = false;
                {
                    let mut npcs = world.npcs.lock().expect("npcs");
                    for npc in npcs.iter_mut() {
                        if npc.aggro.as_deref() == Some(name.as_str()) {
                            npc.aggro = None;
                        }
                    }
                }
                let mut out = String::new();
                out.push_str(&role.stats.stat_line(&world.player_tables));
                out.push_str(&format!("warp {rw} {rx} {ry}\n"));
                out.push_str("msg Bạn đã về thành dưỡng sức!\n");
                out.push_str(&format!("ok revive {rw} {rx} {ry}\n"));
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        "horse" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.stats.horse {
                    if role.stats.equipped[10].is_none() {
                        return "msg Bạn không có ngựa!\nfail no_horse\n".to_string();
                    }
                    role.stats.horse = true;
                } else {
                    role.stats.horse = false;
                }
                role.stats.recalc_equip_bonuses(&world.player_tables);
                let on = if role.stats.horse { 1 } else { 0 };
                let msg = if role.stats.horse {
                    "Đã lên ngựa! Tốc độ di chuyển tăng mạnh."
                } else {
                    "Đã xuống ngựa."
                };
                format!("msg {msg}\n{}ok horse {on}\n", role.stats.stat_line(&world.player_tables))
            };
            save_account_snapshot(world, &name);
            out
        }
        "warp" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(wid) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail warp <world_id>\n".to_string();
            };
            {
                let accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "msg Không thể dịch chuyển khi đã tử vong!\nfail player_dead\n".to_string();
                }
                if role.stats.fight_state != 0 {
                    return "msg Không thể dịch chuyển khi đang ở trạng thái chiến đấu!\nfail in_combat\n".to_string();
                }
                if role.stats.disabled_use_town_p {
                    return "msg Tại khu vực này không thể dịch chuyển!\nfail town_portal_disabled\n".to_string();
                }
            }
            if !world.loaded_worlds.contains_key(&wid) {
                return "fail map_not_loaded\n".to_string();
            }
            let (rw, sx, sy) = if wid == 193 {
                let tx = 145 * 256 + 128;
                let ty = 183 * 512 + 256;
                find_nearest_open_walkable(&world.obstacles, wid, tx, ty, 1, 16)
                    .map(|(nx, ny)| (wid, nx, ny))
                    .unwrap_or_else(|| world.resolve_revive_pos(wid, -1, wid))
            } else if wid == 90 {
                let tx = 226 * 256 + 128;
                let ty = 205 * 512 + 256;
                find_nearest_open_walkable(&world.obstacles, wid, tx, ty, 1, 16)
                    .map(|(nx, ny)| (wid, nx, ny))
                    .unwrap_or_else(|| world.resolve_revive_pos(wid, -1, wid))
            } else if wid == 21 {
                let tx = 338 * 256 + 128;
                let ty = 246 * 512 + 256;
                find_nearest_open_walkable(&world.obstacles, wid, tx, ty, 1, 16)
                    .map(|(nx, ny)| (wid, nx, ny))
                    .unwrap_or_else(|| world.resolve_revive_pos(wid, -1, wid))
            } else {
                world.resolve_revive_pos(wid, -1, wid)
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let prev_world = role.world;
            let prev_fight = role.stats.fight_state;
            role.world = rw;
            role.x = sx;
            role.y = sy;
            role.last_trap_id = 0;
            role.open_box_at = None;
            role.open_shop_at = None;
                role.open_shop_id = 0;
            role.open_ktc = false;
            let _ = sync_world_transition_fight_state(&world.safe_zones, prev_world, prev_fight, role);
            role.stat_dirty = false;
            let mut out = format!(
                "warp {rw} {sx} {sy}\n{}",
                role.stats.stat_line(&world.player_tables)
            );
            datau_on_enter_world(role, &mut out);
            out.push_str(&format!("ok warp {rw}\n"));
            out
        }
        // StoreBox (Rương Chứa Đồ 6×10 = 60 ô + gửi/rút tiền) — bắt buộc gặp NPC/Rương trong thành
        "box_open" => {
            "msg Hãy đến gặp Rương Chứa Đồ trong thành để mở rương!\nfail need_npc\n".to_string()
        }
        "box_close" => {
            if let Some(name) = account.clone() {
                let mut accounts = world.accounts.lock().expect("accounts");
                if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                    role.open_box_at = None;
                }
            }
            "ok box_close\n".to_string()
        }
        "shop_close" => {
            if let Some(name) = account.clone() {
                let mut accounts = world.accounts.lock().expect("accounts");
                if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                    role.open_shop_at = None;
                    role.open_shop_id = 0;
                    role.open_ktc = false;
                }
            }
            "ok shop_close\n".to_string()
        }
        "dlg_number" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let number = parts.next().and_then(|v| v.parse::<i32>().ok());
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(record) = accounts.get_mut(&name) else {
                return "fail enter first\n".to_string();
            };
            let active = record.active_session == Some(session_id);
            let Some(role) = record.role.as_mut() else {
                return "fail enter first\n".to_string();
            };
            if !active || !matches!(role.dialog, Some(ActiveDialog::AdminCardNumber(_))) {
                return "fail dlg_number\n".to_string();
            }
            let Some(ActiveDialog::AdminCardNumber(prompt)) = role.dialog.take() else {
                return "fail dlg_number\n".to_string();
            };
            let (reply, changed) = crate::admin_card::answer_number(role, world, &name, prompt, number);
            drop(accounts);
            if changed {
                save_account_snapshot(world, &name);
            }
            reply
        }
        "dialog_close" => {
            if let Some(name) = account.clone() {
                let mut accounts = world.accounts.lock().expect("accounts");
                if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                    role.dialog = None;
                }
            }
            "ok dialog_close\n".to_string()
        }
        // Kỳ Trân Các: giữ nút mở nhanh nhưng chỉ cho mở trong khu vực phi chiến đấu (fight_state == 0)
        "ktc_open" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            if role.stats.fight_state != 0 {
                role.open_ktc = false;
                return "msg Chỉ có thể mở Kỳ Trân Các trong khu vực không chiến đấu (phi chiến đấu)!\nfail combat_zone\n".to_string();
            }
            role.open_ktc = true;
            "shop_open 0\nok ktc_open\n".to_string()
        }
        "bag_move" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail bag_move <uid> [tab] <gx> <gy>\n".to_string();
            };
            let p1 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p2 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p3 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let (tab, gx, gy) = match (p1, p2, p3) {
                (Some(t), Some(x), Some(y)) => (t, x, y),
                (Some(x), Some(y), None) => (0, x, y),
                _ => return "fail bag_move <uid> [tab] <gx> <gy>\n".to_string(),
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                match role.stats.move_in_bag(uid, tab, gx, gy) {
                    Ok(other) => format!("{}ok bag_move {uid}{}\n", role.stats.inv_lines(), exchanged(other)),
                    Err("no_space") => return "msg Không thể đặt vật phẩm vào vị trí này!\nfail no_space\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_put" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail box_put <uid> [[tab] gx gy]\n".to_string();
            };
            let p1 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p2 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p3 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let target = match (p1, p2, p3) {
                (Some(t), Some(x), Some(y)) => Some((t, x, y)),
                (Some(x), Some(y), None) => Some((0, x, y)),
                _ => None,
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành để cất vật phẩm!\nfail need_npc\n".to_string();
                }
                match role.stats.put_in_store_box(uid, target) {
                    Ok((iname, other)) => {
                        let mut out = format!("msg Đã cất [{iname}] vào Rương chứa đồ.\n");
                        out.push_str(&role.stats.inv_lines());
                        out.push_str(&role.stats.stat_line(&world.player_tables));
                        emit_store_box_lines(role, &mut out);
                        out.push_str(&format!("ok box_put {uid}{}\n", exchanged(other)));
                        out
                    }
                    Err("box_full") => return "msg Rương chứa đồ không đủ chỗ trống!\nfail box_full\n".to_string(),
                    Err("box_no_space") => return "msg Vị trí trong Rương đã bị chiếm hoặc không đủ ô!\nfail box_no_space\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_take" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail box_take <uid> [[tab] gx gy]\n".to_string();
            };
            let p1 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p2 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p3 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let target = match (p1, p2, p3) {
                (Some(t), Some(x), Some(y)) => Some((t, x, y)),
                (Some(x), Some(y), None) => Some((0, x, y)),
                _ => None,
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành để lấy vật phẩm!\nfail need_npc\n".to_string();
                }
                match role.stats.take_from_store_box(uid, target) {
                    Ok((iname, other)) => {
                        let mut out = format!("msg Đã lấy [{iname}] về Hành trang.\n");
                        out.push_str(&role.stats.inv_lines());
                        out.push_str(&role.stats.stat_line(&world.player_tables));
                        emit_store_box_lines(role, &mut out);
                        out.push_str(&format!("ok box_take {uid}{}\n", exchanged(other)));
                        out
                    }
                    Err("bag_full") => return "msg Hành trang không đủ chỗ trống!\nfail bag_full\n".to_string(),
                    Err("bag_no_space") => return "msg Vị trí trong Hành trang đã bị chiếm hoặc không đủ ô!\nfail bag_no_space\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_move" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail box_move <uid> [tab] <gx> <gy>\n".to_string();
            };
            let p1 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p2 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let p3 = parts.next().and_then(|v| v.parse::<u8>().ok());
            let (tab, gx, gy) = match (p1, p2, p3) {
                (Some(t), Some(x), Some(y)) => (t, x, y),
                (Some(x), Some(y), None) => (0, x, y),
                _ => return "fail box_move <uid> [tab] <gx> <gy>\n".to_string(),
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành!\nfail need_npc\n".to_string();
                }
                match role.stats.move_in_store_box(uid, tab, gx, gy) {
                    Ok(other) => {
                        let mut out = String::new();
                        emit_store_box_lines(role, &mut out);
                        out.push_str(&format!("ok box_move {uid}{}\n", exchanged(other)));
                        out
                    }
                    Err("box_no_space") => return "msg Vị trí trong Rương đã bị chiếm hoặc không đủ ô!\nfail box_no_space\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "bag_split" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail bag_split <uid> <qty>\n".to_string();
            };
            let Some(qty) = parts.next().and_then(|v| v.parse::<u16>().ok()) else {
                return "fail bag_split <uid> <qty>\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                match role.stats.split_in_bag(uid, qty, &mut || world.next_uid.fetch_add(1, Ordering::Relaxed)) {
                    Ok(new_uid) => format!(
                        "{}{}ok bag_split {new_uid}\n",
                        role.stats.inv_lines(),
                        role.stats.stat_line(&world.player_tables)
                    ),
                    Err("bag_full") => return "msg Hành trang không đủ chỗ trống để tách vật phẩm!\nfail bag_full\n".to_string(),
                    Err("not_stackable") => return "msg Vật phẩm này không thể tách!\nfail not_stackable\n".to_string(),
                    Err("bad_qty") => return "msg Số lượng tách không hợp lệ!\nfail bad_qty\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_split" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail box_split <uid> <qty>\n".to_string();
            };
            let Some(qty) = parts.next().and_then(|v| v.parse::<u16>().ok()) else {
                return "fail box_split <uid> <qty>\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành!\nfail need_npc\n".to_string();
                }
                match role.stats.split_in_store_box(uid, qty, &mut || world.next_uid.fetch_add(1, Ordering::Relaxed)) {
                    Ok(new_uid) => {
                        let mut out = String::new();
                        emit_store_box_lines(role, &mut out);
                        out.push_str(&format!("ok box_split {new_uid}\n"));
                        out
                    }
                    Err("box_full") => return "msg Rương chứa đồ không đủ chỗ trống để tách vật phẩm!\nfail box_full\n".to_string(),
                    Err("not_stackable") => return "msg Vật phẩm này không thể tách!\nfail not_stackable\n".to_string(),
                    Err("bad_qty") => return "msg Số lượng tách không hợp lệ!\nfail bad_qty\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_equip" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail box_equip <uid> [slot]\n".to_string();
            };
            let target_slot = parts.next().and_then(|v| v.parse::<usize>().ok());
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành!\nfail need_npc\n".to_string();
                }
                match role.stats.equip_from_store_box(uid, target_slot, &world.player_tables) {
                    Ok(iname) => {
                        role.stat_dirty = false;
                        let mut out = format!("msg Đã trang bị [{iname}] từ Rương!\n");
                        out.push_str(&role.stats.stat_line(&world.player_tables));
                        out.push_str(&role.stats.inv_lines());
                        emit_store_box_lines(role, &mut out);
                        out.push_str(&format!("ok box_equip {uid}\n"));
                        out
                    }
                    Err("box_full") => return "msg Rương chứa đồ không đủ chỗ trống để đổi trang bị!\nfail box_full\n".to_string(),
                    Err(e) => return format!("fail {e}\n"),
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_deposit" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(req) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail box_deposit <amount>\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành!\nfail need_npc\n".to_string();
                }
                let amt = req.max(0).min(role.stats.cash);
                if amt <= 0 {
                    return "msg Không đủ ngân lượng để gửi vào Rương.\nfail no_cash\n".to_string();
                }
                let Some(next_store) = crate::trade::checked_add_cash(role.stats.store_cash, amt) else {
                    return "msg Ngân lượng trong Rương đã đầy!\nfail cash_overflow\n".to_string();
                };
                role.stats.cash -= amt;
                role.stats.store_cash = next_store;
                let mut out = format!("msg Đã gửi {amt} lượng vào Rương chứa đồ.\n");
                out.push_str(&role.stats.stat_line(&world.player_tables));
                emit_store_box_lines(role, &mut out);
                out.push_str(&format!("ok box_deposit {amt}\n"));
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        "box_withdraw" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(req) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail box_withdraw <amount>\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.is_near_open_box() {
                    role.open_box_at = None;
                    return "msg Hãy đến gặp Rương Chứa Đồ trong thành!\nfail need_npc\n".to_string();
                }
                let amt = req.max(0).min(role.stats.store_cash);
                if amt <= 0 {
                    return "msg Không đủ ngân lượng trong Rương để rút.\nfail no_cash\n".to_string();
                }
                let Some(next_cash) = crate::trade::checked_add_cash(role.stats.cash, amt) else {
                    return "msg Ngân lượng mang theo đã đầy!\nfail cash_overflow\n".to_string();
                };
                role.stats.store_cash -= amt;
                role.stats.cash = next_cash;
                let mut out = format!("msg Đã rút {amt} lượng từ Rương chứa đồ.\n");
                out.push_str(&role.stats.stat_line(&world.player_tables));
                emit_store_box_lines(role, &mut out);
                out.push_str(&format!("ok box_withdraw {amt}\n"));
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        // Thổ Địa Phù (TownPortal) — dùng chung helper try_use_town_portal
        "use_portal" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                match try_use_town_portal(
                    world,
                    &name,
                    role,
                    |stats| stats.consume_bag_genre(ITEM_GENRE_TOWNPORTAL),
                    "msg Không có Thổ Địa Phù trong hành trang! Hãy mua thêm ở Tiệm Tạp Hóa.\nfail no_portal\n",
                    |rw| format!("ok use_portal {rw}\n"),
                ) {
                    Ok(reply) => reply,
                    Err(err) => return err,
                }
            };
            save_account_snapshot(world, &name);
            out
        }
        // Hệ thống Dã Tẩu (Nhiệm vụ chuỗi + 5 phần thưởng chuẩn VLTK 1)
        "datau_open" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            emit_datau_lines(role, true, &mut out);
            out.push_str("ok datau_open\n");
            out
        }
        "datau_accept" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let now = world.frames.load(Ordering::Relaxed);
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let cur_kind = role.stats.tasks.get(&DATAU_TASK_KIND).copied().unwrap_or(0);
                let ready = role.stats.tasks.get(&DATAU_TASK_REWARD_READY).copied().unwrap_or(0);
                if cur_kind != 0 || ready != 0 {
                    let mut out = "msg Bạn đang có nhiệm vụ Dã Tẩu chưa hoàn tất hoặc chưa nhận thưởng!\n".to_string();
                    emit_datau_lines(role, false, &mut out);
                    out.push_str("ok datau_accept\n");
                    return out;
                }
                let streak = role.stats.tasks.get(&DATAU_TASK_STREAK).copied().unwrap_or(0);
                let roll = (streak as u64 + now) % 3;
                let (kind, target, need, desc) = match roll {
                    0 => {
                        let count = (8 + (streak % 5) * 3).min(25);
                        (1, role.stats.level.max(1), count, format!("Tiêu diệt {count} quái vật luyện công bất kỳ"))
                    }
                    1 => {
                        let explore_candidates = [2, 7, 70, 74, 90, 92, 131, 176];
                        let pick = explore_candidates
                            .iter()
                            .copied()
                            .filter(|&w| w != role.world && world.loaded_worlds.contains_key(&w))
                            .nth((streak as usize) % explore_candidates.len().max(1))
                            .unwrap_or(2);
                        (3, pick, 1, format!("Đi Xa Phu thăm dò bản đồ số {pick}"))
                    }
                    _ => {
                        let silver = 3000 + (streak.min(20)) * 500;
                        (2, silver, silver, format!("Đóng góp {silver} lượng ngân lượng cho Dã Tẩu"))
                    }
                };
                role.stats.tasks.insert(DATAU_TASK_KIND, kind);
                role.stats.tasks.insert(DATAU_TASK_TARGET, target);
                role.stats.tasks.insert(DATAU_TASK_NEED, need);
                role.stats.tasks.insert(DATAU_TASK_DONE, 0);
                role.stats.tasks.insert(DATAU_TASK_REWARD_READY, 0);
                let mut out = format!("msg Dã Tẩu giao nhiệm vụ #{}: {desc}!\n", streak + 1);
                emit_datau_lines(role, false, &mut out);
                out.push_str("ok datau_accept\n");
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        "datau_complete" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let kind = role.stats.tasks.get(&DATAU_TASK_KIND).copied().unwrap_or(0);
                let need = role.stats.tasks.get(&DATAU_TASK_NEED).copied().unwrap_or(0);
                let done = role.stats.tasks.get(&DATAU_TASK_DONE).copied().unwrap_or(0);
                if kind == 0 {
                    return "msg Bạn chưa nhận nhiệm vụ Dã Tẩu nào.\nfail no_quest\n".to_string();
                }
                if kind == 2 {
                    if role.stats.cash < need {
                        return format!("msg Không đủ {need} lượng để hoàn thành nhiệm vụ Dã Tẩu!\nfail no_cash\n");
                    }
                    role.stats.cash -= need;
                    role.stats.tasks.insert(DATAU_TASK_DONE, need);
                } else if done < need {
                    return format!("msg Nhiệm vụ Dã Tẩu chưa xong ({done}/{need})!\nfail incomplete\n");
                }
                role.stats.tasks.insert(DATAU_TASK_REWARD_READY, 1);
                let mut out = "msg Tuyệt vời! Hãy chọn 1 trong 5 phần thưởng Dã Tẩu bên dưới!\n".to_string();
                out.push_str(&role.stats.stat_line(&world.player_tables));
                emit_datau_lines(role, false, &mut out);
                out.push_str("ok datau_complete\n");
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        "datau_reward" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(choice) = parts.next().and_then(|v| v.parse::<u8>().ok()) else {
                return "fail datau_reward <0..4>\n".to_string();
            };
            let now = world.frames.load(Ordering::Relaxed);
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let ready = role.stats.tasks.get(&DATAU_TASK_REWARD_READY).copied().unwrap_or(0);
                if ready == 0 {
                    return "msg Chưa hoàn thành nhiệm vụ Dã Tẩu để nhận thưởng!\nfail not_ready\n".to_string();
                }
                let streak = role.stats.tasks.get(&DATAU_TASK_STREAK).copied().unwrap_or(0) + 1;
                role.stats.tasks.insert(DATAU_TASK_STREAK, streak);
                role.stats.tasks.insert(DATAU_TASK_KIND, 0);
                role.stats.tasks.insert(DATAU_TASK_TARGET, 0);
                role.stats.tasks.insert(DATAU_TASK_NEED, 0);
                role.stats.tasks.insert(DATAU_TASK_DONE, 0);
                role.stats.tasks.insert(DATAU_TASK_REWARD_READY, 0);

                let effective = if choice >= 4 { ((now + streak as u64) % 4) as u8 } else { choice };
                let mut out = String::new();
                match effective {
                    0 => {
                        let exp = (role.stats.level * 4000 + streak * 2500).max(5000);
                        let lv_up = role.stats.add_exp(exp, &world.player_tables);
                        out.push_str(&format!("msg [Dã Tẩu #{streak}] Nhận được +{exp} điểm Kinh nghiệm!\n"));
                        if lv_up > 0 {
                            out.push_str(&format!("msg Chúc mừng bạn đã lên cấp {}!\n", role.stats.level));
                        }
                    }
                    1 => {
                        let silver = 15_000 + streak * 5_000;
                        role.stats.cash = role.stats.cash.saturating_add(silver);
                        out.push_str(&format!("msg [Dã Tẩu #{streak}] Nhận được +{silver} lượng bạc!\n"));
                    }
                    2 => {
                        let uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                        let seed = now ^ (streak as u64 * 0x9E37);
                        let item = world
                            .item_catalog
                            .roll_equip_drop(role.stats.level as i16, uid, seed)
                            .unwrap_or_else(|| {
                                world
                                    .item_catalog
                                    .make_lua_item(
                                        0,
                                        0,
                                        0,
                                        (role.stats.level as i32).clamp(1, 10),
                                        (uid % 5) as u8,
                                        uid,
                                    )
                                    .or_else(|| world.item_catalog.make_potion(uid, 0, 1, 1))
                                    .unwrap_or_else(|| {
                                        world.item_catalog.make_lua_item(0, 0, 0, 1, 0, uid).expect("fallback item")
                                    })
                            });
                        let iname = item.name.clone();
                        if role.stats.add_to_bag(item).is_ok() {
                            out.push_str(&format!("msg [Dã Tẩu #{streak}] Nhận được trang bị [{iname}]!\n"));
                            out.push_str(&role.stats.inv_lines());
                        } else {
                            role.stats.cash = role.stats.cash.saturating_add(25_000);
                            out.push_str("msg Hành trang đầy — Dã Tẩu đổi thưởng thành +25.000 lượng!\n");
                        }
                    }
                    _ => {
                        role.stats.attr_points = role.stats.attr_points.saturating_add(2);
                        let granted = grant_town_portals(&world.item_catalog, &mut role.stats, 3, || {
                            world.next_uid.fetch_add(1, Ordering::Relaxed)
                        });
                        if granted > 0 {
                            out.push_str(&format!("msg [Dã Tẩu #{streak}] Nhận được +2 điểm Tiềm năng và +{granted} lá Thổ Địa Phù!\n"));
                            out.push_str(&role.stats.inv_lines());
                        } else {
                            out.push_str(&format!("msg [Dã Tẩu #{streak}] Nhận được +2 điểm Tiềm năng!\n"));
                        }
                    }
                }
                out.push_str(&role.stats.stat_line(&world.player_tables));
                emit_datau_lines(role, false, &mut out);
                out.push_str(&format!("ok datau_reward {choice}\n"));
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        "datau_cancel" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let out = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                role.stats.tasks.insert(DATAU_TASK_KIND, 0);
                role.stats.tasks.insert(DATAU_TASK_TARGET, 0);
                role.stats.tasks.insert(DATAU_TASK_NEED, 0);
                role.stats.tasks.insert(DATAU_TASK_DONE, 0);
                role.stats.tasks.insert(DATAU_TASK_REWARD_READY, 0);
                let mut out = "msg Đã hủy nhiệm vụ Dã Tẩu hiện tại.\n".to_string();
                emit_datau_lines(role, false, &mut out);
                out.push_str("ok datau_cancel\n");
                out
            };
            save_account_snapshot(world, &name);
            out
        }
        "say" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let channel = match parts.next().unwrap_or("all") {
                c @ ("whisper" | "team" | "tong" | "faction") => c,
                _ => "all",
            };
            let text: String = parts.collect::<Vec<_>>().join(" ");
            if text.trim().is_empty() {
                return "ok say\n".to_string();
            }
            let clean = clean_line(&text);
            let mut accounts = world.accounts.lock().expect("accounts");
            let (role_name, faction) = accounts
                .get(&name)
                .and_then(|a| a.role.as_ref())
                .map(|r| (r.name.clone(), r.stats.faction.clone()))
                .unwrap_or_else(|| (name.clone(), String::new()));
            // Only the people of a channel may read it.
            let team = match channel {
                "team" => {
                    let teams = world.teams.lock().expect("teams");
                    let Some(team) = teams.team_of(&name) else {
                        return "msg Bạn chưa vào tổ đội!\nfail no_team\n".to_string();
                    };
                    team.people()
                }
                "faction" if faction.is_empty() => {
                    return "msg Bạn chưa gia nhập môn phái!\nfail no_faction\n".to_string();
                }
                "whisper" | "tong" => {
                    return "msg Kênh trò chuyện này chưa mở!\nfail channel_closed\n".to_string();
                }
                _ => Vec::new(),
            };
            let line = format!("chat {channel} {role_name} {clean}");
            for (acct_name, acct) in accounts.iter_mut() {
                let Some(other) = acct.role.as_mut().filter(|_| acct_name != &name) else { continue };
                let reads = match channel {
                    "team" => team.contains(acct_name),
                    "faction" => other.stats.faction == faction,
                    _ => true,
                };
                if reads {
                    other.pending_events.push(line.clone());
                }
            }
            format!("{line}\nok say\n")
        }
        "usepotion" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Không thể dùng thuốc khi đang giao dịch!\nfail trading\n".to_string();
            }
            let Some(slot) = parts.next().and_then(parse_quick_slot) else {
                return "fail usepotion <1-9>\n".to_string();
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                let Some(q) = role.stats.quick_potions[slot - 1] else {
                    return format!(
                        "msg Ô phím tắt [{slot}] chưa gắn vật phẩm tiêu hao!\nok usepotion 0\n"
                    );
                };
                if q.genre == ITEM_GENRE_TOWNPORTAL {
                    let no_msg = format!(
                        "msg Đã hết Thổ Địa Phù ở phím tắt [{slot}]! Hãy mua thêm ở Tiệm Tạp Hóa.\nok usepotion 0\n"
                    );
                    match try_use_town_portal(
                        world,
                        &name,
                        role,
                        |stats| stats.consume_bag_genre(ITEM_GENRE_TOWNPORTAL),
                        &no_msg,
                        |_| format!("ok usepotion {slot}\n"),
                    ) {
                        Ok(reply) => reply,
                        Err(err) => return err,
                    }
                } else {
                    if role.stats.potion_count(q.detail, q.level) <= 0 {
                        return format!(
                            "msg Đã hết thuốc ở phím tắt [{slot}]! Hãy gặp Chủ Tiệm Thuốc trong thành hoặc mở Kỳ Trân Các ở khu phi chiến đấu.\nok usepotion 0\n"
                        );
                    }
                    let Some(tpl) = world.item_catalog.potion(q.detail, q.level) else {
                        return "fail no_potion\n".to_string();
                    };
                    if !role.stats.consume_potion(q.detail, q.level) {
                        return "ok usepotion 0\n".to_string();
                    }
                    if let Err(reason) = role.stats.apply_potion_template(tpl) {
                        return format!("fail {reason}\n");
                    }
                    role.stat_dirty = false;
                    let msg = format_potion_use_msg(tpl);
                    format!(
                        "msg {msg}\n{}{}ok usepotion {slot}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.inv_lines()
                    )
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "useitem" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Không thể sử dụng vật phẩm khi đang giao dịch!\nfail trading\n".to_string();
            }
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail useitem <uid>\n".to_string();
            };
            enum UseItemAction {
                Reply(String),
                MagicScript(String),
            }
            let action = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(record) = accounts.get_mut(&name) else {
                    return "fail enter first\n".to_string();
                };
                let active = record.active_session == Some(session_id);
                let Some(role) = record.role.as_mut() else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.is_dead() {
                    return "fail player_dead\n".to_string();
                }
                let Some(idx) = role.stats.bag.iter().position(|i| i.uid == uid) else {
                    return "fail no_item\n".to_string();
                };
                if crate::admin_card::is_card(&role.stats.bag[idx]) {
                    return if active {
                        crate::admin_card::open(role, world, &name, uid)
                    } else {
                        "fail admin_card_denied\n".into()
                    };
                }
                let item_genre = role.stats.bag[idx].genre;
                if item_genre == ITEM_GENRE_TOWNPORTAL {
                    match try_use_town_portal(
                        world,
                        &name,
                        role,
                        |stats| {
                            if let Some(pos) = stats.bag.iter().position(|i| i.uid == uid) {
                                if stats.bag[pos].count <= 1 {
                                    stats.bag.remove(pos);
                                } else {
                                    stats.bag[pos].count -= 1;
                                }
                                true
                            } else {
                                false
                            }
                        },
                        "fail no_item\n",
                        |_| format!("ok useitem {uid}\n"),
                    ) {
                        Ok(reply) => UseItemAction::Reply(reply),
                        Err(err) => return err,
                    }
                } else if item_genre == ITEM_GENRE_MEDICINE {
                    let detail = role.stats.bag[idx].detail as u8;
                    let level = role.stats.bag[idx].level;
                    let Some(tpl) = world.item_catalog.potion(detail, level) else {
                        return "fail no_potion\n".to_string();
                    };
                    if let Err(reason) = role.stats.apply_potion_template(tpl) {
                        return format!("fail {reason}\n");
                    }
                    if role.stats.bag[idx].count <= 1 {
                        role.stats.bag.remove(idx);
                    } else {
                        role.stats.bag[idx].count -= 1;
                    }
                    role.stat_dirty = false;
                    let msg = format_potion_use_msg(tpl);
                    UseItemAction::Reply(format!(
                        "msg {msg}\n{}{}ok useitem {uid}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.inv_lines()
                    ))
                } else if item_genre == ITEM_GENRE_MAGIC {
                    let detail = role.stats.bag[idx].detail;
                    let particular = role.stats.bag[idx].particular;
                    let Some(script) = world
                        .item_catalog
                        .item_script(item_genre, detail, particular)
                        .map(|s| s.to_string())
                    else {
                        return "fail not_consumable\n".to_string();
                    };
                    UseItemAction::MagicScript(script)
                } else {
                    return "fail not_consumable\n".to_string();
                }
            };
            let reply = match action {
                UseItemAction::Reply(r) => r,
                UseItemAction::MagicScript(script) => {
                    let (outcome, snap) = match run_role_script(world, &name, &script, "main") {
                        Ok(r) => r,
                        Err(e) => return format!("fail lua {}\n", clean_line(&e)),
                    };
                    let mut accounts = world.accounts.lock().expect("accounts");
                    let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                        return "fail enter first\n".to_string();
                    };
                    let prev_world = role.world;
                    let prev_fight = role.stats.fight_state;
                    role.world = snap.world;
                    role.x = snap.x;
                    role.y = snap.y;
                    role.stats = snap.stats;
                    let _ = sync_world_transition_fight_state(&world.safe_zones, prev_world, prev_fight, role);
                    // JX convention: item script returning `1` keeps the item; `0` or nil consumes 1 unit.
                    let mut consumed = false;
                    if outcome.return_int != Some(1) {
                        if let Some(pos) = role.stats.bag.iter().position(|i| i.uid == uid) {
                            if role.stats.bag[pos].count <= 1 {
                                role.stats.bag.remove(pos);
                            } else {
                                role.stats.bag[pos].count -= 1;
                            }
                            consumed = true;
                        }
                    }
                    let mut out = String::new();
                    emit_script_outcome(
                        script,
                        outcome,
                        role,
                        &world.player_tables,
                        &world.quest_guide,
                        &world.item_catalog,
                        &world.next_uid,
                        &mut out,
                    );
                    if consumed && !out.contains("inv_end\n") {
                        out.push_str(&role.stats.inv_lines());
                    }
                    out.push_str(&format!("ok useitem {uid}\n"));
                    out
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "bindpotion" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(slot) = parts.next().and_then(parse_quick_slot) else {
                return "fail bindpotion <1-9> <detail> <level> [genre]\n".to_string();
            };
            let Some(detail) = parts.next().and_then(|v| v.parse::<u8>().ok()) else {
                return "fail bindpotion <1-9> <detail> <level> [genre]\n".to_string();
            };
            let Some(level) = parts.next().and_then(|v| v.parse::<i32>().ok()) else {
                return "fail bindpotion <1-9> <detail> <level> [genre]\n".to_string();
            };
            let genre = parts
                .next()
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(ITEM_GENRE_MEDICINE);
            let bind_name = if genre == ITEM_GENRE_TOWNPORTAL {
                world
                    .item_catalog
                    .find_simple_item(ITEM_GENRE_TOWNPORTAL, detail as u16, 0)
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| "Thổ Địa Phù".to_string())
            } else if genre == ITEM_GENRE_MEDICINE {
                let Some(tpl) = world.item_catalog.potion(detail, level) else {
                    return "fail no_potion\n".to_string();
                };
                tpl.name.clone()
            } else {
                return "fail not_consumable\n".to_string();
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                role.stats.quick_potions[slot - 1] = Some(QuickPotionRef {
                    genre,
                    detail,
                    level,
                });
                role.stat_dirty = false;
                format!(
                    "msg Đã gắn [{bind_name}] vào phím tắt [{slot}].\n{}ok bindpotion {slot}\n",
                    role.stats.stat_line(&world.player_tables)
                )
            };
            save_account_snapshot(world, &name);
            reply
        }
        "sell" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Đang giao dịch, không thể bán vật phẩm!\nfail trading\n".to_string();
            }
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail sell <uid>\n".to_string();
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.can_buy_shop() {
                    role.open_shop_at = None;
                    role.open_shop_id = 0;
                    if role.stats.fight_state != 0 {
                        role.open_ktc = false;
                    }
                    return "msg Hãy mở cửa hàng NPC trong thành để bán vật phẩm!\nfail need_npc\n".to_string();
                }
                let Some(idx) = role.stats.bag.iter().position(|i| i.uid == uid) else {
                    return "msg Vật phẩm không còn trong hành trang.\nok sell fail\n".to_string();
                };
                if !role.stats.bag[idx].is_sellable() {
                    return "msg Vật phẩm nhiệm vụ không thể bán!\nok sell fail\n".to_string();
                }
                let gain = role.stats.bag[idx].sell_price();
                let Some(next_cash) = crate::trade::checked_add_cash(role.stats.cash, gain) else {
                    return "msg Ngân lượng mang theo đã đầy!\nfail cash_overflow\n".to_string();
                };
                let item = role.stats.bag.remove(idx);
                let cnt = item.count;
                let iname = item.name;
                role.stats.cash = next_cash;
                role.stat_dirty = false;
                if cnt > 1 {
                    format!(
                        "msg Đã bán x{cnt} [{iname}] (+{gain} lượng).\n{}{}ok sell {uid}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.inv_lines()
                    )
                } else {
                    format!(
                        "msg Đã bán [{iname}] (+{gain} lượng).\n{}{}ok sell {uid}\n",
                        role.stats.stat_line(&world.player_tables),
                        role.stats.inv_lines()
                    )
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "repair" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(uid) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail repair <uid>\n".to_string();
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.can_buy_shop() {
                    role.open_shop_at = None;
                    role.open_shop_id = 0;
                    if role.stats.fight_state != 0 {
                        role.open_ktc = false;
                    }
                    return "msg Hãy mở cửa hàng NPC trong thành để sửa trang bị!\nfail need_npc\n".to_string();
                }
                let worn_idx = role
                    .stats
                    .equipped
                    .iter()
                    .position(|s| s.as_ref().is_some_and(|i| i.uid == uid));
                let bag_idx = if worn_idx.is_none() {
                    role.stats.bag.iter().position(|i| i.uid == uid)
                } else {
                    None
                };
                let (can_repair, cost, iname) = if let Some(s) = worn_idx {
                    let it = role.stats.equipped[s].as_ref().unwrap();
                    (
                        it.can_be_repaired(),
                        it.repair_price(world.repair_params),
                        it.name.clone(),
                    )
                } else if let Some(bi) = bag_idx {
                    let it = &role.stats.bag[bi];
                    (
                        it.can_be_repaired(),
                        it.repair_price(world.repair_params),
                        it.name.clone(),
                    )
                } else {
                    return "msg Không tìm thấy trang bị cần sửa.\nok repair fail\n".to_string();
                };
                if !can_repair || cost == 0 {
                    return "msg Trang bị này không thể sửa hoặc độ bền đang đầy!\nok repair fail\n".to_string();
                }
                if role.stats.cash < cost {
                    return format!(
                        "msg Không đủ ngân lượng để sửa [{iname}] (cần {cost} lượng)!\nok repair fail\n"
                    );
                }
                role.stats.cash -= cost;
                if let Some(s) = worn_idx {
                    let it = role.stats.equipped[s].as_mut().unwrap();
                    it.durability = it.max_durability.min(0xffff);
                    role.stats.recalc_equip_bonuses(&world.player_tables);
                } else if let Some(bi) = bag_idx {
                    let it = &mut role.stats.bag[bi];
                    it.durability = it.max_durability.min(0xffff);
                }
                role.stat_dirty = false;
                format!(
                    "msg Đã sửa [{iname}] (-{cost} lượng).\n{}{}ok repair {uid} {cost}\n",
                    role.stats.stat_line(&world.player_tables),
                    role.stats.inv_lines()
                )
            };
            save_account_snapshot(world, &name);
            reply
        }
        "sell_white" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Đang giao dịch, không thể bán vật phẩm!\nfail trading\n".to_string();
            }
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.can_buy_shop() {
                    role.open_shop_at = None;
                    role.open_shop_id = 0;
                    if role.stats.fight_state != 0 {
                        role.open_ktc = false;
                    }
                    return "msg Hãy mở cửa hàng NPC trong thành để bán vật phẩm!\nfail need_npc\n".to_string();
                }
                let mut sold_count = 0usize;
                let mut total_gain = 0i32;
                let mut cash_cursor = role.stats.cash;
                let mut overflow = false;
                role.stats.bag.retain(|it| {
                    if it.genre == crate::item::ITEM_GENRE_EQUIP && it.quality == 0 && it.is_sellable() {
                        let gain = it.sell_price();
                        if let Some(next) = crate::trade::checked_add_cash(cash_cursor, gain) {
                            cash_cursor = next;
                            total_gain = total_gain.saturating_add(gain);
                            sold_count += 1;
                            false
                        } else {
                            overflow = true;
                            true
                        }
                    } else {
                        true
                    }
                });
                if overflow && sold_count == 0 {
                    return "msg Ngân lượng mang theo đã đầy!\nfail cash_overflow\n".to_string();
                }
                if sold_count == 0 {
                    return "msg Không có trang bị trắng nào trong hành trang để bán.\nok sell_white 0\n".to_string();
                }
                role.stats.cash = cash_cursor;
                role.stat_dirty = false;
                format!(
                    "msg Đã bán {sold_count} trang bị trắng (+{total_gain} lượng).\n{}{}ok sell_white {sold_count}\n",
                    role.stats.stat_line(&world.player_tables),
                    role.stats.inv_lines()
                )
            };
            save_account_snapshot(world, &name);
            reply
        }
                "buy" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            if crate::trade::is_trading(world, &name) {
                return "msg Đang giao dịch, không thể mua vật phẩm!\nfail trading\n".to_string();
            }
            let Some(item_key) = parts.next() else {
                return "fail buy <item>\n".to_string();
            };
            let req_qty = parts
                .next()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(1)
                .clamp(1, 20);
            let pot_spec: Option<(u8, i32, u16)> = match item_key {
                "hp_pot" => Some((0, 1, 5)),
                "mp_pot" => Some((1, 1, 5)),
                "full_pot" => Some((2, 1, 3)),
                _ => item_key.strip_prefix("pot_").and_then(|rest| {
                    let (d, l) = rest.split_once('_')?;
                    Some((d.parse::<u8>().ok()?, l.parse::<i32>().ok()?, req_qty))
                }),
            };
            let reply = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if !role.can_buy_shop() {
                    role.open_shop_at = None;
                role.open_shop_id = 0;
                    if role.stats.fight_state != 0 {
                        role.open_ktc = false;
                    }
                    return "msg Hãy đến gặp NPC Tạp Hóa / Tiệm Thuốc / Thợ Rèn hoặc mở Kỳ Trân Các trong khu phi chiến đấu để mua hàng!\nfail need_npc\n".to_string();
                }
                if let Some(goods_id) = item_key.strip_prefix("good_").and_then(|s| s.parse::<usize>().ok()) {
                    let active_shop_id = if role.open_ktc && role.stats.fight_state == 0 {
                        0
                    } else if role.is_near_open_shop() {
                        role.open_shop_id
                    } else {
                        -1
                    };
                    if active_shop_id < 0 || !world.item_catalog.shop_contains(active_shop_id, goods_id) {
                        return "msg Cửa hàng này không bán vật phẩm này!
ok buy fail
".to_string();
                    }
                    let Some(spec) = world.item_catalog.good_spec(goods_id).copied() else {
                        return "msg Mặt hàng không tồn tại.
ok buy fail
".to_string();
                    };
                    if spec.genre == ITEM_GENRE_MEDICINE {
                        let Some(tpl) = world.item_catalog.potion(spec.detail as u8, spec.level) else {
                            return "msg Mặt hàng không tồn tại.
ok buy fail
".to_string();
                        };
                        let total_cost = tpl.price.saturating_mul(req_qty as i32);
                        if role.stats.cash < total_cost {
                            return format!(
                                "msg Không đủ {total_cost} lượng bạc để mua x{req_qty} [{}]!
ok buy fail
",
                                tpl.name
                            );
                        }
                        match role.stats.add_potion(
                            &world.item_catalog,
                            spec.detail as u8,
                            spec.level,
                            req_qty,
                            &mut || world.next_uid.fetch_add(1, Ordering::Relaxed),
                        ) {
                            Ok(t) => {
                                role.stats.cash -= total_cost;
                                role.stat_dirty = false;
                                format!(
                                    "msg Đã mua x{req_qty} [{}] (-{total_cost} lượng).
{}{}ok buy {item_key}
",
                                    t.name,
                                    role.stats.stat_line(&world.player_tables),
                                    role.stats.inv_lines()
                                )
                            }
                            Err("bag_full") => {
                                return "msg Hành trang đã đầy! Hãy dùng hoặc vứt bớt đồ trước khi mua.
ok buy fail
".to_string();
                            }
                            Err(_) => {
                                return "msg Mặt hàng không tồn tại.
ok buy fail
".to_string();
                            }
                        }
                    } else {
                        let buy_count: u16 = if spec.genre == crate::item::ITEM_GENRE_EQUIP {
                            1
                        } else {
                            req_qty
                        };
                        let probe_uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                        let Some((first_item, unit_price)) = world.item_catalog.make_good_instance(goods_id, probe_uid) else {
                            return "msg Mặt hàng không tồn tại.
ok buy fail
".to_string();
                        };
                        let iname = first_item.name.clone();
                        let total_cost = unit_price.saturating_mul(buy_count as i32);
                        if role.stats.cash < total_cost {
                            return format!(
                                "msg Không đủ {total_cost} lượng bạc để mua x{buy_count} [{iname}]!
ok buy fail
"
                            );
                        }
                        if role.stats.add_to_bag(first_item).is_err() {
                            return "msg Hành trang không đủ chỗ trống!
fail bag_full
".to_string();
                        }
                        let mut bought: u16 = 1;
                        while bought < buy_count {
                            let uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                            let Some((next_item, _)) = world.item_catalog.make_good_instance(goods_id, uid) else {
                                break;
                            };
                            if role.stats.add_to_bag(next_item).is_err() {
                                break;
                            }
                            bought += 1;
                        }
                        let spent = unit_price.saturating_mul(bought as i32);
                        role.stats.cash -= spent;
                        role.stat_dirty = false;
                        if bought > 1 {
                            format!(
                                "msg Đã mua x{bought} [{iname}] (-{spent} lượng).
{}{}ok buy {item_key}
",
                                role.stats.stat_line(&world.player_tables),
                                role.stats.inv_lines()
                            )
                        } else {
                            format!(
                                "msg Đã mua [{iname}] (-{spent} lượng).
{}{}ok buy {item_key}
",
                                role.stats.stat_line(&world.player_tables),
                                role.stats.inv_lines()
                            )
                        }
                    }
                } else if let Some((detail, level, pot_qty)) = pot_spec {
                    let Some(tpl) = world.item_catalog.potion(detail, level) else {
                        return "msg Mặt hàng không tồn tại.\nok buy fail\n".to_string();
                    };
                    let total_cost = tpl.price.saturating_mul(pot_qty as i32);
                    if role.stats.cash < total_cost {
                        return format!(
                            "msg Không đủ {total_cost} lượng bạc để mua x{pot_qty} [{}]!\nok buy fail\n",
                            tpl.name
                        );
                    }
                    let add_res = role.stats.add_potion(
                        &world.item_catalog,
                        detail,
                        level,
                        pot_qty,
                        &mut || world.next_uid.fetch_add(1, Ordering::Relaxed),
                    );
                    match add_res {
                        Ok(t) => {
                            role.stats.cash -= total_cost;
                            role.stat_dirty = false;
                            format!(
                                "msg Đã mua x{pot_qty} [{}] (-{total_cost} lượng).\n{}{}ok buy {item_key}\n",
                                t.name,
                                role.stats.stat_line(&world.player_tables),
                                role.stats.inv_lines()
                            )
                        }
                        Err("bag_full") => {
                            return "msg Hành trang đã đầy! Hãy dùng hoặc vứt bớt đồ trước khi mua.\nok buy fail\n".to_string();
                        }
                        Err(_) => {
                            return "msg Mặt hàng không tồn tại.\nok buy fail\n".to_string();
                        }
                    }
                } else {
                    match item_key {
                        "horse" => {
                            if role.stats.cash < 500 {
                                return "msg Không đủ 500 lượng bạc để mua Chiến Mã!\nok buy fail\n".to_string();
                            }
                            let uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                            let horse_item = crate::item::ItemCatalog::make_horse(
                                uid,
                                "赤兔",
                                60,
                                r"\spr\item\equip\horse\horse009.spr",
                            );
                            if role.stats.add_to_bag(horse_item).is_err() {
                                return "msg Hành trang không đủ chỗ trống (Chiến Mã cần 2×3 ô)!\nfail bag_full\n".to_string();
                            }
                            role.stats.cash -= 500;
                            role.stat_dirty = false;
                            format!(
                                "msg Đã mua [赤兔] (-500 lượng)! Mở Hành trang [I] để trang bị.\n{}{}ok buy horse\n",
                                role.stats.stat_line(&world.player_tables),
                                role.stats.inv_lines()
                            )
                        }
                        "gold_set" => {
                            if role.stats.cash < 10_000 {
                                return "msg Không đủ 10.000 lượng bạc để mua Rương Hoàng Kim!\nok buy fail\n".to_string();
                            }
                            return "msg Tính năng Rương Hoàng Kim đã ngừng hỗ trợ.\nok buy fail\n".to_string();
                            }
                        "weapon" | "armor" | "boot" | "belt" | "ring" => {
                            let (cost, want_detail) = match item_key {
                                "weapon" => (100, 0u8),
                                "armor" => (120, 2u8),
                                "boot" => (80, 5u8),
                                "belt" => (80, 6u8),
                                _ => (150, 3u8),
                            };
                            if role.stats.cash < cost {
                                return format!("msg Không đủ {cost} lượng bạc!\nok buy fail\n");
                            }
                            let seed = world.frames.load(Ordering::Relaxed).wrapping_add(role.stats.cash as u64);
                            let mut rolled = None;
                            for attempt in 0..48u64 {
                                let uid = world.next_uid.fetch_add(1, Ordering::Relaxed);
                                if let Some(it) = world.item_catalog.roll_equip_drop(
                                    role.stats.level.max(1) as i16,
                                    uid,
                                    seed.wrapping_add(attempt * 97),
                                ) {
                                    if it.detail == want_detail as u16 || attempt == 47 {
                                        rolled = Some(it);
                                        break;
                                    }
                                }
                            }
                            let Some(it) = rolled else {
                                return "msg Cửa hàng tạm hết món này.\nok buy fail\n".to_string();
                            };
                            let iname = it.name.clone();
                            if role.stats.add_to_bag(it).is_err() {
                                return "msg Hành trang không đủ chỗ trống!\nfail bag_full\n".to_string();
                            }
                            role.stats.cash -= cost;
                            role.stat_dirty = false;
                            format!(
                                "msg Đã mua [{iname}] (-{cost} lượng)!\n{}{}ok buy {item_key}\n",
                                role.stats.stat_line(&world.player_tables),
                                role.stats.inv_lines()
                            )
                        }
                        _ => return "msg Mặt hàng không tồn tại.\nok buy fail\n".to_string(),
                    }
                }
            };
            save_account_snapshot(world, &name);
            reply
        }
        "quit" => "bye\n".to_string(),
        _ => "fail unknown\n".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn admin_card_redeems_rewards_through_game_commands() {
        use crate::item::{BAG_CAPACITY, BAG_TABS};
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let root = DataRoot::open(path).expect("server data");
        let mut world = World {
            accounts: Default::default(),
            admin_card_accounts: HashSet::from(["cardtest".to_string()]),
            spawn_world: 53,
            spawn_x: 0,
            spawn_y: 0,
            frames: Default::default(),
            next_session: Default::default(),
            push_txs: Mutex::new(HashMap::new()),
            goddess: None,
            ladder: Default::default(),
            save_tx: None,
            tickets: Default::default(),
            online_count: Default::default(),
            bishop_tx: None,
            player_tables: PlayerTables::load(&root),
            item_catalog: ItemCatalog::load(&root),
            quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
            root: Mutex::new(root),
            loaded_worlds: Default::default(),
            indoor_worlds: Default::default(),
            revive_positions: Default::default(),
            default_revive: Default::default(),
            npcs: Default::default(),
            map_objs: Default::default(),
            gold_templates: Default::default(),
            repair_params: Default::default(),
            ground_items: Default::default(),
            next_uid: AtomicU32::new(1),
            obstacles: Default::default(),
            trades: Default::default(),
            teams: Default::default(),
            missions: Default::default(),
            projectiles: Default::default(),
            missiles: Default::default(),
            traps: Default::default(),
            trap_scripts: Default::default(),
            safe_zones: Default::default(),
            toggle_gate_tids: Default::default(),
        };
        world.tickets.lock().unwrap().insert("cardtest-ticket".into(), PendingTicket {
            account: "cardtest".into(),
            role: "CardTest".into(),
            expires_at: Instant::now() + Duration::from_secs(30),
        });
        let mut account = None;
        assert!(command("token cardtest-ticket", &mut account, 1, &world).starts_with("ok CardTest"));
        assert!(enter_role(&world, "unlisted", "NoAdminCard", 2).starts_with("ok "));
        assert!(!command("inv", &mut Some("unlisted".into()), 2, &world).contains("Thẻ_Admin"));
        let card = {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("cardtest").unwrap().role.as_mut().unwrap();
            role.stats.faction = "唐门".into();
            role.stats.bag.iter().find(|it| crate::admin_card::is_card(it)).unwrap().clone()
        };
        let use_card = format!("useitem {}", card.uid);
        let run = |cmd: &str| command(cmd, &mut account.clone(), 1, &world);

        assert_eq!(command(&use_card, &mut account.clone(), 2, &world), "fail admin_card_denied
");
        assert!(run(&use_card).contains("Kỹ năng 90 và 120"));
        assert!(run("choose 0").contains("Kỹ năng 120"));
        assert_eq!(command("choose 2", &mut account.clone(), 2, &world), "dlg_close
fail admin_card_denied
");
        // Skill 710 is a post-SHXT 120 skill absent from SHXT 2006 `skills.txt`.
        let _ = run("choose 2");
        assert!(run(&use_card).contains("Thẻ Admin"));
        run("choose 0");
        assert!(run("choose 1").contains("skill 339 20"));

        for (choice, count) in [6, 5, 9, 4, 4].into_iter().enumerate() {
            run(&use_card);
            assert!(run("choose 2").contains("An Bang"));
            let reply = run(&format!("choose {choice}"));
            assert!(reply.contains(&format!("Đã nhận {count} trang bị")), "{reply}");
        }
        run(&use_card);
        assert!(run("choose 1").contains("Băng Hàn"));
        assert!(run("choose 0").contains("Đã nhận 5 trang bị"));
        run(&use_card);
        assert!(run("choose 3").contains("Ô Vân Đạp Tuyết"));
        assert!(run("choose 4").contains("Chiếu Dạ Ngọc Sư Tử"));
        assert!(run("choose 0").contains("Đã nhận 1 trang bị"));
        run(&use_card);
        run("choose 4");
        assert!(run("choose 0").contains("Đã nhận 1 trang bị"));

        {
            let accounts = world.accounts.lock().unwrap();
            let role = accounts["cardtest"].role.as_ref().unwrap();
            let saved = role.to_role_data("cardtest");
            let restored = Role::from_role_data(
                &saved, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 32, 32),
            );
            // Skill 710 is post-SHXT (120); verify 9x skill 339 and Admin Card persistence.
            assert_eq!(restored.stats.have_magic(339), 20);
            assert!(restored.stats.bag.iter().any(|it| it.uid == card.uid && crate::admin_card::is_card(it)));
            assert!(restored.stats.bag.iter().any(|it| it.detail == 10 && it.req_level == 80));
        }

        for detail in 0..10 {
            let blue = world.item_catalog.make_card_blue(detail, 1, 100 + u32::from(detail)).unwrap();
            assert_eq!(blue.quality, 1);
            assert_eq!(blue.detail, u16::from(detail));
        }
        // Authentic SHXT 2006 horse.txt contains 10 level-80+ mounts (37 was post-SHXT).
        assert_eq!(world.item_catalog.templates.iter().filter(|it| it.detail == 10 && it.req_level >= 80).count(), 10);

        let stats = || world.accounts.lock().unwrap()["cardtest"].role.as_ref().unwrap().stats.clone();
        let open_page = |page: usize| {
            run(&use_card);
            run(&format!("choose {page}"))
        };
        // Every page ends with a choice that closes the menu and gives nothing.
        let leave = |page: String| {
            let last = page.lines().filter(|l| l.starts_with("dlg_opt ")).last().unwrap().to_string();
            let idx = last.strip_prefix("dlg_opt ").and_then(|l| l.strip_suffix(" Thoát")).expect(&last);
            let before = run("inv");
            assert_eq!(run(&format!("choose {idx}")), "dlg_close\nok choose\n");
            assert!(world.accounts.lock().unwrap()["cardtest"].role.as_ref().unwrap().dialog.is_none());
            assert_eq!(run("inv"), before);
        };
        leave(run(&use_card));
        for page in 0..7 {
            leave(open_page(page));
        }
        for option in [3, 4] {
            open_page(6);
            leave(run(&format!("choose {option}")));
        }

        assert!(open_page(5).contains("cấp hiện tại: 1)"));
        assert!(run("choose 7").contains("stat series=1 level=200 "));
        open_page(5);
        assert!(run("choose 8").contains("đang ở cấp 200"), "+10 at the highest level");
        assert_eq!((stats().level, stats().skill_points, stats().attr_points), (200, 199, 995));
        open_page(5);
        let down = run("choose 0");
        // Skill 710 is post-SHXT (120); verify level-down resets 9x skill 339 instead.
        assert!(down.contains("level=60 ") && down.contains("skill 339 0 20"), "{down}");
        open_page(5);
        run("choose 9");
        assert_eq!(stats().level, 61);

        // Points with a typed amount: only one good number from the right session counts.
        let ask = |option: usize| {
            assert!(open_page(6).contains("Điểm tiềm năng"));
            run(&format!("choose {option}"))
        };
        assert!(ask(0).contains("num_input 100000\n"));
        let before = stats().skill_points;
        assert_eq!(command("dlg_number 5", &mut account.clone(), 2, &world), "fail dlg_number\n");
        assert!(run("dlg_number 5").contains(&format!("spoint={} ", before + 5)));
        assert_eq!(run("dlg_number 5"), "fail dlg_number\n");
        assert_eq!(stats().skill_points, before + 5);
        for bad in ["0", "-3", "100001", "99999999999", "x", ""] {
            ask(1);
            let before = stats().attr_points;
            assert!(run(&format!("dlg_number {bad}")).ends_with("fail dlg_number\n"), "{bad:?}");
            assert_eq!(run("dlg_number 1"), "fail dlg_number\n", "a bad number uses up the prompt");
            assert_eq!(stats().attr_points, before);
        }
        ask(0);
        run("dialog_close");
        assert_eq!(run("dlg_number 5"), "fail dlg_number\n");

        world.accounts.lock().unwrap().get_mut("cardtest").unwrap().role.as_mut().unwrap().stats.cash = 0;
        ask(2);
        assert!(run("dlg_number 100000").contains("cash=1000000000 "));
        ask(2);
        assert!(run("dlg_number 100000").contains("cash=2000000000 "));
        ask(2);
        assert!(run("dlg_number 1").contains("Vượt quá"));
        assert_eq!(stats().cash, 2_000_000_000);

        assert!(open_page(6).contains("Danh vọng"));
        run("choose 3");
        assert!(run("choose 4").contains("repute=500 "));
        open_page(6);
        run("choose 4");
        assert!(run("choose 0").contains("lead 2 100 "));
        open_page(6);
        run("choose 4");
        assert!(run("choose 1").contains("num_input 1000000000\n"));
        assert!(run("dlg_number 1000000000").contains("kinh nghiệm lãnh đạo"));
        assert_eq!(stats().lead_exp, 1_000_000_100);

        {
            let want = stats();
            let accounts = world.accounts.lock().unwrap();
            let saved = accounts["cardtest"].role.as_ref().unwrap().to_role_data("cardtest");
            let back = Role::from_role_data(
                &saved, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 32, 32),
            ).stats;
            let key = |s: &CharacterStats| (s.level, s.skill_points, s.attr_points, s.cash, s.repute(), s.lead_exp, s.life_max);
            assert_eq!(key(&back), key(&want));
        }

        // Leave enough space for the first reward only. The entire transaction must fail.
        let before = {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("cardtest").unwrap().role.as_mut().unwrap();
            role.stats.bag = vec![card.clone()];
            let mut filler = card.clone();
            filler.genre = crate::item::ITEM_GENRE_QUEST;
            for i in 0..(usize::from(BAG_TABS) * BAG_CAPACITY - 5) {
                filler.uid = 1000 + i as u32;
                filler.grid_x = u8::MAX;
                filler.grid_y = u8::MAX;
                role.stats.add_to_bag(filler.clone()).unwrap();
            }
            role.stats.inv_lines()
        };
        run(&use_card);
        run("choose 2");
        assert!(run("choose 4").contains("không đủ chỗ"));
        assert_eq!(run("inv"), format!("{before}ok inv
"));

        assert!(run(&use_card).contains("Thẻ Admin"));
        world.admin_card_accounts.clear();
        assert!(command("choose 4", &mut account, 1, &world).contains("admin_card_denied"));

        world.admin_card_accounts.insert("cardtest".into());
        for cmd in [use_card.as_str(), "choose 6", "choose 0"] {
            command(cmd, &mut account, 1, &world);
        }
        world.admin_card_accounts.clear();
        assert!(command("dlg_number 5", &mut account, 1, &world).contains("admin_card_denied"));
    }

    #[test]
    fn baling_safe_zone_is_watertight_at_all_gates() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let slots = crate::world::load_worlds(&root);
        let Some(slot) = slots.iter().find(|s| s.id == 53) else { return };
        let Some(map) = crate::region::load_map(&root, slot) else { return };
        let (reg, cell) = jx_data::locate(52100, 97700);
        assert_eq!(reg, (101, 95));
        let g = map.obstacles.get(&reg).expect("region (101, 95) obstacles");
        assert!(!jx_data::is_blocked(g, cell), "(52100, 97700) must be walkable");

        let scripts = index_trap_scripts(&root);
        let (safe_zones, _) = build_safe_zones(&root, &[map], &scripts);
        let safe = safe_zones.get(&53).expect("world 53 safe zone");

        // Spawn + Tangmen guard + all 4 gate IN points are inside safe zone
        assert!(safe.contains(&(50432 / 32, 100864 / 32)));
        assert!(safe.contains(&(51623 / 32, 101582 / 32)));
        for pt in [(1652, 3237), (1542, 3116), (1564, 3251), (1628, 3100)] {
            assert!(safe.contains(&pt), "missing gate IN {pt:?}");
        }

        // Half-diagonal obstacle cells along walkable street edges in Ba Lăng Huyện (197, 196)
        // must be included in safe_zones so brushing walls doesn't flip fight_state.
        for pt in [
            (1582, 3138), // LT1
            (1581, 3139), // LT1
            (1580, 3140), // LT1
            (1578, 3144), // LT1
            (1583, 3148), // RB1
            (1583, 3151), // RT1
        ] {
            assert!(safe.contains(&pt), "missing half-diagonal walkway cell {pt:?}");
        }

        // Gate OUT points + East Gate edge gap + wild deer + north wilds (521, 977) are outside safe zone
        for pt in [
            (1654, 3242),
            (1539, 3112),
            (1562, 3256),
            (1631, 3096),
            (1657, 3236),
            (54000 / 32, 100651 / 32),
            (48414 / 32, 99947 / 32),
            (52100 / 32, 97700 / 32),
        ] {
            assert!(!safe.contains(&pt), "leak at {pt:?}");
        }
    }

    #[test]
    fn half_diagonal_wall_keeps_safe_zone_watertight() {
        // Build a synthetic single-region map with a diagonal wall of LT cells
        // separating bottom-right (safe interior) from top-left (outside).
        // Wall cells: (x, y) where x + y == 6 for x in 0..=6, plus full walls
        // sealing the rest of the 16x32 region border.
        let mut grid = Box::new([0u8; 16 * 32]);
        let full = (jx_data::OBSTACLE_TYPE_FULL << 4) | jx_data::OBSTACLE_NORMAL;
        let lt = (jx_data::OBSTACLE_TYPE_LT << 4) | jx_data::OBSTACLE_NORMAL;
        for x in 0..16 {
            for y in 0..32 {
                if x == 0 || x == 15 || y == 0 || y == 31 {
                    grid[x * 32 + y] = full;
                }
            }
        }
        // Diagonal LT barrier from (1, 5) to (5, 1): open on (+x, +y), blocked on (-x, -y)
        for i in 1..=5 {
            grid[i * 32 + (6 - i)] = lt;
        }
        // Place a dummy toggle gate trap far inside the interior border so BFS runs
        let mut traps = HashMap::new();
        traps.insert((14, 30), 999_999u32);
        let mut trap_scripts = HashMap::new();
        // Use a real toggle-gate script from data/server if available; otherwise skip
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let real_scripts = index_trap_scripts(&root);
        let Some((_, toggle_vpath)) = real_scripts.iter().find(|(_, vp)| {
            root.read_text(vp).is_ok_and(|t| {
                let c: String = t.chars().filter(|ch| !ch.is_whitespace()).collect();
                c.contains("SetFightState(0)") && c.contains("SetFightState(1)")
            })
        }) else {
            return;
        };
        trap_scripts.insert(999_999u32, toggle_vpath.clone());

        let mut obstacles = HashMap::new();
        obstacles.insert((0, 0), grid);
        let map = crate::region::LoadedMap {
            id: 9999,
            folder: "diag_test".into(),
            indoor: false,
            cells: 512,
            spawn_x: 8 * 32 + 16,
            spawn_y: 8 * 32 + 16,
            obstacles,
            real_regions: [(0, 0)].into_iter().collect(),
            traps,
            npcs: Vec::new(),
            objs: Vec::new(),
        };
        let (safe_zones, _) = build_safe_zones(&root, &[map], &trap_scripts);
        let safe = safe_zones.get(&9999).expect("synthetic safe zone");

        // Interior and the open-facing LT diagonal wall cells must be safe
        assert!(safe.contains(&(8, 8)));
        for i in 1..=5 {
            assert!(safe.contains(&(i as i32, (6 - i) as i32)), "missing LT cell ({i}, {})", 6 - i);
        }
        // Top-left side behind the LT diagonal wall must NOT leak into safe_zones
        assert!(!safe.contains(&(1, 1)), "BFS leaked across LT diagonal wall to (1, 1)");
        assert!(!safe.contains(&(2, 2)), "BFS leaked across LT diagonal wall to (2, 2)");
        assert!(!safe.contains(&(2, 3)), "BFS leaked across LT diagonal wall to (2, 3)");
    }

    #[test]
    fn server_jump_raycast_leaps_jumpfly_and_stops_at_normal_wall() {
        let mut obs = HashMap::new();
        let mut g = Box::new([0u8; 16 * 32]);
        // Place low fence (OBSTACLE_JUMP_FLY) at gx=5, and solid wall (OBSTACLE_NORMAL) at gx=9 along gy=5
        g[5 * 32 + 5] = jx_data::OBSTACLE_JUMP_FLY;
        g[9 * 32 + 5] = jx_data::OBSTACLE_NORMAL;
        obs.insert((53, 0, 0), g);
        let traps = HashMap::new();
        let toggle = HashSet::new();

        // Jump east across gx=5 from gx=3 -> lands past gx=5 at gx=7..8, stopped before wall gx=9
        let land = compute_jump_pos(&obs, &traps, &toggle, 53, 3 * 32 + 16, 5 * 32 + 16, 12 * 32, 5 * 32 + 16)
            .expect("should jump across OBSTACLE_JUMP_FLY fence");
        let lx_cell = land.0.div_euclid(32);
        assert!(lx_cell > 5 && lx_cell < 9, "landed at cell {lx_cell}, pos {land:?}");

        // Right next to solid wall at gx=8 aiming into gx=9 -> rejected
        let blocked = compute_jump_pos(&obs, &traps, &toggle, 53, 8 * 32 + 24, 5 * 32 + 16, 10 * 32, 5 * 32 + 16);
        assert!(blocked.is_none(), "expected blocked against normal wall, got {blocked:?}");
    }

    #[test]
    fn role_data_roundtrip_preserves_buffed_max_without_double_count() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let catalog = ItemCatalog::load(&root);

        let mut role = Role {
            name: "Huy".into(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: CharacterStats::new_wood(&tables),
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
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
        };
        let base_hp = role.stats.life_max;
        role.stats.add_to_bag(ItemInstance {
            uid: 10,
            name: "测试衣".into(),
            genre: crate::item::ITEM_GENRE_EQUIP,
            count: 1,
            detail: 2,
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_faction: None,
            quality: 1,
            price: 100,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 30,
            attack_rating_pct: 0,
            durability: 15,
            max_durability: 15,
            width: 2,
            height: 3,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![MagicLine { attr_id: 85, val: 25, param3: 0 }],
            magic_times: Vec::new(),
        }).unwrap();
        role.stats.equip_from_bag(10, &tables).unwrap();
        assert_eq!(role.stats.life_max, base_hp + 25);
        role.stats.life = role.stats.life_max;

        let mut obs = HashMap::new();
        obs.insert((53, 50432 / 512, 100864 / 1024), Box::new([0u8; 16 * 32]));

        let data = role.to_role_data("huy");
        assert_eq!(data.life_max, base_hp);
        let restored = Role::from_role_data(&data, &tables, &catalog, &obs, (53, 50432, 100864));
        assert_eq!(restored.stats.life_max, base_hp + 25);
        assert_eq!(restored.stats.life, base_hp + 25);
        assert_eq!(restored.stats.defense(), role.stats.defense());
    }

    #[test]
    fn role_data_roundtrip_preserves_horse_slot_10() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let catalog = ItemCatalog::load(&root);

        let mut role = Role {
            name: "Huy".into(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: CharacterStats::new_wood(&tables),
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
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
        };
        role.stats.level = 36;
        (role.stats.pk_value, role.stats.exp) = (7, -50);
        let horse = ItemInstance {
            uid: 198,
            name: "Hồng Mã".into(),
            genre: crate::item::ITEM_GENRE_EQUIP,
            count: 1,
            detail: 10,
            particular: 4,
            series: 0,
            level: 3,
            req_level: 30,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_faction: None,
            quality: 0,
            price: 10000,
            icon: r"\spr\item\equip\horse\horse002.spr".into(),
            obj_idx: 40,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 2,
            height: 3,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![
                MagicLine { attr_id: 111, val: 20, param3: 0 },
                MagicLine { attr_id: 85, val: 20, param3: 0 },
            ],
            magic_times: Vec::new(),
        };
        role.stats.add_to_bag(horse).unwrap();
        role.stats.equip_from_bag(198, &tables).unwrap();
        assert!(role.stats.equipped[10].is_some());

        let data = role.to_role_data("huy");
        assert_eq!(data.equipped.len(), 11);
        assert_eq!(data.equipped[10].as_ref().map(|i| i.uid), Some(198));

        let json = serde_json::to_string(&data).unwrap();
        let parsed: RoleData = serde_json::from_str(&json).unwrap();
        let mut obs = HashMap::new();
        obs.insert((53, 50432 / 512, 100864 / 1024), Box::new([0u8; 16 * 32]));
        let restored = Role::from_role_data(&parsed, &tables, &catalog, &obs, (53, 50432, 100864));
        assert_eq!((restored.stats.pk_value, restored.stats.exp), (7, -50));
        let worn_horse = restored.stats.equipped[10].as_ref().expect("horse preserved in slot 10");
        assert_eq!(worn_horse.uid, 198);
        assert_eq!(worn_horse.name, "Hồng Mã");
        assert_eq!(worn_horse.particular, 4);
        assert_eq!(worn_horse.level, 3);
    }

    #[test]
    fn starter_spawns_for_baling_and_jiangjin_are_walkable() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let slots = crate::world::load_worlds(&root);
        let mut loaded_worlds = HashMap::new();
        let mut obstacles = HashMap::new();
        for wid in [20i32, 53, 99, 100, 101] {
            let Some(slot) = slots.iter().find(|s| s.id == wid) else { return };
            let Some(map) = crate::region::load_map(&root, slot) else { return };
            loaded_worlds.insert(wid, (map.spawn_x, map.spawn_y));
            for (k, g) in map.obstacles {
                obstacles.insert((wid, k.0, k.1), g);
            }
        }
        let (revive_positions, default_revive) = load_revive_positions(&root);
        let fallback = (53, loaded_worlds[&53].0, loaded_worlds[&53].1);

        for wid in [53i32, 20, 99, 100, 101] {
            let sp = resolve_starter_spawn(
                &obstacles,
                &loaded_worlds,
                &revive_positions,
                &default_revive,
                fallback,
                wid,
            );
            assert_eq!(sp.0, wid);
            assert!(
                is_walkable_pos(&obstacles, wid, sp.1, sp.2),
                "world {wid} spawn {sp:?} not walkable"
            );
        }

        // Unknown / unloaded world ID safely falls back to Ba Lăng Huyện (53)
        let sp_unk = resolve_starter_spawn(
            &obstacles,
            &loaded_worlds,
            &revive_positions,
            &default_revive,
            fallback,
            999,
        );
        assert_eq!(sp_unk, fallback);
    }

    #[test]
    fn starter_villages_99_100_101_have_watertight_safe_zones() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let slots = crate::world::load_worlds(&root);
        let cases = [
            (20i32, (113472, 199232), (108000, 190000)),
            (99i32, (52160, 102368), (48000, 95000)),
            (100i32, (51616, 101920), (46000, 95000)),
            (101i32, (54048, 100896), (47000, 94000)),
        ];
        let mut maps = Vec::new();
        for &(wid, _, _) in &cases {
            let slot = slots.iter().find(|s| s.id == wid).expect("starter slot");
            maps.push(crate::region::load_map(&root, slot).expect("starter map"));
        }
        let scripts = index_trap_scripts(&root);
        let (safe_zones, _) = build_safe_zones(&root, &maps, &scripts);
        for (wid, in_pt, out_pt) in cases {
            let safe = safe_zones
                .get(&wid)
                .unwrap_or_else(|| panic!("world {wid} missing safe zone"));
            assert!(!safe.is_empty(), "world {wid} empty safe zone");
            assert!(
                safe.contains(&(in_pt.0 / 32, in_pt.1 / 32)),
                "world {wid} revive {in_pt:?} outside safe zone"
            );
            assert!(
                !safe.contains(&(out_pt.0 / 32, out_pt.1 / 32)),
                "world {wid} wilds {out_pt:?} leaked into safe zone"
            );
        }
    }

    #[test]
    fn all_ten_sect_hqs_and_five_starters_have_open_revive_positions() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let slots = crate::world::load_worlds(&root);
        let target_worlds: [i32; 24] = [
            20, 53, 99, 100, 101, 174, // starter villages + Long Tuyền Thôn
            13, 25, 49, 59, 81, 103, 115, 131, 154, 183, // 10 sect HQs
            1, 2, 11, 37, 121, 153, 162, 176, // 8 iconic cities/towns/maps
        ];
        let mut obstacles = HashMap::new();
        for wid in target_worlds {
            let slot = slots
                .iter()
                .find(|s| s.id == wid)
                .unwrap_or_else(|| panic!("missing world {wid} in WorldSet.ini"));
            let map = crate::region::load_map(&root, slot)
                .unwrap_or_else(|| panic!("failed to load world {wid}"));
            for (k, g) in map.obstacles {
                obstacles.insert((wid, k.0, k.1), g);
            }
        }
        let (revive_positions, default_revive) = load_revive_positions(&root);

        for wid in target_worlds {
            assert!(
                default_revive.contains_key(&wid),
                "world {wid} missing from RevivePos.ini"
            );
            let pts: Vec<(i32, i32, i32)> = revive_positions
                .iter()
                .filter_map(|(&(w, rid), &(x, y))| (w == wid).then_some((rid, x, y)))
                .collect();
            assert!(!pts.is_empty(), "world {wid} has no revive points");
            for (rid, rx, ry) in pts {
                assert!(
                    is_open_walkable_pos(&obstacles, wid, rx, ry, MIN_OUTDOOR_OPEN_CELLS),
                    "world {wid} revive id={rid} ({rx}, {ry}) is blocked or inside isolated pocket"
                );
            }
        }

        // Exact Ngũ Độc Giáo (world 183) revive entries + trapped pocket detection
        assert_eq!(revive_positions.get(&(183, 70)), Some(&(55872, 85536)));
        assert_eq!(revive_positions.get(&(183, 71)), Some(&(47712, 101664)));
        assert!(!is_walkable_pos(&obstacles, 183, 43264, 93696), "wor midpoint is blocked");
        assert!(is_walkable_pos(&obstacles, 183, 43184, 93744), "pocket cell itself is walkable");
        assert!(
            !is_open_walkable_pos(&obstacles, 183, 43184, 93744, MIN_OUTDOOR_OPEN_CELLS),
            "(43184, 93744) must be detected as a trapped isolated pocket"
        );
    }

    #[test]
    fn nhan_dang_son_loads_with_npcs_traps_and_open_entry() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let slots = crate::world::load_worlds(&root);
        let slot = slots
            .iter()
            .find(|s| s.id == 195)
            .expect("missing world 195 (Nhạn Đãng Sơn) in WorldSet.ini");
        let map = crate::region::load_map(&root, slot)
            .expect("failed to load world 195 (Nhạn Đãng Sơn)");
        assert!(!map.obstacles.is_empty(), "world 195 has no obstacle grids");
        assert!(!map.npcs.is_empty(), "world 195 has no baked NPCs");
        assert!(!map.traps.is_empty(), "world 195 has no traps");

        let mut obstacles = HashMap::new();
        for (k, g) in map.obstacles {
            obstacles.insert((195, k.0, k.1), g);
        }
        // Arrival point from Long Tuyền Thôn: NewWorld(195, 682, 2863) -> pixels (21824, 91616)
        assert!(
            is_open_walkable_pos(&obstacles, 195, 682 * 32, 2863 * 32, MIN_OUTDOOR_OPEN_CELLS),
            "world 195 entry (682, 2863) from Long Tuyền Thôn is blocked or trapped"
        );
    }

    /// A server with the real item tables, no maps, and one role in game.
    fn world_with_role(acct: &str) -> Option<World> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let root = DataRoot::open(path).ok()?;
        let player_tables = PlayerTables::load(&root);
        let item_catalog = ItemCatalog::load(&root);
        let data = jx_role::starter_role_data(acct, "Tester", 1, 0, 53);
        let role = Role::from_role_data(&data, &player_tables, &item_catalog, &HashMap::new(), (53, 1, 1));
        let account = Account { password: String::new(), role: Some(role), active_session: Some(1) };
        Some(World {
            accounts: Mutex::new(HashMap::from([(acct.to_string(), account)])),
            admin_card_accounts: Default::default(),
            spawn_world: 53,
            spawn_x: 1,
            spawn_y: 1,
            frames: AtomicU64::new(0),
            projectiles: Mutex::new(Vec::new()),
        missiles: Mutex::new(Vec::new()),
            next_session: AtomicU64::new(2),
            push_txs: Mutex::new(HashMap::new()),
            goddess: None,
            ladder: Default::default(),
            save_tx: None,
            tickets: Default::default(),
            online_count: Default::default(),
            bishop_tx: None,
            gold_templates: NpcGoldTemplateTable::load(&root),
            quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
            root: Mutex::new(root),
            player_tables,
            loaded_worlds: HashMap::new(),
            indoor_worlds: HashSet::new(),
            revive_positions: HashMap::new(),
            default_revive: HashMap::new(),
            npcs: Mutex::new(Vec::new()),
            map_objs: Vec::new(),
            item_catalog,
            repair_params: Default::default(),
            ground_items: Mutex::new(Vec::new()),
            next_uid: AtomicU32::new(1),
            obstacles: HashMap::new(),
            trades: Default::default(),
            teams: Default::default(),
            missions: Default::default(),
            traps: HashMap::new(),
            trap_scripts: HashMap::new(),
            safe_zones: HashMap::new(),
            toggle_gate_tids: HashSet::new(),
        })
    }

    fn add_role(world: &World, acct: &str, faction: &str) {
        let data = jx_role::starter_role_data(acct, acct, 1, 0, 53);
        let mut role =
            Role::from_role_data(&data, &world.player_tables, &world.item_catalog, &HashMap::new(), (53, 1, 1));
        role.stats.faction = faction.into();
        let account = Account { password: String::new(), role: Some(role), active_session: Some(9) };
        world.accounts.lock().unwrap().insert(acct.into(), account);
    }

    #[test]
    fn only_the_people_of_a_channel_read_it() {
        let Some(world) = world_with_role("me") else { return };
        add_role(&world, "mate", "唐门");
        add_role(&world, "kin", "少林派");
        add_role(&world, "other", "唐门");
        let say = |line: &str| command(line, &mut Some("me".to_string()), 1, &world);
        let readers = || {
            let mut accounts = world.accounts.lock().unwrap();
            let mut out: Vec<String> = accounts
                .iter_mut()
                .filter_map(|(n, a)| {
                    let events = std::mem::take(&mut a.role.as_mut().unwrap().pending_events);
                    (!events.is_empty()).then(|| n.clone())
                })
                .collect();
            out.sort();
            out
        };
        assert!(say("say all xin chào").ends_with("ok say\n"));
        assert_eq!(readers(), ["kin", "mate", "other"]);
        for closed in ["whisper", "tong"] {
            assert!(say(&format!("say {closed} bí mật")).ends_with("fail channel_closed\n"));
            assert!(readers().is_empty(), "{closed}");
        }
        assert!(say("say team a").ends_with("fail no_team\n"));
        assert!(say("say faction a").ends_with("fail no_faction\n"));
        assert!(readers().is_empty());

        world.accounts.lock().unwrap().get_mut("me").unwrap().role.as_mut().unwrap().stats.faction = "少林派".into();
        assert!(say("say faction a").starts_with("chat faction Tester a\n"));
        assert_eq!(readers(), ["kin"]);
        world.teams.lock().unwrap().make_for_test("me", &["mate"]);
        assert!(say("say team a").ends_with("ok say\n"));
        assert_eq!(readers(), ["mate"]);
    }

    #[test]
    fn death_calc_exp_splits_by_damage_checks_range_and_picks_drop_owner() {
        let Some(world) = world_with_role("killer") else { return };
        add_role(&world, "top", "少林派");
        add_role(&world, "mate", "少林派");
        add_role(&world, "far", "唐门");
        {
            let mut accounts = world.accounts.lock().unwrap();
            for (acct, x, y) in [("killer", 1000, 1000), ("top", 1500, 1000), ("mate", 1050, 1000), ("far", 2024, 1000)] {
                let r = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
                r.world = 53;
                r.x = x;
                r.y = y;
                r.stats.level = 10;
                r.stats.exp = 0;
                r.stats.next_exp = 10000;
            }
        }
        world.teams.lock().unwrap().make_for_test("top", &["mate"]);

        let ev = NpcDeathEvent {
            acct: "killer".into(),
            npc_id: 99,
            exp: 1000,
            hp_max: 1000,
            npc_level: 10,
            npc_elite: 0,
            npc_name: "TestMob".into(),
            npc_world: 53,
            npc_x: 1000,
            npc_y: 1000,
            has_drops: false,
            drop_rate_file: String::new(),
            treasure: 0,
            series: 0,
            script: String::new(),
            prev_temps: [0, 0, 0],
            damage_records: vec![
                ("top".into(), 600),
                ("killer".into(), 100),
                ("far".into(), 300),
            ],
        };
        let res = {
            let mut accounts = world.accounts.lock().unwrap();
            distribute_npc_death_exp(&world, &mut accounts, &ev)
        };
        // Killer (solo, in range) gets 100 EXP.
        assert_eq!(res.killer_exp, (100, 0));
        // Drop owner is the highest-damage party ("top"'s team) -> nearest member ("mate").
        assert_eq!(res.drop_owner.as_deref(), Some("mate"));

        let accounts = world.accounts.lock().unwrap();
        let top_r = accounts.get("top").unwrap().role.as_ref().unwrap();
        let mate_r = accounts.get("mate").unwrap().role.as_ref().unwrap();
        let far_r = accounts.get("far").unwrap().role.as_ref().unwrap();
        // Team pool = 600 EXP split equally (65% each = 390).
        assert_eq!(top_r.stats.exp, 390);
        assert_eq!(mate_r.stats.exp, 390);
        assert!(top_r.pending_events.iter().any(|l| l.contains("390")));
        assert!(mate_r.pending_events.iter().any(|l| l.contains("390")));
        // Solo player at distance == 1024 (strict <) gets nothing.
        assert_eq!(far_r.stats.exp, 0);
        assert!(far_r.pending_events.is_empty());
    }

    /// Puts plain items of the given `(uid, width, height, tab, x, y)` in a room.
    fn fill(world: &World, box_room: bool, items: &[(u32, u8, u8, u8, u8, u8)]) {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.open_box_at = Some((role.world, role.x, role.y));
        let room = if box_room { &mut role.stats.store_box } else { &mut role.stats.bag };
        room.clear();
        for &(uid, width, height, grid_tab, grid_x, grid_y) in items {
            let mut it = ItemCatalog::make_horse(uid, "x", 1, "a.spr");
            (it.width, it.height, it.grid_tab, it.grid_x, it.grid_y) = (width, height, grid_tab, grid_x, grid_y);
            room.push(it);
        }
    }

    fn places(world: &World, box_room: bool) -> Vec<(u32, u8, u8, u8)> {
        let accounts = world.accounts.lock().unwrap();
        let stats = &accounts["acc"].role.as_ref().unwrap().stats;
        let room = if box_room { &stats.store_box } else { &stats.bag };
        let mut out: Vec<_> = room.iter().map(|i| (i.uid, i.grid_tab, i.grid_x, i.grid_y)).collect();
        out.sort();
        out
    }

    #[test]
    fn an_item_put_on_another_one_changes_places_with_it() {
        let Some(world) = world_with_role("acc") else { return };
        let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

        // Same size: they change places. The reply names the item that made room.
        fill(&world, false, &[(101, 1, 1, 0, 0, 0), (102, 1, 1, 1, 5, 5)]);
        assert!(run("bag_move 101 1 5 5").ends_with("ok bag_move 101 102\n"));
        assert_eq!(places(&world, false), [(101, 1, 5, 5), (102, 0, 0, 0)]);

        // The old place of the small item is too small for the sword: first free place.
        fill(&world, false, &[(101, 1, 1, 0, 5, 9), (102, 2, 4, 0, 0, 0)]);
        assert!(run("bag_move 101 0 1 1").ends_with("ok bag_move 101 102\n"));
        assert_eq!(places(&world, false), [(101, 0, 1, 1), (102, 0, 2, 0)]);

        // The two overlap after the exchange unless the sword looks for another place.
        fill(&world, false, &[(101, 2, 2, 0, 0, 0), (102, 2, 2, 0, 2, 0)]);
        assert!(run("bag_move 101 0 1 0").ends_with("ok bag_move 101 102\n"));
        assert_eq!(places(&world, false), [(101, 0, 1, 0), (102, 0, 3, 0)]);

        // Two items in the way: refused, nothing moves.
        let two = [(101, 2, 1, 0, 0, 0), (102, 1, 1, 0, 2, 0), (103, 1, 1, 0, 3, 0)];
        fill(&world, false, &two);
        assert!(run("bag_move 101 0 2 0").ends_with("fail no_space\n"));
        assert_eq!(places(&world, false), [(101, 0, 0, 0), (102, 0, 2, 0), (103, 0, 3, 0)]);

        // Bag and chest, both ways.
        fill(&world, false, &[(101, 1, 2, 0, 0, 0)]);
        fill(&world, true, &[(201, 1, 1, 2, 3, 3)]);
        assert!(run("box_put 101 2 3 2").ends_with("ok box_put 101 201\n"));
        assert_eq!((places(&world, false), places(&world, true)), (vec![(201, 0, 0, 0)], vec![(101, 2, 3, 2)]));
        assert!(run("box_take 101 0 0 0").ends_with("ok box_take 101 201\n"));
        assert_eq!((places(&world, false), places(&world, true)), (vec![(101, 0, 0, 0)], vec![(201, 2, 3, 2)]));
        fill(&world, true, &[(201, 1, 1, 0, 0, 0), (202, 1, 1, 0, 1, 0)]);
        assert!(run("box_move 201 0 1 0").ends_with("ok box_move 201 202\n"));
        assert_eq!(places(&world, true), [(201, 0, 1, 0), (202, 0, 0, 0)]);

        // A full bag has no room for the larger item of the chest: refused, nothing is lost.
        let full: Vec<_> =
            (0..300u32).map(|i| (1000 + i, 1, 1, (i / 60) as u8, (i % 6) as u8, (i % 60 / 6) as u8)).collect();
        fill(&world, false, &full);
        fill(&world, true, &[(201, 1, 2, 0, 0, 0)]);
        let before = (places(&world, false), places(&world, true));
        assert!(run("box_put 1000 0 0 0").ends_with("fail box_no_space\n"));
        assert_eq!((places(&world, false), places(&world, true)), before);
    }

    #[test]
    fn a_worn_item_goes_to_the_asked_cell_or_stays_worn() {
        let Some(world) = world_with_role("acc") else { return };
        let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
        let wear = || {
            let mut it = ItemCatalog::make_horse(50, "x", 1, "a.spr");
            (it.width, it.height) = (2, 2);
            world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().stats.equipped[10] = Some(it);
        };
        let worn = || world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.equipped[10].is_some();

        wear();
        fill(&world, false, &[(101, 1, 1, 1, 0, 0)]);
        // Taken cells, outside the grid, no such page, half a place: nothing moves.
        for (place, reason) in [
            ("1 0 0", "fail bag_no_space"),
            ("0 5 0", "fail bag_no_space"),
            ("0 255 255", "fail bag_no_space"),
            ("5 0 0", "fail invalid_tab"),
            ("0 1", "fail unequip <slot> [tab gx gy]"),
            ("0 1 x", "fail unequip <slot> [tab gx gy]"),
            ("0 1 1 1", "fail unequip <slot> [tab gx gy]"),
        ] {
            let reply = run(&format!("unequip 10 {place}"));
            assert!(reply.ends_with(&format!("{reason}\n")), "{place}: {reply}");
            assert!(worn() && places(&world, false) == [(101, 1, 0, 0)], "{place}");
        }
        assert!(run("unequip 10 1 3 4").ends_with("ok unequip 10\n"));
        assert!(!worn());
        assert_eq!(places(&world, false), [(50, 1, 3, 4), (101, 1, 0, 0)]);

        // Without a place it goes to the first free one, as before.
        wear();
        fill(&world, false, &[(101, 1, 1, 0, 0, 0)]);
        assert!(run("unequip 10").ends_with("ok unequip 10\n"));
        assert_eq!(places(&world, false), [(50, 0, 1, 0), (101, 0, 0, 0)]);
    }

    #[test]
    fn the_same_medicine_still_stacks_instead_of_changing_places() {
        let Some(world) = world_with_role("acc") else { return };
        {
            let mut accounts = world.accounts.lock().unwrap();
            let bag = &mut accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats.bag;
            bag.clear();
            for (uid, x) in [(7, 0), (8, 1)] {
                let mut it = world.item_catalog.make_potion(uid, 0, 1, 3).unwrap();
                (it.grid_tab, it.grid_x, it.grid_y) = (0, x, 0);
                bag.push(it);
            }
        }
        let reply = command("bag_move 7 0 1 0", &mut Some("acc".to_string()), 1, &world);
        assert!(reply.ends_with("ok bag_move 7\n"), "{reply}");
        let accounts = world.accounts.lock().unwrap();
        let bag = &accounts["acc"].role.as_ref().unwrap().stats.bag;
        assert_eq!(bag.iter().map(|i| (i.uid, i.count)).collect::<Vec<_>>(), [(8, 6)]);
    }

    #[test]
    fn an_open_shop_stops_the_player_but_accepts_the_same_position() {
        let Some(world) = world_with_role("a") else { return };
        let mut account = Some("a".to_string());
        let (x, y) = {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("a").unwrap().role.as_mut().unwrap();
            role.open_shop_at = Some((role.world, role.x, role.y));
            role.stats.move_state = MoveState::Run;
            (role.x, role.y)
        };
        let state = || {
            let accounts = world.accounts.lock().unwrap();
            let role = accounts["a"].role.as_ref().unwrap();
            (role.x, role.y, role.stats.move_state)
        };

        let reply = command(&format!("move {x} {y} stand"), &mut account, 1, &world);
        assert_eq!(reply, format!("ok move {x} {y}\n"));
        assert_eq!(state(), (x, y, MoveState::Stand));

        let reply = command(&format!("move {} {y} run", x + 8), &mut account, 1, &world);
        assert_eq!(reply, format!("fail blocked {x} {y}\n"));
        assert_eq!(state(), (x, y, MoveState::Stand));
    }

    #[test]
    fn the_ninth_quick_slot_binds_is_used_and_is_saved() {
        let Some(world) = world_with_role("acc") else { return };
        let mut account = Some("acc".to_string());
        let mut run = |line: &str| command(line, &mut account, 1, &world);
        {
            let mut accounts = world.accounts.lock().unwrap();
            let stats = &mut accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats;
            stats.add_potion(&world.item_catalog, 0, 1, 2, &mut || 7).unwrap();
        }

        for slot in ["0", "10", "x"] {
            assert!(run(&format!("bindpotion {slot} 0 1")).starts_with("fail bindpotion <1-9>"));
            assert!(run(&format!("usepotion {slot}")).starts_with("fail usepotion <1-9>"));
        }
        assert!(run("usepotion 9").ends_with("ok usepotion 0\n"), "slot 9 starts empty");
        let bound = run("bindpotion 9 0 1");
        assert!(bound.ends_with("ok bindpotion 9\n"), "{bound}");
        assert!(bound.contains(" pot9=2 qpot9=0:1 ") && bound.contains(" qpot8=none "), "{bound}");
        let used = run("usepotion 9");
        assert!(used.ends_with("ok usepotion 9\n"), "{used}");
        assert!(used.contains(" pot9=1 "), "{used}");

        let accounts = world.accounts.lock().unwrap();
        let saved = accounts["acc"].role.as_ref().unwrap().to_role_data("acc");
        assert_eq!(saved.quick_potions[8], Some(QuickPotionRef { genre: 1, detail: 0, level: 1 }));
        let back = Role::from_role_data(&saved, &world.player_tables, &world.item_catalog, &HashMap::new(), (53, 1, 1));
        assert_eq!(back.stats.quick_potions, saved.quick_potions);
    }

    #[test]
    fn transitioning_from_safe_zone_to_map_without_safe_zones_enables_fight_state() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let catalog = crate::item::ItemCatalog::load(&root);
        let obs = HashMap::new();
        let mut role = Role::from_role_data(
            &jx_role::starter_role_data("acc", "tester", 1, 0, 174),
            &tables,
            &catalog,
            &obs,
            (174, 100 * 32 + 16, 100 * 32 + 16),
        );
        role.stats.fight_state = 0;
        role.stat_dirty = false;

        let mut safe_zones: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();
        let mut town_safe = HashSet::new();
        town_safe.insert((100, 100));
        safe_zones.insert(174, town_safe);

        let prev_world = role.world;
        let prev_fight = role.stats.fight_state;
        role.world = 195;
        role.x = 682 * 32;
        role.y = 2863 * 32;
        let _ = sync_world_transition_fight_state(&safe_zones, prev_world, prev_fight, &mut role);
        assert_eq!(role.stats.fight_state, 1);
        assert!(role.stat_dirty);
    }

    #[test]
    fn a_ladder_query_returns_the_lines_of_one_board() {
        let Some(world) = world_with_role("acc") else { return };
        let ask = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
        assert_eq!(ask("ladder 2"), "ladder_end 2\nok ladder\n", "no boards yet");

        let entry = |name: &str, value| LadderEntry { name: name.into(), value };
        let mut boards = vec![Vec::new(); LADDER_COUNT];
        boards[1] = vec![entry("Đại Hiệp", 5_000_000_000), entry("a|b", 7)];
        *world.ladder.lock().unwrap() = boards;
        assert_eq!(ask("ladder 2"), "ladder 2|5000000000|Đại Hiệp\nladder 2|7|a|b\nladder_end 2\nok ladder\n");
        assert_eq!(ask("ladder 25"), "ladder_end 25\nok ladder\n");
        for bad in ["ladder", "ladder 0", "ladder 26", "ladder -1", "ladder x"] {
            assert!(ask(bad).starts_with("fail ladder"), "{bad}");
        }
        assert!(command("ladder 1", &mut None, 1, &world).starts_with("fail login"));
    }

    #[test]
    fn in_sync_region_matches_3x3_512x1024_grid() {
        let px = 512 * 10 + 100;
        let py = 1024 * 5 + 200;
        assert!(in_sync_region(px, py, px, py));
        assert!(in_sync_region(512 * 9, 1024 * 4, px, py));
        assert!(in_sync_region(512 * 11 + 511, 1024 * 6 + 1023, px, py));
        assert!(!in_sync_region(512 * 8 + 511, py, px, py));
        assert!(!in_sync_region(512 * 12, py, px, py));
        assert!(!in_sync_region(px, 1024 * 3 + 1023, px, py));
        assert!(!in_sync_region(px, 1024 * 7, px, py));
    }

    #[test]
    fn npcs_ignores_client_coords_and_uses_server_3x3_region() {
        let Some(world) = world_with_role("acc") else { return };
        let (pw, px, py) = {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.world = 53;
            role.x = 512 * 10 + 100;
            role.y = 1024 * 10 + 100;
            (role.world, role.x, role.y)
        };
        let make_npc = |id: u32, x: i32, y: i32, name: &str| NpcInstance {
            id,
            world: pw,
            template: 1,
            name: name.into(),
            base_name: name.into(),
            script: String::new(),
            kind: 0,
            level: 1,
            elite: 0,
            can_be_gold: false,
            gold_type: None,
            series: 0,
            treasure: 0,
            base_treasure: 0,
            cur_frame: 0,
            spawn_x: x,
            spawn_y: y,
            x,
            y,
            hp: 100,
            hp_max: 100,
            exp: 10,
            ar: 10,
            def: 10,
            min_dmg: 1,
            max_dmg: 2,
            walk_speed: 4,
            attack_frame: 18,
            ai_mode: 5,
            vision_radius: 400,
            active_radius: 400,
            phys_res: 0,
            fire_res: 0,
            cold_res: 0,
            light_res: 0,
            poison_res: 0,
            phys_res_max: 0,
            fire_res_max: 0,
            cold_res_max: 0,
            light_res_max: 0,
            poison_res_max: 0,
            life_replenish: 0,
            hit_recover: 0,
            hurt_frame: 10,
            base_hp_max: 100,
            base_exp: 10,
            base_ar: 10,
            base_def: 10,
            base_min_dmg: 1,
            base_max_dmg: 2,
            base_walk_speed: 4,
            base_has_drops: false,
            base_phys_res: 0,
            base_fire_res: 0,
            base_cold_res: 0,
            base_light_res: 0,
            base_poison_res: 0,
            base_phys_res_max: 0,
            base_fire_res_max: 0,
            base_cold_res_max: 0,
            base_light_res_max: 0,
            base_poison_res_max: 0,
            base_life_replenish: 0,
            revive_ticks: 100,
            has_drops: false,
            drop_rate_file: String::new(),
            state: NpcState::Stand,
            aggro: None,
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 0,
            slow_until: 0,
            stun_until: 0,
            poison_ticks: 0,
            poison_dmg: 0,
            next_poison_tick: 0,
            poison_interval: 0,
            poison_caster: None,
            curses: Vec::new(),
            death_calc_exp: Default::default(),
            cur_camp: None,
        };
        let far_x = px + 512 * 3;
        let far_y = py;
        {
            let mut npcs = world.npcs.lock().unwrap();
            npcs.push(make_npc(101, px + 50, py + 50, "NearNpc"));
            npcs.push(make_npc(102, px + 512, py - 1024, "AdjRegionNpc"));
            npcs.push(make_npc(103, far_x, far_y, "FarNpc"));
        }
        // Client tries to snoop at far_x, far_y with max radius 4000x8000.
        let reply = command(
            &format!("npcs {far_x} {far_y} 4000 8000"),
            &mut Some("acc".to_string()),
            1,
            &world,
        );
        assert!(reply.contains("NearNpc"), "{reply}");
        assert!(reply.contains("AdjRegionNpc"), "{reply}");
        assert!(!reply.contains("FarNpc"), "must not leak distant NPC: {reply}");
    }

    #[test]
    fn warp_blocks_dead_combat_and_disabled_town_portal() {
        let Some(world) = world_with_role("acc") else { return };
        let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.life = 0;
        }
        let dead_res = run("warp 53");
        assert!(dead_res.contains("fail player_dead") && dead_res.contains("msg "), "{dead_res}");

        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.life = role.stats.life_max;
            role.stats.fight_state = 1;
        }
        let combat_res = run("warp 53");
        assert!(combat_res.contains("fail in_combat") && combat_res.contains("msg "), "{combat_res}");

        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.fight_state = 0;
            role.stats.disabled_use_town_p = true;
        }
        let disabled_res = run("warp 53");
        assert!(
            disabled_res.contains("fail town_portal_disabled") && disabled_res.contains("msg "),
            "{disabled_res}"
        );
    }

    #[test]
    fn town_portal_unified_rules_stand_up_and_no_buy_portal() {
        let Some(world) = world_with_role("acc") else { return };
        let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

        // buy_portal command must be removed.
        let buy_res = run("buy_portal");
        assert!(buy_res.starts_with("fail "), "buy_portal should be removed: {buy_res}");

        // Prepare role with cash, no town portal items, fight_state = 1.
        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.cash = 5000;
            role.stats.fight_state = 1;
            role.stats.disabled_use_town_p = false;
            role.stats.bag.retain(|i| i.genre != ITEM_GENRE_TOWNPORTAL);
        }
        let no_item = run("use_portal");
        assert!(no_item.contains("fail no_portal"), "{no_item}");
        {
            let accounts = world.accounts.lock().unwrap();
            let role = accounts["acc"].role.as_ref().unwrap();
            assert_eq!(role.stats.cash, 5000, "must not charge 500 cash fallback");
        }

        // Grant 3 TownPortal items and bind slot 8 to TownPortal.
        let first_uid = {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            let granted = grant_town_portals(&world.item_catalog, &mut role.stats, 3, || {
                world.next_uid.fetch_add(1, Ordering::Relaxed)
            });
            assert_eq!(granted, 3, "expected TownPortal template in catalog");
            role.stats.quick_potions[7] = Some(QuickPotionRef {
                genre: ITEM_GENRE_TOWNPORTAL,
                detail: 0,
                level: 1,
            });
            role.stats
                .bag
                .iter()
                .find(|i| i.genre == ITEM_GENRE_TOWNPORTAL)
                .unwrap()
                .uid
        };

        // 1) All three paths must reject when fight_state == 0.
        {
            let mut accounts = world.accounts.lock().unwrap();
            accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats.fight_state = 0;
        }
        for cmd in ["use_portal".to_string(), "usepotion 8".to_string(), format!("useitem {first_uid}")] {
            let res = run(&cmd);
            assert!(res.contains("fail not_in_combat"), "{cmd}: {res}");
        }

        // 2) All three paths must reject when disabled_use_town_p == true.
        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.fight_state = 1;
            role.stats.disabled_use_town_p = true;
        }
        for cmd in ["use_portal".to_string(), "usepotion 8".to_string(), format!("useitem {first_uid}")] {
            let res = run(&cmd);
            assert!(res.contains("fail town_portal_disabled"), "{cmd}: {res}");
        }

        // 3) All three paths succeed in combat when sitting, stand up, and consume 1 item each.
        for (expected_rem, cmd) in [
            (2, "use_portal".to_string()),
            (1, "usepotion 8".to_string()),
            (0, format!("useitem {first_uid}")),
        ] {
            {
                let mut accounts = world.accounts.lock().unwrap();
                let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
                role.stats.fight_state = 1;
                role.stats.disabled_use_town_p = false;
                role.stats.move_state = MoveState::Sit;
            }
            let res = run(&cmd);
            assert!(res.contains("warp "), "{cmd}: {res}");
            assert!(res.contains(&format!("(Còn {expected_rem} lá)")), "{cmd}: {res}");
            let accounts = world.accounts.lock().unwrap();
            let role = accounts["acc"].role.as_ref().unwrap();
            assert_eq!(role.stats.move_state, MoveState::Stand, "{cmd} must stand up");
            assert_eq!(role.stats.fight_state, 0, "{cmd} must clear fight_state");
            assert_eq!(role.stats.bag_genre_count(ITEM_GENRE_TOWNPORTAL), expected_rem);
        }
    }

    #[test]
    fn legacy_portals_counter_migrates_to_bag_items() {
        let Some(world) = world_with_role("acc") else { return };
        let mut data = jx_role::starter_role_data("acc", "tester", 1, 0, 53);
        data.portals = 3;
        let role = Role::from_role_data(
            &data,
            &world.player_tables,
            &world.item_catalog,
            &HashMap::new(),
            (53, 100, 100),
        );
        assert_eq!(role.stats.bag_genre_count(ITEM_GENRE_TOWNPORTAL), 3);
        let resaved = role.to_role_data("acc");
        assert_eq!(resaved.portals, 0, "migrated counter must be zeroed on save");
    }
}
