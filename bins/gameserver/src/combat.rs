//! Monster template loading (`NpcS.txt`), Lua-driven level stat scaling, combat math, and 18 FPS AI.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};

use jx_data::{DataRoot, Obstacles, TabFile};

use crate::item::{GroundItem, GroundKind};
use crate::listen::Account;
use crate::lua_vm::{NpcComputedStats, NpcFormulaParams, NpcLevelDataParams, NpcLevelScriptEvaluator};
use crate::region::LoadedMap;

/// Authentic Minh Phụng `defNPC_GOLD_RATE` (`KNpcGold.cpp:16`): 20% chance on revive for `bSpecialNpc` spots.
pub const NPC_GOLD_RATE: i32 = 20;

#[derive(Clone, Debug)]
pub struct NpcGoldTemplate {
    pub exp_mul: i32,
    pub life_mul: i32,
    pub ar_mul: i32,
    pub def_mul: i32,
    pub min_dmg_mul: i32,
    pub max_dmg_mul: i32,
    pub walk_speed_add: i32,
    pub fire_res: i32,
    pub cold_res: i32,
    pub light_res: i32,
    pub poison_res: i32,
    pub phys_res: i32,
    /// `NpcGoldTemplate.txt` `Treasure` bonus added when NPC rolls elite/gold (`KNpcGold.cpp:168`).
    pub treasure: i32,
}

#[derive(Clone, Default, Debug)]
pub struct NpcGoldTemplateTable {
    pub rows: Vec<NpcGoldTemplate>,
}

impl NpcGoldTemplateTable {
    pub fn load(root: &DataRoot) -> Self {
        let Ok(txt) = root.read_text(r"\settings\npc\NpcGoldTemplate.txt") else {
            return Self::default();
        };
        let tab = TabFile::parse(&txt);
        let mut rows = Vec::with_capacity(tab.data_rows());
        for row in 2..=tab.height() {
            let label = tab.get(row, "类型").unwrap_or("").trim();
            if label.is_empty() {
                continue;
            }
            rows.push(NpcGoldTemplate {
                exp_mul: tab.get_int(row, "Exp", 1).max(1),
                life_mul: tab.get_int(row, "Life", 1).max(1),
                ar_mul: tab.get_int(row, "AttackRating", 1).max(1),
                def_mul: tab.get_int(row, "Defense", 1).max(1),
                min_dmg_mul: tab.get_int(row, "MinDamage", 1).max(1),
                max_dmg_mul: tab.get_int(row, "MaxDamage", 1).max(1),
                walk_speed_add: tab.get_int(row, "WalkSpeed", 0),
                fire_res: tab.get_int(row, "FireResist", 0),
                cold_res: tab.get_int(row, "ColdResist", 0),
                light_res: tab.get_int(row, "LightingResist", 0),
                poison_res: tab.get_int(row, "PoisonResist", 0),
                phys_res: tab.get_int(row, "PhycicsResist", 0),
                treasure: tab.get_int(row, "Treasure", 0),
            });
        }
        Self { rows }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
}

#[derive(Clone, Debug)]
pub struct NpcTemplate {
    pub kind: i16,
    pub series: i32,
    pub level_script: String,
    pub params: NpcFormulaParams,
    pub level_data: NpcLevelDataParams,
    pub walk_speed: i32,
    /// `NpcS.txt` `RunSpeed` (default 10 per `jx_linux_y::KNpcTemplate::InitNpcBaseData` `0x080bb000`).
    pub run_speed: i32,
    /// `NpcS.txt` `AttackSpeed` (frames per attack at 18 FPS; default 20 per `KNpcTemplate.cpp:90`).
    pub attack_frame: u64,
    /// `NpcS.txt` `CastSpeed` (frames per cast at 18 FPS; default 20 per `0x080bb000`).
    pub cast_frame: u64,
    /// `NpcS.txt` `HurtFrame` (default 10 per `jx_linux_y::KNpcTemplate::InitNpcBaseData`).
    pub hurt_frame: i32,
    /// `NpcS.txt` `HitRecover` (default 0 per `jx_linux_y::KNpcTemplate::InitNpcBaseData`).
    pub hit_recover: i32,
    pub phys_res_max: i32,
    pub fire_res_max: i32,
    pub cold_res_max: i32,
    pub light_res_max: i32,
    pub poison_res_max: i32,
    pub vision_radius: i32,
    pub active_radius: i32,
    pub ai_mode: i32,
    /// `NpcS.txt` `AIParam1..AIParam9` (`m_AiParam[0..9]` in `jx_linux_y::KNpcTemplate::InitNpcLevelData`).
    pub ai_params: [i32; 9],
    /// `NpcS.txt` `AIMaxTime` (default 25 per `0x080bb000`).
    pub ai_max_time: u8,
    /// `NpcS.txt` `Skill1/Level1 .. Skill4/Level4` (base level parsed from `base|slope` or integer).
    pub skills: [(u16, i32); 4],
    /// Raw `Level1..4` expressions from `NpcS.txt` (e.g. `"1|0.2"`), evaluated against NPC level on spawn.
    pub skill_level_exprs: [String; 4],
    /// `NpcS.txt` `AuraSkillId` / `AuraSkillLevel`.
    pub aura_skill: (u16, i32),
    /// `NpcS.txt` `PasstSkillId` / `PasstSkillLevel`.
    pub passive_skill: (u16, i32),
    /// 10 base elemental damage columns (`Physical/Poison/Cold/Fire/Lighting` × `DamageBase/MagicBase`).
    pub base_elem_damage: NpcBaseElemDamage,
    pub revive_ticks: u64,
    pub has_drops: bool,
    pub drop_rate_file: String,
    /// `NpcS.txt` `Treasure` column: number of drop rolls per death (`jx_linux_y::KNpc::DeathPunish`).
    pub treasure: i32,
}

#[derive(Default)]
pub struct NpcTemplateTable {
    rows: Vec<NpcTemplate>,
}

fn col_f64(tab: &TabFile, row: usize, col: &str, default: f64) -> f64 {
    tab.get(row, col)
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(default)
}

/// Ten elemental base damage columns from `NpcS.txt` copied by `KNpc::LoadDataFromTemplate` (`0x0809ffe0`).
/// Channel order: `[0] = Physical, [1] = Poison, [2] = Cold, [3] = Fire, [4] = Lightning`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NpcBaseElemDamage {
    pub damage_base: [(i32, i32); 5],
    pub magic_base: [(i32, i32); 5],
}

fn parse_pipe_range(raw: &str) -> (i32, i32) {
    let s = raw.trim();
    if s.is_empty() {
        return (0, 0);
    }
    let mut it = s.split('|');
    let lo = it
        .next()
        .and_then(|v| v.trim().parse::<i32>().ok())
        .unwrap_or(0);
    let hi = it
        .next()
        .and_then(|v| v.trim().parse::<i32>().ok())
        .unwrap_or(lo);
    if hi < lo { (lo, lo) } else { (lo, hi) }
}

/// Applies an NPC's `PasstSkillId` / `PasstSkillLevel` passive attributes onto its stats.
/// Skips post-SHXT passive skills (outside the SHXT skill cap).
pub fn apply_npc_passive_skill(
    npc: &mut NpcInstance,
    root: &jx_data::DataRoot,
    tables: &crate::player::PlayerTables,
) {
    let (sid, lv) = npc.passive_skill;
    if sid == 0 || lv <= 0 {
        return;
    }
    let Some(sdef) = tables.skill_def(sid) else {
        return;
    };
    if sdef.lvl_set_script.is_empty() && sdef.lvl_settings.is_empty() {
        return;
    }
    let norm_script = sdef.lvl_set_script.replace('/', "\\");
    let attribs = crate::lua_vm::eval_skill_script_attribs(root, &norm_script, &sdef.lvl_settings, lv);
    for (k, (v1, _, _)) in attribs {
        match k.as_str() {
            "physicsres_p" => npc.phys_res += v1,
            "fireres_p" => npc.fire_res += v1,
            "coldres_p" => npc.cold_res += v1,
            "lightingres_p" => npc.light_res += v1,
            "poisonres_p" => npc.poison_res += v1,
            "allres_p" => {
                npc.phys_res += v1;
                npc.fire_res += v1;
                npc.cold_res += v1;
                npc.light_res += v1;
                npc.poison_res += v1;
            }
            "lifemax_v" => {
                npc.hp_max = (npc.hp_max + v1).max(1);
                npc.hp = npc.hp_max;
            }
            "lifemax_p" => {
                let delta = (npc.hp_max as i64 * v1 as i64 / 100) as i32;
                npc.hp_max = (npc.hp_max + delta).max(1);
                npc.hp = npc.hp_max;
            }
            "lifereplenish_v" => npc.life_replenish += v1,
            "adddefense_v" => npc.def = (npc.def + v1).max(0),
            "attackratingenhance_p" => {
                let delta = (npc.ar as i64 * v1 as i64 / 100) as i32;
                npc.ar = (npc.ar + delta).max(0);
            }
            "fasthitrecover_v" => npc.hit_recover += v1,
            _ => {}
        }
    }
}

/// Parses an integer column that may contain a `base|slope` expression (e.g. `"1|0.2"` → `1`).
pub fn parse_pipe_base_int(raw: &str, default: i32) -> i32 {
    let s = raw.trim();
    if s.is_empty() {
        return default;
    }
    let head = s.split('|').next().unwrap_or(s).trim();
    head.parse::<i32>()
        .or_else(|_| head.parse::<f64>().map(|v| v.round() as i32))
        .unwrap_or(default)
}

/// Evaluates an `NpcS.txt` `base|slope` expression (e.g. `"1|0.2"`) at `npc_level`.
pub fn eval_pipe_level_expr(raw: &str, npc_level: i32, default: i32) -> i32 {
    let s = raw.trim();
    if s.is_empty() {
        return default;
    }
    let mut parts = s.split('|');
    let base = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(default as f64);
    let slope = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(0.0);
    (base + slope * npc_level.max(0) as f64).round() as i32
}

impl NpcTemplateTable {
    pub fn load(root: &DataRoot) -> Self {
        let Ok(txt) = root.read_text(r"\settings\NpcS.txt") else {
            return Self::default();
        };
        let tab = TabFile::parse(&txt);
        let mut rows = Vec::with_capacity(tab.data_rows());
        for row in 2..=tab.height() {
            let kind = tab.get_int(row, "Kind", 0) as i16;
            let series = tab.get_int(row, "Series", 0);
            let level_script = tab.get(row, "LevelScript").unwrap_or("").trim().to_string();
            let walk_speed = tab.get_int(row, "WalkSpeed", 4);
            let run_speed = tab.get_int(row, "RunSpeed", 10);
            let raw_attack_frame = tab.get_int(row, "AttackSpeed", 20);
            let attack_frame = if raw_attack_frame > 0 {
                raw_attack_frame as u64
            } else {
                20
            };
            let raw_cast_frame = tab.get_int(row, "CastSpeed", 20);
            let cast_frame = if raw_cast_frame > 0 {
                raw_cast_frame as u64
            } else {
                20
            };
            let vision_radius = tab.get_int(row, "VisionRadius", 400);
            let active_radius = tab.get_int(row, "ActiveRadius", 700);
            let ai_mode = parse_pipe_base_int(tab.get(row, "AIMode").unwrap_or(""), 4);
            let ai_params = [
                parse_pipe_base_int(tab.get(row, "AIParam1").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam2").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam3").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam4").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam5").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam6").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam7").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam8").unwrap_or(""), 0),
                parse_pipe_base_int(tab.get(row, "AIParam9").unwrap_or(""), 0),
            ];
            let ai_max_time = tab.get_int(row, "AIMaxTime", 25).clamp(0, 255) as u8;
            let skill_cols = [
                ("Skill1", "Level1"),
                ("Skill2", "Level2"),
                ("Skill3", "Level3"),
                ("Skill4", "Level4"),
            ];
            let mut skills = [(0u16, 0i32); 4];
            let mut skill_level_exprs = [String::new(), String::new(), String::new(), String::new()];
            for (idx, (sk_col, lv_col)) in skill_cols.iter().enumerate() {
                let id = parse_pipe_base_int(tab.get(row, sk_col).unwrap_or(""), 0);
                let lv_expr = tab.get(row, lv_col).unwrap_or("").trim().to_string();
                if (1..2000).contains(&id) {
                    let base_lv = parse_pipe_base_int(&lv_expr, 1).max(0);
                    skills[idx] = (id as u16, base_lv);
                }
                skill_level_exprs[idx] = lv_expr;
            }
            let aura_id = tab.get_int(row, "AuraSkillId", 0);
            let aura_skill = if aura_id > 0 {
                let lv = parse_pipe_base_int(tab.get(row, "AuraSkillLevel").unwrap_or(""), 0).max(0);
                (aura_id as u16, lv)
            } else {
                (0, 0)
            };
            let passive_id = tab.get_int(row, "PasstSkillId", 0);
            let passive_skill = if passive_id > 0 {
                let lv = parse_pipe_base_int(tab.get(row, "PasstSkillLevel").unwrap_or(""), 0).max(0);
                (passive_id as u16, lv)
            } else {
                (0, 0)
            };
            let range_col = |col: &str| parse_pipe_range(tab.get(row, col).unwrap_or(""));
            let base_elem_damage = NpcBaseElemDamage {
                damage_base: [
                    range_col("PhysicalDamageBase"),
                    range_col("PoisonDamageBase"),
                    range_col("ColdDamageBase"),
                    range_col("FireDamageBase"),
                    range_col("LightingDamageBase"),
                ],
                magic_base: [
                    range_col("PhysicalMagicBase"),
                    range_col("PoisonMagicBase"),
                    range_col("ColdMagicBase"),
                    range_col("FireMagicBase"),
                    range_col("LightingMagicBase"),
                ],
            };
            let revive_frame = tab.get_int(row, "ReviveFrame", 0);
            let drop_rate_file = tab.get(row, "DropRateFile").unwrap_or("").trim().to_string();
            let treasure = tab.get_int(row, "Treasure", 0);
            let has_drops = !drop_rate_file.is_empty() && treasure > 0;
            let revive_ticks = if revive_frame > 0 {
                (revive_frame as u64).max(180)
            } else if walk_speed == 0 {
                // Training dummies (ReviveFrame=0, static) respawn quickly for Võ Sư quest
                27
            } else {
                360
            };
            let params = NpcFormulaParams {
                exp_param: col_f64(&tab, row, "ExpParam", 100.0),
                exp_p1: col_f64(&tab, row, "ExpParam1", 0.0),
                exp_p2: col_f64(&tab, row, "ExpParam2", 0.0),
                exp_p3: col_f64(&tab, row, "ExpParam3", 0.0),
                life_param: col_f64(&tab, row, "LifeParam", 100.0),
                life_p1: col_f64(&tab, row, "LifeParam1", 0.0),
                life_p2: col_f64(&tab, row, "LifeParam2", 0.0),
                life_p3: col_f64(&tab, row, "LifeParam3", 100.0),
                ar_param: col_f64(&tab, row, "ARParam", 100.0),
                ar_p1: col_f64(&tab, row, "ARParam1", 0.0),
                ar_p2: col_f64(&tab, row, "ARParam2", 0.0),
                ar_p3: col_f64(&tab, row, "ARParam3", 10.0),
                def_param: col_f64(&tab, row, "DefenseParam", 100.0),
                def_p1: col_f64(&tab, row, "DefenseParam1", 0.0),
                def_p2: col_f64(&tab, row, "DefenseParam2", 0.0),
                def_p3: col_f64(&tab, row, "DefenseParam3", 0.0),
                min_dmg_param: col_f64(&tab, row, "MinDamageParam", 100.0),
                min_dmg_p1: col_f64(&tab, row, "MinDamageParam1", 0.0),
                min_dmg_p2: col_f64(&tab, row, "MinDamageParam2", 0.0),
                min_dmg_p3: col_f64(&tab, row, "MinDamageParam3", 0.0),
                max_dmg_param: col_f64(&tab, row, "MaxDamageParam", 100.0),
                max_dmg_p1: col_f64(&tab, row, "MaxDamageParam1", 0.0),
                max_dmg_p2: col_f64(&tab, row, "MaxDamageParam2", 0.0),
                max_dmg_p3: col_f64(&tab, row, "MaxDamageParam3", 0.0),
            };
            let col_param = |col: &str| -> String {
                let s = tab.get(row, col).unwrap_or("").trim();
                if s.is_empty() { "0|0".to_string() } else { s.to_string() }
            };
            let level_data = NpcLevelDataParams {
                life_replenish: col_param("LifeReplenish"),
                fire_resist: col_param("FireResist"),
                cold_resist: col_param("ColdResist"),
                light_resist: col_param("LightResist"),
                poison_resist: col_param("PoisonResist"),
                physics_resist: col_param("PhysicsResist"),
            };
            let raw_hurt_frame = tab.get_int(row, "HurtFrame", 10);
            let hurt_frame = if raw_hurt_frame > 0 { raw_hurt_frame } else { 10 };
            let hit_recover = tab.get_int(row, "HitRecover", 0);
            let phys_res_max = tab.get_int(row, "PhysicsResistMax", 0);
            let fire_res_max = tab.get_int(row, "FireResistMax", 0);
            let cold_res_max = tab.get_int(row, "ColdResistMax", 0);
            let light_res_max = tab.get_int(row, "LightResistMax", 0);
            let poison_res_max = tab.get_int(row, "PoisonResistMax", 0);
            rows.push(NpcTemplate {
                kind,
                series,
                level_script,
                params,
                level_data,
                walk_speed,
                run_speed,
                attack_frame,
                cast_frame,
                hurt_frame,
                hit_recover,
                phys_res_max,
                fire_res_max,
                cold_res_max,
                light_res_max,
                poison_res_max,
                vision_radius,
                active_radius,
                ai_mode,
                ai_params,
                ai_max_time,
                skills,
                skill_level_exprs,
                aura_skill,
                passive_skill,
                base_elem_damage,
                revive_ticks,
                has_drops,
                drop_rate_file,
                treasure,
            });
        }
        Self { rows }
    }

    pub fn get(&self, template_id: i32) -> Option<&NpcTemplate> {
        usize::try_from(template_id).ok().and_then(|idx| self.rows.get(idx))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiDecision {
    Idle,
    CommonAction,
    ReturnToOrigin,
    FollowAttack { skill_slot: usize },
    SelfHealSkill(usize),
    Flee(i32, i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowAttackAction {
    None,
    CastSkill { skill_id: u16, skill_lv: i32 },
    WalkTo { x: i32, y: i32 },
}

/// Hostility check using `pk::camp_relation` (`k71u`: select players & hostile bots by camp).
#[inline]
pub fn is_hostile_camp(npc_camp: Option<i32>, target_camp: i32) -> bool {
    match npc_camp {
        Some(c) => crate::pk::camp_relation(c, target_camp) == crate::pk::Relation::Enemy,
        None => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcState {
    Stand,
    Walk,
    Attack { until: u64 },
    Hurt { until: u64 },
    Dead { death_tick: u64, revive_at: u64 },
}

impl NpcState {
    pub fn protocol_name(&self) -> &'static str {
        match self {
            Self::Stand => "stand",
            Self::Walk => "walk",
            Self::Attack { .. } => "attack",
            Self::Hurt { .. } => "hurt",
            Self::Dead { .. } => "dead",
        }
    }

    pub fn is_dead(&self) -> bool {
        matches!(self, Self::Dead { .. })
    }
}

/// Shared combat status container (curses, poison DoT, slow, stun) used identically
/// for both PvE (`NpcInstance`) and PvP (`Role`) targets.
#[derive(Clone, Debug, Default)]
pub struct CombatStatus {
    pub slow_until: u64,
    pub stun_until: u64,
    /// `KNpc::DoHurt` (`0x08099270`) stagger end tick (shared by PvE and PvP, `ecs8`).
    pub hurt_until: u64,
    pub poison_ticks: u16,
    pub poison_dmg: i32,
    pub next_poison_tick: u64,
    pub poison_interval: u64,
    pub poison_caster: Option<String>,
    pub curses: Vec<NpcCurseState>,
}

impl CombatStatus {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Returns `true` when stunned or staggered (`DoHurt`), blocking move/cast/attack.
    #[inline]
    pub fn is_locked(&self, now: u64) -> bool {
        now < self.stun_until || now < self.hurt_until
    }

    /// Mirrors `KNpc::DoHurt` (`jx_linux_y` `0x08099270`, SHXT scope):
    /// shared by both players (`Role`) and monsters (`NpcInstance`).
    /// - ignored if already hurt, dead, or `hit_recover >= 100`
    /// - triggers with 50% chance (`g_Random(100) > 49`)
    /// - duration is `(hurt_frame * (100 - hit_recover) / 100).max(1)` frames
    pub fn try_do_hurt(
        &mut self,
        now: u64,
        hurt_frame: i32,
        hit_recover: i32,
        is_dead: bool,
        seed: u64,
    ) -> bool {
        if is_dead || now < self.hurt_until || hit_recover >= 100 {
            return false;
        }
        if rng_percent(seed) < 50 {
            return false;
        }
        let frames = (hurt_frame.max(1) * (100 - hit_recover) / 100).max(1) as u64;
        self.hurt_until = now + frames;
        true
    }

    pub fn prune_curses(&mut self, now: u64) {
        if !self.curses.is_empty() {
            self.curses.retain(|c| now < c.until_tick);
        }
    }

    /// Applies or refreshes a curse/debuff (`KNpc::SetStateSkillEffect` `0x080a11b0`).
    /// - If an active curse with the same `skill_id` has a strictly higher `level`, ignore.
    /// - Same `level` refreshes duration; higher `level` upgrades.
    /// - Does NOT retroactively modify running `m_PoisonState` (`poison_ticks`).
    pub fn apply_curse(&mut self, now: u64, curse: &crate::player::EvaluatedCurse) {
        self.prune_curses(now);
        if let Some(existing) = self.curses.iter().find(|c| c.skill_id == curse.skill_id) {
            if curse.level < existing.level {
                return;
            }
        }
        self.curses.retain(|c| c.skill_id != curse.skill_id);
        self.curses.push(NpcCurseState {
            skill_id: curse.skill_id,
            level: curse.level,
            state_special_id: curse.state_special_id,
            until_tick: now.saturating_add(curse.duration_frames.max(18)),
            poison_time_reduce_p: curse.poison_time_reduce_p,
            freeze_time_reduce_p: curse.freeze_time_reduce_p,
            stun_time_reduce_p: curse.stun_time_reduce_p,
            poison_res_p: curse.poison_res_p,
            fire_res_p: curse.fire_res_p,
            cold_res_p: curse.cold_res_p,
            light_res_p: curse.light_res_p,
            phys_res_p: curse.phys_res_p,
            all_res_p: curse.all_res_p,
            def_add: curse.def_add,
            walk_speed_p: curse.walk_speed_p,
            melee_return_p: curse.melee_return_p,
            ar_pct: curse.ar_pct,
            phys_dmg_p: curse.phys_dmg_p,
            hit_recover_v: curse.hit_recover_v,
            life_replenish_v: curse.life_replenish_v,
            deadly_strike_p: curse.deadly_strike_p,
            cast_speed_v: curse.cast_speed_v,
            range_return_p: curse.range_return_p,
            mana_replenish_v: curse.mana_replenish_v,
        });
    }

    pub fn curse_melee_return_p(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.melee_return_p).sum()
    }

    pub fn curse_ar_pct(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.ar_pct).sum()
    }

    pub fn curse_phys_dmg_p(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.phys_dmg_p).sum()
    }

    pub fn curse_hit_recover_v(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.hit_recover_v).sum()
    }

    pub fn curse_cast_speed_v(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.cast_speed_v).sum()
    }

    pub fn curse_range_return_p(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.range_return_p).sum()
    }

    pub fn curse_life_replenish_v(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.life_replenish_v).sum()
    }

    pub fn curse_deadly_strike_p(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.deadly_strike_p).sum()
    }

    pub fn curse_mana_replenish_v(&self, now: u64) -> i32 {
        self.curses.iter().filter(|c| now < c.until_tick).map(|c| c.mana_replenish_v).sum()
    }

    pub fn curse_def_add(&self, now: u64) -> i32 {
        self.curses
            .iter()
            .filter(|c| now < c.until_tick)
            .map(|c| c.def_add)
            .sum()
    }

    pub fn curse_walk_speed_p(&self, now: u64) -> i32 {
        self.curses
            .iter()
            .filter(|c| now < c.until_tick)
            .map(|c| c.walk_speed_p)
            .sum()
    }

    pub fn poison_time_reduce_p(&self, now: u64) -> i32 {
        self.curses
            .iter()
            .filter(|c| now < c.until_tick)
            .map(|c| c.poison_time_reduce_p)
            .sum()
    }

    pub fn freeze_time_reduce_p(&self, now: u64) -> i32 {
        self.curses
            .iter()
            .filter(|c| now < c.until_tick)
            .map(|c| c.freeze_time_reduce_p)
            .sum()
    }

    pub fn stun_time_reduce_p(&self, now: u64) -> i32 {
        self.curses
            .iter()
            .filter(|c| now < c.until_tick)
            .map(|c| c.stun_time_reduce_p)
            .sum()
    }

    pub fn scale_poison_time(&self, base_frames: u64, now: u64) -> u64 {
        apply_poison_or_stun_time_reduce(base_frames, self.poison_time_reduce_p(now)).max(1)
    }

    pub fn scale_freeze_time(&self, base_frames: u64, now: u64) -> u64 {
        apply_freeze_time_reduce(base_frames, self.freeze_time_reduce_p(now)).max(1)
    }

    pub fn scale_stun_time(&self, base_frames: u64, now: u64) -> u64 {
        apply_poison_or_stun_time_reduce(base_frames, self.stun_time_reduce_p(now)).max(1)
    }

    pub fn curse_res_delta(&self, now: u64, elem: Option<crate::player::SkillElement>) -> i32 {
        self.curses
            .iter()
            .filter(|c| now < c.until_tick)
            .map(|c| {
                c.all_res_p
                    + match elem {
                        Some(crate::player::SkillElement::Fire) => c.fire_res_p,
                        Some(crate::player::SkillElement::Cold) => c.cold_res_p,
                        Some(crate::player::SkillElement::Light) => c.light_res_p,
                        Some(crate::player::SkillElement::Poison) => c.poison_res_p,
                        None => c.phys_res_p,
                    }
            })
            .sum()
    }

    pub fn active_curse_state_ids(&self, now: u64) -> Vec<u16> {
        let mut ids = Vec::new();
        for c in &self.curses {
            if now < c.until_tick && c.state_special_id > 0 && !ids.contains(&c.state_special_id) {
                ids.push(c.state_special_id);
            }
        }
        ids
    }

    /// Unified `KNpc::ReceiveDamage` poison mixing (`KNpc.cpp:2413-2435`).
    /// `extra_reduce_pct` is the player's equipment `poison_reduce` (0 for NPCs).
    pub fn apply_poison_mix(
        &mut self,
        now: u64,
        caster_acct: &str,
        dmg: i32,
        ticks: u16,
        interval: u64,
        extra_reduce_pct: i32,
    ) {
        if dmg <= 0 || ticks == 0 {
            return;
        }
        let iv = interval.max(1);
        let t2 = (ticks as u64).saturating_mul(iv).max(iv);
        let (final_d, raw_t, final_c) = if self.poison_ticks > 0 && self.poison_dmg > 0 {
            let d1 = self.poison_dmg as u64;
            let c1 = (if self.poison_interval > 0 { self.poison_interval } else { iv }).clamp(1, 120);
            let t1 = (self.poison_ticks as u64).saturating_mul(c1).max(c1);
            let d2 = dmg as u64;
            let c2 = iv;
            let mixed_d = (((c1 + c2) * d1 / c1) + ((c1 + c2) * d2 / c2)) / 2;
            let denom = (d1 * c2 + d2 * c1).max(1);
            let mixed_t = (t1 * d1 * c2 + t2 * d2 * c1) / denom;
            let mixed_c = ((c1 + c2) / 2).max(1);
            (mixed_d, mixed_t, mixed_c)
        } else {
            (dmg as u64, t2, iv)
        };
        // `KNpc::ReceiveDamage` (`0x080a1dd0`): curse and equipment/buff reduction sum into ONE stat.
        let total_reduce = self.poison_time_reduce_p(now) + extra_reduce_pct;
        let final_t = apply_poison_or_stun_time_reduce(raw_t, total_reduce).max(1);
        self.poison_dmg = final_d.clamp(1, i32::MAX as u64) as i32;
        self.poison_ticks = final_t.div_ceil(final_c).clamp(1, 2000) as u16;
        self.poison_interval = final_c;
        self.next_poison_tick = if self.next_poison_tick > now {
            self.next_poison_tick.min(now + final_c)
        } else {
            now + final_c
        };
        self.poison_caster = Some(caster_acct.to_string());
    }

    /// Mirrors `KNpcAttribModify::PoisonDamageReduceV` (`0x080ae070`, attr `109`):
    /// directly subtracts `reduce_v` from `m_PoisonState.nValue[0]`; clears poison if `< 1`.
    pub fn apply_poison_damage_reduce(&mut self, reduce_v: i32) {
        if reduce_v <= 0 || self.poison_ticks == 0 {
            return;
        }
        let next = self.poison_dmg - reduce_v;
        self.poison_dmg = next;
        if next < 1 {
            self.poison_dmg = 0;
            self.poison_ticks = 0;
            self.poison_interval = 0;
            self.poison_caster = None;
        }
    }
}

/// Shared damage return (`magic_meleedamagereturn_v/_p`, `magic_rangedamagereturn_v/_p`)
/// used by both PvE (monster-vs-player) and PvP (`pk::strike`).
#[inline]
pub fn calc_damage_return(flat: i32, pct: i32, dmg: i32) -> i32 {
    flat.max(0) + dmg.max(0) * pct.max(0) / 100
}

/// Mirrors `KNpc::CalcDamage` (`0x0809e790`) for `damage_return`:
/// flat + percent return is computed once **per non-zero damage channel** before PK `rate`,
/// then each channel's return passes through `returnres_p` (capped at `MAX_RESIST_CAP` = 95%)
/// and PK `rate`.
pub fn calc_return_damage_mitigated(
    flat: i32,
    pct: i32,
    channels: &[i32],
    return_res_p: i32,
    pk_rate: i32,
) -> i32 {
    let res = return_res_p.min(MAX_RESIST_CAP);
    let mut sum = 0i64;
    for &ch in channels {
        if ch <= 0 {
            continue;
        }
        let raw = calc_damage_return(flat, pct, ch);
        if raw <= 0 {
            continue;
        }
        let after_res = (raw as i64 * (100 - res) as i64) / 100;
        let after_pk = (after_res * pk_rate as i64) / 100;
        sum += after_pk.max(0);
    }
    sum.min(i32::MAX as i64) as i32
}

/// Mirrors `KNpc::DoKnockBack` (`0x08099b80`) + `KNpc::TestMovePos` (`0x08099900`):
/// moves `(src_x, src_y)` away from `(atk_x, atk_y)` up to `dist` mps units (default `64` if `<= 0`),
/// stopping at the last walkable point before an obstacle.
pub fn knockback_pos(
    src_x: i32,
    src_y: i32,
    atk_x: i32,
    atk_y: i32,
    dist: i32,
    world: i32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
) -> (i32, i32) {
    let dx = (src_x - atk_x) as f64;
    let dy = (src_y - atk_y) as f64;
    let len = dx.hypot(dy);
    if len < 1.0 {
        return (src_x, src_y);
    }
    let d = if dist > 0 { dist } else { 64 };
    let ux = dx / len;
    let uy = dy / len;
    if obstacles.is_empty() {
        return (
            src_x + (ux * d as f64) as i32,
            src_y + (uy * d as f64) as i32,
        );
    }
    let step = 8;
    let mut last_x = src_x;
    let mut last_y = src_y;
    let mut s = step;
    while s <= d {
        let nx = src_x + (ux * s as f64) as i32;
        let ny = src_y + (uy * s as f64) as i32;
        if !walkable(obstacles, world, nx, ny) {
            break;
        }
        last_x = nx;
        last_y = ny;
        s += step;
    }
    if s > d {
        let nx = src_x + (ux * d as f64) as i32;
        let ny = src_y + (uy * d as f64) as i32;
        if walkable(obstacles, world, nx, ny) {
            last_x = nx;
            last_y = ny;
        }
    }
    (last_x, last_y)
}

/// Shared resistance cap (`0x5f = 95`) verified in `KNpc::CalcDamage` (`0x0809e790`)
/// and `KNpc::CalcCurRes` (`0x08090320`). Shared by both PvE and PvP (`5ufx`).
pub const MAX_RESIST_CAP: i32 = 95;
/// Shared lower bound for resistance after curses and five-element counter reduction.
pub const MIN_RESIST_FLOOR: i32 = -150;

/// Shared per-channel resistance mitigation used by both PvE (`NpcInstance`) and PvP (`Role`).
///
/// Mirrors `KNpc::CalcDamage` (`0x0809e790`), `KNpc::CalcCurRes` (`0x08090320`), and
/// `KNpc::ModifyAllMaxRes` (`0x08091b90`, SHXT scope: lowers all 5 max resists by `series_delta / 7`).
#[inline]
pub fn mitigate_channel(
    raw_dmg: i32,
    base_res: i32,
    curse_delta: i32,
    series_delta: i32,
    min_res: i32,
    max_res: i32,
) -> i32 {
    let eff_max = (max_res + series_delta / 7).min(MAX_RESIST_CAP);
    let mut res = base_res + curse_delta + series_delta;
    if res > eff_max {
        res = ((res - eff_max) * (MAX_RESIST_CAP - eff_max)) / 400 + eff_max;
    }
    let res = res.clamp(min_res, MAX_RESIST_CAP);
    ((raw_dmg.max(1) as i64 * (100 - res) as i64) / 100).max(1) as i32
}

/// Shared element effect application (`slow`, `poison`, `stun`) used by both PvE and PvP.
///
/// Mirrors the status side-effects in `KNpc::ReceiveDamage` (`0x080a1dd0`).
#[allow(clippy::too_many_arguments)]
pub fn apply_hit_element_effects(
    status: &mut CombatStatus,
    now: u64,
    caster_acct: &str,
    eval: &crate::player::EvaluatedSkillDamage,
    elem: Option<crate::player::SkillElement>,
    skill_lv: i32,
    freeze_reduce_pct: i32,
    stun_reduce_pct: i32,
    poison_reduce_pct: i32,
    poison_dmg_reduce: i32,
    eq_poison_dmg: i32,
    default_poison_ticks: u16,
    default_poison_interval: u64,
    default_light_stun_frames: u64,
    seed: u64,
) {
    // Cold slow: do not refresh while already slowed (`7hc7`, `0x08092810` / `0x080ae930`).
    if eval.slow_frames > 0 && now >= status.slow_until {
        let total_freeze_reduce = status.freeze_time_reduce_p(now) + freeze_reduce_pct;
        let t = apply_freeze_time_reduce(eval.slow_frames, total_freeze_reduce);
        if t > 0 {
            status.slow_until = now + t;
        }
    }

    // Skill poison: only apply when the skill/hit actually carries `eval.poison_dmg > 0`.
    // Do not synthesize fallback poison damage from `skill_lv` when effect attributes are missing.
    let _ = (elem, skill_lv);
    if eval.poison_dmg > 0 {
        let ticks = if eval.poison_ticks > 0 {
            eval.poison_ticks as u16
        } else {
            default_poison_ticks.max(1)
        };
        let interval = if eval.poison_interval > 0 {
            eval.poison_interval
        } else {
            default_poison_interval.max(1)
        };
        status.apply_poison_mix(now, caster_acct, eval.poison_dmg, ticks, interval, poison_reduce_pct);
    }
    if eq_poison_dmg > 0 {
        let c2 = (10u64 * (100 - eval.poison_enh.clamp(0, 99)) as u64 / 100).max(1);
        let ticks = 60u64.div_ceil(c2).clamp(1, 2000) as u16;
        status.apply_poison_mix(now, caster_acct, eq_poison_dmg, ticks, c2, poison_reduce_pct);
    }
    if poison_dmg_reduce > 0 {
        status.apply_poison_damage_reduce(poison_dmg_reduce);
    }

    // Stun (`KNpc::ReceiveDamage` `0x080a1dd0`): equipment adds to chance only; the duration
    // comes from the skill (`eval.stun_frames`), and an active stun is not extended.
    let _ = default_light_stun_frames;
    if now >= status.stun_until && eval.stun_frames > 0 {
        let stun_frames = roll_stun_frames(eval.stun_pct, eval.stun_frames, seed ^ 0x57A1);
        if stun_frames > 0 {
            let total_stun_reduce = status.stun_time_reduce_p(now) + stun_reduce_pct;
            let t = apply_poison_or_stun_time_reduce(stun_frames, total_stun_reduce);
            if t > 0 {
                status.stun_until = status.stun_until.max(now + t);
            }
        }
    }
}

/// Cap for poison and stun time reduction in `KNpc::ReceiveDamage` (`0x080a1dd0`, `0x4b = 75%`):
/// at `>= 75%`, duration is always `frames / 4`.
pub const POISON_STUN_TIME_REDUCE_MAX: i32 = 75;

/// `g_GlobalSetting.m_nFreezeTimeReduceMax` (`data/server/settings/gamesetting.ini:254`).
pub const FREEZE_TIME_REDUCE_MAX: i32 = 77;

#[inline]
pub fn apply_poison_or_stun_time_reduce(frames: u64, reduce_pct: i32) -> u64 {
    if reduce_pct >= POISON_STUN_TIME_REDUCE_MAX {
        frames / 4
    } else {
        let clamped = reduce_pct.max(-300);
        ((frames as i128 * (100 - clamped as i128)) / 100).max(0) as u64
    }
}

#[inline]
pub fn apply_freeze_time_reduce(frames: u64, reduce_pct: i32) -> u64 {
    let clamped = reduce_pct.clamp(-300, FREEZE_TIME_REDUCE_MAX);
    ((frames as i128 * (100 - clamped as i128)) / 100).max(0) as u64
}

/// `defMAX_CALC_EXP_NUM` in `KNpcDeathCalcExp.h:13` (`0x24 / 0xc = 3` in `jx_linux_y`).
pub const MAX_CALC_EXP_NUM: usize = 3;

/// `defMAX_CALC_EXP_TIME` in `KNpcDeathCalcExp.h:14` (`0x4b0 = 1200` frames in `jx_linux_y`).
pub const MAX_CALC_EXP_TIME: u32 = 1200;

/// One damage-tracking slot in `KNpcDeathCalcExp`.
/// When the attacker belongs to a party, `attack_acct` stores the party leader's account
/// (matching `g_Team[teamId].m_nCaptain` in `KNpcDeathCalcExp::AddDamage` / `0x080b2770`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CalcExpSlot {
    pub attack_acct: String,
    pub total_damage: i64,
    pub time_left: u32,
}

/// Tracks up to 3 attacking parties (solo players or teams keyed by leader account)
/// with a 1200-frame decay timer (`KNpcDeathCalcExp`, `jx_linux_y` `0x080b2710..0x080b2b80`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NpcDeathCalcExp {
    pub slots: [CalcExpSlot; MAX_CALC_EXP_NUM],
}

impl NpcDeathCalcExp {
    pub fn clear(&mut self) {
        for slot in &mut self.slots {
            slot.attack_acct.clear();
            slot.total_damage = 0;
            slot.time_left = 0;
        }
    }

    /// Mirrors `KNpcDeathCalcExp::Active()` (`0x080b2710`): decrements each occupied slot's
    /// timer and clears the slot once it reaches 0.
    pub fn active(&mut self) {
        for slot in &mut self.slots {
            if slot.attack_acct.is_empty() {
                continue;
            }
            slot.time_left = slot.time_left.saturating_sub(1);
            if slot.time_left == 0 {
                slot.attack_acct.clear();
                slot.total_damage = 0;
            }
        }
    }

    /// Mirrors `KNpcDeathCalcExp::AddDamage` (`0x080b2770`).
    /// `party_key_acct` must already be resolved to the team leader if the attacker is in a team.
    pub fn add_damage(&mut self, party_key_acct: &str, damage: i32) {
        if party_key_acct.is_empty() || damage <= 0 {
            return;
        }
        for slot in &mut self.slots {
            if slot.attack_acct == party_key_acct {
                slot.total_damage = slot.total_damage.saturating_add(damage as i64);
                slot.time_left = MAX_CALC_EXP_TIME;
                return;
            }
        }
        for slot in &mut self.slots {
            if slot.attack_acct.is_empty() {
                slot.attack_acct = party_key_acct.to_string();
                slot.total_damage = damage as i64;
                slot.time_left = MAX_CALC_EXP_TIME;
                return;
            }
        }
    }

    /// Returns all non-empty `(party_key_acct, total_damage)` slots and clears the tracker.
    pub fn take_entries(&mut self) -> Vec<(String, i64)> {
        let mut out = Vec::with_capacity(MAX_CALC_EXP_NUM);
        for slot in &mut self.slots {
            if !slot.attack_acct.is_empty() && slot.total_damage > 0 {
                out.push((std::mem::take(&mut slot.attack_acct), slot.total_damage));
            } else {
                slot.attack_acct.clear();
            }
            slot.total_damage = 0;
            slot.time_left = 0;
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct NpcInstance {
    pub id: u32,
    pub world: i32,
    pub template: i32,
    pub name: String,
    pub base_name: String,
    pub script: String,
    pub kind: i16,
    pub level: i16,
    /// `0` = normal, `1` = Quái Tinh Anh (xanh, `KNpcGold`), `2` = Boss Hoàng Kim / Thủ Lĩnh (vàng).
    pub elite: u8,
    /// Mirrors `KNpcGold::m_nIsGold` (set from `KSPNpc::bSpecialNpc`).
    pub can_be_gold: bool,
    /// Mirrors `KNpcGold::m_nIsGolding` + `m_nGoldType` (index into `NpcGoldTemplateTable`).
    pub gold_type: Option<usize>,
    pub cur_frame: i16,
    pub spawn_x: i32,
    pub spawn_y: i32,
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub hp_max: i32,
    pub exp: i32,
    pub ar: i32,
    pub def: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub walk_speed: i32,
    pub run_speed: i32,
    /// `NpcS.txt` `AttackSpeed` (frames between attacks at 18 FPS).
    pub attack_frame: u64,
    /// `NpcS.txt` `CastSpeed` (frames between casts at 18 FPS).
    pub cast_frame: u64,
    /// Authentic `NpcS.txt` `AIMode`: `1..=3` = aggressive (auto-aggro in `vision_radius`), `4..=6` = passive.
    pub ai_mode: i32,
    /// `NpcS.txt` `AIParam1..AIParam9`.
    pub ai_params: [i32; 9],
    /// `NpcS.txt` `AIMaxTime`.
    pub ai_max_time: u8,
    pub vision_radius: i32,
    pub active_radius: i32,
    /// Mirrors `KNpc::m_CurrentActiveRadius` used by `KNpcAI::CommonAction` / `KeepActiveRange`.
    pub current_active_radius: i32,
    /// Resolved `Skill1/Level1 .. Skill4/Level4` for this NPC instance's level.
    pub skills: [(u16, i32); 4],
    pub aura_skill: (u16, i32),
    pub passive_skill: (u16, i32),
    /// 10 base elemental damage columns from `NpcS.txt`.
    pub base_elem_damage: NpcBaseElemDamage,
    pub phys_res: i32,
    pub fire_res: i32,
    pub cold_res: i32,
    pub light_res: i32,
    pub poison_res: i32,
    pub phys_res_max: i32,
    pub fire_res_max: i32,
    pub cold_res_max: i32,
    pub light_res_max: i32,
    pub poison_res_max: i32,
    /// `m_CurrentFatallyStrikeRes` (`fatallystrikeres_p`, attrib 173).
    pub fatally_strike_res: i32,
    pub life_replenish: i32,
    pub hit_recover: i32,
    pub hurt_frame: i32,
    pub base_hp_max: i32,
    pub base_exp: i32,
    pub base_ar: i32,
    pub base_def: i32,
    pub base_min_dmg: i32,
    pub base_max_dmg: i32,
    pub base_walk_speed: i32,
    pub base_has_drops: bool,
    pub base_treasure: i32,
    pub base_phys_res: i32,
    pub base_fire_res: i32,
    pub base_cold_res: i32,
    pub base_light_res: i32,
    pub base_poison_res: i32,
    pub base_phys_res_max: i32,
    pub base_fire_res_max: i32,
    pub base_cold_res_max: i32,
    pub base_light_res_max: i32,
    pub base_poison_res_max: i32,
    pub base_life_replenish: i32,
    pub series: u8,
    pub treasure: i32,
    pub revive_ticks: u64,
    pub has_drops: bool,
    pub drop_rate_file: String,
    pub state: NpcState,
    pub aggro: Option<String>,
    pub next_attack_tick: u64,
    pub patrol_target: Option<(i32, i32)>,
    pub next_patrol_tick: u64,
    /// Shared combat status (slow, stun, poison DoT, curses) used identically for PvE and PvP (`q32w`).
    pub status: CombatStatus,
    pub death_calc_exp: NpcDeathCalcExp,
    /// Per-instance camp override set by Lua `SetNpcCurCamp`.
    pub cur_camp: Option<i32>,
}

/// Active curse/debuff applied to an NPC (e.g. Vạn Độc Thực Tâm, Xuyên Tâm Độc Thích, Xích Diệm Thực Thiên).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcCurseState {
    pub skill_id: u16,
    pub level: i32,
    pub state_special_id: u16,
    pub until_tick: u64,
    pub poison_time_reduce_p: i32,
    pub freeze_time_reduce_p: i32,
    pub stun_time_reduce_p: i32,
    pub poison_res_p: i32,
    pub fire_res_p: i32,
    pub cold_res_p: i32,
    pub light_res_p: i32,
    pub phys_res_p: i32,
    pub all_res_p: i32,
    pub def_add: i32,
    pub walk_speed_p: i32,
    pub melee_return_p: i32,
    pub ar_pct: i32,
    pub phys_dmg_p: i32,
    pub hit_recover_v: i32,
    pub life_replenish_v: i32,
    pub deadly_strike_p: i32,
    pub cast_speed_v: i32,
    pub range_return_p: i32,
    pub mana_replenish_v: i32,
}

impl NpcInstance {
    /// Adds `NpcS.txt` `Physical/Poison/Cold/Fire/Lighting` `*DamageBase` (outer/physical)
    /// or `*MagicBase` (inner/magic) onto an evaluated NPC skill hit.
    pub fn apply_base_elem_damage(&self, eval: &mut crate::player::EvaluatedSkillDamage, seed: u64) {
        let arr = if eval.is_outer {
            &self.base_elem_damage.damage_base
        } else {
            &self.base_elem_damage.magic_base
        };
        let roll_ch = |i: usize| {
            let (lo, hi) = arr[i];
            if hi > 0 {
                damage_roll(lo.max(0), hi, seed ^ (0xE1E0_0000u64 + i as u64 * 0x101))
            } else {
                0
            }
        };
        let phys = roll_ch(0);
        let poison = roll_ch(1);
        let cold = roll_ch(2);
        let fire = roll_ch(3);
        let light = roll_ch(4);
        if phys > 0 {
            eval.phys_dmg += phys;
        }
        if poison > 0 {
            eval.eq_poison += poison;
        }
        if cold > 0 {
            eval.eq_cold += cold;
        }
        if fire > 0 {
            eval.eq_fire += fire;
        }
        if light > 0 {
            eval.eq_light += light;
        }
    }

    /// Mirrors `KNpc::LoadDataFromTemplate` / `KNpc::CalcDamage` resistance math.
    /// Records player/team damage against this NPC (`KNpc.cpp:2340` + `KNpcDeathCalcExp::AddDamage`),
    /// clamped to remaining HP. Call this **before** subtracting `raw_dmg` from `self.hp`.
    pub fn record_damage(&mut self, party_key_acct: &str, raw_dmg: i32) {
        if self.kind != 0 {
            return;
        }
        let clamped = raw_dmg.max(0).min(self.hp.max(0));
        self.death_calc_exp.add_damage(party_key_acct, clamped);
    }

    /// Mirrors `KNpcAI::ProcessAIType01..03` (`AIMode 1..=3` actively scan for enemies within `VisionRadius`).
    #[inline]
    pub fn can_attack(&self) -> bool {
        self.max_dmg > 0 || self.skills.iter().any(|(id, _)| *id > 0)
    }

    pub fn is_aggressive(&self) -> bool {
        matches!(self.ai_mode, 1..=3)
            && self.kind == 0
            && self.can_attack()
            && self.walk_speed > 0
            && self.vision_radius > 0
            && self.active_radius > 0
    }

    /// Mirrors `KNpcAI::CommonAction` (`jx_linux_y` `0x080a6210`).
    /// Returns `None` for `do_stand` (`kind == 3`, dialog NPC), or `Some((tx, ty))` for `do_walk`.
    pub fn common_action(&self, rng: &mut impl FnMut(u32) -> u32) -> Option<(i32, i32)> {
        if self.kind == 3 {
            return None;
        }
        let mut off_x = 0i32;
        let mut off_y = 0i32;
        if rng(100) > 79 {
            let half = (self.current_active_radius / 2).max(1) as u32;
            let mut rx = rng(half) as i32;
            let mut ry = rng(half) as i32;
            if (rx & 1) != 0 {
                rx = -rx;
            }
            if (ry & 1) != 0 {
                ry = -ry;
            }
            off_x = rx;
            off_y = ry;
        }
        Some((self.spawn_x + off_x, self.spawn_y + off_y))
    }

    /// Mirrors `KNpcAI::KeepActiveRange` (`jx_linux_y` `0x080a64a0`).
    /// Returns `Some((spawn_x, spawn_y))` when the NPC must walk back to origin (`TRUE`),
    /// or `None` when inside active range (`FALSE`, resetting `current_active_radius = active_radius`).
    pub fn keep_active_range(&mut self) -> Option<(i32, i32)> {
        let dx = (self.spawn_x - self.x) as i64;
        let dy = (self.spawn_y - self.y) as i64;
        let dist_sq = dx * dx + dy * dy;
        let act = self.active_radius as i64;
        if dist_sq > act * act {
            self.current_active_radius = self.active_radius >> 1;
        }
        let cur_act = self.current_active_radius as i64;
        if dist_sq > cur_act * cur_act {
            return Some((self.spawn_x, self.spawn_y));
        }
        self.current_active_radius = self.active_radius;
        None
    }

    /// Mirrors `KNpcAI::Flee` (`jx_linux_y` `0x080a6330`).
    /// Computes the exact flee walk destination `(tx, ty)` away from `(threat_x, threat_y)`.
    pub fn flee_target(&self, threat_x: i32, threat_y: i32) -> (i32, i32) {
        let x1 = self.x as i64;
        let y1 = self.y as i64;
        let denom = x1 + 1 + y1;
        let ratio = if denom != 0 { (x1 << 10) / denom } else { 512 };
        let x_heft = ((ratio * 100) >> 10) as i32;
        let y_heft = (((0x400 - ratio) * 100) >> 10) as i32;
        let tx = if threat_x < self.x {
            self.x + x_heft
        } else {
            self.x - x_heft
        };
        let ty = if threat_y < self.y {
            self.y + y_heft
        } else {
            self.y - y_heft
        };
        (tx, ty)
    }

    /// Decision emitted by `KNpcAI::ProcessAIType01..06` (`re/dump/jx_linux_y`).
    pub fn process_ai_type(
        &mut self,
        has_target: bool,
        enemy_dist_sq: i64,
        attack_range_sq: i64,
        threat_x: i32,
        threat_y: i32,
        ai_add_life_time: &mut i32,
        rng: &mut impl FnMut(u32) -> u32,
    ) -> AiDecision {
        // Types 1..=3 scan for enemies in `KeepActiveRange`; 4..=6 and out-of-range modes (0, 9, 700) stay idle until aggroed.
        if !has_target {
            if !matches!(self.ai_mode, 1..=3) {
                let p0 = self.ai_params[0];
                if p0 > 0 && (rng(100) as i32) < p0 {
                    return AiDecision::CommonAction;
                }
                return AiDecision::Idle;
            }
            if self.keep_active_range().is_some() {
                return AiDecision::ReturnToOrigin;
            }
            let p0 = self.ai_params[0];
            if p0 > 0 && (rng(100) as i32) < p0 {
                return AiDecision::CommonAction;
            }
            return AiDecision::Idle;
        }

        if self.keep_active_range().is_some() {
            return AiDecision::ReturnToOrigin;
        }

        if !matches!(self.ai_mode, 1..=6) {
            return AiDecision::FollowAttack { skill_slot: 0 };
        }

        let hp_max = self.hp_max.max(1) as i64;
        let hp_pct = (self.hp as i64 * 100) / hp_max;
        let p = &self.ai_params;

        // Low-HP branch for Types 2/5 (self-heal or flee) and Types 3/6 (skill 1 or flee).
        match self.ai_mode {
            2 | 5 => {
                if hp_pct < p[1] as i64 && (rng(100) as i32) < p[2] {
                    // Note: `p[9]` is `AIParam10` in original C++ (default 0 when absent in 9-param npcs.txt).
                    let max_heals = 0;
                    if *ai_add_life_time < max_heals && (rng(100) as i32) < p[3] {
                        *ai_add_life_time += 1;
                        return AiDecision::SelfHealSkill(1);
                    }
                    let (fx, fy) = self.flee_target(threat_x, threat_y);
                    return AiDecision::Flee(fx, fy);
                }
            }
            3 | 6 => {
                if hp_pct < p[1] as i64 && (rng(100) as i32) < p[2] {
                    if (rng(100) as i32) < p[3] {
                        return AiDecision::FollowAttack { skill_slot: 1 };
                    }
                    let (fx, fy) = self.flee_target(threat_x, threat_y);
                    return AiDecision::Flee(fx, fy);
                }
            }
            _ => {}
        }

        // Distance vs attack range (`m_AiParam[10]` in C++, passed as `attack_range_sq`).
        let is_type_1_or_4 = matches!(self.ai_mode, 1 | 4);
        if enemy_dist_sq > attack_range_sq {
            let r = rng(100) as i32;
            let (stand_p, roam_p) = if is_type_1_or_4 {
                (p[5], p[6])
            } else {
                (p[7], p[8])
            };
            if r < stand_p {
                return AiDecision::Idle;
            }
            if r < stand_p + roam_p {
                return AiDecision::CommonAction;
            }
            return AiDecision::FollowAttack { skill_slot: 0 };
        }

        // In range: pick skill slot weighted by `AIParam`.
        let r = rng(100) as i32;
        let slot = if is_type_1_or_4 {
            if r < p[1] {
                1
            } else if r < p[1] + p[2] {
                2
            } else if r < p[1] + p[2] + p[3] {
                3
            } else if r < p[1] + p[2] + p[3] + p[4] {
                4
            } else {
                return AiDecision::Idle;
            }
        } else if r < p[4] {
            2
        } else if r < p[4] + p[5] {
            3
        } else if r < p[4] + p[5] + p[6] {
            4
        } else {
            return AiDecision::Idle;
        };

        if self.skills[slot - 1].0 == 0 {
            AiDecision::CommonAction
        } else {
            AiDecision::FollowAttack { skill_slot: slot }
        }
    }

    /// Mirrors `KNpcAI::CheckAttackTarget` (`jx_linux_y` `0x080a3640`).
    /// Switches aggro to `last_damage_acct` for fighting monsters (`kind == 0`), and clears
    /// aggro if the target is dead or a peaceful player (`fight_mode == 0`).
    pub fn check_attack_target(
        &mut self,
        last_damage_acct: Option<&str>,
        target_dead: bool,
        target_is_player_peaceful: bool,
    ) {
        if self.kind == 0 {
            if let Some(attacker) = last_damage_acct {
                if self.aggro.as_deref() != Some(attacker) {
                    self.aggro = Some(attacker.to_string());
                }
            }
        }
        if target_dead || target_is_player_peaceful {
            self.aggro = None;
        }
    }

    /// Mirrors `KNpcAI::KeepAttackRange` (`jx_linux_y` `0x080a7020`).
    /// Returns a walk coordinate around `(enemy_x, enemy_y)` at distance `range`.
    pub fn keep_attack_range(
        &self,
        enemy_x: i32,
        enemy_y: i32,
        range: i32,
        quadrant: u32,
    ) -> (i32, i32) {
        let dx = (enemy_x - self.x) as f64;
        let dy = (enemy_y - self.y) as f64;
        let dist = dx.hypot(dy);
        let (mut ox, mut oy) = if dist > 0.0 {
            (
                (dx / dist * range as f64).round() as i32,
                (dy / dist * range as f64).round() as i32,
            )
        } else {
            (range, 0)
        };
        match quadrant % 4 {
            1 => ox = -ox,
            2 => oy = -oy,
            3 => {
                ox = -ox;
                oy = -oy;
            }
            _ => {}
        }
        (enemy_x + ox, enemy_y + oy)
    }

    /// Mirrors `KNpcAI::FollowAttack` (`jx_linux_y` `0x080a72c0`).
    /// Selects `skill_slot` (1..=4, or first non-zero skill when 0) and casts from range when
    /// within both `attack_radius` and `vision_radius`, otherwise steps closer or repositions.
    #[allow(clippy::too_many_arguments)]
    pub fn follow_attack(
        &self,
        enemy_x: i32,
        enemy_y: i32,
        skill_slot: usize,
        attack_radius: i32,
        enemy_dead: bool,
        enemy_hidden: bool,
        quadrant: u32,
    ) -> FollowAttackAction {
        if enemy_dead {
            return FollowAttackAction::None;
        }
        let dx = (enemy_x - self.x) as i64;
        let dy = (enemy_y - self.y) as i64;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq <= 0x400 {
            let (wx, wy) =
                self.keep_attack_range(enemy_x, enemy_y, self.walk_speed + 0x20, quadrant);
            return FollowAttackAction::WalkTo { x: wx, y: wy };
        }
        let atk_r = attack_radius.max(32) as i64;
        let vis_r = self.vision_radius.max(32) as i64;
        if dist_sq < atk_r * atk_r && dist_sq < vis_r * vis_r && !enemy_hidden {
            let chosen = if (1..=4).contains(&skill_slot) && self.skills[skill_slot - 1].0 > 0 {
                self.skills[skill_slot - 1]
            } else {
                self.skills
                    .iter()
                    .copied()
                    .find(|(id, _)| *id > 0)
                    .unwrap_or((0, 0))
            };
            if chosen.0 > 0 {
                return FollowAttackAction::CastSkill {
                    skill_id: chosen.0,
                    skill_lv: chosen.1.max(1),
                };
            }
        }
        let dist = (dist_sq as f64).sqrt().max(1.0);
        let half_r = atk_r.min(vis_r) as f64 / 2.0;
        let wx = enemy_x - ((dx as f64 / dist) * half_r).round() as i32;
        let wy = enemy_y - ((dy as f64 / dist) * half_r).round() as i32;
        FollowAttackAction::WalkTo { x: wx, y: wy }
    }

    pub fn visible_at(&self, now: u64) -> bool {
        match self.state {
            NpcState::Dead { death_tick, revive_at } => {
                let linger = if revive_at.saturating_sub(death_tick) <= 36 { 10 } else { 45 };
                now.saturating_sub(death_tick) <= linger
            }
            _ => true,
        }
    }

    /// Apply or refresh a curse/debuff on this NPC (delegates to shared `CombatStatus`).
    pub fn apply_curse(&mut self, now: u64, curse: &crate::player::EvaluatedCurse) {
        self.status.apply_curse(now, curse);
    }

    pub fn prune_curses(&mut self, now: u64) {
        self.status.prune_curses(now);
    }

    pub fn scale_poison_time(&self, base_frames: u64, now: u64) -> u64 {
        self.status.scale_poison_time(base_frames, now)
    }

    pub fn scale_freeze_time(&self, base_frames: u64, now: u64) -> u64 {
        self.status.scale_freeze_time(base_frames, now)
    }

    pub fn active_curse_state_ids(&self, now: u64) -> Vec<u16> {
        self.status.active_curse_state_ids(now)
    }

    /// Apply elemental or physical resistance (`NpcGoldTemplate.txt`: 50% all-res, 100% single-element capped at 90% so mono-element skills still deal ≥1),
    /// plus any active curse resistance modifiers (e.g. Xuyên Tâm Độc Thích, Xích Diệm Thực Thiên, Đoạn Cân Hủ Cốt).
    pub fn apply_resist(&self, raw_dmg: i32, elem: Option<crate::player::SkillElement>) -> i32 {
        self.apply_resist_with_delta(raw_dmg, elem, 0)
    }

    /// Applies resistance with an extra delta (e.g. `seriesdamage_p` five-element counter reduction).
    pub fn apply_resist_with_delta(
        &self,
        raw_dmg: i32,
        elem: Option<crate::player::SkillElement>,
        extra_res_delta: i32,
    ) -> i32 {
        let curse_delta: i32 = self
            .status
            .curses
            .iter()
            .map(|c| {
                c.all_res_p
                    + match elem {
                        Some(crate::player::SkillElement::Fire) => c.fire_res_p,
                        Some(crate::player::SkillElement::Cold) => c.cold_res_p,
                        Some(crate::player::SkillElement::Light) => c.light_res_p,
                        Some(crate::player::SkillElement::Poison) => c.poison_res_p,
                        None => c.phys_res_p,
                    }
            })
            .sum();
        let (base_res, res_max) = match elem {
            Some(crate::player::SkillElement::Fire) => (self.fire_res, self.fire_res_max),
            Some(crate::player::SkillElement::Cold) => (self.cold_res, self.cold_res_max),
            Some(crate::player::SkillElement::Light) => (self.light_res, self.light_res_max),
            Some(crate::player::SkillElement::Poison) => (self.poison_res, self.poison_res_max),
            None => (self.phys_res, self.phys_res_max),
        };
        let cap = if res_max > 0 { res_max.min(MAX_RESIST_CAP) } else { MAX_RESIST_CAP };
        mitigate_channel(raw_dmg, base_res, curse_delta, extra_res_delta, MIN_RESIST_FLOOR, cap)
    }

    /// Mirrors `KNpc::ReceiveDamage` + `KNpc::CalcDamage` per channel with five-element counter
    /// resistance reduction (`seriesdamage_p`). When `elem_channels` is non-zero, each element
    /// `[phys, cold, fire, light, poison]` is mitigated against its own resistance independently.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_split_resist_eval(
        &self,
        phys_dmg: i32,
        elem_dmg: i32,
        elem: Option<crate::player::SkillElement>,
        elem_channels: [i32; 5],
        atk_series: i32,
        series_damage_p: i32,
    ) -> (i32, i32) {
        let series_delta = if series_damage_p > 0
            && crate::player::series_counters(atk_series, self.series as i32)
        {
            -series_damage_p
        } else {
            0
        };
        let m_phys = if phys_dmg > 0 {
            self.apply_resist_with_delta(phys_dmg, None, series_delta)
        } else {
            0
        };
        let m_elem = if elem_channels.iter().any(|&v| v > 0) {
            use crate::player::SkillElement;
            let specs = [
                (elem_channels[0], None),
                (elem_channels[1], Some(SkillElement::Cold)),
                (elem_channels[2], Some(SkillElement::Fire)),
                (elem_channels[3], Some(SkillElement::Light)),
                (elem_channels[4], Some(SkillElement::Poison)),
            ];
            let mut sum = 0i32;
            for (raw, ch_elem) in specs {
                if raw > 0 {
                    sum += self.apply_resist_with_delta(raw, ch_elem, series_delta);
                }
            }
            sum
        } else if elem_dmg > 0 {
            self.apply_resist_with_delta(elem_dmg, elem, series_delta)
        } else {
            0
        };
        (m_phys, m_elem)
    }

    /// Mirrors `KNpc::DoHurt` (`jx_linux_y` `0x08099270`) with the `nDoHurt` pre-gate from
    /// `KNpc::ReceiveDamage` (`0x080a1dd0`) / `KNpc::CalcDamage` (`0x0809e790`).
    /// Step 1: `g_Random(100) < do_hurt` (`do_hurt == 0` never staggers).
    /// Step 2: `hit_recover < 100` and 50% stagger chance (`g_Random(100) > 49`).
    pub fn try_do_hurt_with_chance(&mut self, now: u64, do_hurt: i32, seed: u64) -> bool {
        if do_hurt <= 0 {
            return false;
        }
        if do_hurt < 100 && rng_percent(seed ^ 0xD048_5552) >= do_hurt {
            return false;
        }
        self.try_do_hurt(now, seed)
    }

    /// Mirrors `KNpc::ReceiveDamage` + `KNpc::CalcDamage` per channel with five-element counter
    /// resistance reduction (`seriesdamage_p`). Returns `(mitigated_phys, mitigated_elem)`.
    pub fn apply_split_resist_channels(
        &self,
        phys_dmg: i32,
        elem_dmg: i32,
        elem: Option<crate::player::SkillElement>,
        atk_series: i32,
        series_damage_p: i32,
    ) -> (i32, i32) {
        self.apply_split_resist_eval(phys_dmg, elem_dmg, elem, [0; 5], atk_series, series_damage_p)
    }

    /// Mirrors `KNpc::DoHurt` (`jx_linux_y` `0x08099270`, SHXT scope: strips post-SHXT
    /// `m_cAntiHitRecover` and `m_CurrentIgnoreNegativeStatePercent`):
    /// - ignored if already `Hurt` or `Dead`, or if `hit_recover >= 100`
    /// - triggers with 50% chance (`g_Random(100) > 49`)
    /// - duration is `(hurt_frame * (100 - hit_recover) / 100).max(1)` frames
    pub fn try_do_hurt(&mut self, now: u64, seed: u64) -> bool {
        if matches!(self.state, NpcState::Hurt { .. } | NpcState::Dead { .. }) {
            return false;
        }
        let eff_recover = self.hit_recover + self.status.curse_hit_recover_v(now);
        if eff_recover >= 100 {
            return false;
        }
        if rng_percent(seed) < 50 {
            return false;
        }
        let frames = (self.hurt_frame * (100 - eff_recover) / 100).max(1) as u64;
        self.state = NpcState::Hurt { until: now + frames };
        true
    }

    /// Mirrors `KNpc::ReceiveDamage` + `KNpc::CalcDamage` per channel: evaluates physical
    /// damage against `phys_res` and elemental damage against the skill's element resistance.
    pub fn apply_split_resist(
        &self,
        phys_dmg: i32,
        elem_dmg: i32,
        elem: Option<crate::player::SkillElement>,
    ) -> i32 {
        let (mp, me) = self.apply_split_resist_channels(phys_dmg, elem_dmg, elem, -1, 0);
        (mp + me).max(1)
    }

    /// Mirrors `KNpcGold::RecoverBackData()` (`KNpc.cpp:1076`): revert elite/gold monster back to base stats on death.
    pub fn recover_gold_data(&mut self) {
        if !self.can_be_gold || self.gold_type.is_none() {
            return;
        }
        self.gold_type = None;
        self.elite = 0;
        self.name = self.base_name.clone();
        self.hp_max = self.base_hp_max;
        self.exp = self.base_exp;
        self.ar = self.base_ar;
        self.def = self.base_def;
        self.min_dmg = self.base_min_dmg;
        self.max_dmg = self.base_max_dmg;
        self.walk_speed = self.base_walk_speed;
        self.has_drops = self.base_has_drops;
        self.treasure = self.base_treasure;
        self.phys_res = self.base_phys_res;
        self.fire_res = self.base_fire_res;
        self.cold_res = self.base_cold_res;
        self.light_res = self.base_light_res;
        self.poison_res = self.base_poison_res;
        self.phys_res_max = self.base_phys_res_max;
        self.fire_res_max = self.base_fire_res_max;
        self.cold_res_max = self.base_cold_res_max;
        self.light_res_max = self.base_light_res_max;
        self.poison_res_max = self.base_poison_res_max;
        self.life_replenish = self.base_life_replenish;
    }

    /// Apply a specific `NpcGoldTemplate` row to this NPC (`KNpcGold::RandChangeGold`).
    pub fn apply_gold_template(&mut self, tpl_idx: usize, tpl: &NpcGoldTemplate) {
        self.gold_type = Some(tpl_idx);
        self.elite = 1;
        self.name = format!("[Tinh Anh] {}", self.base_name);
        self.exp = self.base_exp.saturating_mul(tpl.exp_mul).max(1);
        self.hp_max = self.base_hp_max.saturating_mul(tpl.life_mul).max(1);
        self.hp = self.hp_max;
        self.ar = self.base_ar.saturating_mul(tpl.ar_mul).max(1);
        self.def = self.base_def.saturating_mul(tpl.def_mul).max(1);
        self.min_dmg = self.base_min_dmg.saturating_mul(tpl.min_dmg_mul);
        self.max_dmg = self.base_max_dmg.saturating_mul(tpl.max_dmg_mul);
        self.walk_speed = (self.base_walk_speed + tpl.walk_speed_add).max(1);
        self.fire_res = tpl.fire_res;
        self.cold_res = tpl.cold_res;
        self.light_res = tpl.light_res;
        self.poison_res = tpl.poison_res;
        self.phys_res = tpl.phys_res;
        self.treasure = self.base_treasure.saturating_add(tpl.treasure);
        self.has_drops = self.treasure > 0;
    }

    /// Mirrors `KNpcGold::RandChangeGold()` (`KNpc.cpp:5059`): 20% chance on revive for `bSpecialNpc` spawns.
    pub fn rand_change_gold(&mut self, seed: u64, gold_templates: &NpcGoldTemplateTable) -> bool {
        if !self.can_be_gold || self.gold_type.is_some() || gold_templates.is_empty() {
            return false;
        }
        if rng_percent(seed) >= NPC_GOLD_RATE {
            return false;
        }
        let mut z = seed ^ 0x474F_4C44_5450_4C01;
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let tpl_idx = (z as usize) % gold_templates.len();
        self.apply_gold_template(tpl_idx, &gold_templates.rows[tpl_idx]);
        true
    }
}

pub fn translate_npc_name_vi(root: &DataRoot, raw_name: &str) -> String {
    let trimmed = raw_name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let dict = load_npc_names_vi(root);
    dict.get(trimmed).cloned().unwrap_or_else(|| trimmed.to_string())
}

fn load_npc_names_vi(root: &DataRoot) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(txt) = root.read_text(r"\settings\vi_dict.tsv") else {
        return out;
    };
    for raw in txt.lines() {
        let line = raw.trim_end_matches('\r');
        let mut cols = line.splitn(3, '\t');
        let (Some(kind), Some(zh), Some(vi)) = (cols.next(), cols.next(), cols.next()) else {
            continue;
        };
        if kind.trim() != "npc" {
            continue;
        }
        let zh = zh.trim();
        let vi = vi.trim();
        if !zh.is_empty() && !vi.is_empty() {
            out.insert(zh.to_string(), vi.to_string());
        }
    }
    out
}

/// Evaluates `makeboss.lua`'s `Linear(level, param1, param2) = floor(param1 * level + param2)`
/// for `Level1..4` expressions (`"slope|base"`, e.g. `"0|20"` -> `20`, `"0|35"` -> `35`).
pub fn eval_linear_skill_level(raw: &str, npc_level: i32, default: i32) -> i32 {
    let s = raw.trim();
    if s.is_empty() {
        return default;
    }
    let mut parts = s.split('|');
    let slope = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(0.0);
    let base = parts
        .next()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(default as f64);
    (slope * npc_level.max(0) as f64 + base).floor() as i32
}

pub fn build_npc_from_template(
    root: &DataRoot,
    templates: &NpcTemplateTable,
    id: u32,
    world: i32,
    template_id: i32,
    level: i16,
    x: i32,
    y: i32,
    name: String,
    elite: u8,
) -> Option<NpcInstance> {
    let t = templates.get(template_id)?;
    let lv = level.max(1);
    let mut eval = NpcLevelScriptEvaluator::new(root);
    let stats = eval.eval_with_series_and_level_data(
        &t.level_script,
        t.series,
        lv as i32,
        &t.params,
        &t.level_data,
    );
    let is_boss_script = t.level_script.to_ascii_lowercase().contains("makeboss.lua");
    let mut skills = t.skills;
    for (idx, (sid, base_lv)) in skills.iter_mut().enumerate() {
        if *sid > 0 {
            *base_lv = if is_boss_script {
                eval_linear_skill_level(&t.skill_level_exprs[idx], lv as i32, *base_lv).max(1)
            } else {
                eval_pipe_level_expr(&t.skill_level_exprs[idx], lv as i32, *base_lv).max(1)
            };
        }
    }
    let series = t.series.clamp(0, 4) as u8;
    Some(NpcInstance {
        id,
        world,
        template: template_id,
        name: name.clone(),
        base_name: name,
        script: String::new(),
        kind: t.kind,
        level: lv,
        elite,
        can_be_gold: false,
        gold_type: None,
        cur_frame: 0,
        spawn_x: x,
        spawn_y: y,
        x,
        y,
        hp: stats.hp_max,
        hp_max: stats.hp_max,
        exp: stats.exp,
        ar: stats.ar,
        def: stats.def,
        min_dmg: stats.min_dmg,
        max_dmg: stats.max_dmg,
        walk_speed: t.walk_speed,
        run_speed: t.run_speed,
        attack_frame: t.attack_frame,
        cast_frame: t.cast_frame,
        ai_mode: t.ai_mode,
        ai_params: t.ai_params,
        ai_max_time: t.ai_max_time,
        vision_radius: t.vision_radius,
        active_radius: t.active_radius,
        current_active_radius: t.active_radius,
        skills,
        aura_skill: t.aura_skill,
        passive_skill: t.passive_skill,
        base_elem_damage: t.base_elem_damage,
        phys_res: stats.phys_res,
        fire_res: stats.fire_res,
        cold_res: stats.cold_res,
        light_res: stats.light_res,
        poison_res: stats.poison_res,
        phys_res_max: t.phys_res_max,
        fire_res_max: t.fire_res_max,
        cold_res_max: t.cold_res_max,
        light_res_max: t.light_res_max,
        poison_res_max: t.poison_res_max,
        fatally_strike_res: 0,
        life_replenish: stats.life_replenish,
        hit_recover: t.hit_recover,
        hurt_frame: t.hurt_frame,
        base_hp_max: stats.hp_max,
        base_exp: stats.exp,
        base_ar: stats.ar,
        base_def: stats.def,
        base_min_dmg: stats.min_dmg,
        base_max_dmg: stats.max_dmg,
        base_walk_speed: t.walk_speed,
        base_has_drops: t.has_drops,
        base_treasure: t.treasure,
        base_phys_res: stats.phys_res,
        base_fire_res: stats.fire_res,
        base_cold_res: stats.cold_res,
        base_light_res: stats.light_res,
        base_poison_res: stats.poison_res,
        base_phys_res_max: t.phys_res_max,
        base_fire_res_max: t.fire_res_max,
        base_cold_res_max: t.cold_res_max,
        base_light_res_max: t.light_res_max,
        base_poison_res_max: t.poison_res_max,
        base_life_replenish: stats.life_replenish,
        series,
        treasure: t.treasure,
        revive_ticks: t.revive_ticks,
        has_drops: t.has_drops,
        drop_rate_file: t.drop_rate_file.clone(),
        state: NpcState::Stand,
        aggro: None,
        next_attack_tick: 0,
        patrol_target: None,
        next_patrol_tick: 18 + ((id as u64 * 17) % 108),
        status: crate::combat::CombatStatus::default(),
        death_calc_exp: NpcDeathCalcExp::default(),
        cur_camp: None,
    })
}

pub fn build_npcs(root: &DataRoot, maps: &[LoadedMap], templates: &NpcTemplateTable) -> Vec<NpcInstance> {
    let mut eval = NpcLevelScriptEvaluator::new(root);
    let vi_names = load_npc_names_vi(root);
    let mut cache: HashMap<(i32, i16), NpcComputedStats> = HashMap::new();
    let mut out = Vec::new();
    let mut next_id: u32 = 1;

    for map in maps {
        let _map_start = out.len();
        for s in &map.npcs {
            let tpl = templates.get(s.template);
            let kind = if s.kind != 0 {
                s.kind
            } else {
                tpl.map(|t| t.kind).unwrap_or(0)
            };
            let lv = s.level.max(1);
            let stats = if kind == 0 {
                *cache.entry((s.template, lv)).or_insert_with(|| {
                    if let Some(t) = tpl {
                        eval.eval_with_series_and_level_data(
                            &t.level_script,
                            t.series,
                            lv as i32,
                            &t.params,
                            &t.level_data,
                        )
                    } else {
                        NpcComputedStats {
                            hp_max: 50,
                            exp: 100,
                            ar: 20,
                            def: 10,
                            min_dmg: 2,
                            max_dmg: 3,
                            life_replenish: 0,
                            phys_res: 0,
                            fire_res: 0,
                            cold_res: 0,
                            light_res: 0,
                            poison_res: 0,
                        }
                    }
                })
            } else {
                NpcComputedStats {
                    hp_max: 100,
                    exp: 0,
                    ar: 0,
                    def: 0,
                    min_dmg: 0,
                    max_dmg: 0,
                    life_replenish: 0,
                    phys_res: 0,
                    fire_res: 0,
                    cold_res: 0,
                    light_res: 0,
                    poison_res: 0,
                }
            };
            let resolved_name = vi_names.get(&s.name).cloned().unwrap_or_else(|| s.name.clone());
            let walk_speed = tpl.map(|t| t.walk_speed).unwrap_or(4);
            let attack_frame = tpl.map(|t| t.attack_frame).unwrap_or(20);
            let hurt_frame = tpl.map(|t| t.hurt_frame).unwrap_or(10);
            let hit_recover = tpl.map(|t| t.hit_recover).unwrap_or(0);
            let phys_res_max = tpl.map(|t| t.phys_res_max).unwrap_or(0);
            let fire_res_max = tpl.map(|t| t.fire_res_max).unwrap_or(0);
            let cold_res_max = tpl.map(|t| t.cold_res_max).unwrap_or(0);
            let light_res_max = tpl.map(|t| t.light_res_max).unwrap_or(0);
            let poison_res_max = tpl.map(|t| t.poison_res_max).unwrap_or(0);
            let ai_mode = tpl.map(|t| t.ai_mode).unwrap_or(4);
            let run_speed = tpl.map(|t| t.run_speed).unwrap_or(10);
            let cast_frame = tpl.map(|t| t.cast_frame).unwrap_or(20);
            let ai_params = tpl.map(|t| t.ai_params).unwrap_or([0; 9]);
            let ai_max_time = tpl.map(|t| t.ai_max_time).unwrap_or(25);
            let vision_radius = tpl.map(|t| t.vision_radius).unwrap_or(400);
            let active_radius = tpl.map(|t| t.active_radius).unwrap_or(700);
            let skills = if let Some(t) = tpl {
                let mut resolved = t.skills;
                for (idx, (id, base_lv)) in resolved.iter_mut().enumerate() {
                    if *id > 0 {
                        *base_lv = eval_pipe_level_expr(&t.skill_level_exprs[idx], lv as i32, *base_lv).max(1);
                    }
                }
                resolved
            } else {
                [(0, 0); 4]
            };
            let aura_skill = tpl.map(|t| t.aura_skill).unwrap_or((0, 0));
            let passive_skill = tpl.map(|t| t.passive_skill).unwrap_or((0, 0));
            let base_elem_damage = tpl.map(|t| t.base_elem_damage).unwrap_or_default();
            let has_drops = tpl.is_some_and(|t| t.has_drops);
            let treasure = tpl.map(|t| t.treasure).unwrap_or(0);
            let series = tpl.map(|t| t.series.clamp(0, 4) as u8).unwrap_or(0);
            let drop_rate_file = tpl.map(|t| t.drop_rate_file.clone()).unwrap_or_default();
            // Mirrors KNpcSet::Add (`KNpcSet.cpp:324`): only `bSpecialNpc` spawns get `m_cGold.SetGoldTypeAndBackData()`
            let can_be_gold = s.special && kind == 0 && walk_speed > 0 && s.script.is_empty();
            out.push(NpcInstance {
                id: next_id,
                world: map.id,
                template: s.template,
                name: resolved_name.clone(),
                base_name: resolved_name,
                script: s.script.clone(),
                kind,
                level: lv,
                elite: 0,
                can_be_gold,
                gold_type: None,
                cur_frame: s.cur_frame,
                spawn_x: s.x,
                spawn_y: s.y,
                x: s.x,
                y: s.y,
                hp: stats.hp_max,
                hp_max: stats.hp_max,
                exp: stats.exp,
                ar: stats.ar,
                def: stats.def,
                min_dmg: stats.min_dmg,
                max_dmg: stats.max_dmg,
                walk_speed,
                run_speed,
                attack_frame,
                cast_frame,
                ai_mode,
                ai_params,
                ai_max_time,
                vision_radius,
                active_radius,
                current_active_radius: active_radius,
                skills,
                aura_skill,
                passive_skill,
                base_elem_damage,
                phys_res: stats.phys_res,
                fire_res: stats.fire_res,
                cold_res: stats.cold_res,
                light_res: stats.light_res,
                poison_res: stats.poison_res,
                phys_res_max,
                fire_res_max,
                cold_res_max,
                light_res_max,
                poison_res_max,
                fatally_strike_res: 0,
                life_replenish: stats.life_replenish,
                hit_recover,
                hurt_frame,
                base_hp_max: stats.hp_max,
                base_exp: stats.exp,
                base_ar: stats.ar,
                base_def: stats.def,
                base_min_dmg: stats.min_dmg,
                base_max_dmg: stats.max_dmg,
                base_walk_speed: walk_speed,
                base_has_drops: has_drops,
                base_treasure: treasure,
                base_phys_res: stats.phys_res,
                base_fire_res: stats.fire_res,
                base_cold_res: stats.cold_res,
                base_light_res: stats.light_res,
                base_poison_res: stats.poison_res,
                base_phys_res_max: phys_res_max,
                base_fire_res_max: fire_res_max,
                base_cold_res_max: cold_res_max,
                base_light_res_max: light_res_max,
                base_poison_res_max: poison_res_max,
                base_life_replenish: stats.life_replenish,
                series,
                treasure,
                revive_ticks: tpl.map(|t| t.revive_ticks).unwrap_or(960),
                has_drops,
                drop_rate_file,
                state: NpcState::Stand,
                aggro: None,
                next_attack_tick: 0,
                patrol_target: None,
                next_patrol_tick: 18 + ((next_id as u64 * 17) % 108),
                status: crate::combat::CombatStatus::default(),
                death_calc_exp: NpcDeathCalcExp::default(),
                cur_camp: None,
            });
            next_id += 1;
        }
    }
    out
}

pub fn rng_percent(seed: u64) -> i32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % 100) as i32
}

/// Mirrors `KNpc::CheckHitTarget`: `nPercent = AR * 100 / (AR + Def * (100 - ignore) / 100)`,
/// clamped to `MIN_HIT_PERCENT` (5) .. `MAX_HIT_PERCENT` (95); 50% when `AR + Def == 0`.
/// Mirrors `KNpc::CheckHitTarget` (`0x080951b0`):
/// - `ar < 0`: always miss (`false`).
/// - `def < 0`: hit chance is `95%`.
/// - otherwise `pct = ar * 100 / (ar + defense)` (50 if denominator is 0), clamped to `[5, 95]`.
pub fn check_hit_target(ar: i32, def: i32, ignore_def_pct: i32, seed: u64) -> bool {
    if ar < 0 {
        return false;
    }
    let pct = if def < 0 {
        95
    } else {
        let defense = i64::from(def) * i64::from(100 - ignore_def_pct.clamp(0, 100)) / 100;
        let denom = i64::from(ar) + defense;
        if denom == 0 {
            50
        } else {
            (i64::from(ar) * 100 / denom).clamp(5, 95) as i32
        }
    };
    rng_percent(seed) < pct
}

pub fn attack_connects(uses_ar: bool, rating: i32, defense: i32, ignore_def: i32, seed: u64) -> bool {
    !uses_ar || check_hit_target(rating, defense, ignore_def, seed)
}

/// Deadly strike doubles the hit. The Minh Phụng dump stores `m_CurrentDeadlyStrike` and skill
/// `deadlystrike_p`, but never rolls them; VLTK combat treats a successful roll as double damage.
pub fn apply_deadly_strike(dmg: i32, pct: i32, seed: u64) -> i32 {
    if dmg > 0 && pct > 0 && rng_percent(seed) < pct.min(100) {
        dmg.saturating_mul(2)
    } else {
        dmg
    }
}

/// Mirrors `KNpc::CalcDamage` (`0x0809e790`, `m_CurrentManaShield`):
/// `nManaDamage = pct * dmg / 100`. If current mana covers it, deduct from both mana and HP dmg.
/// Otherwise mana becomes `0` and HP damage is **not** reduced.
pub fn apply_mana_shield(dmg: i32, mana: i32, mana_shield_pct: i32) -> (i32, i32) {
    if dmg <= 0 || mana_shield_pct <= 0 {
        return (dmg, mana);
    }
    let mana_dmg = (mana_shield_pct as i64 * dmg as i64 / 100) as i32;
    let new_mana = mana - mana_dmg;
    if new_mana < 0 {
        (dmg, 0)
    } else {
        ((dmg - mana_dmg).max(0), new_mana)
    }
}

/// Mirrors `KNpc::CalcDamage` (`0x0809e790`, `m_CurrentDynamicMagicShield`):
/// reduces each non-poison damage channel before resistance by
/// `shield * dmg / total_non_poison_dmg`, clamped to at least `1` when `dmg > 0`.
/// Never consumes the shield pool.
pub fn apply_dynamic_magic_shield(dmg: i32, shield: i32, total_dmg: i32) -> i32 {
    if dmg <= 0 || shield <= 0 || total_dmg <= 0 {
        return dmg;
    }
    let reduce = (i64::from(shield) * i64::from(dmg) / i64::from(total_dmg)) as i32;
    (dmg - reduce).max(1)
}

/// Consolidates evaluated hit damage into `[phys, cold, fire, light, poison]`,
/// folding `elem_channels` (or `(elem_dmg, elem)` fallback) and `eq_*` lines.
pub fn damage_channels(eval: &crate::player::EvaluatedSkillDamage) -> [i32; 5] {
    let mut ch = [
        eval.phys_dmg.max(0),
        eval.eq_cold.max(0),
        eval.eq_fire.max(0),
        eval.eq_light.max(0),
        eval.eq_poison.max(0),
    ];
    if eval.elem_channels.iter().any(|&v| v > 0) {
        ch[0] = ch[0].saturating_add(eval.elem_channels[0].max(0));
        ch[1] = ch[1].saturating_add(eval.elem_channels[1].max(0));
        ch[2] = ch[2].saturating_add(eval.elem_channels[2].max(0));
        ch[3] = ch[3].saturating_add(eval.elem_channels[3].max(0));
        ch[4] = ch[4].saturating_add(eval.elem_channels[4].max(0));
    } else if eval.elem_dmg > 0 {
        let idx = match eval.elem {
            None => 0,
            Some(crate::player::SkillElement::Cold) => 1,
            Some(crate::player::SkillElement::Fire) => 2,
            Some(crate::player::SkillElement::Light) => 3,
            Some(crate::player::SkillElement::Poison) => 4,
        };
        ch[idx] = ch[idx].saturating_add(eval.elem_dmg);
    }
    ch
}

/// Mirrors elemental armor absorption (`KNpc.cpp:2156-2225`, attrs `129..=133`):
/// returns `(remaining_damage, remaining_armor)`.
pub fn apply_elemental_armor(dmg: i32, armor_pool: i32) -> (i32, i32) {
    if dmg <= 0 || armor_pool <= 0 {
        return (dmg, armor_pool.max(0));
    }
    let next = armor_pool - dmg;
    if next < 0 {
        (-next, 0)
    } else {
        (0, next)
    }
}

/// Element & crit/fatal metadata emitted alongside `hit` packets for floating damage styling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitResult {
    pub dmg: i32,
    pub elem: &'static str,
    pub crit: bool,
    pub fatal: bool,
}

impl HitResult {
    pub fn elem_token(elem: Option<crate::player::SkillElement>) -> &'static str {
        match elem {
            Some(crate::player::SkillElement::Fire) => "fire",
            Some(crate::player::SkillElement::Cold) => "cold",
            Some(crate::player::SkillElement::Light) => "light",
            Some(crate::player::SkillElement::Poison) => "poison",
            None => "phys",
        }
    }

    pub fn tokens(&self) -> String {
        let mut out = format!("elem={}", self.elem);
        if self.crit {
            out.push_str(" crit");
        }
        if self.fatal {
            out.push_str(" fatal");
        }
        out
    }
}

/// Mirrors `KNpc::ReceiveDamage` (`0x080a1dd0`, `FatallyStrike` at `0xe4`):
/// returns extra HP damage equal to `(max(0, 100 - res_pct) * (target_life / 4)) / 100` on hit.
pub fn apply_fatally_strike(target_life: i32, pct: i32, res_pct: i32, seed: u64) -> i32 {
    if target_life > 0 && pct > 0 && rng_percent(seed) < pct.min(100) {
        let eff = (100 - res_pct).max(0) as i64;
        (eff * (target_life / 4) as i64 / 100) as i32
    } else {
        0
    }
}

/// Mirrors `KNpc::ReceiveDamage` (`0x080a1dd0`, `KnockBack` at `0xc4`).
pub fn roll_knockback(pct: i32, seed: u64) -> bool {
    pct > 0 && rng_percent(seed) < pct.min(100)
}

/// Mirrors `KNpc::ReceiveDamage` (`0x080a1dd0`, `Stun` at `0xf4`).
pub fn roll_stun_frames(pct: i32, base_frames: u64, seed: u64) -> u64 {
    if pct > 0 && base_frames > 0 && rng_percent(seed) < pct.min(100) {
        base_frames
    } else {
        0
    }
}

pub fn damage_roll(min_dmg: i32, max_dmg: i32, seed: u64) -> i32 {
    let lo = min_dmg.max(1);
    let hi = max_dmg.max(lo);
    if hi == lo {
        return lo;
    }
    let span = (hi - lo + 1) as u64;
    let mut z = seed.wrapping_add(0xD6E8_FEB8_6659_FD93);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^= z >> 27;
    lo + (z % span) as i32
}

pub const SKILL_CELL_SIZE: i32 = 32;

pub fn in_skill_cells(center: (i32, i32), target: (i32, i32), range: i32) -> bool {
    let cell = |x: i32| x.div_euclid(SKILL_CELL_SIZE);
    let range = range.max(0) as u32;
    cell(center.0).abs_diff(cell(target.0)) < range
        && cell(center.1).abs_diff(cell(target.1)) < range
}

/// KMissle::ProcessCollision uses GetNextNpcRound, except a direct hit
/// with DmgRange=1 searches only the struck NPC's cell.
pub fn in_missile_damage_cells(center: (i32, i32), target: (i32, i32), range: i32, direct: bool) -> bool {
    if range < 1 {
        return false;
    }
    if direct && range == 1 {
        return in_skill_cells(center, target, 1);
    }
    let cell = |v: i32| i64::from(v.div_euclid(SKILL_CELL_SIZE));
    let dx = cell(center.0) - cell(target.0);
    let dy = cell(center.1) - cell(target.1);
    dx * dx + dy * dy <= i64::from(range).pow(2)
}

/// Intersect the flight segment with the target cell and its surrounding cells.
pub fn skill_cell_contact(start: (f64, f64), end: (f64, f64), target: (i32, i32), range: i32) -> Option<(f64, f64)> {
    let size = f64::from(SKILL_CELL_SIZE);
    let range = f64::from(range.saturating_sub(1).max(0));
    let mut enter: f64 = 0.0;
    let mut exit: f64 = 1.0;
    for (from, to, coord) in [(start.0, end.0, target.0), (start.1, end.1, target.1)] {
        let cell = f64::from(coord.div_euclid(SKILL_CELL_SIZE));
        let low = (cell - range) * size;
        let high = (cell + range + 1.0) * size;
        let delta = to - from;
        if delta == 0.0 {
            if from < low || from >= high {
                return None;
            }
        } else {
            let a = (low - from) / delta;
            let b = (high - from) / delta;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
        }
    }
    if enter > exit {
        return None;
    }
    let point = (start.0 + (end.0 - start.0) * enter, start.1 + (end.1 - start.1) * enter);
    (enter < exit || in_skill_cells(target, (point.0.floor() as i32, point.1.floor() as i32), range as i32 + 1))
        .then_some(point)
}

pub fn scene_dist(ax: i32, ay: i32, bx: i32, by: i32) -> f64 {
    let dx = (ax - bx) as f64;
    let dy = (ay - by) as f64;
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod skill_cell_tests {
    use super::*;

    #[test]
    fn cell_range_85l6_counts_the_full_square() {
        let center = (-1, 31);
        for range in 1..=4 {
            let mut hits = 0;
            for dx in -5..=5 {
                for dy in -5..=5 {
                    let target = (center.0 + dx * SKILL_CELL_SIZE, center.1 + dy * SKILL_CELL_SIZE);
                    hits += i32::from(in_skill_cells(center, target, range));
                }
            }
            assert_eq!(hits, (2 * range - 1).pow(2));
        }
        assert!(in_skill_cells((-32, 0), (-1, 31), 1));
        assert!(!in_skill_cells((-1, 31), (0, 31), 1));
        assert!(in_skill_cells((0, 0), (63, 63), 2));
        assert!(!in_skill_cells((0, 0), (64, 63), 2));
    }

    #[test]
    fn cell_range_85l6_explosion_is_round_and_direct_range_one_uses_hit_cell() {
        let center = (-1, 0);
        assert!(!in_missile_damage_cells(center, center, 0, true));
        assert!(in_missile_damage_cells(center, (63, 0), 2, false));
        assert!(!in_missile_damage_cells(center, (63, 32), 2, false));
        assert!(in_missile_damage_cells(center, (31, 32), 2, true));
        assert!(in_missile_damage_cells(center, (-32, 31), 1, true));
        assert!(!in_missile_damage_cells(center, (0, 0), 1, true));
        assert!(in_missile_damage_cells(center, (0, 0), 1, false));
    }

    #[test]
    fn cell_range_85l6_swept_projectile_respects_cell_edges() {
        let target = (0, 0);
        assert!(skill_cell_contact((-100.0, 15.0), (100.0, 15.0), target, 0).is_some());
        assert!(skill_cell_contact((100.0, 15.0), (-100.0, 15.0), target, 0).is_some());
        assert!(!skill_cell_contact((-100.0, 32.0), (100.0, 32.0), target, 0).is_some());
        assert!(skill_cell_contact((-100.0, 32.0), (100.0, 32.0), target, 2).is_some());
        assert!(skill_cell_contact((-10.0, -10.0), (0.0, 0.0), target, 0).is_some());
        assert!(!skill_cell_contact((40.0, 40.0), (32.0, 32.0), target, 0).is_some());
        assert!(skill_cell_contact((4.0, 4.0), (4.0, 4.0), target, 0).is_some());
        assert!(!skill_cell_contact((-4.0, 4.0), (-4.0, 4.0), target, 0).is_some());
    }
}

fn walkable(obstacles: &HashMap<(i32, i32, i32), Obstacles>, world: i32, x: i32, y: i32) -> bool {
    let ((rx, ry), cell, dx, dy) = jx_data::locate_with_offset(x, y);
    obstacles
        .get(&(world, rx, ry))
        .is_some_and(|g| !jx_data::is_blocked_at(g, cell, dx, dy))
}

fn step_toward(
    x: i32,
    y: i32,
    gx: i32,
    gy: i32,
    speed: i32,
    world: i32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    allow_unblock: bool,
) -> Option<(i32, i32)> {
    let dx = (gx - x) as f64;
    let dy = (gy - y) as f64;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 1.0 {
        return None;
    }
    let step = (speed.max(1) as f64).min(dist);
    let nx = x + (dx / dist * step).round() as i32;
    let ny = y + (dy / dist * step).round() as i32;
    if walkable(obstacles, world, nx, ny) {
        Some((nx, ny))
    } else if nx != x && walkable(obstacles, world, nx, y) {
        Some((nx, y))
    } else if ny != y && walkable(obstacles, world, x, ny) {
        Some((x, ny))
    } else if allow_unblock && walkable(obstacles, world, gx, gy) {
        Some((nx, ny))
    } else {
        None
    }
}

/// Snapshot of an NPC killed by a player (direct hit, AOE splash, or Poison DoT),
/// used by `listen::process_npc_death` so every death path runs `OnDeath`, EXP/level-up,
/// drops, Dã Tẩu progress, and F12 quest sync uniformly (mirrors `KNpc::DeathPunish` / `KNpc.cpp:1070`).
#[derive(Debug, Clone)]
pub struct NpcDeathEvent {
    pub acct: String,
    pub npc_id: u32,
    pub exp: i32,
    pub hp_max: i32,
    pub npc_level: i16,
    #[allow(dead_code)]
    pub npc_elite: u8,
    pub npc_name: String,
    pub npc_world: i32,
    pub npc_x: i32,
    pub npc_y: i32,
    pub has_drops: bool,
    pub drop_rate_file: String,
    pub treasure: i32,
    pub series: u8,
    pub script: String,
    pub prev_temps: [i32; 3],
    /// Accumulated per-party damage records from `KNpcDeathCalcExp::CalcExp`
    /// (`(leader_or_solo_acct, total_damage)`).
    pub damage_records: Vec<(String, i64)>,
}

/// Mirrors `KTeam::GetAroundTeammateNum` (`0x080e4ee0`):
/// counts other members of the same party on the same map with `dx^2 + dy^2 <= 0xfffff` (`1_048_575`).
pub fn around_teammate_count(
    team_leaders: &HashMap<String, String>,
    players_in_world: &[(String, i32, i32)],
    acct: &str,
    x: i32,
    y: i32,
) -> i32 {
    let Some(my_leader) = team_leaders.get(acct) else {
        return 0;
    };
    let mut count = 0;
    for (other, ox, oy) in players_in_world {
        if other == acct || team_leaders.get(other) != Some(my_leader) {
            continue;
        }
        let dx = (*ox - x) as i64;
        let dy = (*oy - y) as i64;
        if dx * dx + dy * dy <= crate::player::AROUND_TEAMMATE_DIST_SQ {
            count += 1;
        }
    }
    count
}

fn around_teammate_count_for_hit(
    team_leaders: &HashMap<String, String>,
    players_in_world: &[(String, i32, i32, i32)],
    acct: &str,
    x: i32,
    y: i32,
) -> i32 {
    let Some(my_leader) = team_leaders.get(acct) else {
        return 0;
    };
    let mut count = 0;
    for (other, ox, oy, _camp) in players_in_world {
        if other == acct || team_leaders.get(other) != Some(my_leader) {
            continue;
        }
        let dx = (*ox - x) as i64;
        let dy = (*oy - y) as i64;
        if dx * dx + dy * dy <= crate::player::AROUND_TEAMMATE_DIST_SQ {
            count += 1;
        }
    }
    count
}

/// Resolves `acct` to its `KNpcDeathCalcExp` slot key using a precomputed `team_leaders` map.
#[inline]
pub fn party_key_from<'a>(team_leaders: &'a HashMap<String, String>, acct: &'a str) -> &'a str {
    team_leaders.get(acct).map(String::as_str).unwrap_or(acct)
}

/// Advances all NPC state machines at 18 FPS. Lock order caller MUST keep: `accounts` -> `npcs` -> `ground_items`.
/// In-flight projectile launched by an NPC toward a player (`#343`).
#[derive(Clone, Debug)]
pub struct PendingNpcProjectile {
    pub npc_id: u32,
    pub npc_world: i32,
    pub npc_series: i32,
    pub npc_ar: i32,
    pub target_acct: String,
    pub skill_id: u16,
    pub skill_lv: i32,
    pub start_x: i32,
    pub start_y: i32,
    pub aim_x: i32,
    pub aim_y: i32,
    pub hit_radius: f64,
    pub arrive_tick: u64,
    pub is_melee: bool,
    pub uses_ar: bool,
    pub eval: crate::player::EvaluatedSkillDamage,
    pub seed: u64,
}

/// Applies an NPC's evaluated skill hit to a player with per-element resistances,
/// five-element countering, status effects, stagger (`TryDoHurt`), and melee/ranged return.
/// Does NOT apply `pk::rate` (per #341 / #343).
#[allow(clippy::too_many_arguments)]
pub fn apply_npc_skill_hit_to_player(
    now: u64,
    npc_id: u32,
    npc_series: i32,
    npc_ar: i32,
    npc_opt: Option<&mut NpcInstance>,
    target_acct: &str,
    role: &mut crate::listen::Role,
    player_tables: &crate::player::PlayerTables,
    ground_items: &mut Vec<GroundItem>,
    next_uid: &AtomicU32,
    team_leaders: &HashMap<String, String>,
    eval: &crate::player::EvaluatedSkillDamage,
    is_melee: bool,
    uses_ar: bool,
    seed: u64,
) -> Option<NpcDeathEvent> {
    apply_npc_skill_hit_to_player_with_team(
        now,
        npc_id,
        npc_series,
        npc_ar,
        npc_opt,
        target_acct,
        role,
        player_tables,
        ground_items,
        next_uid,
        team_leaders,
        eval,
        is_melee,
        uses_ar,
        seed,
        0,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn apply_npc_skill_hit_to_player_with_team(
    now: u64,
    npc_id: u32,
    npc_series: i32,
    npc_ar: i32,
    npc_opt: Option<&mut NpcInstance>,
    target_acct: &str,
    role: &mut crate::listen::Role,
    player_tables: &crate::player::PlayerTables,
    ground_items: &mut Vec<GroundItem>,
    next_uid: &AtomicU32,
    team_leaders: &HashMap<String, String>,
    eval: &crate::player::EvaluatedSkillDamage,
    is_melee: bool,
    uses_ar: bool,
    seed: u64,
    around_teammates: i32,
) -> Option<NpcDeathEvent> {
    role.last_combat_tick = now;
    let eff_def = (role.stats.defense() + role.status.curse_def_add(now)).max(0);
    if uses_ar && !check_hit_target(npc_ar, eff_def, eval.ignore_def, seed) {
        role.pending_events.push(format!("pmiss {npc_id}"));
        return None;
    }
    let eb = role.stats.compute_equip_bonuses();
    let (rphy, rcold, rlight, rfire, rpois) = role.stats.resistances(player_tables);
    let series_delta = if eval.series_damage_p > 0
        && crate::player::series_counters(
            if eval.series >= 0 { eval.series } else { npc_series },
            role.stats.series as i32,
        )
    {
        -eval.series_damage_p
    } else {
        0
    };
    let ch = damage_channels(eval);
    let total_non_poison = ch[0].saturating_add(ch[1]).saturating_add(ch[2]).saturating_add(ch[3]);
    let mitigate = |amount: i32, elem: Option<crate::player::SkillElement>| -> i32 {
        if amount <= 0 {
            return 0;
        }
        let amount = if elem == Some(crate::player::SkillElement::Poison) {
            amount
        } else {
            apply_dynamic_magic_shield(amount, eb.dynamic_magic_shield, total_non_poison)
        };
        let (base_res, armor) = match elem {
            None => (rphy, eb.physics_armor_v),
            Some(crate::player::SkillElement::Cold) => (rcold, eb.cold_armor_v),
            Some(crate::player::SkillElement::Light) => (rlight, eb.light_armor_v),
            Some(crate::player::SkillElement::Fire) => (rfire, eb.fire_armor_v),
            Some(crate::player::SkillElement::Poison) => (rpois, eb.poison_armor_v),
        };
        let res_delta = role.status.curse_res_delta(now, elem);
        let after_res = mitigate_channel(
            amount,
            base_res,
            res_delta,
            series_delta,
            MIN_RESIST_FLOOR,
            MAX_RESIST_CAP,
        );
        apply_elemental_armor(after_res, armor).0
    };
    let phys = apply_deadly_strike(mitigate(ch[0], None), eval.deadly_pct, seed ^ 0xC817);
    let m_cold = mitigate(ch[1], Some(crate::player::SkillElement::Cold));
    let m_fire = mitigate(ch[2], Some(crate::player::SkillElement::Fire));
    let m_light = mitigate(ch[3], Some(crate::player::SkillElement::Light));
    let m_poison = mitigate(ch[4], Some(crate::player::SkillElement::Poison));
    let channels = [phys, m_cold, m_fire, m_light, m_poison];
    let total = (phys + m_cold + m_fire + m_light + m_poison)
        .max(if ch.iter().any(|&v| v > 0) { 1 } else { 0 });

    apply_hit_element_effects(
        &mut role.status,
        now,
        target_acct,
        eval,
        eval.elem,
        1,
        eb.freeze_reduce,
        eb.stun_reduce,
        eb.poison_reduce,
        eb.poison_dmg_reduce,
        eval.eq_poison,
        1,
        1,
        0,
        seed,
    );

    let (dmg, new_mana) = apply_mana_shield(total, role.stats.mana, eb.mana_shield_pct);
    role.stats.mana = new_mana;
    role.stats.life = (role.stats.life - dmg).max(0);
    if role.stats.move_state == crate::player::MoveState::Sit {
        role.stats.move_state = crate::player::MoveState::Stand;
    }
    if role.stats.life > 0 && dmg > 0 {
        let eff_recover = eb.hit_recover + role.status.curse_hit_recover_v(now);
        role.status
            .try_do_hurt(now, player_tables.hurt_frame, eff_recover, false, seed ^ 0x4855_5254);
    }
    role.pending_events.push(format!("phit {npc_id} {dmg}"));

    let mut npc_death = None;
    if dmg > 0 {
        if eb.dmg_to_mana > 0 {
            role.stats.mana =
                (role.stats.mana + eb.dmg_to_mana * dmg / 100).min(role.stats.mana_max);
        }
        let (ret_flat, ret_pct) = if is_melee {
            (
                eb.melee_ret,
                (eb.melee_ret_pct + role.status.curse_melee_return_p(now)).max(0),
            )
        } else {
            (eb.range_ret, eb.range_ret_pct)
        };
        let reflect = calc_return_damage_mitigated(ret_flat, ret_pct, &channels, 0, 100);
        if reflect > 0 {
            if let Some(npc) = npc_opt {
                if npc.hp > 0 {
                    if let Some(ref acct) = npc.aggro.clone() {
                        let key = party_key_from(team_leaders, acct);
                        npc.record_damage(key, reflect);
                    }
                    npc.hp = (npc.hp - reflect).max(0);
                    role.pending_events
                        .push(format!("hit {} {} {} {}", npc.id, reflect, npc.hp, npc.hp_max));
                    if npc.hp <= 0 {
                        npc.state = NpcState::Dead {
                            death_tick: now,
                            revive_at: now + npc.revive_ticks,
                        };
                        let damage_records = npc.death_calc_exp.take_entries();
                        if let Some(acct) = npc.aggro.take() {
                            let prev_temps = [
                                role.stats.task_temps.get(&28).copied().unwrap_or(0),
                                role.stats.task_temps.get(&29).copied().unwrap_or(0),
                                role.stats.task_temps.get(&30).copied().unwrap_or(0),
                            ];
                            npc_death = Some(NpcDeathEvent {
                                acct,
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
                            });
                        }
                        npc.recover_gold_data();
                    }
                }
            }
        }
    }

    let (abraded, notices) =
        role.stats
            .abrade_equipped(crate::player::AbradeKind::Defend, seed ^ 0x4445_4641);
    if abraded {
        role.inv_dirty = true;
        role.pending_msgs.extend(notices);
    }
    role.stat_dirty = true;
    if role.stats.life <= 0 {
        role.stats.clear_potion_states();
        let (lost_exp, lost_money, dropped_money) = if role.stats.death_punish {
            role.stats.apply_npc_death_punish_with_team(around_teammates)
        } else {
            (0, 0, 0)
        };
        role.stats.move_state = crate::player::MoveState::Stand;
        role.dialog = None;
        if dropped_money > 0 {
            ground_items.push(GroundItem {
                id: next_uid.fetch_add(1, Ordering::Relaxed),
                world: role.world,
                x: role.x,
                y: role.y,
                spawned_tick: now,
                owner: None,
                belong_until: 0,
                life_ticks: crate::item::DEFAULT_GROUND_LIFE_TICKS,
                kind: GroundKind::Money(dropped_money),
            });
        }
        role.pending_events
            .push(format!("pdead {lost_exp} {lost_money} {dropped_money}"));
        let mut parts = Vec::new();
        if lost_exp > 0 {
            parts.push(format!("mất {lost_exp} điểm kinh nghiệm"));
        }
        if lost_money > 0 {
            if dropped_money > 0 {
                parts.push(format!("mất {lost_money} lượng (rơi {dropped_money} lượng)"));
            } else {
                parts.push(format!("mất {lost_money} lượng"));
            }
        }
        let detail = if parts.is_empty() {
            "Bạn đã trọng thương! Hãy bấm Về thành dưỡng sức.".to_string()
        } else {
            format!(
                "Bạn đã trọng thương ({})! Hãy bấm Về thành dưỡng sức.",
                parts.join(", ")
            )
        };
        role.pending_msgs.push(detail);
    }
    npc_death
}

/// Resolves in-flight NPC projectiles whose `arrive_tick <= now`.
/// If the player moved out of the projectile path/impact radius, the shot misses.
#[allow(clippy::too_many_arguments)]
pub fn tick_npc_projectiles(
    now: u64,
    projectiles: &mut Vec<PendingNpcProjectile>,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    player_tables: &crate::player::PlayerTables,
    ground_items: &mut Vec<GroundItem>,
    next_uid: &AtomicU32,
    team_leaders: &HashMap<String, String>,
) -> Vec<NpcDeathEvent> {
    let mut deaths = Vec::new();
    let mut i = 0;
    while i < projectiles.len() {
        if projectiles[i].arrive_tick > now {
            i += 1;
            continue;
        }
        let proj = projectiles.swap_remove(i);
        let around = match accounts.get(&proj.target_acct).and_then(|a| a.role.as_ref()) {
            Some(r) => {
                let mut cnt = 0;
                if let Some(my_leader) = team_leaders.get(&proj.target_acct) {
                    for (other, oacc) in accounts.iter() {
                        if other == &proj.target_acct || team_leaders.get(other) != Some(my_leader) {
                            continue;
                        }
                        if let Some(orole) = oacc.role.as_ref() {
                            if orole.world == r.world && orole.stats.fight_state != 0 && !orole.stats.is_dead() {
                                let dx = (orole.x - r.x) as i64;
                                let dy = (orole.y - r.y) as i64;
                                if dx * dx + dy * dy <= crate::player::AROUND_TEAMMATE_DIST_SQ {
                                    cnt += 1;
                                }
                            }
                        }
                    }
                }
                cnt
            }
            None => 0,
        };
        let Some(role) = accounts.get_mut(&proj.target_acct).and_then(|a| a.role.as_mut()) else {
            continue;
        };
        if role.world != proj.npc_world || role.stats.fight_state == 0 || role.stats.is_dead() {
            continue;
        }
        // Check if the player is still within `hit_radius` of the aimed impact point.
        if scene_dist(role.x, role.y, proj.aim_x, proj.aim_y) > proj.hit_radius {
            role.pending_events.push(format!("pmiss {}", proj.npc_id));
            continue;
        }
        let npc_opt = npcs.iter_mut().find(|n| n.id == proj.npc_id);
        if let Some(ev) = apply_npc_skill_hit_to_player_with_team(
            now,
            proj.npc_id,
            proj.npc_series,
            proj.npc_ar,
            npc_opt,
            &proj.target_acct,
            role,
            player_tables,
            ground_items,
            next_uid,
            team_leaders,
            &proj.eval,
            proj.is_melee,
            proj.uses_ar,
            proj.seed,
            around,
        ) {
            deaths.push(ev);
        }
    }
    deaths
}

/// Returns any NPCs killed by Poison DoT this tick so the caller can run unified death handling (`OnDeath`, drops, EXP, F12).
#[allow(clippy::too_many_arguments)]
pub fn tick_npcs(
    now: u64,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    gold_templates: &NpcGoldTemplateTable,
    player_tables: &crate::player::PlayerTables,
    ground_items: &mut Vec<GroundItem>,
    next_uid: &AtomicU32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    team_leaders: &HashMap<String, String>,
) -> Vec<NpcDeathEvent> {
    let mut local_projs = Vec::new();
    tick_npcs_with_skills(
        now,
        None,
        &mut local_projs,
        accounts,
        npcs,
        gold_templates,
        player_tables,
        ground_items,
        next_uid,
        obstacles,
        safe_zones,
        team_leaders,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn tick_npcs_with_skills(
    now: u64,
    root: Option<&DataRoot>,
    npc_projectiles: &mut Vec<PendingNpcProjectile>,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    gold_templates: &NpcGoldTemplateTable,
    player_tables: &crate::player::PlayerTables,
    ground_items: &mut Vec<GroundItem>,
    next_uid: &AtomicU32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    team_leaders: &HashMap<String, String>,
) -> Vec<NpcDeathEvent> {
    let mut poison_deaths = Vec::new();
    // Pre-index online combat-ready players per world so aggressive NPCs (`AIMode 1..=3`)
    // can scan nearby targets in O(players_on_map) without scanning accounts on empty maps.
    let mut combat_players: HashMap<i32, Vec<(String, i32, i32, i32)>> = HashMap::new();
    for (acct, acc) in accounts.iter() {
        let Some(role) = acc.role.as_ref() else {
            continue;
        };
        if role.stats.fight_state == 0 || role.stats.is_dead() {
            continue;
        }
        let in_safe = safe_zones
            .get(&role.world)
            .is_some_and(|s| s.contains(&(role.x.div_euclid(32), role.y.div_euclid(32))));
        if in_safe {
            continue;
        }
        combat_players
            .entry(role.world)
            .or_default()
            .push((acct.clone(), role.x, role.y, role.stats.cur_camp));
    }
    for npc in npcs.iter_mut() {
        let action_busy = match npc.state {
            NpcState::Dead { revive_at, .. } => {
                if now >= revive_at {
                    // Ensure gold/elite data is reverted before rolling fresh KNpcGold::RandChangeGold()
                    npc.recover_gold_data();
                    npc.hp = npc.hp_max;
                    npc.x = npc.spawn_x;
                    npc.y = npc.spawn_y;
                    npc.aggro = None;
                    npc.patrol_target = None;
                    npc.next_patrol_tick = now + 54;
                    npc.status.slow_until = 0;
                    npc.status.stun_until = 0;
                    npc.status.poison_ticks = 0;
                    npc.status.poison_dmg = 0;
                    npc.status.poison_interval = 0;
                    npc.status.poison_caster = None;
                    npc.status.curses.clear();
                    npc.death_calc_exp.clear();
                    npc.state = NpcState::Stand;
                    let seed = now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                    npc.rand_change_gold(seed, gold_templates);
                }
                continue;
            }
            NpcState::Hurt { until } | NpcState::Attack { until } => {
                if now >= until {
                    npc.state = NpcState::Stand;
                    false
                } else {
                    true
                }
            }
            NpcState::Stand | NpcState::Walk => false,
        };

        if npc.kind != 0 {
            continue;
        }

        npc.prune_curses(now);
        npc.death_calc_exp.active();

        // Mirrors `KNpc::ProcessState` (`jx_linux_y` `0x0809f6f0`): natural life replenish every 10 frames.
        if now % 10 == 0 && npc.life_replenish != 0 && npc.hp > 0 {
            npc.hp = (npc.hp + npc.life_replenish).clamp(0, npc.hp_max);
        }

        // Five-Elements Poison DoT (Độc sát) — runs every tick regardless of Hurt/Attack animation
        // so continuous hits or mob swings never pause poison damage.
        if npc.status.poison_ticks > 0 && now >= npc.status.next_poison_tick {
            let pdmg = npc.apply_resist(npc.status.poison_dmg, Some(crate::player::SkillElement::Poison));
            npc.status.poison_ticks -= 1;
            let iv = if npc.status.poison_interval > 0 { npc.status.poison_interval } else { 18 };
            npc.status.next_poison_tick = now + iv;
            let credit_acct = npc.aggro.clone().or_else(|| npc.status.poison_caster.clone());
            if npc.status.poison_ticks == 0 {
                npc.status.poison_dmg = 0;
                npc.status.poison_interval = 0;
                npc.status.poison_caster = None;
            }
            if let Some(ref acct) = credit_acct {
                let key = party_key_from(team_leaders, acct);
                npc.record_damage(key, pdmg);
            }
            npc.hp = (npc.hp - pdmg).max(0);
            if let Some(ref acct) = credit_acct {
                if let Some(role) = accounts.get_mut(acct).and_then(|a| a.role.as_mut()) {
                    role.pending_events
                        .push(format!("hit {} {} {} {}", npc.id, pdmg, npc.hp, npc.hp_max));
                }
            }
            if npc.hp <= 0 {
                npc.state = NpcState::Dead {
                    death_tick: now,
                    revive_at: now + npc.revive_ticks,
                };
                npc.aggro = None;
                npc.status.poison_caster = None;
                let damage_records = npc.death_calc_exp.take_entries();
                if let Some(acct) = credit_acct {
                    let prev_temps = accounts
                        .get(&acct)
                        .and_then(|a| a.role.as_ref())
                        .map(|r| {
                            [
                                r.stats.task_temps.get(&28).copied().unwrap_or(0),
                                r.stats.task_temps.get(&29).copied().unwrap_or(0),
                                r.stats.task_temps.get(&30).copied().unwrap_or(0),
                            ]
                        })
                        .unwrap_or([0, 0, 0]);
                    poison_deaths.push(NpcDeathEvent {
                        acct,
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
                    });
                }
                npc.recover_gold_data();
                continue;
            }
        }
        if action_busy {
            continue;
        }
        // Five-Elements Lightning Stun (Lôi sát choáng)
        if now < npc.status.stun_until {
            npc.state = NpcState::Stand;
            continue;
        }

        let leash = if npc.active_radius > 0 {
            npc.active_radius as f64
        } else {
            550.0
        };

        // Proactive aggro for aggressive monsters (`AIMode 1..=3`, mirrors `KNpcAI::ProcessAIType01..03`).
        if npc.aggro.is_none() && npc.is_aggressive() {
            if let Some(players) = combat_players.get(&npc.world) {
                let vision = npc.vision_radius as f64;
                let mut best: Option<(f64, &str)> = None;
                for (acct, px, py, pcamp) in players {
                    if !is_hostile_camp(None, *pcamp) {
                        continue;
                    }
                    let dist = scene_dist(npc.x, npc.y, *px, *py);
                    if dist > vision {
                        continue;
                    }
                    if scene_dist(*px, *py, npc.spawn_x, npc.spawn_y) > leash {
                        continue;
                    }
                    if best.is_none_or(|(bd, _)| dist < bd) {
                        best = Some((dist, acct.as_str()));
                    }
                }
                if let Some((_, best_acct)) = best {
                    npc.aggro = Some(best_acct.to_string());
                    npc.patrol_target = None;
                    npc.next_attack_tick = now + 8;
                }
            }
        }

        let mut ai_rng_state = now
            ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
            ^ (npc.ai_max_time as u64);
        let mut ai_rng = |n: u32| -> u32 {
            if n <= 1 {
                return 0;
            }
            ai_rng_state = ai_rng_state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((ai_rng_state >> 32) % n as u64) as u32
        };
        let mut ai_add_life_time = 0i32;

        if let Some(ref acct) = npc.aggro.clone() {
            npc.patrol_target = None;
            if !npc.can_attack() {
                npc.aggro = None;
                continue;
            }
            let (target_dead, target_peaceful, target_valid) = match accounts.get(acct).and_then(|a| a.role.as_ref()) {
                Some(r) => {
                    let dead = r.stats.is_dead();
                    let peaceful = r.stats.fight_state == 0;
                    let valid = r.world == npc.world
                        && !dead
                        && !peaceful
                        && !safe_zones
                            .get(&npc.world)
                            .is_some_and(|s| s.contains(&(r.x.div_euclid(32), r.y.div_euclid(32))))
                        && scene_dist(r.x, r.y, npc.spawn_x, npc.spawn_y) <= leash;
                    (dead, peaceful, valid)
                }
                None => (true, false, false),
            };
            npc.check_attack_target(None, target_dead, target_peaceful);
            if !target_valid || npc.aggro.is_none() {
                npc.aggro = None;
                continue;
            }
            let Some(role) = accounts.get_mut(acct).and_then(|a| a.role.as_mut()) else {
                npc.aggro = None;
                continue;
            };
            let dist = scene_dist(npc.x, npc.y, role.x, role.y);
            let default_atk_radius = if npc.skills[0].0 > 0 {
                player_tables
                    .skill_def(npc.skills[0].0)
                    .map(|d| d.attack_radius)
                    .unwrap_or(112)
                    .max(112)
            } else {
                112
            };
            let dist_sq = {
                let dx = (role.x - npc.x) as i64;
                let dy = (role.y - npc.y) as i64;
                dx * dx + dy * dy
            };
            let atk_range_sq = (default_atk_radius as i64) * (default_atk_radius as i64);
            let decision = npc.process_ai_type(
                true,
                dist_sq,
                atk_range_sq,
                role.x,
                role.y,
                &mut ai_add_life_time,
                &mut ai_rng,
            );
            let chosen_slot = match decision {
                AiDecision::Idle => {
                    npc.state = NpcState::Stand;
                    continue;
                }
                AiDecision::CommonAction => {
                    if let Some((px, py)) = npc.common_action(&mut ai_rng) {
                        let in_safe = safe_zones
                            .get(&npc.world)
                            .is_some_and(|sz| sz.contains(&(px.div_euclid(32), py.div_euclid(32))));
                        if !in_safe && walkable(obstacles, npc.world, px, py) {
                            if let Some((nx, ny)) = step_toward(npc.x, npc.y, px, py, npc.walk_speed.max(3), npc.world, obstacles, false) {
                                npc.x = nx;
                                npc.y = ny;
                                npc.state = NpcState::Walk;
                            }
                        }
                    } else {
                        npc.state = NpcState::Stand;
                    }
                    continue;
                }
                AiDecision::ReturnToOrigin => {
                    npc.aggro = None;
                    if let Some((nx, ny)) = step_toward(npc.x, npc.y, npc.spawn_x, npc.spawn_y, npc.walk_speed.max(5), npc.world, obstacles, false) {
                        npc.x = nx;
                        npc.y = ny;
                        npc.state = NpcState::Walk;
                    } else {
                        npc.state = NpcState::Stand;
                    }
                    continue;
                }
                AiDecision::Flee(fx, fy) => {
                    let spd = (npc.walk_speed.max(5) * (100 + npc.status.curse_walk_speed_p(now)).clamp(10, 300) / 100).max(1);
                    let spd = if now < npc.status.slow_until { (spd / 2).max(2) } else { spd };
                    if let Some((nx, ny)) = step_toward(npc.x, npc.y, fx, fy, spd, npc.world, obstacles, false) {
                        let enters_safe = safe_zones
                            .get(&npc.world)
                            .is_some_and(|s| s.contains(&(nx.div_euclid(32), ny.div_euclid(32))));
                        if !enters_safe {
                            npc.x = nx;
                            npc.y = ny;
                            npc.state = NpcState::Walk;
                        } else {
                            npc.state = NpcState::Stand;
                        }
                    } else {
                        npc.state = NpcState::Stand;
                    }
                    continue;
                }
                AiDecision::SelfHealSkill(_slot) => {
                    if now >= npc.next_attack_tick {
                        npc.hp = (npc.hp + npc.hp_max / 4).min(npc.hp_max);
                        npc.next_attack_tick = now + npc.cast_frame.max(npc.attack_frame).max(1);
                        npc.state = NpcState::Attack { until: now + 10 };
                    }
                    continue;
                }
                AiDecision::FollowAttack { skill_slot } => skill_slot,
            };
            let active_slot = if chosen_slot >= 1 && chosen_slot <= 4 && npc.skills[chosen_slot - 1].0 > 0 {
                chosen_slot
            } else {
                1
            };
            let skill_atk_radius = if npc.skills[active_slot - 1].0 > 0 {
                player_tables
                    .skill_def(npc.skills[active_slot - 1].0)
                    .map(|d| d.attack_radius)
                    .unwrap_or(112)
                    .max(112)
            } else {
                112
            };
            let follow_action = npc.follow_attack(
                role.x,
                role.y,
                active_slot,
                skill_atk_radius,
                false,
                false,
                (now % 4) as u32,
            );
            let can_ranged_cast = matches!(follow_action, FollowAttackAction::CastSkill { .. }) && dist > 112.0;
            if dist <= skill_atk_radius as f64 && (dist <= 112.0 || can_ranged_cast) {
                if now >= npc.next_attack_tick {
                    if let FollowAttackAction::CastSkill { skill_id, .. } = follow_action {
                        if dist > 112.0 {
                            let dx = (role.x - npc.x) as f32;
                            let dy = (role.y - npc.y) as f32;
                            let angle = dy.atan2(dx).rem_euclid(std::f32::consts::TAU);
                            let dir = ((angle / (std::f32::consts::TAU / 8.0)).round() as i32).rem_euclid(8);
                            role.pending_events.push(format!(
                                "ncast {} {} {} {} {} {} {}",
                                npc.id, skill_id, dir, npc.x, npc.y, role.x, role.y
                            ));
                            npc.next_attack_tick = now + npc.cast_frame.max(npc.attack_frame).max(1);
                        } else {
                            npc.next_attack_tick = now + npc.attack_frame.max(1);
                        }
                    } else {
                        npc.next_attack_tick = now + npc.attack_frame.max(1);
                    }
                    npc.state = NpcState::Attack { until: now + 10 };
                    role.last_combat_tick = now;
                    let seed = now ^ ((npc.id as u64) << 16);
                    let raw = damage_roll(npc.min_dmg, npc.max_dmg, seed ^ 0x55AA);
                    let (used_skill_id, used_skill_lv) = match follow_action {
                        FollowAttackAction::CastSkill { skill_id, skill_lv } => (skill_id, skill_lv.max(1)),
                        _ => (npc.skills[0].0, npc.skills[0].1.max(1)),
                    };
                    let sdef = (used_skill_id > 0)
                        .then(|| player_tables.skill_def(used_skill_id))
                        .flatten();
                    let mut eval = match (root, sdef) {
                        (Some(r), Some(d)) => crate::player::SkillDef::evaluate_skill_damage(
                            r,
                            Some(d),
                            used_skill_id,
                            raw,
                            used_skill_lv,
                            seed ^ 0x5A5A,
                        ),
                        _ => crate::player::EvaluatedSkillDamage {
                            phys_dmg: raw,
                            is_outer: true,
                            series: npc.series as i32,
                            ..Default::default()
                        },
                    };
                    npc.apply_base_elem_damage(&mut eval, seed ^ 0xBA5E);
                    let phys_p = npc.status.curse_phys_dmg_p(now);
                    if phys_p != 0 && eval.phys_dmg > 0 {
                        eval.phys_dmg = (eval.phys_dmg as i64 * (100 + phys_p as i64).max(0) / 100) as i32;
                    }
                    let deadly_p = npc.status.curse_deadly_strike_p(now);
                    if deadly_p != 0 {
                        eval.deadly_pct = (eval.deadly_pct + deadly_p).max(0);
                    }
                    let eff_npc_ar = ((npc.ar as i64) * (100 + npc.status.curse_ar_pct(now) as i64).max(0) / 100) as i32;
                    let is_melee = sdef.map(|d| d.is_melee).unwrap_or(true);
                    let uses_ar = sdef.map(|d| d.is_use_ar).unwrap_or(true);
                    let flight = sdef
                        .filter(|d| !is_melee && d.missle_move_kind != 0 && d.missle_speed > 0)
                        .map(|d| d.projectile_flight_frames(used_skill_id, dist).max(1))
                        .unwrap_or(0);
                    if flight > 0 {
                        let hit_radius = sdef
                            .map(|d| (d.missle_dmg_range.max(1) * 32) as f64)
                            .unwrap_or(64.0)
                            .max(48.0);
                        npc_projectiles.push(PendingNpcProjectile {
                            npc_id: npc.id,
                            npc_world: npc.world,
                            npc_series: npc.series as i32,
                            npc_ar: eff_npc_ar,
                            target_acct: acct.clone(),
                            skill_id: used_skill_id,
                            skill_lv: used_skill_lv,
                            start_x: npc.x,
                            start_y: npc.y,
                            aim_x: role.x,
                            aim_y: role.y,
                            hit_radius,
                            arrive_tick: now + flight,
                            is_melee: false,
                            uses_ar,
                            eval,
                            seed,
                        });
                    } else {
                        let around = combat_players
                            .get(&role.world)
                            .map(|ps| around_teammate_count_for_hit(team_leaders, ps, acct, role.x, role.y))
                            .unwrap_or(0);
                        if let Some(ev) = apply_npc_skill_hit_to_player_with_team(
                            now,
                            npc.id,
                            npc.series as i32,
                            eff_npc_ar,
                            Some(npc),
                            acct,
                            role,
                            player_tables,
                            ground_items,
                            next_uid,
                            team_leaders,
                            &eval,
                            is_melee,
                            uses_ar,
                            seed,
                            around,
                        ) {
                            poison_deaths.push(ev);
                        }
                        if role.stats.life <= 0 {
                            npc.aggro = None;
                        }
                    }
                }
            } else if let Some((nx, ny)) = step_toward(
                npc.x,
                npc.y,
                role.x,
                role.y,
                {
                    let spd = (npc.walk_speed.max(5) * (100 + npc.status.curse_walk_speed_p(now)).clamp(10, 300) / 100).max(1);
                    if now < npc.status.slow_until {
                        (spd / 2).max(2)
                    } else {
                        spd
                    }
                },
                npc.world,
                obstacles,
                true,
            ) {
                let enters_safe = safe_zones
                    .get(&npc.world)
                    .is_some_and(|s| s.contains(&(nx.div_euclid(32), ny.div_euclid(32))));
                if enters_safe {
                    npc.aggro = None;
                    npc.state = NpcState::Stand;
                } else {
                    npc.x = nx;
                    npc.y = ny;
                    npc.state = NpcState::Walk;
                }
            } else {
                npc.state = NpcState::Stand;
            }
        } else if npc.walk_speed > 0 && npc.can_attack() {
            let idle_decision = npc.process_ai_type(
                false,
                i64::MAX,
                0,
                npc.spawn_x,
                npc.spawn_y,
                &mut ai_add_life_time,
                &mut ai_rng,
            );
            if idle_decision == AiDecision::ReturnToOrigin {
                if let Some((nx, ny)) = step_toward(npc.x, npc.y, npc.spawn_x, npc.spawn_y, npc.walk_speed.max(5), npc.world, obstacles, false) {
                    npc.x = nx;
                    npc.y = ny;
                    npc.state = NpcState::Walk;
                } else {
                    npc.state = NpcState::Stand;
                }
                continue;
            }
            if npc.patrol_target.is_none() && now >= npc.next_patrol_tick {
                let candidate = if idle_decision == AiDecision::CommonAction {
                    npc.common_action(&mut ai_rng)
                } else {
                    let s = now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9));
                    let ox = (rng_percent(s) * 256 / 100) - 128;
                    let oy = (rng_percent(s ^ 0x5A5A_A5A5) * 256 / 100) - 128;
                    Some((npc.spawn_x + ox, npc.spawn_y + oy))
                };
                if let Some((px, py)) = candidate {
                    let in_safe = safe_zones
                        .get(&npc.world)
                        .is_some_and(|sz| sz.contains(&(px.div_euclid(32), py.div_euclid(32))));
                    let moved = (px - npc.spawn_x).abs().max((py - npc.spawn_y).abs()) >= 32;
                    if !in_safe && walkable(obstacles, npc.world, px, py) && moved {
                        npc.patrol_target = Some((px, py));
                    } else {
                        npc.next_patrol_tick = now + 54;
                    }
                } else {
                    npc.next_patrol_tick = now + 54;
                }
            }
            if let Some((gx, gy)) = npc.patrol_target {
                let spd = npc.walk_speed.max(3);
                if scene_dist(npc.x, npc.y, gx, gy) <= spd as f64 {
                    npc.patrol_target = None;
                    npc.state = NpcState::Stand;
                    npc.next_patrol_tick = now + 72 + (rng_percent(now ^ npc.id as u64) as u64 % 72);
                } else if let Some((nx, ny)) = step_toward(npc.x, npc.y, gx, gy, spd, npc.world, obstacles, false) {
                    let enters_safe = safe_zones
                        .get(&npc.world)
                        .is_some_and(|s| s.contains(&(nx.div_euclid(32), ny.div_euclid(32))));
                    if enters_safe {
                        npc.patrol_target = None;
                        npc.state = NpcState::Stand;
                        npc.next_patrol_tick = now + 90;
                    } else {
                        npc.x = nx;
                        npc.y = ny;
                        npc.state = NpcState::Walk;
                    }
                } else {
                    npc.patrol_target = None;
                    npc.state = NpcState::Stand;
                    npc.next_patrol_tick = now + 54;
                }
            }
        } else if npc.x != npc.spawn_x || npc.y != npc.spawn_y {
            if let Some((nx, ny)) = step_toward(
                npc.x,
                npc.y,
                npc.spawn_x,
                npc.spawn_y,
                npc.walk_speed.max(5),
                npc.world,
                obstacles,
                false,
            ) {
                npc.x = nx;
                npc.y = ny;
                npc.state = NpcState::Walk;
            } else {
                npc.x = npc.spawn_x;
                npc.y = npc.spawn_y;
                npc.state = NpcState::Stand;
            }
        }
    }
    poison_deaths
}

#[cfg(test)]
mod tests {
    use crate::player::PlayerTables;
    use super::*;
    use std::path::Path;

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn gold_npc_templates_load_and_follow_minhphung_defense_and_revive_lifecycle() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let gold_templates = NpcGoldTemplateTable::load(&root);
        assert_eq!(gold_templates.len(), 16, "expected 16 rows in SHXT 2006 NpcGoldTemplate.txt");
        for tpl in &gold_templates.rows {
            assert!(tpl.def_mul >= 2, "gold defense multiplier should be >= 2");
            assert!(tpl.ar_mul >= 2, "gold AR multiplier should be >= 2");
            assert!(tpl.phys_res >= 50, "gold physical resist should be >= 50%");
            assert!(tpl.fire_res >= 50 && tpl.cold_res >= 50 && tpl.light_res >= 50 && tpl.poison_res >= 50);
        }

        let slots = crate::world::load_worlds(&root);
        let slot = slots.iter().find(|s| s.id == 53).expect("Ba Lăng Huyện");
        let map = crate::region::load_map(&root, slot).expect("load map 53");
        let templates = NpcTemplateTable::load(&root);
        let mut npcs = build_npcs(&root, &[map], &templates);

        // Authentic Minh Phụng: bSpecialNpc spawns start as normal (elite == 0), NOT pre-promoted
        let special_count = npcs.iter().filter(|n| n.can_be_gold).count();
        assert_eq!(special_count, 2, "Ba Lăng Huyện has 2 bSpecialNpc spawns");
        assert!(
            npcs.iter().all(|n| n.elite != 1),
            "no monster should be pre-promoted to elite=1 before revive"
        );

        // Apply a gold template to a special spawn: defense doubles, 50%+ resist halves damage
        let idx = npcs.iter().position(|n| n.can_be_gold).unwrap();
        let base_def = npcs[idx].def;
        let base_hp = npcs[idx].hp_max;
        let base_name = npcs[idx].name.clone();
        let base_phys_res = npcs[idx].phys_res;
        let base_phys_dmg = npcs[idx].apply_resist(100, None);
        assert_eq!(base_phys_dmg, 100 - base_phys_res);

        npcs[idx].apply_gold_template(0, &gold_templates.rows[0]);
        assert_eq!(npcs[idx].elite, 1);
        assert_eq!(npcs[idx].name, format!("[Tinh Anh] {base_name}"));
        assert_eq!(npcs[idx].def, base_def * gold_templates.rows[0].def_mul);
        assert_eq!(npcs[idx].hp_max, base_hp * gold_templates.rows[0].life_mul);
        assert_eq!(npcs[idx].apply_resist(100, None), 50);
        assert_eq!(npcs[idx].apply_resist(100, Some(crate::player::SkillElement::Fire)), 50);

        // On death, RecoverBackData() reverts to normal stats (including base resists from NpcS.txt)
        npcs[idx].recover_gold_data();
        assert_eq!(npcs[idx].elite, 0);
        assert_eq!(npcs[idx].gold_type, None);
        assert_eq!(npcs[idx].name, base_name);
        assert_eq!(npcs[idx].def, base_def);
        assert_eq!(npcs[idx].hp_max, base_hp);
        assert_eq!(npcs[idx].phys_res, base_phys_res);
        assert_eq!(npcs[idx].apply_resist(100, None), base_phys_dmg);

        // Across 200 revives, a bSpecialNpc spawn rolls ~20% elite (never 100% continuous)
        let mut gold_hits = 0usize;
        for trial in 1..=200u64 {
            npcs[idx].recover_gold_data();
            if npcs[idx].rand_change_gold(trial * 7919, &gold_templates) {
                gold_hits += 1;
            }
        }
        assert!(
            (20..=65).contains(&gold_hits),
            "expected ~20% (40/200) gold revives, got {gold_hits}/200"
        );

        // Non-special spawns never turn elite on revive
        let normal_idx = npcs.iter().position(|n| n.kind == 0 && !n.can_be_gold && n.elite == 0).unwrap();
        for trial in 1..=50u64 {
            assert!(!npcs[normal_idx].rand_change_gold(trial * 7919, &gold_templates));
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn aggressive_npcs_auto_aggro_while_passive_and_safe_zone_stay_calm() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let templates = NpcTemplateTable::load(&root);
        assert!(
            templates.rows.iter().any(|t| t.kind == 0 && matches!(t.ai_mode, 1..=3) && t.vision_radius > 0),
            "expected aggressive Kind=0 templates parsed from NpcS.txt"
        );
        assert!(
            templates.rows.iter().any(|t| t.kind == 0 && t.ai_mode >= 4),
            "expected passive Kind=0 templates parsed from NpcS.txt"
        );

        let tables = crate::player::PlayerTables::load(&root);
        let make_npc = |id: u32, ai_mode: i32, x: i32, y: i32| NpcInstance {
            id,
            world: 53,
            template: 0,
            name: "TestMob".into(),
            base_name: "TestMob".into(),
            script: String::new(),
            kind: 0,
            level: 10,
            cur_frame: 0,
            spawn_x: x,
            spawn_y: y,
            x,
            y,
            hp: 500,
            hp_max: 500,
            exp: 100,
            ar: 100,
            def: 20,
            min_dmg: 10,
            max_dmg: 20,
            walk_speed: 6,
            run_speed: 10,
            attack_frame: 20,
            cast_frame: 20,
            ai_mode,
            ai_params: [0; 9],
            ai_max_time: 25,
            vision_radius: 400,
            active_radius: 700,
            current_active_radius: 700,
            skills: [(0, 0); 4],
            aura_skill: (0, 0),
            passive_skill: (0, 0),
            base_elem_damage: NpcBaseElemDamage::default(),
            can_be_gold: false,
            elite: 0,
            gold_type: None,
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
            fatally_strike_res: 0,
            life_replenish: 0,
            hit_recover: 0,
            hurt_frame: 10,
            base_hp_max: 500,
            base_exp: 100,
            base_ar: 100,
            base_def: 20,
            base_min_dmg: 10,
            base_max_dmg: 20,
            base_walk_speed: 6,
            base_has_drops: false,
            base_treasure: 0,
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
            series: 0,
            treasure: 0,
            revive_ticks: 360,
            has_drops: false,
            drop_rate_file: String::new(),
            state: NpcState::Stand,
            aggro: None,
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 999,
            status: crate::combat::CombatStatus::default(),
            death_calc_exp: Default::default(),
            cur_camp: None,
        };

        let mut stats = crate::player::CharacterStats::new_wood(&tables);
        stats.fight_state = 1;
        let role = crate::listen::Role {
            name: "tester".into(),
            world: 53,
            x: 10_000,
            y: 10_000,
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
            status: CombatStatus::default(),
            last_move_at: None,
            last_attack_at: None,
            last_chat_tick: None,
            pk_switch_at: None,
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
        };

        let mut accounts = HashMap::new();
        accounts.insert(
            "tester".into(),
            Account {
                password: String::new(),
                role: Some(role),
                active_session: Some(1),
            },
        );
        let gold_templates = NpcGoldTemplateTable::default();
        let player_tables = PlayerTables::load(&DataRoot::open("../../data/server").unwrap());
        let mut ground = Vec::new();
        let next_uid = AtomicU32::new(1);
        let obstacles = HashMap::new();
        let mut safe_zones: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();

        // 1. Aggressive mob in vision (dist=200 <= 400) auto-aggros; passive mob (ai_mode=4) & far mob (dist=500 > 400) do not
        let mut npcs = vec![
            make_npc(1, 3, 10_200, 10_000),
            make_npc(2, 4, 10_200, 10_000),
            make_npc(3, 1, 10_500, 10_000),
        ];
        tick_npcs(
            100,
            &mut accounts,
            &mut npcs,
            &gold_templates,
            &player_tables,
            &mut ground,
            &next_uid,
            &obstacles,
            &safe_zones,
            &HashMap::new(),
        );
        assert_eq!(npcs[0].aggro.as_deref(), Some("tester"), "AIMode=3 must auto-aggro player in VisionRadius");
        assert_eq!(npcs[1].aggro, None, "AIMode=4 (passive) must not auto-aggro");
        assert_eq!(npcs[2].aggro, None, "mob outside VisionRadius must not auto-aggro");

        // 2. Player standing in safe zone or with fight_state=0 must not be auto-aggroed
        let mut npcs_safe = vec![make_npc(4, 1, 10_200, 10_000)];
        safe_zones
            .entry(53)
            .or_default()
            .insert((10_000_i32.div_euclid(32), 10_000_i32.div_euclid(32)));
        tick_npcs(
            101,
            &mut accounts,
            &mut npcs_safe,
            &gold_templates,
            &player_tables,
            &mut ground,
            &next_uid,
            &obstacles,
            &safe_zones,
            &HashMap::new(),
        );
        assert_eq!(npcs_safe[0].aggro, None, "must not aggro player inside safe_zones");

        safe_zones.clear();
        accounts.get_mut("tester").unwrap().role.as_mut().unwrap().stats.fight_state = 0;
        tick_npcs(
            102,
            &mut accounts,
            &mut npcs_safe,
            &gold_templates,
            &player_tables,
            &mut ground,
            &next_uid,
            &obstacles,
            &safe_zones,
            &HashMap::new(),
        );
        assert_eq!(npcs_safe[0].aggro, None, "must not aggro player with fight_state == 0");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn poison_dot_kill_emits_npc_death_event_with_script_and_drops() {
        let mut npc = NpcInstance {
            id: 42,
            template: 1,
            world: 179,
            x: 57909,
            y: 83279,
            spawn_x: 57909,
            spawn_y: 83279,
            name: "罗宵七鬼".into(),
            base_name: "罗宵七鬼".into(),
            level: 30,
            cur_frame: 0,
            kind: 0,
            script: r"\script\江南区\罗霄山\罗霄山
pc\战斗_wul20_罗宵七鬼.lua".into(),
            hp: 5,
            hp_max: 500,
            exp: 350,
            ar: 100,
            def: 20,
            min_dmg: 10,
            max_dmg: 20,
            walk_speed: 6,
            run_speed: 10,
            attack_frame: 20,
            cast_frame: 20,
            ai_mode: 3,
            ai_params: [0; 9],
            ai_max_time: 25,
            vision_radius: 400,
            active_radius: 700,
            current_active_radius: 700,
            skills: [(0, 0); 4],
            aura_skill: (0, 0),
            passive_skill: (0, 0),
            base_elem_damage: NpcBaseElemDamage::default(),
            can_be_gold: false,
            elite: 0,
            gold_type: None,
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
            fatally_strike_res: 0,
            life_replenish: 0,
            hit_recover: 0,
            hurt_frame: 10,
            base_hp_max: 500,
            base_exp: 350,
            base_ar: 100,
            base_def: 20,
            base_min_dmg: 10,
            base_max_dmg: 20,
            base_walk_speed: 6,
            base_has_drops: true,
            base_treasure: 1,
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
            series: 0,
            treasure: 1,
            revive_ticks: 960,
            has_drops: true,
            drop_rate_file: String::new(),
            state: NpcState::Stand,
            aggro: Some("matansat".into()),
            next_attack_tick: 999,
            patrol_target: None,
            next_patrol_tick: 999,
            status: CombatStatus {
                slow_until: 0,
                stun_until: 0,
                hurt_until: 0,
                poison_ticks: 2,
                poison_dmg: 25,
                next_poison_tick: 100,
                poison_interval: 18,
                poison_caster: Some("matansat".into()),
                curses: Vec::new(),
            },
            death_calc_exp: Default::default(),
            cur_camp: None,
        };
        let mut accounts = HashMap::new();
        let gold_templates = NpcGoldTemplateTable::default();
        let player_tables = PlayerTables::load(&DataRoot::open("../../data/server").unwrap());
        let mut ground = Vec::new();
        let next_uid = AtomicU32::new(1);
        let obstacles = HashMap::new();
        let safe_zones = HashMap::new();

        let deaths = tick_npcs(
            100,
            &mut accounts,
            std::slice::from_mut(&mut npc),
            &gold_templates,
            &player_tables,
            &mut ground,
            &next_uid,
            &obstacles,
            &safe_zones,
            &HashMap::new(),
        );
        assert!(npc.state.is_dead());
        assert_eq!(deaths.len(), 1);
        assert_eq!(deaths[0].acct, "matansat");
        assert_eq!(deaths[0].npc_id, 42);
        assert_eq!(deaths[0].exp, 350);
        assert_eq!(
            deaths[0].script,
            r"\script\江南区\罗霄山\罗霄山
pc\战斗_wul20_罗宵七鬼.lua"
        );
        assert!(deaths[0].has_drops);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudu_curses_scale_poison_duration_and_reduce_resistance() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let tables = crate::player::PlayerTables::load(&root);
        let s73 = tables.skill_def(73).expect("Vạn Độc Thực Tâm (73)");
        assert!(s73.is_curse(), "skill 73 must be recognized as a curse");
        let c73_lv1 = s73.evaluate_curse(&root, 73, 1);
        assert_eq!(c73_lv1.state_special_id, 7);
        assert_eq!(c73_lv1.duration_frames, 18 * 45);
        assert_eq!(c73_lv1.poison_time_reduce_p, -100);

        let c73_lv20 = s73.evaluate_curse(&root, 73, 20);
        assert_eq!(c73_lv20.duration_frames, 18 * 120);
        assert_eq!(c73_lv20.poison_time_reduce_p, -200);

        let s72 = tables.skill_def(72).expect("Xuyên Tâm Độc Thích (72)");
        assert!(s72.is_curse(), "skill 72 must be recognized as a curse");
        let c72_lv20 = s72.evaluate_curse(&root, 72, 20);
        assert_eq!(c72_lv20.state_special_id, 11);
        assert_eq!(c72_lv20.poison_res_p, -49);
        assert_eq!(c72_lv20.duration_frames, 18 * 90);

        let mut npc = NpcInstance {
            id: 77,
            world: 183,
            template: 1,
            cur_frame: 0,
            kind: 0,
            level: 40,
            elite: 0,
            can_be_gold: false,
            gold_type: None,
            base_name: "TestMob".into(),
            name: "TestMob".into(),
            script: String::new(),
            spawn_x: 1000,
            spawn_y: 1000,
            x: 1000,
            y: 1000,
            hp: 1000,
            hp_max: 1000,
            exp: 100,
            ar: 100,
            def: 100,
            min_dmg: 10,
            max_dmg: 20,
            walk_speed: 4,
            run_speed: 10,
            attack_frame: 20,
            cast_frame: 20,
            ai_mode: 4,
            ai_params: [0; 9],
            ai_max_time: 25,
            vision_radius: 400,
            active_radius: 700,
            current_active_radius: 700,
            skills: [(0, 0); 4],
            aura_skill: (0, 0),
            passive_skill: (0, 0),
            base_elem_damage: NpcBaseElemDamage::default(),
            phys_res: 0,
            fire_res: 0,
            cold_res: 0,
            light_res: 0,
            poison_res: 20,
            phys_res_max: 0,
            fire_res_max: 0,
            cold_res_max: 0,
            light_res_max: 0,
            poison_res_max: 0,
            fatally_strike_res: 0,
            life_replenish: 0,
            hit_recover: 0,
            hurt_frame: 10,
            base_hp_max: 1000,
            base_exp: 100,
            base_ar: 100,
            base_def: 100,
            base_min_dmg: 10,
            base_max_dmg: 20,
            base_walk_speed: 4,
            base_has_drops: false,
            base_treasure: 0,
            base_phys_res: 0,
            base_fire_res: 0,
            base_cold_res: 0,
            base_light_res: 0,
            base_poison_res: 20,
            base_phys_res_max: 0,
            base_fire_res_max: 0,
            base_cold_res_max: 0,
            base_light_res_max: 0,
            base_poison_res_max: 0,
            base_life_replenish: 0,
            series: 0,
            treasure: 0,
            revive_ticks: 360,
            has_drops: false,
            drop_rate_file: String::new(),
            state: NpcState::Stand,
            aggro: None,
            next_attack_tick: 999,
            patrol_target: None,
            next_patrol_tick: 999,
            status: crate::combat::CombatStatus::default(),
            death_calc_exp: Default::default(),
            cur_camp: None,
        };

        // Baseline: 60 frames poison stays 60 frames; 100 poison dmg against 20% res -> 80
        assert_eq!(npc.scale_poison_time(60, 100), 60);
        assert_eq!(npc.apply_resist(100, Some(crate::player::SkillElement::Poison)), 80);

        // Apply Vạn Độc Thực Tâm Lv.1 (-100% -> 2x poison duration)
        npc.apply_curse(100, &c73_lv1);
        assert_eq!(npc.scale_poison_time(60, 100), 120);
        assert_eq!(npc.active_curse_state_ids(100), vec![7]);

        // Upgrade to Lv.20 (-200% -> 3x poison duration) and stack Xuyên Tâm Độc Thích Lv.20 (-49% poison res)
        npc.apply_curse(100, &c73_lv20);
        npc.apply_curse(100, &c72_lv20);
        assert_eq!(npc.scale_poison_time(60, 100), 180);
        assert_eq!(npc.active_curse_state_ids(100), vec![7, 11]);
        // 20% base res - 49% curse = -29% -> 100 * 129 / 100 = 129
        assert_eq!(npc.apply_resist(100, Some(crate::player::SkillElement::Poison)), 129);

        // After 120s (2160 frames), both curses expire
        npc.prune_curses(100 + 18 * 120);
        assert!(npc.active_curse_state_ids(100 + 18 * 120).is_empty());
        assert_eq!(npc.scale_poison_time(60, 100 + 18 * 120), 60);
        assert_eq!(npc.apply_resist(100, Some(crate::player::SkillElement::Poison)), 80);

        // Casting Vạn Độc Thực Tâm on an ALREADY poisoned mob immediately extends remaining poison_ticks,
        // and Poison DoT must tick even while the NPC is in Hurt or Attack state.
        npc.hp = 500;
        npc.status.poison_ticks = 6;
        npc.status.poison_dmg = 40;
        npc.status.poison_interval = 10;
        npc.status.next_poison_tick = 200;
        npc.status.poison_caster = Some("wudu".into());
        // KNpc::SetStateSkillEffect (0x080a11b0) does NOT retroactively alter running poison_ticks.
        npc.apply_curse(200, &c73_lv1);
        assert_eq!(npc.status.poison_ticks, 6, "apply_curse must not extend active poison_ticks per 0x080a11b0");

        npc.state = NpcState::Hurt { until: 220 };
        let mut accounts = HashMap::new();
        let gold_templates = NpcGoldTemplateTable::default();
        let player_tables = PlayerTables::load(&DataRoot::open("../../data/server").unwrap());
        let mut ground = Vec::new();
        let next_uid = AtomicU32::new(1);
        let obstacles = HashMap::new();
        let safe_zones = HashMap::new();

        tick_npcs(
            200,
            &mut accounts,
            std::slice::from_mut(&mut npc),
            &gold_templates,
            &player_tables,
            &mut ground,
            &next_uid,
            &obstacles,
            &safe_zones,
            &HashMap::new(),
        );
        assert!(npc.hp < 500, "poison DoT must deal damage during Hurt state");
        assert_eq!(npc.status.poison_ticks, 5);

        let hp_after_hurt = npc.hp;
        npc.state = NpcState::Attack { until: 230 };
        tick_npcs(
            210,
            &mut accounts,
            std::slice::from_mut(&mut npc),
            &gold_templates,
            &player_tables,
            &mut ground,
            &next_uid,
            &obstacles,
            &safe_zones,
            &HashMap::new(),
        );
        assert!(npc.hp < hp_after_hurt, "poison DoT must deal damage during Attack state");
        assert_eq!(npc.status.poison_ticks, 4);
    }

    #[test]
    fn death_calc_exp_tracks_three_parties_clamps_and_expires() {
        let mut tracker = NpcDeathCalcExp::default();
        tracker.add_damage("p1", 300);
        tracker.add_damage("p2", 200);
        tracker.add_damage("p3", 100);
        // 4th party is ignored when all 3 slots are occupied.
        tracker.add_damage("p4", 500);
        assert_eq!(tracker.slots[0].attack_acct, "p1");
        assert_eq!(tracker.slots[1].attack_acct, "p2");
        assert_eq!(tracker.slots[2].attack_acct, "p3");

        // Advance 1199 frames; refresh p1 only.
        for _ in 0..(MAX_CALC_EXP_TIME - 1) {
            tracker.active();
        }
        tracker.add_damage("p1", 50);
        assert_eq!(tracker.slots[0].total_damage, 350);
        assert_eq!(tracker.slots[0].time_left, MAX_CALC_EXP_TIME);
        assert_eq!(tracker.slots[1].time_left, 1);

        // One more tick expires p2 and p3, keeping p1.
        tracker.active();
        assert_eq!(tracker.slots[0].attack_acct, "p1");
        assert!(tracker.slots[1].attack_acct.is_empty());
        assert!(tracker.slots[2].attack_acct.is_empty());

        // Freed slot accepts p4.
        tracker.add_damage("p4", 250);
        let entries = tracker.take_entries();
        assert_eq!(entries, vec![("p1".to_string(), 350), ("p4".to_string(), 250)]);
        assert!(tracker.slots.iter().all(|s| s.attack_acct.is_empty() && s.total_damage == 0 && s.time_left == 0));
    }

    #[test]
    fn record_damage_clamps_to_remaining_hp() {
        let mut tracker = NpcDeathCalcExp::default();
        let mut npc_hp = 80;
        let clamp = |hp: i32, raw: i32| raw.max(0).min(hp.max(0));
        tracker.add_damage("a", clamp(npc_hp, 50));
        npc_hp -= 50;
        tracker.add_damage("b", clamp(npc_hp, 9999));
        let entries = tracker.take_entries();
        assert_eq!(entries, vec![("a".to_string(), 50), ("b".to_string(), 30)]);
    }

    fn test_npc() -> NpcInstance {
        NpcInstance {
            id: 1,
            world: 53,
            template: 0,
            name: "Test".into(),
            base_name: "Test".into(),
            script: String::new(),
            kind: 0,
            level: 10,
            elite: 0,
            can_be_gold: false,
            gold_type: None,
            cur_frame: 0,
            spawn_x: 0,
            spawn_y: 0,
            x: 0,
            y: 0,
            hp: 1000,
            hp_max: 1000,
            exp: 100,
            ar: 100,
            def: 100,
            min_dmg: 10,
            max_dmg: 20,
            walk_speed: 4,
            run_speed: 10,
            attack_frame: 20,
            cast_frame: 20,
            ai_mode: 4,
            ai_params: [0; 9],
            ai_max_time: 25,
            vision_radius: 400,
            active_radius: 700,
            current_active_radius: 700,
            skills: [(0, 0); 4],
            aura_skill: (0, 0),
            passive_skill: (0, 0),
            base_elem_damage: NpcBaseElemDamage::default(),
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
            fatally_strike_res: 0,
            life_replenish: 0,
            hit_recover: 0,
            hurt_frame: 10,
            base_hp_max: 1000,
            base_exp: 100,
            base_ar: 100,
            base_def: 100,
            base_min_dmg: 10,
            base_max_dmg: 20,
            base_walk_speed: 4,
            base_has_drops: false,
            base_treasure: 0,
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
            series: 0,
            treasure: 0,
            revive_ticks: 360,
            has_drops: false,
            drop_rate_file: String::new(),
            state: NpcState::Stand,
            aggro: None,
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 0,
            status: crate::combat::CombatStatus::default(),
            death_calc_exp: NpcDeathCalcExp::default(),
            cur_camp: None,
        }
    }

    #[test]
    fn do_hurt_follows_jx_linux_y_hit_recover_and_chance() {
        let mut npc = test_npc();
        npc.hurt_frame = 12;
        npc.hit_recover = 100;
        for seed in 0..50u64 {
            assert!(!npc.try_do_hurt(100, seed), "HitRecover >= 100 must never hurt");
        }
        assert_eq!(npc.state, NpcState::Stand);

        npc.hit_recover = 50;
        let hurt_seed = (0..1000u64).find(|&s| rng_percent(s) >= 50).unwrap();
        let no_hurt_seed = (0..1000u64).find(|&s| rng_percent(s) < 50).unwrap();
        assert!(!npc.try_do_hurt(100, no_hurt_seed));
        assert!(npc.try_do_hurt(100, hurt_seed));
        // (12 * (100 - 50) / 100).max(1) = 6 frames
        assert_eq!(npc.state, NpcState::Hurt { until: 106 });
        // Already Hurt -> ignored
        assert!(!npc.try_do_hurt(102, hurt_seed));
    }

    #[test]
    fn apply_resist_respects_resist_max_and_95_cap() {
        let mut npc = test_npc();
        npc.fire_res = 80;
        npc.fire_res_max = 60;
        // KNpc::CalcCurRes (0x08090320): 60 + ((80 - 60) * (95 - 60)) / 400 = 61 -> dmg = 39.
        assert_eq!(npc.apply_resist(100, Some(crate::player::SkillElement::Fire)), 39);

        npc.fire_res = 99;
        npc.fire_res_max = 0; // fallback cap 95
        assert_eq!(npc.apply_resist(100, Some(crate::player::SkillElement::Fire)), 5);

        npc.fire_res = 99;
        npc.fire_res_max = 120; // still capped at 95
        assert_eq!(npc.apply_resist(100, Some(crate::player::SkillElement::Fire)), 5);
    }

    #[test]
    fn recover_gold_data_restores_base_resists_and_regen() {
        let mut npc = test_npc();
        npc.can_be_gold = true;
        npc.gold_type = Some(0);
        npc.base_fire_res = 35;
        npc.base_cold_res = 20;
        npc.base_light_res = 15;
        npc.base_poison_res = 10;
        npc.base_phys_res = 25;
        npc.base_fire_res_max = 75;
        npc.base_life_replenish = 12;
        npc.fire_res = 85;
        npc.fire_res_max = 90;
        npc.life_replenish = 50;

        npc.recover_gold_data();
        assert_eq!(npc.fire_res, 35);
        assert_eq!(npc.cold_res, 20);
        assert_eq!(npc.light_res, 15);
        assert_eq!(npc.poison_res, 10);
        assert_eq!(npc.phys_res, 25);
        assert_eq!(npc.fire_res_max, 75);
        assert_eq!(npc.life_replenish, 12);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn npc_template_and_level_data_load_from_npcs_txt() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let tpls = NpcTemplateTable::load(&root);
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let mut saw_resist = false;
        let mut saw_regen = false;
        let mut saw_hit_recover_100 = false;
        for row in &tpls.rows {
            if row.hit_recover >= 100 {
                saw_hit_recover_100 = true;
            }
            if row.kind != 0 || row.level_script.is_empty() {
                continue;
            }
            if !saw_resist || !saw_regen {
                let s = eval.eval_with_series_and_level_data(
                    &row.level_script,
                    row.series,
                    50,
                    &row.params,
                    &row.level_data,
                );
                if s.fire_res != 0 || s.cold_res != 0 || s.light_res != 0 || s.poison_res != 0 || s.phys_res != 0 {
                    saw_resist = true;
                }
                if s.life_replenish != 0 {
                    saw_regen = true;
                }
            }
            if saw_resist && saw_regen && saw_hit_recover_100 {
                break;
            }
        }
        assert!(saw_resist, "expected at least one NpcS.txt monster with non-zero resist via GetNpcLevelData");
        assert!(saw_regen, "expected at least one NpcS.txt monster with non-zero LifeReplenish via GetNpcLevelData");
        assert!(saw_hit_recover_100, "expected at least one NpcS.txt monster with HitRecover >= 100");
    }

    #[test]
    fn mana_shield_matches_calc_damage_0x0809e790() {
        // Enough mana: deducts from both mana and HP damage.
        assert_eq!(apply_mana_shield(100, 80, 30), (70, 50));
        // Insufficient mana: mana becomes 0, HP damage is NOT reduced.
        assert_eq!(apply_mana_shield(100, 20, 30), (100, 0));
        // Zero/disabled shield: unchanged.
        assert_eq!(apply_mana_shield(100, 80, 0), (100, 80));
    }

    #[test]
    fn elemental_armor_absorbs_and_breaks_cleanly() {
        assert_eq!(apply_elemental_armor(40, 100), (0, 60));
        assert_eq!(apply_elemental_armor(120, 100), (20, 0));
        assert_eq!(apply_elemental_armor(50, 0), (50, 0));
    }

    #[test]
    fn fatally_strike_knockback_and_stun_roll_match_receive_damage() {
        // 100% fatally strike on 400 HP with 0 res -> 100 extra dmg; with 40% res -> 60 extra dmg.
        assert_eq!(apply_fatally_strike(400, 100, 0, 1), 100);
        assert_eq!(apply_fatally_strike(400, 100, 40, 1), 60);
        assert_eq!(apply_fatally_strike(400, 100, 120, 1), 0);
        assert_eq!(apply_fatally_strike(400, 0, 0, 1), 0);
        // Knockback & stun at 0% / 100%.
        assert!(!roll_knockback(0, 1));
        assert!(roll_knockback(100, 1));
        assert_eq!(roll_stun_frames(0, 18, 1), 0);
        assert_eq!(roll_stun_frames(100, 18, 1), 18);
    }

    #[test]
    fn poison_damage_reduce_v_matches_0x080ae070() {
        let mut st = CombatStatus::default();
        st.apply_poison_mix(0, "p1", 50, 5, 10, 0);
        st.apply_poison_damage_reduce(20);
        assert_eq!(st.poison_dmg, 30);
        assert!(st.poison_ticks > 0);
        st.apply_poison_damage_reduce(30);
        assert_eq!(st.poison_dmg, 0);
        assert_eq!(st.poison_ticks, 0);
        assert!(st.poison_caster.is_none());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn npcs_txt_loads_ai_params_skills_and_speeds_hb2r() {
        let root_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        if !root_path.join("settings/NpcS.txt").exists() && !root_path.join("settings/npcs.txt").exists() {
            return;
        }
        let root = DataRoot::open(&root_path).expect("open data/server");
        let tbl = NpcTemplateTable::load(&root);
        let sample = tbl
            .rows
            .iter()
            .find(|r| r.skills[0].0 == 153 && r.walk_speed == 6 && r.attack_frame == 18)
            .expect("expected monster row with Skill1=153, WalkSpeed=6, AttackSpeed=18");
        assert_eq!(sample.run_speed, 6);
        assert_eq!(sample.cast_frame, 18);
        assert_eq!(sample.ai_mode, 1);
        assert_eq!(sample.ai_params[0], 60);
        assert_eq!(sample.ai_params[1], 100);
        assert_eq!(sample.ai_max_time, 36);
        assert!(sample.skill_level_exprs[0].starts_with('1'));
        assert_eq!(eval_pipe_level_expr("1|0.2", 90, 1), 19);
    }

    #[test]
    fn knpcai_base_helpers_match_jx_linux_y() {
        let mut npc = test_npc();
        npc.spawn_x = 1000;
        npc.spawn_y = 2000;
        npc.x = 1000;
        npc.y = 2000;
        npc.active_radius = 700;
        npc.current_active_radius = 700;

        // CommonAction: kind == 3 returns None (do_stand)
        npc.kind = 3;
        assert_eq!(npc.common_action(&mut |_| 99), None);

        // CommonAction: roll <= 79 walks back to origin
        npc.kind = 0;
        assert_eq!(npc.common_action(&mut |_| 50), Some((1000, 2000)));

        // CommonAction: roll > 79 picks offset within current_active_radius / 2 (odd negated)
        let mut seq = [80u32, 3, 4].into_iter();
        assert_eq!(
            npc.common_action(&mut |_| seq.next().unwrap_or(0)),
            Some((997, 2004))
        );

        // KeepActiveRange: inside range returns None
        assert_eq!(npc.keep_active_range(), None);
        assert_eq!(npc.current_active_radius, 700);

        // KeepActiveRange: outside active_radius halves current_active_radius and returns origin
        npc.x = 1800;
        assert_eq!(npc.keep_active_range(), Some((1000, 2000)));
        assert_eq!(npc.current_active_radius, 350);

        // KeepActiveRange: returning within halved range resets current_active_radius
        npc.x = 1200;
        assert_eq!(npc.keep_active_range(), None);
        assert_eq!(npc.current_active_radius, 700);

        // Flee: moves away from threat using exact integer formula from 0x080a6330
        npc.x = 1000;
        npc.y = 1000;
        let (fx, fy) = npc.flee_target(900, 1100);
        assert!(fx > npc.x);
        assert!(fy < npc.y);
    }

    #[test]
    fn shared_pve_pvp_combat_status_and_mitigation_q32w() {
        let mut npc = test_npc();
        let mut role_status = CombatStatus::default();
        let curse = crate::player::EvaluatedCurse {
            skill_id: 73,
            level: 1,
            state_special_id: 73,
            duration_frames: 180,
            poison_time_reduce_p: -100,
            freeze_time_reduce_p: 0,
            stun_time_reduce_p: 0,
            poison_res_p: -20,
            fire_res_p: 0,
            cold_res_p: 0,
            light_res_p: 0,
            phys_res_p: 0,
            all_res_p: 0,
            def_add: 0,
            walk_speed_p: 0,
            ..Default::default()
        };
        npc.apply_curse(100, &curse);
        role_status.apply_curse(100, &curse);
        assert_eq!(
            npc.status.curse_res_delta(100, Some(crate::player::SkillElement::Poison)),
            role_status.curse_res_delta(100, Some(crate::player::SkillElement::Poison)),
        );
        assert_eq!(
            npc.apply_resist_with_delta(100, Some(crate::player::SkillElement::Poison), 0),
            mitigate_channel(100, npc.poison_res, -20, 0, -100, 90),
        );

        let eval = crate::player::EvaluatedSkillDamage {
            phys_dmg: 0,
            elem_dmg: 50,
            elem: Some(crate::player::SkillElement::Poison),
            poison_dmg: 20,
            poison_ticks: 6,
            poison_interval: 10,
            slow_frames: 36,
            stun_frames: 18,
            ..Default::default()
        };
        apply_hit_element_effects(
            &mut npc.status,
            100,
            "caster",
            &eval,
            eval.elem,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            42,
        );
        apply_hit_element_effects(
            &mut role_status,
            100,
            "caster",
            &eval,
            eval.elem,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            42,
        );
        assert_eq!(npc.status.slow_until, role_status.slow_until);
        assert_eq!(npc.status.stun_until, role_status.stun_until);
        assert_eq!(npc.status.poison_dmg, role_status.poison_dmg);
        assert_eq!(npc.status.poison_ticks, role_status.poison_ticks);
        assert_eq!(npc.status.poison_interval, role_status.poison_interval);
    }

    #[test]
    fn player_do_hurt_matches_0x08099270_and_locks_actions_ecs8() {
        let mut st = CombatStatus::default();
        // Dead or HitRecover >= 100 never stagger.
        for seed in 0..32u64 {
            assert!(!st.try_do_hurt(100, 10, 0, true, seed));
            assert!(!st.try_do_hurt(100, 10, 100, false, seed));
        }
        // Find a triggering seed (50% chance).
        let hit_seed = (0..128u64).find(|&s| rng_percent(s) >= 50).unwrap();
        let miss_seed = (0..128u64).find(|&s| rng_percent(s) < 50).unwrap();
        assert!(!st.try_do_hurt(100, 10, 40, false, miss_seed));
        assert!(!st.is_locked(100));

        assert!(st.try_do_hurt(100, 10, 40, false, hit_seed));
        // Duration = max(1, 10 * (100 - 40) / 100) = 6 frames -> hurt_until = 106.
        assert_eq!(st.hurt_until, 106);
        assert!(st.is_locked(105));
        assert!(!st.is_locked(106));
        // Does not re-trigger while already staggered.
        assert!(!st.try_do_hurt(103, 10, 0, false, hit_seed));
    }

    #[test]
    fn curse_level_overwrite_def_add_and_walk_speed_p_6w37() {
        let mut st = CombatStatus::default();
        let lv10 = crate::player::EvaluatedCurse {
            skill_id: 72,
            level: 10,
            state_special_id: 11,
            duration_frames: 180,
            def_add: -50,
            walk_speed_p: -30,
            ..Default::default()
        };
        let lv3 = crate::player::EvaluatedCurse {
            skill_id: 72,
            level: 3,
            state_special_id: 11,
            duration_frames: 360,
            def_add: -10,
            walk_speed_p: -5,
            ..Default::default()
        };
        let lv15 = crate::player::EvaluatedCurse {
            skill_id: 72,
            level: 15,
            state_special_id: 11,
            duration_frames: 180,
            def_add: -80,
            walk_speed_p: -45,
            ..Default::default()
        };
        st.apply_curse(100, &lv10);
        assert_eq!(st.curse_def_add(100), -50);
        assert_eq!(st.curse_walk_speed_p(100), -30);

        // Lower level must NOT overwrite higher level (`KNpc::SetStateSkillEffect` 0x080a11b0).
        st.apply_curse(120, &lv3);
        assert_eq!(st.curse_def_add(120), -50);
        assert_eq!(st.curse_walk_speed_p(120), -30);

        // Higher level upgrades cleanly.
        st.apply_curse(130, &lv15);
        assert_eq!(st.curse_def_add(130), -80);
        assert_eq!(st.curse_walk_speed_p(130), -45);
    }

    #[test]
    fn calc_cur_res_and_poison_enh_parity() {
        // KNpc::CalcCurRes (0x08090320): res=115, max_res=75 -> 75 + (40 * 20) / 400 = 77 -> dmg = 23.
        assert_eq!(mitigate_channel(100, 115, 0, 0, MIN_RESIST_FLOOR, 75), 23);
        // When max_res == 95, cap stays at 95 -> dmg = 5.
        assert_eq!(mitigate_channel(100, 120, 0, 0, MIN_RESIST_FLOOR, MAX_RESIST_CAP), 5);

        // poison_enh=50 halves equipment poison interval from 10 to 5 frames, keeping 60 total frames (12 ticks).
        let mut st = CombatStatus::default();
        let eval = crate::player::EvaluatedSkillDamage {
            poison_enh: 50,
            ..Default::default()
        };
        apply_hit_element_effects(&mut st, 100, "p1", &eval, None, 1, 0, 0, 0, 0, 20, 1, 1, 0, 1);
        assert_eq!(st.poison_interval, 5);
        assert_eq!(st.poison_ticks, 12);

        // Shared damage return helper matches PvE and PvP.
        assert_eq!(calc_damage_return(10, 25, 200), 60);
        assert_eq!(calc_damage_return(-5, -10, 200), 0);
    }

    #[test]
    fn process_ai_types_01_to_06_match_jx_linux_y_47l4() {
        let base_npc = |ai_mode: i32| {
            let mut npc = test_npc();
            npc.ai_mode = ai_mode;
            npc.spawn_x = 1000;
            npc.spawn_y = 1000;
            npc.x = 1000;
            npc.y = 1000;
            npc.hp = 200;
            npc.hp_max = 1000;
            npc.active_radius = 700;
            npc.current_active_radius = 700;
            npc.skills = [(153, 1), (154, 1), (0, 0), (0, 0)];
            npc
        };
        let mut heals = 0;

        // Type 1: aggressive, weighted skill 1..4 in range
        let mut n1 = base_npc(1);
        n1.ai_params = [50, 60, 40, 0, 0, 10, 20, 0, 0];
        assert_eq!(
            n1.process_ai_type(true, 100, 1000, 900, 900, &mut heals, &mut |_| 10),
            AiDecision::FollowAttack { skill_slot: 1 }
        );
        // Out of range: r=5 < p[5]=10 -> Idle; r=20 < 30 -> CommonAction; r=50 -> chase
        assert_eq!(
            n1.process_ai_type(true, 2000, 1000, 900, 900, &mut heals, &mut |_| 5),
            AiDecision::Idle
        );
        assert_eq!(
            n1.process_ai_type(true, 2000, 1000, 900, 900, &mut heals, &mut |_| 20),
            AiDecision::CommonAction
        );
        assert_eq!(
            n1.process_ai_type(true, 2000, 1000, 900, 900, &mut heals, &mut |_| 50),
            AiDecision::FollowAttack { skill_slot: 0 }
        );

        // Type 2: low HP flees when hp_pct < p[1] and roll < p[2]
        let mut n2 = base_npc(2);
        n2.ai_params = [50, 50, 100, 0, 100, 0, 0, 0, 0];
        assert!(matches!(
            n2.process_ai_type(true, 100, 1000, 900, 900, &mut heals, &mut |_| 0),
            AiDecision::Flee(_, _)
        ));

        // Type 3: low HP attacks with skill 1 when roll < p[3]
        let mut n3 = base_npc(3);
        n3.ai_params = [50, 50, 100, 100, 100, 0, 0, 0, 0];
        assert_eq!(
            n3.process_ai_type(true, 100, 1000, 900, 900, &mut heals, &mut |_| 0),
            AiDecision::FollowAttack { skill_slot: 1 }
        );

        // Type 4: passive without target idles when roll >= p[0]
        let mut n4 = base_npc(4);
        n4.ai_params = [30, 100, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            n4.process_ai_type(false, 0, 1000, 900, 900, &mut heals, &mut |_| 80),
            AiDecision::Idle
        );

        // Type 5: passive with low HP flees
        let mut n5 = base_npc(5);
        n5.ai_params = [0, 50, 100, 0, 100, 0, 0, 0, 0];
        assert!(matches!(
            n5.process_ai_type(true, 100, 1000, 900, 900, &mut heals, &mut |_| 0),
            AiDecision::Flee(_, _)
        ));

        // Type 6: passive with low HP attacks with skill 1 or flees
        let mut n6 = base_npc(6);
        n6.ai_params = [0, 50, 100, 100, 100, 0, 0, 0, 0];
        assert_eq!(
            n6.process_ai_type(true, 100, 1000, 900, 900, &mut heals, &mut |_| 0),
            AiDecision::FollowAttack { skill_slot: 1 }
        );
    }

    #[test]
    fn follow_attack_keep_range_and_camp_target_k71u() {
        let mut npc = test_npc();
        npc.x = 1000;
        npc.y = 1000;
        npc.walk_speed = 6;
        npc.vision_radius = 400;
        npc.skills = [(153, 18), (0, 0), (0, 0), (0, 0)];

        // Trường Bạch Sơn monster casts Skill1=153 from range (300px < 400px vision & 360px atk).
        assert_eq!(
            npc.follow_attack(1300, 1000, 1, 360, false, false, 0),
            FollowAttackAction::CastSkill {
                skill_id: 153,
                skill_lv: 18,
            }
        );
        // Out of range: walks toward enemy stopping half radius away.
        assert_eq!(
            npc.follow_attack(1600, 1000, 1, 360, false, false, 0),
            FollowAttackAction::WalkTo { x: 1420, y: 1000 }
        );
        // Too close (dist_sq <= 0x400): repositions via KeepAttackRange.
        assert!(matches!(
            npc.follow_attack(1010, 1000, 1, 360, false, false, 0),
            FollowAttackAction::WalkTo { .. }
        ));
        // Dead enemy returns None.
        assert_eq!(
            npc.follow_attack(1200, 1000, 1, 360, true, false, 0),
            FollowAttackAction::None
        );

        // CheckAttackTarget: switches to last damager, clears on peaceful/dead.
        npc.check_attack_target(Some("hero"), false, false);
        assert_eq!(npc.aggro.as_deref(), Some("hero"));
        npc.check_attack_target(None, false, true);
        assert_eq!(npc.aggro, None);

        // Camp hostility check (camp 1 vs camp 2 hostile, camp 1 vs camp 1 allied).
        assert!(is_hostile_camp(Some(1), 2));
        assert!(!is_hostile_camp(Some(1), 1));
        assert!(is_hostile_camp(None, 0));
    }

    #[test]
    fn issue_343_npc_skill_elements_projectiles_and_return() {
        use crate::item::{ItemInstance, MagicLine};
        use crate::player::{CharacterStats, EvaluatedSkillDamage, PlayerTables, SkillElement};
        use std::sync::atomic::AtomicU32;

        // Negative pipe expression like `1|-40` clamps to >= 1 when applied at spawn.
        assert_eq!(eval_pipe_level_expr("1|-40", 10, 1).max(1), 1);

        let root = jx_data::DataRoot::open(std::env::temp_dir()).unwrap();
        let tables = PlayerTables::load(&root);
        let make_role = |x: i32, y: i32, extra_lines: Vec<MagicLine>| {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.life_max = 2000;
            stats.life = 2000;
            stats.fight_state = 1;
            if !extra_lines.is_empty() {
                stats.equipped[0] = Some(ItemInstance {
                    uid: 1,
                    name: "TestEquip".into(),
                    genre: 0,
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
                    quality: 1,
                    price: 0,
                    base_price: 0,
                    icon: String::new(),
                    obj_idx: 0,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    attack_rating_pct: 0,
                    durability: 100,
                    max_durability: 100,
                    width: 1,
                    height: 1,
                    grid_x: 0,
                    grid_y: 0,
                    grid_tab: 0,
                    gold_id: 0,
                    ma_levels: [0; 6],
                    gold_set_id: 0,
                    gold_set_total: 0,
                    magic_level_sum: 0,
                    magic: extra_lines,
                    magic_times: Vec::new(),
                });
            }
            crate::listen::Role {
                name: "Hero".into(),
                world: 53,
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
                status: CombatStatus::default(),
                last_move_at: None,
                last_attack_at: None,
                last_chat_tick: None,
                pk_switch_at: None,
                revenge: None,
                dir: 0,
                last_pushed_sflags: 0,
                team_id: 0,
            }
        };
        let mline = |attr: u16, val: i32| MagicLine { attr_id: attr, val, param3: 0 };
        let mut ground = Vec::new();
        let next_uid = AtomicU32::new(1);
        let leaders = HashMap::new();

        // 1. Elemental resistance reduces Lightning, Fire, Cold, and Poison separately,
        //    and applies Cold slow, Poison DoT, and Lightning stun.
        let mut cases = [
            (SkillElement::Light, 103, 100),  // lightingres_p
            (SkillElement::Fire, 102, 100),   // fireres_p
            (SkillElement::Cold, 105, 100),   // coldres_p
            (SkillElement::Poison, 101, 100), // poisonres_p
        ];
        for (elem, res_attr, dmg) in &mut cases {
            let mut role_no_res = make_role(100, 100, vec![]);
            let mut role_res = make_role(100, 100, vec![mline(*res_attr, 50)]);
            let eval = EvaluatedSkillDamage {
                phys_dmg: 0,
                elem_dmg: *dmg,
                elem: Some(*elem),
                poison_dmg: if *elem == SkillElement::Poison { 15 } else { 0 },
                poison_ticks: if *elem == SkillElement::Poison { 4 } else { 0 },
                poison_interval: 10,
                slow_frames: if *elem == SkillElement::Cold { 36 } else { 0 },
                stun_pct: if *elem == SkillElement::Light { 100 } else { 0 },
                stun_frames: if *elem == SkillElement::Light { 9 } else { 0 },
                ..Default::default()
            };
            apply_npc_skill_hit_to_player(
                100, 1, 0, 1000, None, "hero", &mut role_no_res, &tables, &mut ground, &next_uid, &leaders, &eval, false, false, 1,
            );
            apply_npc_skill_hit_to_player(
                100, 1, 0, 1000, None, "hero", &mut role_res, &tables, &mut ground, &next_uid, &leaders, &eval, false, false, 1,
            );
            let taken_no_res = 2000 - role_no_res.stats.life;
            let taken_res = 2000 - role_res.stats.life;
            assert!(taken_res < taken_no_res, "50% resist must reduce {elem:?} damage: {taken_res} vs {taken_no_res}");
            match elem {
                SkillElement::Cold => assert!(role_no_res.status.slow_until > 100, "cold must slow"),
                SkillElement::Poison => assert_eq!(role_no_res.status.poison_dmg, 15, "poison must apply DoT"),
                SkillElement::Light => assert_eq!(role_no_res.status.stun_until, 109, "lightning must stun"),
                SkillElement::Fire => {}
            }
        }

        // 2. Ranged NPC projectile has flight time and misses when the player leaves its path.
        let mut projs = vec![PendingNpcProjectile {
            npc_id: 77,
            npc_world: 53,
            npc_series: 0,
            npc_ar: 1000,
            target_acct: "hero".into(),
            skill_id: 153,
            skill_lv: 5,
            start_x: 0,
            start_y: 0,
            aim_x: 200,
            aim_y: 0,
            hit_radius: 48.0,
            arrive_tick: 120,
            is_melee: false,
            uses_ar: false,
            eval: EvaluatedSkillDamage { phys_dmg: 80, ..Default::default() },
            seed: 9,
        }];
        let mut accounts = HashMap::new();
        accounts.insert(
            "hero".into(),
            Account { password: String::new(), role: Some(make_role(200, 0, vec![])), active_session: Some(1) },
        );
        let mut npcs = Vec::new();
        // Before arrive_tick: no damage.
        tick_npc_projectiles(110, &mut projs, &mut accounts, &mut npcs, &tables, &mut ground, &next_uid, &leaders);
        assert_eq!(accounts.get("hero").unwrap().role.as_ref().unwrap().stats.life, 2000);
        assert_eq!(projs.len(), 1);
        // Player dodges away before arrive_tick: projectile misses.
        accounts.get_mut("hero").unwrap().role.as_mut().unwrap().x = 500;
        tick_npc_projectiles(120, &mut projs, &mut accounts, &mut npcs, &tables, &mut ground, &next_uid, &leaders);
        assert_eq!(accounts.get("hero").unwrap().role.as_ref().unwrap().stats.life, 2000);
        assert!(accounts.get("hero").unwrap().role.as_ref().unwrap().pending_events.iter().any(|e| e == "pmiss 77"));

        // 3. Melee vs ranged damage return: melee_ret (117) only reflects melee, range_ret (119) only reflects ranged.
        let mut role_melee = make_role(100, 100, vec![mline(117, 25)]);
        let eval = EvaluatedSkillDamage { phys_dmg: 100, ..Default::default() };
        let mut mob_melee = test_npc();
        mob_melee.hp = 500;
        mob_melee.hp_max = 500;
        apply_npc_skill_hit_to_player(
            100, 1, 0, 1000, Some(&mut mob_melee), "hero", &mut role_melee, &tables, &mut ground, &next_uid, &leaders, &eval, true, false, 1,
        );
        assert_eq!(mob_melee.hp, 475, "melee hit must trigger melee_ret (25)");

        let mut role_ranged = make_role(100, 100, vec![mline(119, 40)]);
        let mut mob_ranged = test_npc();
        mob_ranged.hp = 500;
        mob_ranged.hp_max = 500;
        apply_npc_skill_hit_to_player(
            100, 2, 0, 1000, Some(&mut mob_ranged), "hero", &mut role_ranged, &tables, &mut ground, &next_uid, &leaders, &eval, false, false, 1,
        );
        assert_eq!(mob_ranged.hp, 460, "ranged hit must trigger range_ret (40), not melee_ret");
    }

    #[test]
    fn tick_npcs_exercises_all_6_ai_types_and_low_hp_and_skills() {
        use crate::listen::Account;
        use crate::player::{CharacterStats, PlayerTables};
        use std::sync::atomic::AtomicU32;

        let root = jx_data::DataRoot::open(std::env::temp_dir()).unwrap();
        let tables = PlayerTables::load(&root);
        let make_world = |px: i32, py: i32| {
            let mut accounts = HashMap::new();
            let mut stats = CharacterStats::new_wood(&tables);
            stats.life_max = 1000;
            stats.life = 1000;
            stats.fight_state = 1;
            stats.cur_camp = 1;
            let role = crate::listen::Role {
                name: "Hero".into(),
                world: 53,
                x: px,
                y: py,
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
                status: CombatStatus::default(),
                last_move_at: None,
                last_attack_at: None,
                last_chat_tick: None,
                pk_switch_at: None,
                revenge: None,
                dir: 0,
                last_pushed_sflags: 0,
                team_id: 0,
            };
            accounts.insert(
                "hero".to_string(),
                Account {
                    password: String::new(),
                    role: Some(role),
                    active_session: Some(1),
                },
            );
            let mut obs = HashMap::new();
            for rx in 0..4 {
                for ry in 0..4 {
                    obs.insert((53, rx, ry), Box::new([0u8; 16 * 32]));
                }
            }
            (accounts, obs)
        };
        let make_mob = |mode: i32, hp: i32, params: [i32; 9]| {
            let mut npc = test_npc();
            npc.id = 100 + mode as u32;
            npc.world = 53;
            npc.spawn_x = 500;
            npc.spawn_y = 500;
            npc.x = 500;
            npc.y = 500;
            npc.hp = hp;
            npc.hp_max = 1000;
            npc.min_dmg = 10;
            npc.max_dmg = 20;
            npc.walk_speed = 8;
            npc.vision_radius = 400;
            npc.active_radius = 700;
            npc.current_active_radius = 700;
            npc.ai_mode = mode;
            npc.ai_params = params;
            npc.ai_max_time = 25;
            npc.attack_frame = 10;
            npc.cast_frame = 10;
            npc.skills = [(101, 1), (102, 1), (103, 1), (104, 1)];
            npc
        };

        let gold = NpcGoldTemplateTable::default();
        let safe = HashMap::new();
        let leaders = HashMap::new();
        let next_uid = AtomicU32::new(1);

        // 1. Type 1 (aggressive) acquires target proactively and attacks with AIParam-selected skill slot 2.
        let (mut acc, obs) = make_world(560, 500);
        let mut npcs = [make_mob(1, 1000, [0, 0, 100, 0, 0, 0, 0, 0, 0])];
        let mut ground = Vec::new();
        tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert_eq!(npcs[0].aggro.as_deref(), Some("hero"), "type 1 must proactively aggro");
        tick_npcs(20, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert!(matches!(npcs[0].state, NpcState::Attack { .. }), "type 1 must attack via skill slot 2");

        // 2. Type 2 (low HP) flees away from the player through tick_npcs.
        let (mut acc, obs) = make_world(560, 500);
        let mut mob2 = make_mob(2, 100, [0, 50, 100, 0, 100, 0, 0, 0, 0]);
        mob2.aggro = Some("hero".into());
        let mut npcs = [mob2];
        tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert!(npcs[0].x < 500, "type 2 at low HP must flee away from player at x=560, got x={}", npcs[0].x);
        assert_eq!(npcs[0].state, NpcState::Walk);

        // 3. Type 3 (low HP) uses skill 1 instead of fleeing when p[3] = 100.
        let (mut acc, obs) = make_world(560, 500);
        let mut mob3 = make_mob(3, 100, [0, 50, 100, 100, 100, 0, 0, 0, 0]);
        mob3.aggro = Some("hero".into());
        let mut npcs = [mob3];
        tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert!(matches!(npcs[0].state, NpcState::Attack { .. }), "type 3 at low HP must attack with skill 1");

        // 4. Type 4 (passive) does NOT proactively aggro, attacks when aggroed using AIParam skill slot 4.
        let (mut acc, obs) = make_world(560, 500);
        let mut npcs = [make_mob(4, 1000, [0, 0, 0, 0, 100, 0, 0, 0, 0])];
        tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert_eq!(npcs[0].aggro, None, "type 4 must not proactively aggro");
        npcs[0].aggro = Some("hero".into());
        tick_npcs(20, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert!(matches!(npcs[0].state, NpcState::Attack { .. }), "type 4 must attack with slot 4");

        // 5. Type 5 (passive low HP) flees when aggroed at low HP.
        let (mut acc, obs) = make_world(560, 500);
        let mut mob5 = make_mob(5, 100, [0, 50, 100, 0, 100, 0, 0, 0, 0]);
        mob5.aggro = Some("hero".into());
        let mut npcs = [mob5];
        tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert!(npcs[0].x < 500, "type 5 at low HP must flee");

        // 6. Type 6 (passive low HP) attacks with skill 1 when p[3] = 100.
        let (mut acc, obs) = make_world(560, 500);
        let mut mob6 = make_mob(6, 100, [0, 50, 100, 100, 100, 0, 0, 0, 0]);
        mob6.aggro = Some("hero".into());
        let mut npcs = [mob6];
        tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
        assert!(matches!(npcs[0].state, NpcState::Attack { .. }), "type 6 at low HP must attack with skill 1");

        // Out-of-range AIMode values (0, 9, 700) must not panic or proactively aggro.
        for bad_mode in [0i32, 9, 700] {
            let (mut acc, obs) = make_world(560, 500);
            let mut npcs = [make_mob(bad_mode, 1000, [0; 9])];
            tick_npcs(10, &mut acc, &mut npcs, &gold, &tables, &mut ground, &next_uid, &obs, &safe, &leaders);
            assert_eq!(npcs[0].aggro, None, "mode {bad_mode} must not proactively aggro");
        }
    }

    #[test]
    fn issue_302_apply_hit_element_effects_no_fallbacks() {
        // 1. Poison element without poison_dmg must NOT synthesize `(15 + skill_lv * 3)` fallback.
        let mut st = CombatStatus::default();
        let eval_no_poison = crate::player::EvaluatedSkillDamage {
            phys_dmg: 20,
            elem: Some(crate::player::SkillElement::Poison),
            poison_dmg: 0,
            poison_ticks: 0,
            poison_interval: 0,
            ..Default::default()
        };
        apply_hit_element_effects(
            &mut st,
            100,
            "caster",
            &eval_no_poison,
            eval_no_poison.elem,
            10,
            0,
            0,
            0,
            0,
            0,
            4,
            18,
            22,
            1,
        );
        assert_eq!(st.poison_dmg, 0, "missing poison_dmg must not fall back to formula");
        assert_eq!(st.poison_ticks, 0);

        // 2. Fixed-tick poison applies exact per-tick damage, ticks, and interval.
        let eval_poison = crate::player::EvaluatedSkillDamage {
            phys_dmg: 50,
            elem_dmg: 0,
            elem: Some(crate::player::SkillElement::Poison),
            poison_dmg: 12,
            poison_ticks: 5,
            poison_interval: 10,
            ..Default::default()
        };
        apply_hit_element_effects(
            &mut st,
            100,
            "caster",
            &eval_poison,
            eval_poison.elem,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            1,
        );
        assert_eq!(st.poison_dmg, 12);
        assert_eq!(st.poison_ticks, 5);
        assert_eq!(st.poison_interval, 10);

        // 3. Hit without stun_p / stun_frames must never stun, even when stun_pct comes from equipment.
        let eval_equip_stun_only = crate::player::EvaluatedSkillDamage {
            phys_dmg: 30,
            elem: Some(crate::player::SkillElement::Light),
            stun_pct: 100, // e.g. from equipment line 72/147
            stun_frames: 0,
            ..Default::default()
        };
        for seed in 0..16u64 {
            apply_hit_element_effects(
                &mut st,
                100,
                "caster",
                &eval_equip_stun_only,
                eval_equip_stun_only.elem,
                1,
                0,
                0,
                0,
                0,
                0,
                1,
                1,
                22,
                seed,
            );
        }
        assert_eq!(st.stun_until, 0, "equipment stun_pct without skill stun_frames must not stun");

        // 4. With skill stun_frames > 0, equipment stun_pct enables stunning at 100% chance.
        let eval_with_skill_stun = crate::player::EvaluatedSkillDamage {
            stun_pct: 100,
            stun_frames: 9,
            ..Default::default()
        };
        apply_hit_element_effects(
            &mut st,
            100,
            "caster",
            &eval_with_skill_stun,
            None,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            7,
        );
        assert_eq!(st.stun_until, 109);
    }

    #[test]
    fn around_teammate_count_excludes_self_and_checks_radius() {
        let mut leaders = HashMap::new();
        leaders.insert("dead".into(), "lead".into());
        leaders.insert("near".into(), "lead".into());
        leaders.insert("far".into(), "lead".into());
        leaders.insert("other".into(), "other_lead".into());

        let players = vec![
            ("dead".into(), 1000, 1000),
            ("near".into(), 2023, 1000), // dx = 1023 -> dx^2 = 1_046_529 <= 0xfffff (counted)
            ("far".into(), 2024, 1000),  // dx = 1024 -> dx^2 = 1_048_576 > 0xfffff (excluded)
            ("other".into(), 1000, 1000), // different party (excluded)
        ];
        assert_eq!(around_teammate_count(&leaders, &players, "dead", 1000, 1000), 1);
        assert_eq!(around_teammate_count(&leaders, &players, "solo", 1000, 1000), 0);
    }

    #[test]
    fn status_time_reduce_caps_and_additive_curse_stacking_333() {
        // Poison and stun cap at 75% (frames / 4 at >= 75%).
        for pct in [74, 75, 100] {
            let expected = if pct >= 75 { 25 } else { 26 };
            assert_eq!(apply_poison_or_stun_time_reduce(100, pct), expected, "pct={pct}");
        }
        // Freeze/slow caps at FreezeTimeReduceMax = 77.
        assert_eq!(apply_freeze_time_reduce(100, 76), 24);
        assert_eq!(apply_freeze_time_reduce(100, 77), 23);
        assert_eq!(apply_freeze_time_reduce(100, 100), 23);

        // Exact issue example: 60-frame poison, curse 73 lv 20 (-200), equipment +50% ->
        // summed reduce = -150% -> 60 * (100 - (-150)) / 100 = 150 frames (NOT 90 frames).
        let mut status = CombatStatus::default();
        status.apply_curse(
            0,
            &crate::player::EvaluatedCurse {
                skill_id: 73,
                level: 20,
                duration_frames: 1000,
                poison_time_reduce_p: -200,
                ..Default::default()
            },
        );
        status.apply_poison_mix(0, "attacker", 10, 6, 10, 50);
        assert_eq!(status.poison_ticks as u64 * status.poison_interval, 150);
    }

    #[test]
    fn series_counter_lowers_max_resist_and_uses_uncapped_base_351() {
        // Below max (50 < 75): no counter -> 50% (500 dmg); counter -60 -> -10% (1100 dmg).
        assert_eq!(mitigate_channel(1000, 50, 0, 0, MIN_RESIST_FLOOR, 75), 500);
        assert_eq!(mitigate_channel(1000, 50, 0, -60, MIN_RESIST_FLOOR, 75), 1100);

        // At max (75 == 75): no counter -> 75% (250 dmg); counter -60 -> 15% (850 dmg).
        assert_eq!(mitigate_channel(1000, 75, 0, 0, MIN_RESIST_FLOOR, 75), 250);
        assert_eq!(mitigate_channel(1000, 75, 0, -60, MIN_RESIST_FLOOR, 75), 850);

        // Over max (120 > 75):
        // - no counter: ((120 - 75) * (95 - 75)) / 400 + 75 = 77 -> 230 dmg.
        // - counter -60: eff_max = 75 + (-60 / 7) = 67; res = 120 - 60 = 60 (<= 67) -> 400 dmg.
        assert_eq!(mitigate_channel(1000, 120, 0, 0, MIN_RESIST_FLOOR, 75), 230);
        assert_eq!(mitigate_channel(1000, 120, 0, -60, MIN_RESIST_FLOOR, 75), 400);

        // Over max after counter (140 > 75, counter -60 -> res = 80 > eff_max 67):
        // ((80 - 67) * (95 - 67)) / 400 + 67 = (13 * 28) / 400 + 67 = 67 -> 330 dmg.
        assert_eq!(mitigate_channel(1000, 140, 0, -60, MIN_RESIST_FLOOR, 75), 330);
    }

    #[test]
    fn hit_result_tokens_include_elem_crit_and_fatal() {
        let normal = HitResult {
            dmg: 120,
            elem: HitResult::elem_token(Some(crate::player::SkillElement::Fire)),
            crit: false,
            fatal: false,
        };
        assert_eq!(normal.tokens(), "elem=fire");

        let crit_only = HitResult {
            dmg: 240,
            elem: HitResult::elem_token(None),
            crit: true,
            fatal: false,
        };
        assert_eq!(crit_only.tokens(), "elem=phys crit");

        let both = HitResult {
            dmg: 480,
            elem: HitResult::elem_token(Some(crate::player::SkillElement::Cold)),
            crit: true,
            fatal: true,
        };
        assert_eq!(both.tokens(), "elem=cold crit fatal");
    }

    #[test]
    fn do_hurt_zero_never_staggers_327() {
        let mut npc = crate::aura::tests::make_test_npc(1, 53, 1000, 1000, 100);
        npc.hit_recover = 0;
        npc.hurt_frame = 10;
        for seed in 0..500u64 {
            assert!(!npc.try_do_hurt_with_chance(100, 0, seed), "DoHurt=0 must never stagger");
        }
    }

    #[test]
    fn npc_base_elem_damage_adds_outer_or_magic_channels_344() {
        let mut npc = crate::aura::tests::make_test_npc(1, 53, 1000, 1000, 100);
        npc.base_elem_damage = NpcBaseElemDamage {
            damage_base: [(10, 10), (20, 20), (0, 0), (0, 0), (0, 0)], // phys, poison
            magic_base: [(0, 0), (0, 0), (0, 0), (50, 50), (0, 0)],   // fire
        };
        let mut outer = crate::player::EvaluatedSkillDamage {
            phys_dmg: 100,
            is_outer: true,
            ..Default::default()
        };
        npc.apply_base_elem_damage(&mut outer, 1);
        assert_eq!(outer.phys_dmg, 110);
        assert_eq!(outer.eq_poison, 20);
        assert_eq!(outer.eq_fire, 0);

        let mut inner = crate::player::EvaluatedSkillDamage {
            phys_dmg: 0,
            is_outer: false,
            ..Default::default()
        };
        npc.apply_base_elem_damage(&mut inner, 1);
        assert_eq!(inner.phys_dmg, 0);
        assert_eq!(inner.eq_poison, 0);
        assert_eq!(inner.eq_fire, 50);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn npc_passive_and_aura_skills_344() {
        let dir = std::path::Path::new("../../data/server");
        if !dir.is_dir() {
            return;
        }
        let root = DataRoot::open(dir).unwrap();
        let tables = crate::player::PlayerTables::load(&root);
        // Passive skill 297 (mianyi.lua) grants fasthitrecover_v=100, status time reduce, fatallystrikeres_p=99.
        let mut npc = crate::aura::tests::make_test_npc(1, 53, 1000, 1000, 5000);
        npc.passive_skill = (297, 10);
        assert_eq!(npc.hit_recover, 0);
        apply_npc_passive_skill(&mut npc, &root, &tables);
        assert_eq!(npc.hit_recover, 100, "passive skill 297 must apply fasthitrecover_v=100");

        // Aura skill 86 (Lưu Thủy) resolves for NPCs without player stats.
        let spec = crate::aura::resolve_npc_aura_spec(&tables, &root, 86, 1);
        assert!(spec.is_some(), "aura skill 86 must resolve for NPC");
    }

    #[test]
    fn return_damage_per_channel_and_res_cap_346() {
        // 1-element hit: flat 20 once.
        assert_eq!(calc_return_damage_mitigated(20, 0, &[100], 0, 100), 20);
        // 2-element hit: flat 20 once per non-zero channel => 40.
        assert_eq!(calc_return_damage_mitigated(20, 0, &[100, 50], 0, 100), 40);
        // Zero channels do not trigger return.
        assert_eq!(calc_return_damage_mitigated(20, 0, &[100, 0, 50, 0], 0, 100), 40);
        // Percent + flat per channel, with returnres_p capped at 95%.
        assert_eq!(calc_return_damage_mitigated(20, 10, &[100], 50, 100), 15);
        assert_eq!(calc_return_damage_mitigated(20, 10, &[100], 120, 100), 1); // (30 * 5) / 100 = 1
        assert_eq!(calc_return_damage_mitigated(100, 0, &[100], 120, 100), 5); // capped at 95%
        // PK rate applies per channel after returnres_p.
        assert_eq!(calc_return_damage_mitigated(100, 0, &[50, 50], 0, 30), 60);
    }

    #[test]
    fn fatally_strike_uses_res_346() {
        assert_eq!(apply_fatally_strike(400, 100, 0, 1), 100);
        assert_eq!(apply_fatally_strike(400, 100, 40, 1), 60);
        assert_eq!(apply_fatally_strike(400, 100, 100, 1), 0);
        assert_eq!(apply_fatally_strike(400, 100, 120, 1), 0);
    }

    #[test]
    fn knockback_stops_before_obstacle_346() {
        // Obstacle grid for region (0, 0) in world 53.
        let mut obs: Obstacles = Box::new([0u8; 512]);
        let start_x = 100;
        let start_y = 100;
        let atk_x = 60;
        let atk_y = 100;
        // Block the cell around x = 132 (32 px ahead of start_x).
        let (_, block_cell, _, _) = jx_data::locate_with_offset(132, start_y);
        obs[block_cell] = 1;
        let mut map = HashMap::new();
        map.insert((53, 0, 0), obs);
        let (nx, ny) = knockback_pos(start_x, start_y, atk_x, atk_y, 64, 53, &map);
        assert_eq!(ny, start_y);
        assert!(nx >= start_x && nx < 132, "knockback must stop before obstacle: nx={nx}");
        // Without obstacles, full distance 64.
        let empty = HashMap::new();
        let (fx, fy) = knockback_pos(start_x, start_y, atk_x, atk_y, 64, 53, &empty);
        assert_eq!((fx, fy), (164, 100));
    }

    #[test]
    fn dynamic_magic_shield_formula_and_pve_350() {
        use crate::item::{ItemInstance, MagicLine};
        use crate::player::{AuraStateBonus, CharacterStats, EvaluatedSkillDamage, PlayerTables, SkillElement};
        use std::sync::atomic::AtomicU32;

        // Pure formula checks for lv 1 (50), lv 10 (230), lv 20 (550).
        for (shield, want_single) in [(50, 950), (230, 770), (550, 450)] {
            assert_eq!(apply_dynamic_magic_shield(1000, shield, 1000), want_single);
            let p = apply_dynamic_magic_shield(600, shield, 1000);
            let l = apply_dynamic_magic_shield(400, shield, 1000);
            assert_eq!(p + l, want_single);
        }
        assert_eq!(apply_dynamic_magic_shield(300, 550, 300), 1);
        assert_eq!(apply_dynamic_magic_shield(100, 550, 300), 1);
        assert_eq!(apply_dynamic_magic_shield(200, 550, 300), 1);
        assert_eq!(apply_dynamic_magic_shield(100, 0, 100), 100);

        let root = jx_data::DataRoot::open(std::env::temp_dir()).unwrap();
        let tables = PlayerTables::load(&root);
        let make_role = |shield: i32, extra_lines: Vec<MagicLine>| {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.life_max = 5000;
            stats.life = 5000;
            stats.fight_state = 1;
            if shield > 0 {
                stats.passive_bonuses.push((
                    630,
                    1,
                    AuraStateBonus {
                        dynamic_magic_shield: shield,
                        ..Default::default()
                    },
                ));
            }
            if !extra_lines.is_empty() {
                stats.equipped[0] = Some(ItemInstance {
                    uid: 1,
                    name: "TestEquip".into(),
                    genre: 0,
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
                    quality: 1,
                    price: 0,
                    base_price: 0,
                    icon: String::new(),
                    obj_idx: 0,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    attack_rating_pct: 0,
                    durability: 100,
                    max_durability: 100,
                    width: 1,
                    height: 1,
                    grid_x: 0,
                    grid_y: 0,
                    grid_tab: 0,
                    gold_id: 0,
                    ma_levels: [0; 6],
                    gold_set_id: 0,
                    gold_set_total: 0,
                    magic_level_sum: 0,
                    magic: extra_lines,
                    magic_times: Vec::new(),
                });
            }
            crate::listen::Role {
                name: "Kunlun".into(),
                world: 53,
                x: 100,
                y: 100,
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
                status: CombatStatus::default(),
                last_move_at: None,
                last_attack_at: None,
                last_chat_tick: None,
                pk_switch_at: None,
                revenge: None,
                dir: 0,
                last_pushed_sflags: 0,
                team_id: 0,
            }
        };
        let mut ground = Vec::new();
        let next_uid = AtomicU32::new(1);
        let leaders = HashMap::new();

        // Single-element and two-element hits at lv 1 (50), 10 (230), 20 (550).
        let (base_rphy, _, base_rlight, _, base_rpois) = make_role(0, vec![]).stats.resistances(&tables);
        for shield in [50, 230, 550] {
            let mut r1 = make_role(shield, vec![]);
            let single = EvaluatedSkillDamage {
                phys_dmg: 1000,
                ..Default::default()
            };
            let want_single = (1000 - shield) * (100 - base_rphy) / 100;
            apply_npc_skill_hit_to_player(
                100, 1, 0, 1000, None, "kl", &mut r1, &tables, &mut ground, &next_uid, &leaders, &single, false, false, 1,
            );
            assert_eq!(5000 - r1.stats.life, want_single, "PvE single shield={shield}");

            // Shield is NOT consumed across consecutive hits.
            apply_npc_skill_hit_to_player(
                120, 1, 0, 1000, None, "kl", &mut r1, &tables, &mut ground, &next_uid, &leaders, &single, false, false, 2,
            );
            assert_eq!(5000 - r1.stats.life, want_single * 2, "PvE shield must persist");

            // Two-element hit with +50% phys resist (attr 104) proves shield runs BEFORE resistance.
            let mut r2 = make_role(shield, vec![MagicLine { attr_id: 104, val: 50, param3: 0 }]);
            let (r2_phy, _, r2_light, ..) = r2.stats.resistances(&tables);
            let p_after_shield = 600 - shield * 600 / 1000;
            let l_after_shield = 400 - shield * 400 / 1000;
            let want_two_with_res = p_after_shield * (100 - r2_phy) / 100 + l_after_shield * (100 - r2_light) / 100;
            let two = EvaluatedSkillDamage {
                phys_dmg: 600,
                elem_dmg: 400,
                elem: Some(SkillElement::Light),
                ..Default::default()
            };
            apply_npc_skill_hit_to_player(
                100, 1, 0, 1000, None, "kl", &mut r2, &tables, &mut ground, &next_uid, &leaders, &two, false, false, 1,
            );
            assert_eq!(5000 - r2.stats.life, want_two_with_res, "PvE two-elem shield={shield}");
        }

        // Below-shield hits leave 1 point (before resist) for each non-poison channel.
        let mut r_low1 = make_role(550, vec![]);
        let low_single = EvaluatedSkillDamage { phys_dmg: 300, ..Default::default() };
        apply_npc_skill_hit_to_player(
            100, 1, 0, 1000, None, "kl", &mut r_low1, &tables, &mut ground, &next_uid, &leaders, &low_single, false, false, 1,
        );
        assert_eq!(5000 - r_low1.stats.life, (1 * (100 - base_rphy) / 100).max(1));

        let mut r_low2 = make_role(550, vec![]);
        let low_two = EvaluatedSkillDamage {
            phys_dmg: 100,
            elem_dmg: 200,
            elem: Some(SkillElement::Light),
            ..Default::default()
        };
        apply_npc_skill_hit_to_player(
            100, 1, 0, 1000, None, "kl", &mut r_low2, &tables, &mut ground, &next_uid, &leaders, &low_two, false, false, 1,
        );
        assert_eq!(
            5000 - r_low2.stats.life,
            (1 * (100 - base_rphy) / 100).max(1) + (1 * (100 - base_rlight) / 100).max(1)
        );

        // Poison channel is excluded from total_non_poison and is NOT reduced by dynamic shield.
        let mut r_pois = make_role(230, vec![]);
        let with_poison = EvaluatedSkillDamage {
            phys_dmg: 600,
            elem_dmg: 400,
            elem: Some(SkillElement::Poison),
            ..Default::default()
        };
        apply_npc_skill_hit_to_player(
            100, 1, 0, 1000, None, "kl", &mut r_pois, &tables, &mut ground, &next_uid, &leaders, &with_poison, false, false, 1,
        );
        assert_eq!(
            5000 - r_pois.stats.life,
            370 * (100 - base_rphy) / 100 + 400 * (100 - base_rpois) / 100
        );
    }
}
