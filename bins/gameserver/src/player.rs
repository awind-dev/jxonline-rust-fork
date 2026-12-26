use std::collections::HashMap;

use jx_data::{DataRoot, IniFile, TabFile};
use jx_role::{faction_id_from_str, QuickPotionRef};

use crate::combat::damage_roll;
use crate::lua_vm::{eval_skill_script_attribs, eval_skill_script_attribs_ordered};
use crate::item::{
    accrues, equip_slots_for_detail, grid_can_place, grid_ensure_all_placed, grid_find_first_fit, plan_exchange,
    grid_free_cells, ItemCatalog, ItemInstance, PotionTemplate, ACTIVATED_BY, BAG_GRID_H,
    BAG_GRID_W, BAG_TABS, EQUIP_SLOT_COUNT, ITEM_GENRE_EQUIP, ITEM_GENRE_MAGIC,
    ITEM_GENRE_MEDICINE, ITEM_GENRE_TOWNPORTAL, POTION_MAX_STACK,
    STORE_BOX_GRID_H, STORE_BOX_GRID_W, STORE_BOX_TABS,
};

#[derive(Clone, Debug)]
pub struct SeriesGrowth {
    pub life_per_level: i32,
    pub stamina_male_per_level: i32,
    pub stamina_female_per_level: i32,
    pub mana_per_level: i32,
    pub life_per_vitality: i32,
    pub stamina_per_vitality: i32,
    pub mana_per_energy: i32,
    pub fire_res: i32,
    pub cold_res: i32,
    pub poison_res: i32,
    pub light_res: i32,
    pub physics_res: i32,
}

impl Default for SeriesGrowth {
    fn default() -> Self {
        // Wood (木系) defaults from SHXT 2006 level_add.txt
        Self {
            life_per_level: 3,
            stamina_male_per_level: 9,
            stamina_female_per_level: 8,
            mana_per_level: 2,
            life_per_vitality: 5,
            stamina_per_vitality: 0,
            mana_per_energy: 3,
            fire_res: 0,
            cold_res: 0,
            poison_res: 0,
            light_res: 25,
            physics_res: -15,
        }
    }
}

impl SeriesGrowth {
    /// Base resistance `[phys, cold, light, fire, poison]` at `level` (`KPlayer::SetBaseResistData` `0x080c5210`).
    pub fn base_resistances(&self, level: i32) -> [i32; 5] {
        [self.physics_res, self.cold_res, self.light_res, self.fire_res, self.poison_res]
            .map(|per_100_levels| resist_at_level(per_100_levels, level))
    }
}

/// `KLevelAdd::GetFireResist` (`0x080db5a0`) and its four siblings: `table * level / 100`, rounded toward zero.
/// A negative value stops falling at level 120, and a level outside `1..=200` gives 0.
fn resist_at_level(per_100_levels: i32, level: i32) -> i32 {
    if !(1..=MAX_LEVEL).contains(&level) {
        return 0;
    }
    let level = if per_100_levels < 0 { level.min(120) } else { level };
    per_100_levels * level / 100
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct AttackRatingSnapshot {
    pub base: i64,
    pub percent: i64,
}

impl AttackRatingSnapshot {
    pub fn with_skill(self, skill_pct: i32) -> i32 {
        let multiplier = (100 + self.percent + i64::from(skill_pct)).max(0);
        (i128::from(self.base.max(0)) * i128::from(multiplier) / 100)
            .min(i128::from(i32::MAX)) as i32
    }
}

#[cfg(test)]
#[test]
fn issue282_attack_rating_rounds_down_and_clamps() {
    let rating = AttackRatingSnapshot { base: 103, percent: 10 };
    assert_eq!(rating.with_skill(3), 116);
    assert_eq!(rating.with_skill(-120), 0);
    assert_eq!(AttackRatingSnapshot { base: i64::from(i32::MAX), percent: 10 }.with_skill(i32::MAX), i32::MAX);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkillElement {
    Cold,
    Poison,
    Light,
    Fire,
}

/// `KNpc::ReceiveDamage` (`0x080a2308`) rolls `g_Random(100) < 0x3c` (60%)
/// before calling `KSkillList::AddSkillExp` (`0x080fdd60`).
pub fn roll_skill_exp_gain(seed: u64) -> bool {
    let mut x = seed ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    (x % 100) < 60
}

/// Tang Men (Đường Môn) traps: missiles that lie on the ground until a monster comes.
pub fn is_trap_skill(skill_id: u16) -> bool {
    matches!(skill_id, 303 | 343 | 345 | 347 | 349 | 351)
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct SkillDef {
    pub id: u16,
    pub req_level: i32,
    pub max_level: i32,
    pub attack_radius: i32,
    pub eqt_limit: i32,
    pub horse_limit: i32,
    pub skill_style: i32,
    pub missles_form: i32,
    pub child_skill_id: i32,
    /// `BaseSkill != 0` (`KSkill::CastZone` `0x08107340`) and `ChildSkillId` exists in `Missles.txt`.
    pub has_missile: bool,
    pub child_skill_level: i32,
    pub child_skill_num: i32,
    pub missle_dmg_range: i32,
    pub missle_collid_range: i32,
    pub missle_dmg_interval: u32,
    pub missle_is_range_dmg: bool,
    pub missle_col_vanish: bool,
    pub missle_col_follow_target: bool,
    pub missle_auto_explode: bool,
    pub missle_move_kind: i32,
    pub missle_speed: i32,
    pub missle_life_time: i32,
    /// `MissleHeight` in `Missles.txt` (`KMissle` keeps it as `<< 10`).
    pub missle_height: i32,
    /// `Zspeed` in `Missles.txt` (1/1024 px per frame).
    pub missle_z_speed: i32,
    pub missle_z_acc: i32,
    pub msls_generate: i32,
    pub msls_generate_data: i32,
    pub wait_time: i32,
    pub client_send: bool,
    pub max_times: i32,
    pub stop_when_move: i32,
    pub by_missle: bool,
    pub event_skill_level: i32,
    pub start_event: bool,
    pub start_skill_id: u16,
    pub fly_event: bool,
    pub fly_skill_id: u16,
    pub fly_event_time: i32,
    pub collide_event: bool,
    pub collide_skill_id: u16,
    pub vanished_event: bool,
    pub vanished_skill_id: u16,
    pub param1: i32,
    pub param2: i32,
    pub is_physical: bool,
    pub is_melee: bool,
    pub is_use_ar: bool,
    pub time_per_cast: i32,
    pub time_per_cast_on_horse: i32,
    pub state_special_id: u16,
    pub is_aura: bool,
    pub is_exp_skill: bool,
    /// `Skills.txt` `SkillCostType`: `0` = Mana, `1` = Stamina, `2` = Life (`KNpc::Cost` `0x080903f0`).
    pub skill_cost_type: u8,
    /// `Skills.txt` `CostValue` (`KSkill::GetSkillCost` `0x08107e70`).
    pub cost_value: i32,
    pub target_self: bool,
    pub target_ally: bool,
    pub target_enemy: bool,
    /// `Skills.txt` `TargetOther`: allows neutral (`relation_none`) targets when `TargetAlly` is set.
    pub target_other: bool,
    /// `Skills.txt` `TargetOnly`: forbids coordinate casts unless `TargetSelf` rewrites target to self.
    pub target_only: bool,
    /// `Skills.txt` `TargetNoNpc`: forbids targeting non-player NPCs (`m_Kind != 1`).
    pub target_no_npc: bool,
    /// `Skills.txt` `Series`: `-1` = no element, `0..=4` = Kim/Mộc/Thủy/Hỏa/Thổ.
    pub series: i32,
    /// `Skills.txt` `DoHurt` (default 100 when empty; overridden by Lua `skill_dohurt`).
    pub do_hurt: i32,
    pub lvl_set_script: String,
    pub level_up_script: String,
    pub lvl_settings: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillRelation {
    Self_,
    Ally,
    Enemy,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillTarget {
    Coord,
    Entity {
        is_player: bool,
        is_dialoger: bool,
        relation: SkillRelation,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissleEventKind {
    Start,
    Fly,
    Collide,
    Vanish,
}

/// Evaluated target curse/debuff (`MisslesForm == 6`, `TargetEnemy == 1`, `StateSpecialId > 0`),
/// e.g. Vạn Độc Thực Tâm (73), Xuyên Tâm Độc Thích (72), Xích Diệm Thực Thiên (70), Đoạn Cân Hủ Cốt (390).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvaluatedCurse {
    pub skill_id: u16,
    pub level: i32,
    pub state_special_id: u16,
    pub duration_frames: u64,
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvaluatedSkillDamage {
    pub phys_dmg: i32,
    pub elem_dmg: i32,
    pub elem: Option<SkillElement>,
    pub poison_dmg: i32,
    pub poison_ticks: u8,
    pub poison_interval: u64,
    pub slow_frames: u64,
    pub stun_frames: u64,
    pub is_outer: bool,
    /// True when the active skill itself has `colddamage_v` with `nValue[0] > 0` (`KNpc::CalcColdAttribDamage` `0x08092810`).
    pub has_skill_cold: bool,
    /// Passive `coldenhance_p` already folded into `slow_frames` (`KNpcAttribModify::ColdEnhanceP` `0x080adbc0`).
    pub cold_enh: i32,
    /// Max slow duration computed from passive `addcolddamage_v` (`KNpcAttribModify::AddColdDamageV` `0x080ae930`).
    pub add_cold_time: u64,
    /// `magic_ignoredefense_p` from the skill data (`KSkills.cpp` damage attrib slot 1); not an equipment attribute in Minh Phụng.
    pub ignore_def: i32,
    /// Equipment elemental damage (attrs 122..125) snapshotted at cast time (`KNpc::AppendSkillEffect`, physical skills only).
    pub eq_fire: i32,
    pub fire_enh: i32,
    /// Skill's own `firedamage_v` max (after `synergy_pct`), used by `CalcFireAttribDamage` (`0x08092c10`).
    pub fire_max: i32,
    pub eq_cold: i32,
    pub eq_light: i32,
    pub eq_poison: i32,
    /// `magic_poisonenhance_p`: shortens the poison tick interval by this percent (`KNpc::AppendSkillEffect`).
    pub poison_enh: i32,
    /// Skill `deadlystrike_p` + passive `deadlystrikeenhance_p`. Equipment `146` is added at hit time.
    pub deadly_pct: i32,
    /// Skill `steallife_p`. Equipment `136` is added at hit time.
    pub steal_life: i32,
    /// Skill `stealmana_p`. Equipment `137` is added at hit time.
    pub steal_mana: i32,
    /// `Skills.txt` `Series` (`0..=4` = Kim/Mộc/Thủy/Hỏa/Thổ, `-1` = none).
    pub series: i32,
    /// `seriesdamage_p` from skill Lua script (five-element counter resistance reduction).
    pub series_damage_p: i32,
    /// Stun chance: skill `stun_p` plus equipment `72`/`147`. `stun_frames` is the time.
    pub stun_pct: i32,
    /// Skill `attackrating_p`: percent of the base attack rating, for this skill only.
    pub ar_pct: i32,
    /// `lightingenhance_p` of the passive skills. Equipment `163` is added at cast time.
    pub light_enh: i32,
    /// Distance from the rolled lightning damage of the skill to its maximum.
    pub light_gap: i32,
    /// Equipment `69`/`145` (`magic_knockback*_p`) snapshotted at cast time.
    pub knockback_pct: i32,
    /// Skill `fatallystrike_p` plus equipment `152` (`magic_fatallystrikeenhance_p`) snapshotted at cast time.
    pub fatally_strike_pct: i32,
    /// Stagger gate chance `nDoHurt` (`0..=100`): `Skills.txt` `DoHurt` or Lua `skill_dohurt`.
    pub do_hurt: i32,
    /// Per-element split of `elem_dmg`: `[phys, cold, fire, light, poison]`.
    /// When all zeros, callers fall back to `(elem_dmg, elem)`.
    pub elem_channels: [i32; 5],
}

/// Authentic JX1 five-element counter check (`0x0808b420`):
/// 0=Kim, 1=Mộc, 2=Thủy, 3=Hỏa, 4=Thổ (Kim→Mộc→Thổ→Thủy→Hỏa→Kim).
pub fn series_counters(attacker: i32, defender: i32) -> bool {
    matches!((attacker, defender), (0, 1) | (1, 4) | (4, 2) | (2, 3) | (3, 0))
}

/// `KNpcAttribModify::MixPoisonDamage`: returns mixed `(damage, total_time, interval)`.
pub fn mix_poison(d1: u64, t1: u64, c1: u64, d2: u64, t2: u64, c2: u64) -> (u64, u64, u64) {
    if c1 == 0 || d1 == 0 {
        return (d2, t2, c2);
    }
    if c2 == 0 || d2 == 0 {
        return (d1, t1, c1);
    }
    let d = ((c1 + c2) * d1 / c1 + (c1 + c2) * d2 / c2) / 2;
    let t = (t1 * d1 * c2 + t2 * d2 * c1) / (d1 * c2 + d2 * c1);
    (d, t, ((c1 + c2) / 2).max(1))
}

/// Authentic VLTK 1 `EqtLimit` weapon requirement labels (`detail * 100 + particular`).
pub fn weapon_limit_name(eqt_limit: i32) -> Option<&'static str> {
    match eqt_limit {
        -2 => None,
        -1 => Some("Tay không (Tháo vũ khí)"),
        0 => Some("Kiếm"),
        1 => Some("Đao"),
        2 => Some("Côn / Bổng"),
        3 => Some("Thương"),
        4 => Some("Chùy"),
        5 => Some("Song Đao"),
        100 => Some("Phi Tiêu"),
        101 => Some("Phi Đao"),
        102 => Some("Tụ Tiễn (Nỏ)"),
        _ => None,
    }
}

/// `KNpcAttribModify::AddColdDamageV` (`0x080ae930`):
/// `nColdTime = min((v / 10) * 4 + 10, 54)` when `v >= 1`, else `0`.
pub fn cold_time_from_add_cold_damage_v(v: i32) -> u64 {
    if v < 1 {
        0
    } else {
        ((v / 10) * 4 + 10).min(54) as u64
    }
}

/// Mirrors `KSkill::AddMagicAttribute` (`re/dump/src/KSkill.c:776-783`) for the shared
/// `m_DamageAttribs[2]` slot: within a single skill/passive source, `physicsdamage_v` (`0x3b`)
/// and `physicsenhance_p` (`0x41`) overwrite each other in `LvlSetting1..N` order (last-write-wins).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PhysicalSlot {
    #[default]
    None,
    Flat((i32, i32, i32)),
    Percent(i32),
}

/// Separated physical damage sources accumulated from the active skill and each passive (`#274`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PhysicalSkillDamage {
    flat: Option<(i32, i32, i32)>,
    percent: i32,
    weapon_percent: i32,
}

impl PhysicalSkillDamage {
    fn add_source(&mut self, ordered: &[(String, (i32, i32, i32))], weapon_code: Option<i32>) {
        let mut slot = PhysicalSlot::None;
        for (key, (v1, v2, v3)) in ordered {
            match key.as_str() {
                "physicsdamage_v" => slot = PhysicalSlot::Flat((*v1, *v2, *v3)),
                "physicsenhance_p" => slot = PhysicalSlot::Percent(*v1),
                "addphysicsdamage_p" => {
                    if weapon_code.is_none_or(|wc| weapon_matches_add_physics_damage_p(*v3, wc)) {
                        self.weapon_percent += *v1;
                    }
                }
                _ => {}
            }
        }
        match slot {
            PhysicalSlot::None => {}
            PhysicalSlot::Flat((v1, v2, v3)) => {
                let entry = self.flat.get_or_insert((0, 0, 0));
                entry.0 += v1;
                if v2 > 0 && entry.1 == 0 {
                    entry.1 = v2;
                }
                if v3 > 0 && entry.2 == 0 {
                    entry.2 = v3;
                }
            }
            PhysicalSlot::Percent(pct) => {
                self.percent += pct;
            }
        }
    }
}

/// `KMissle::GetNpcSearcher` (`0x0808bb00`) + `KRegionSearcher::GetNextNpcRound` (`0x0810a4c0`):
/// Matches `KNpcAttribModify::AddPhysicsDamageP` (`0x080b18a0`):
/// checks `abs(param3)` against the equipped weapon code (`-1` unarmed, `detail * 100 + particular`).
pub fn weapon_matches_add_physics_damage_p(param3: i32, equipped_weapon_code: i32) -> bool {
    let v = param3.unsigned_abs() as i32;
    match v {
        0..=5 | 10 => equipped_weapon_code == v,
        6 => true,
        7 => equipped_weapon_code >= 100,
        8 => (0..=99).contains(&equipped_weapon_code),
        9 => equipped_weapon_code == -1 || equipped_weapon_code == 10,
        _ => true,
    }
}

/// circle radius is `nRange` cells (`dx*dx + dy*dy <= nRange*nRange`), where 1 cell = 32 scene px.
pub fn cell_range_to_scene_px(range_cells: i32) -> f64 {
    range_cells.max(0) as f64 * 32.0
}

impl SkillDef {
    pub fn check_weapon(&self, equipped_weapon_code: i32) -> Result<(), &'static str> {
        if self.eqt_limit == -2 || self.eqt_limit == equipped_weapon_code {
            Ok(())
        } else {
            Err(weapon_limit_name(self.eqt_limit).unwrap_or("Vũ khí môn phái"))
        }
    }

    pub fn check_horse(&self, on_horse: bool) -> Result<(), &'static str> {
        match self.horse_limit {
            0 => Ok(()),
            1 if !on_horse => Ok(()),
            1 => Err("Kỹ năng này không thể thi triển khi đang cưỡi ngựa! Hãy bấm [M] để xuống ngựa."),
            2 if on_horse => Ok(()),
            2 => Err("Kỹ năng này phải cưỡi ngựa mới thi triển được! Hãy bấm [M] để lên ngựa."),
            _ => Err("Trạng thái cưỡi ngựa không hợp lệ cho kỹ năng này."),
        }
    }

    /// Mirrors `KSkill::CanCastSkill` (`0x08101010`) target/coordinate/relation matrix.
    /// Returns the effective target (rewriting `Coord` to `Self_` when `target_self` is set).
    pub fn check_target(&self, target: SkillTarget) -> Result<SkillTarget, &'static str> {
        match target {
            SkillTarget::Coord => {
                if self.target_self {
                    Ok(SkillTarget::Entity {
                        is_player: true,
                        is_dialoger: false,
                        relation: SkillRelation::Self_,
                    })
                } else if self.target_only {
                    Err("target_only")
                } else {
                    Ok(SkillTarget::Coord)
                }
            }
            SkillTarget::Entity { is_player, is_dialoger, relation } => {
                if self.target_self && relation == SkillRelation::Self_ {
                    return Ok(target);
                }
                if self.target_no_npc && !is_player {
                    return Err("target_no_npc");
                }
                if self.target_enemy && relation == SkillRelation::Enemy {
                    return Ok(target);
                }
                if self.target_ally && !is_dialoger {
                    if relation == SkillRelation::Ally
                        || (self.target_self && relation == SkillRelation::Self_)
                        || (self.target_other && relation == SkillRelation::None)
                    {
                        return Ok(target);
                    }
                }
                Err("invalid_target")
            }
        }
    }

    /// Mirrors `KSkill::CanCastSkill` (`0x08101010`) range-check bitmask.
    pub fn checks_cast_range(&self, target_is_entity: bool) -> bool {
        match self.skill_style {
            0 => match self.missles_form {
                0 | 5 | 6 => true,
                1 | 2 => self.target_only && target_is_entity,
                3 => self.param1 == 1,
                _ => false,
            },
            2 | 4 => true,
            _ => false,
        }
    }

    pub fn is_passive(&self) -> bool {
        self.skill_style == 3
    }

    pub fn is_buff_or_heal(&self) -> bool {
        self.skill_style == 2 || self.is_aura || ((self.target_self || self.target_ally) && !self.target_enemy)
    }

    /// Target curse/debuff skill (bùa chú Ngũ Độc / Thiên Nhẫn / Côn Lôn):
    /// `SkillStyle == 0`, `MisslesForm == 6`, `TargetEnemy == 1`, `StateSpecialId > 0`.
    pub fn is_curse(&self) -> bool {
        self.skill_style == 0 && self.missles_form == 6 && self.target_enemy && self.state_special_id > 0
    }

    /// Evaluates curse duration (in 18 FPS frames) and stat modifiers from `LvlSetScript`.
    pub fn evaluate_curse(&self, root: &DataRoot, skill_id: u16, skill_lv: i32) -> EvaluatedCurse {
        let lv = skill_lv.max(1);
        let attrs = eval_skill_script_attribs(root, &self.lvl_set_script, &self.lvl_settings, lv);
        let mut out = EvaluatedCurse {
            skill_id,
            level: lv,
            state_special_id: self.state_special_id,
            duration_frames: 0,
            ..Default::default()
        };
        for (k, (v1, v2, _v3)) in &attrs {
            if *v2 > 0 {
                out.duration_frames = out.duration_frames.max(*v2 as u64);
            }
            match k.as_str() {
                "poisontimereduce_p" => out.poison_time_reduce_p += *v1,
                "freezetimereduce_p" => out.freeze_time_reduce_p += *v1,
                "stuntimereduce_p" => out.stun_time_reduce_p += *v1,
                "poisonres_p" => out.poison_res_p += *v1,
                "fireres_p" => out.fire_res_p += *v1,
                "coldres_p" => out.cold_res_p += *v1,
                "lightingres_p" => out.light_res_p += *v1,
                "physicsres_p" => out.phys_res_p += *v1,
                "allres_p" => out.all_res_p += *v1,
                "adddefense_v" => out.def_add += *v1,
                "fastwalkrun_p" => out.walk_speed_p += *v1,
                "meleedamagereturn_p" => out.melee_return_p += *v1,
                "attackratingenhance_p" => out.ar_pct += *v1,
                "addphysicsdamage_p" => out.phys_dmg_p += *v1,
                "fasthitrecover_v" => out.hit_recover_v += *v1,
                "lifereplenish_v" => out.life_replenish_v += *v1,
                "deadlystrikeenhance_p" => out.deadly_strike_p += *v1,
                "castspeed_v" => out.cast_speed_v += *v1,
                "rangedamagereturn_p" => out.range_return_p += *v1,
                "manareplenish_v" => out.mana_replenish_v += *v1,
                _ => {}
            }
        }
        if out.duration_frames == 0 {
            out.duration_frames = 18 * 30;
        }
        out
    }

    /// Extra run speed (`skill_param1_v`) for `MisslesForm == 11` (`KNpc::DoRunAttack` `0x0809b9c0`).
    /// For skill 40 (Đoạn Hồn Thích): 4 at lv 1, 12 at lv 5, 24 at lv 20.
    pub fn run_attack_speed_bonus(&self, root: &DataRoot, skill_lv: i32) -> i32 {
        let lv = skill_lv.max(1);
        eval_skill_script_attribs(root, &self.lvl_set_script, &self.lvl_settings, lv)
            .get("skill_param1_v")
            .map(|(v1, _, _)| (*v1).max(0))
            .unwrap_or(0)
    }

    /// Area damage range in grid cells. Zero disables direct splash.
    pub fn aoe_cells(&self) -> i32 {
        if self.is_passive() || self.is_buff_or_heal() {
            return 0;
        }
        if self.missle_dmg_range > 1 || self.missle_is_range_dmg {
            self.missle_dmg_range.max(1)
        } else {
            0
        }
    }

    pub fn is_stationary_area_missile(&self) -> bool {
        self.missle_move_kind == 0
            && self.missle_life_time > 0
            && matches!(self.missles_form, 0 | 5 | 6)
            && (self.missle_is_range_dmg || self.missle_auto_explode)
    }

    /// Total waiting ticks between consecutive steps of `DoManyAttack` (`0x0809bb10`):
    /// `GetMissleGenerateTime(step).max(1)`.
    pub fn melee_step_frames(&self, step: usize, seed: u64) -> u32 {
        self.missle_generate_time(step, seed).max(1)
    }

    /// For `SkillStyle == 1` melee skills (`KNpc::CastMeleeSkill` `0x0809bfa0`),
    /// `ChildSkillId` is a child skill in `Skills.txt`, never a row in `Missles.txt`.
    pub fn melee_child_skill<'a>(&self, tables: &'a PlayerTables) -> Option<&'a SkillDef> {
        if self.skill_style != 1 || self.child_skill_id <= 0 {
            return None;
        }
        let child = tables.skill_def(self.child_skill_id as u16)?;
        (child.skill_style == 0).then_some(child)
    }

    /// Returns `true` when this skill spawns authoritative server missiles:
    /// `KSkill::Cast` (`0x08105b70`) requires `m_eSkillStyle == SKILL_SS_Missles` (`0`),
    /// `KSkill::CastZone` (`0x08107340`) requires `m_bBaseSkill != 0` and a valid missile row.
    /// Buffs, heals, passives, and curses keep their own dispatch paths.
    pub fn uses_server_missiles(&self) -> bool {
        self.skill_style == 0
            && self.has_missile
            && !self.client_send
            && !self.is_buff_or_heal()
            && !self.is_curse()
    }

    /// Flight time in 18 FPS ticks for ranged/thrown projectiles, matching client
    /// `spawn_skill_visuals` (`(dist / (speed.max(12) * 18)).clamp(min_dur, 0.85)`).
    /// Returns `0` for melee or stationary/instant skills.
    pub fn projectile_flight_frames(&self, skill_id: u16, dist: f64) -> u64 {
        if self.missle_move_kind == 0 || self.missle_speed <= 0 {
            return 0;
        }
        if self.is_melee && skill_id != 2 && self.attack_radius <= 120 {
            return 0;
        }
        let speed_per_sec = (self.missle_speed.max(12) as f64) * 18.0;
        let min_dur = if self.missle_move_kind == 7 { 0.34 } else { 0.14 };
        let secs = (dist.max(1.0) / speed_per_sec).clamp(min_dur, 0.85);
        (secs * 18.0).round().max(1.0) as u64
    }

    /// Mirrors `KSkill::GetMissleGenerateTime(int nNo)` (`KSkills.cpp:2178-2218`).
    /// Returns the delay in 18 FPS ticks before missile `idx` starts moving/colliding.
    pub fn missle_generate_time(&self, idx: usize, seed: u64) -> u32 {
        let wait = self.wait_time.max(0) as u32;
        let gen_data = self.msls_generate_data.max(0) as u32;
        let rand_val = |salt: u64, limit: u32| -> u32 {
            if limit == 0 {
                0
            } else {
                let mut x = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                x ^= x >> 30;
                x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                x ^= x >> 27;
                (x as u32) % limit
            }
        };
        match self.msls_generate {
            // SKILL_MGS_SAMETIME
            1 => wait + gen_data,
            // SKILL_MGS_ORDER
            2 => wait + (idx as u32) * gen_data,
            // SKILL_MGS_RANDONORDER
            3 => {
                let base = wait + (idx as u32) * gen_data;
                if gen_data == 0 {
                    base
                } else if rand_val(idx as u64 ^ 1, 2) == 1 {
                    base + rand_val(idx as u64 ^ 2, gen_data)
                } else {
                    base.saturating_sub(rand_val(idx as u64 ^ 3, (gen_data / 2).max(1)))
                }
            }
            // SKILL_MGS_RANDONSAME
            4 => wait + rand_val(idx as u64 ^ 4, gen_data),
            // SKILL_MGS_CENTEREXTENDLINE
            5 => {
                if self.child_skill_num <= 1 {
                    wait
                } else {
                    let center = (self.child_skill_num / 2) as isize;
                    let dist = (idx as isize - center).unsigned_abs() as u32;
                    wait + dist * gen_data
                }
            }
            // SKILL_MGS_NULL (0) and any unknown style
            _ => wait,
        }
    }

    /// Mirrors `KSkill::OnMissleEvent` (`0x081057e0` in `jx_linux_y`, 6.0 Bạch Kim).
    /// - When `EventSkillLevel == -1`, inherits `parent_lv` (`this->m_ulLevel`).
    /// - `StartEvent` (`usEvent == 1`) returns `None` in `jx_linux_y::OnMissleEvent`.
    pub fn event_skill_for(&self, kind: MissleEventKind, parent_lv: i32) -> Option<(u16, i32)> {
        let lv = if self.event_skill_level == -1 {
            parent_lv
        } else {
            self.event_skill_level
        };
        if !(1..64).contains(&lv) {
            return None;
        }
        let sid = match kind {
            MissleEventKind::Start => return None,
            MissleEventKind::Fly if self.fly_event && self.fly_skill_id > 0 => self.fly_skill_id,
            MissleEventKind::Collide if self.collide_event && self.collide_skill_id > 0 => self.collide_skill_id,
            MissleEventKind::Vanish if self.vanished_event && self.vanished_skill_id > 0 => self.vanished_skill_id,
            _ => return None,
        };
        Some((sid, lv))
    }

    /// Mirrors `KSkill::OnStartEvent` (`0x08107780` in `jx_linux_y`, 6.0 Bạch Kim).
    /// Called at the end of `CastMissles` (`0x081039e0`) — separate from `OnMissleEvent`
    /// (`0x081057e0`) — with the parent's launcher and target parameters.
    /// When `EventSkillLevel == -1`, inherits `parent_lv` (`this->m_ulLevel`).
    pub fn start_event_skill_for(&self, parent_lv: i32) -> Option<(u16, i32)> {
        if !self.start_event || self.start_skill_id == 0 || usize::from(self.start_skill_id) >= 2000 {
            return None;
        }
        let lv = if self.event_skill_level == -1 {
            parent_lv
        } else {
            self.event_skill_level
        };
        if !(1..64).contains(&lv) {
            return None;
        }
        Some((self.start_skill_id, lv))
    }

    pub fn mana_cost(&self, level: i32) -> i32 {
        let lv = level.max(1);
        if self.req_level >= 150 {
            28 + lv
        } else if self.req_level >= 120 {
            22 + lv
        } else if self.req_level >= 80 {
            16 + lv / 2
        } else if self.req_level >= 50 {
            10 + lv / 2
        } else if self.req_level >= 20 {
            6 + lv / 3
        } else {
            4
        }
    }

    /// Returns a cloned `SkillDef` with per-level Lua overrides applied
    /// (`LoadSkillLevelData` `0x08102b70` / `AddMagicAttribute` `0x081023e0`).
    pub fn resolved_at_level(&self, root: &DataRoot, level: i32) -> SkillDef {
        let mut out = self.clone();
        if self.lvl_set_script.is_empty() || self.lvl_settings.is_empty() {
            return out;
        }
        let attrs = eval_skill_script_attribs(root, &self.lvl_set_script, &self.lvl_settings, level.max(1));
        if let Some(&(v1, _, _)) = attrs.get("skill_misslenum_v") {
            if v1 > 0 {
                out.child_skill_num = v1;
            }
        }
        if let Some(&(v1, _, _)) = attrs.get("skill_misslesform_v") {
            out.missles_form = v1;
        }
        if let Some(&(v1, _, _)) = attrs.get("missle_speed_v") {
            if v1 > 0 {
                out.missle_speed = v1;
            }
        }
        if let Some(&(v1, _, _)) = attrs.get("missle_lifetime_v") {
            if v1 > 0 {
                out.missle_life_time = v1;
            }
        }
        if let Some(&(v1, _, _)) = attrs.get("skill_param1_v") {
            out.param1 = v1;
        }
        if let Some(&(v1, _, _)) = attrs.get("skill_param2_v") {
            out.param2 = v1;
        }
        if let Some(&(v1, _, v3)) = attrs.get("skill_startevent") {
            out.start_event = v1 > 0;
            out.start_skill_id = v3.max(0) as u16;
        }
        if let Some(&(v1, _, _)) = attrs.get("skill_attackradius") {
            if v1 > 0 {
                out.attack_radius = v1;
            }
        }
        if let Some(&(v1, _, _)) = attrs.get("skill_eventskilllevel") {
            if v1 != 0 {
                out.event_skill_level = v1;
            }
        }
        if let Some(&(v1, _, v3)) = attrs.get("skill_collideevent") {
            out.collide_event = v1 != 0;
            if v3 > 0 {
                out.collide_skill_id = v3 as u16;
            }
        }
        if let Some(&(v1, v2, v3)) = attrs.get("skill_flyevent") {
            out.fly_event = v1 != 0;
            if v2 > 0 {
                out.fly_event_time = v2;
            }
            if v3 > 0 {
                out.fly_skill_id = v3 as u16;
            }
        }
        if let Some(&(v1, _, v3)) = attrs.get("skill_vanishedevent") {
            out.vanished_event = v1 != 0;
            if v3 > 0 {
                out.vanished_skill_id = v3 as u16;
            }
        }
        out
    }

    /// `(cost_type, cost)` from Lua `skill_costtype_v` / `skill_cost_v` when declared,
    /// falling back to `Skills.txt` `SkillCostType` / `CostValue` (`KSkill::GetSkillCost` `0x08107e70`,
    /// `KSkill::GetSkillCostType` `0x08107e80`, `KSkill::AddMagicAttribute` `0x081023e0`).
    /// Duplicate `LvlSetting` entries apply in order (last declaration wins).
    pub fn skill_cost_at_level(&self, root: &DataRoot, level: i32) -> (u8, i32) {
        let lv = level.max(1);
        let has_cost = self
            .lvl_settings
            .iter()
            .any(|(name, _)| name.trim().eq_ignore_ascii_case("skill_cost_v"));
        let has_type = self
            .lvl_settings
            .iter()
            .any(|(name, _)| name.trim().eq_ignore_ascii_case("skill_costtype_v"));
        if !has_cost && !has_type {
            return (self.skill_cost_type, self.cost_value);
        }
        let attrs = eval_skill_script_attribs(root, &self.lvl_set_script, &self.lvl_settings, lv);
        let cost_type = if has_type {
            attrs
                .get("skill_costtype_v")
                .map(|&(v1, _, _)| v1.clamp(0, u8::MAX as i32) as u8)
                .unwrap_or(self.skill_cost_type)
        } else {
            self.skill_cost_type
        };
        let cost = if has_cost {
            attrs
                .get("skill_cost_v")
                .map(|&(v1, _, _)| v1)
                .unwrap_or(self.cost_value)
        } else {
            self.cost_value
        };
        (cost_type, cost)
    }

    /// Skill cost value at `level` (delegates to `skill_cost_at_level`).
    pub fn mana_cost_at_level(&self, root: &DataRoot, level: i32) -> i32 {
        self.skill_cost_at_level(root, level).1
    }

    /// Practice EXP gain per hit from Lua `addskillexp1` (`v2`), defaulting to `1` per Bạch Kim 6.0.
    pub fn skill_exp_gain_at_level(&self, root: &DataRoot, level: i32) -> i64 {
        let lv = level.max(1);
        if self
            .lvl_settings
            .iter()
            .any(|(name, _)| name.trim().eq_ignore_ascii_case("addskillexp1"))
        {
            let attrs = eval_skill_script_attribs(root, &self.lvl_set_script, &self.lvl_settings, lv);
            if let Some(&(_v1, v2, _v3)) = attrs.get("addskillexp1") {
                if v2 > 0 {
                    return v2 as i64;
                }
            }
        }
        1
    }

    /// Required practice EXP for `level -> level + 1` from Lua `skill_skillexp_v`,
    /// falling back to `skill_exp_to_next(level)`.
    pub fn skill_exp_to_next_at_level(&self, root: &DataRoot, level: i32) -> i64 {
        if level <= 0 || level >= 20 {
            return 0;
        }
        if self
            .lvl_settings
            .iter()
            .any(|(name, _)| name.trim().eq_ignore_ascii_case("skill_skillexp_v"))
        {
            let attrs = eval_skill_script_attribs(root, &self.lvl_set_script, &self.lvl_settings, level);
            if let Some(&(v1, _, _)) = attrs.get("skill_skillexp_v") {
                if v1 > 0 {
                    return v1 as i64;
                }
            }
        }
        skill_exp_to_next(level)
    }

    pub fn is_outer_attack(&self) -> bool {
        self.is_physical
    }

    pub fn has_physics_enhance_attr(&self, attrs: &HashMap<String, (i32, i32, i32)>) -> bool {
        self.is_physical
            || attrs
                .get("physicsenhance_p")
                .is_some_and(|(v1, _, _)| *v1 != 0)
    }

    fn roll_triple(triple: (i32, i32, i32), seed: u64) -> i32 {
        let (v1, _v2, v3) = triple;
        if v3 > v1 {
            damage_roll(v1, v3, seed)
        } else {
            v1
        }
    }

    fn detect_element_from_attrs(
        attrs: &HashMap<String, (i32, i32, i32)>,
        _skill_id: u16,
    ) -> Option<SkillElement> {
        let has_nonzero = |key: &str| {
            attrs
                .get(key)
                .is_some_and(|(v1, _, v3)| *v1 != 0 || *v3 != 0)
        };
        if has_nonzero("poisondamage_v") || has_nonzero("addpoisondamage_v") || has_nonzero("addpoisonmagic_v") {
            return Some(SkillElement::Poison);
        }
        if has_nonzero("colddamage_v") || has_nonzero("addcolddamage_v") || has_nonzero("addcoldmagic_v") {
            return Some(SkillElement::Cold);
        }
        if has_nonzero("firedamage_v") || has_nonzero("addfiredamage_v") || has_nonzero("addfiremagic_v") {
            return Some(SkillElement::Fire);
        }
        if has_nonzero("lightingdamage_v") || has_nonzero("addlightingdamage_v") || has_nonzero("addlightingmagic_v") {
            return Some(SkillElement::Light);
        }
        None
    }

    pub fn evaluate_skill_damage(
        root: &DataRoot,
        sdef: Option<&SkillDef>,
        skill_id: u16,
        base_dmg: i32,
        skill_lv: i32,
        seed: u64,
    ) -> EvaluatedSkillDamage {
        Self::evaluate_skill_damage_with_passives_and_energy(
            root, None, &[], sdef, skill_id, base_dmg, skill_lv, 0, seed,
        )
    }

    /// Evaluates Bạch Kim 6.0-aligned outer vs inner skill damage from `Skills.txt` + `GetSkillLevelData`,
    /// combining any learned passive/support skills (`skill_style == 3` and `id != skill_id`)
    /// generically across all sects and elements (`Poison`, `Cold`, `Fire`, `Light`, `Physics`).
    pub fn evaluate_skill_damage_with_passives(
        root: &DataRoot,
        tables: Option<&PlayerTables>,
        learned_skills: &[PlayerSkill],
        sdef: Option<&SkillDef>,
        skill_id: u16,
        base_dmg: i32,
        skill_lv: i32,
        seed: u64,
    ) -> EvaluatedSkillDamage {
        Self::evaluate_skill_damage_with_passives_and_energy(
            root,
            tables,
            learned_skills,
            sdef,
            skill_id,
            base_dmg,
            skill_lv,
            0,
            seed,
        )
    }

    /// Evaluates skill damage with the caster's current Energy (`KPlayer::GetEngergyDamage`, `0x080bf2a0`).
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_skill_damage_with_passives_and_energy(
        root: &DataRoot,
        tables: Option<&PlayerTables>,
        learned_skills: &[PlayerSkill],
        sdef: Option<&SkillDef>,
        skill_id: u16,
        base_dmg: i32,
        skill_lv: i32,
        energy: i32,
        seed: u64,
    ) -> EvaluatedSkillDamage {
        Self::evaluate_skill_damage_with_passives_and_weapon(
            root,
            tables,
            learned_skills,
            sdef,
            skill_id,
            base_dmg,
            skill_lv,
            energy,
            None,
            seed,
        )
    }

    /// Evaluates skill damage with Energy and the caster's equipped weapon code (`-1` unarmed),
    /// filtering passive `addphysicsdamage_p` lines by param 3 per `AddPhysicsDamageP` (`0x080b18a0`)
    /// while keeping weapon-independent passive attributes (e.g. `attackratingenhance_p`,
    /// `deadlystrikeenhance_p`) active for all weapons per `CastPassivitySkill` (`0x08100ab0`).
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_skill_damage_with_passives_and_weapon(
        root: &DataRoot,
        tables: Option<&PlayerTables>,
        learned_skills: &[PlayerSkill],
        sdef: Option<&SkillDef>,
        skill_id: u16,
        base_dmg: i32,
        skill_lv: i32,
        energy: i32,
        weapon_code: Option<i32>,
        seed: u64,
    ) -> EvaluatedSkillDamage {
        let lv = skill_lv.max(1);
        if CharacterStats::is_basic_attack(skill_id) {
            return EvaluatedSkillDamage {
                phys_dmg: base_dmg.max(1),
                elem_dmg: 0,
                elem: None,
                is_outer: true,
                ..Default::default()
            };
        }
        let Some(d) = sdef else {
            let total = (base_dmg + lv * 8).max(1);
            return EvaluatedSkillDamage {
                phys_dmg: total,
                elem_dmg: 0,
                elem: None,
                is_outer: true,
                ..Default::default()
            };
        };
        // Pure curse/debuff skills (e.g. 72 Xuyên Tâm Độc Thích, 73 Vạn Độc Thực Tâm, 390 Đoạn Cân Hủ Cốt,
        // 64 Băng Lam Huyền Tinh) deal NO direct or DoT damage — they must never inherit passive poison/damage lines.
        if d.is_curse() {
            return EvaluatedSkillDamage::default();
        }

        let ordered_attrs = eval_skill_script_attribs_ordered(root, &d.lvl_set_script, &d.lvl_settings, lv);
        let mut physical = PhysicalSkillDamage::default();
        physical.add_source(&ordered_attrs, weapon_code);
        let mut attrs: HashMap<String, (i32, i32, i32)> = ordered_attrs.into_iter().collect();
        let ar_pct = attrs.get("attackrating_p").map(|(v1, _, _)| *v1).unwrap_or(0);
        let has_skill_cold = attrs.get("colddamage_v").is_some_and(|(v1, _, _)| *v1 > 0);
        let mut passive_add_cold_time = 0u64;

        let mut synergy_pct = 0i32;
        // Generic passive/support skill aggregation across all sects & elements:
        // 1) any learned passive (`skill_style == 3`) contributes its attributes to the active skill;
        // 2) any learned skill with `addskilldamage1..6` targeting `skill_id` adds its `%` synergy.
        if let Some(tbl) = tables {
            for sk in learned_skills {
                if sk.id == skill_id || sk.level <= 0 {
                    continue;
                }
                let Some(pdef) = tbl.skill_def(sk.id) else {
                    continue;
                };
                if pdef.skill_style == 3 {
                    let pordered = eval_skill_script_attribs_ordered(root, &pdef.lvl_set_script, &pdef.lvl_settings, sk.level);
                    physical.add_source(&pordered, weapon_code);
                    let pattrs: HashMap<String, (i32, i32, i32)> = pordered.into_iter().collect();
                    if let Some(&(cv, _, _)) = pattrs.get("addcolddamage_v") {
                        passive_add_cold_time = passive_add_cold_time.max(cold_time_from_add_cold_damage_v(cv));
                    }
                    for (k, (pv1, pv2, pv3)) in pattrs {
                        if matches!(k.as_str(), "addphysicsdamage_p" | "physicsdamage_v" | "physicsenhance_p") {
                            continue;
                        }
                        let entry = attrs.entry(k).or_insert((0, 0, 0));
                        entry.0 += pv1;
                        if pv2 > 0 && entry.1 == 0 {
                            entry.1 = pv2;
                        }
                        if pv3 > 0 && entry.2 == 0 {
                            entry.2 = pv3;
                        }
                    }
                } else if pdef
                    .lvl_settings
                    .iter()
                    .any(|(name, _)| name.trim().to_ascii_lowercase().starts_with("addskilldamage"))
                {
                    let sattrs = eval_skill_script_attribs(root, &pdef.lvl_set_script, &pdef.lvl_settings, sk.level);
                    for (k, (target_id, _, pct)) in sattrs {
                        if k.starts_with("addskilldamage") && target_id == skill_id as i32 && pct > 0 {
                            synergy_pct += pct;
                        }
                    }
                }
            }
        }

        let is_outer = d.has_physics_enhance_attr(&attrs) || physical.percent != 0;
        let elem = Self::detect_element_from_attrs(&attrs, skill_id);

        let mut phys_dmg = 0i32;
        let mut weapon_enh_phys = 0i32;
        let mut elem_dmg = 0i32;
        let mut passive_elem_dmg = 0i32;
        let mut elem_channels = [0i32; 5]; // [phys, cold, fire, light, poison]
        let mut passive_channels = [0i32; 5];
        let mut weapon_fire = 0i32;
        let mut weapon_light = 0i32;
        let mut light_gap = 0i32;
        let mut fire_max = 0i32;

        if is_outer {
            let enh_pct = physical.percent;
            let add_phys_v = attrs
                .get("addphysicsdamage_v")
                .map(|&t| Self::roll_triple(t, seed ^ 0x1102))
                .unwrap_or(0);
            let phys_base_in = base_dmg.max(1) + add_phys_v;
            let mut outer_phys = (phys_base_in * (100 + enh_pct).max(0)) / 100;
            if let Some(t) = physical.flat {
                outer_phys += Self::roll_triple(t, seed ^ 0x1101);
            }
            // Mirrors `KNpc::CalcPhysicsAttribDamage` (`0x080925f0`): `GetWeaponEnhance()`
            // (`addphysicsdamage_p`, e.g. Bổng pháp) is added AFTER `synergy_pct`.
            weapon_enh_phys = (phys_base_in * physical.weapon_percent) / 100;
            phys_dmg = outer_phys.max(1);
        } else {
            if let Some(t) = physical.flat {
                let rolled = Self::roll_triple(t, seed ^ 0x2201);
                elem_dmg += rolled;
                elem_channels[0] += rolled;
            }
            // `KNpc::CalcPhysicsAttribDamage` (`0x080925f0`): only for a skill with physical damage.
            let has_phys = physical.flat.is_some_and(|(v1, _, _)| v1 > 0);
            if let Some(&t) = attrs.get("addphysicsmagic_v").filter(|_| has_phys) {
                let rolled = Self::roll_triple(t, seed ^ 0x2202);
                passive_elem_dmg += rolled;
                passive_channels[0] += rolled;
            }
            if let Some(&(pct, _, _)) = attrs.get("magicdamage_p") {
                let rolled = (lv * 10 * (100 + pct).max(0)) / 100;
                elem_dmg += rolled;
                elem_channels[0] += rolled;
            }
        }

        for (key, salt, ch_idx) in [
            ("colddamage_v", 0x3301u64, 1usize),
            ("firedamage_v", 0x3304, 2usize),
            ("lightingdamage_v", 0x3307, 3usize),
            ("magicdamage_v", 0x330A, 0usize),
        ] {
            if let Some(&t) = attrs.get(key) {
                let rolled = Self::roll_triple(t, seed ^ salt);
                elem_dmg += rolled;
                elem_channels[ch_idx] += rolled;
                if key == "lightingdamage_v" {
                    light_gap = (t.2 - rolled).max(0);
                }
                if key == "firedamage_v" && t.0 > 0 {
                    fire_max = t.2.max(t.0);
                }
            }
        }
        if is_outer {
            if let Some(&t) = attrs.get("addcolddamage_v") {
                let rolled = Self::roll_triple(t, seed ^ 0x3302);
                passive_elem_dmg += rolled;
                passive_channels[1] += rolled;
            }
            weapon_fire = attrs.get("addfiredamage_v").map_or(0, |&t| Self::roll_triple(t, seed ^ 0x3305));
            weapon_light = attrs.get("addlightingdamage_v").map_or(0, |&t| Self::roll_triple(t, seed ^ 0x3308));
        } else {
            if let Some(&t) = attrs.get("addcoldmagic_v") {
                let rolled = Self::roll_triple(t, seed ^ 0x3303u64);
                passive_elem_dmg += rolled;
                passive_channels[1] += rolled;
            }
            // `KNpc::CalcLightAttribDamage` (`0x08092960`): `addlightingmagic_v` only applies when
            // the skill itself has `lightingdamage_v` with `nValue[0] > 0`.
            if attrs.get("lightingdamage_v").is_some_and(|(v1, _, _)| *v1 > 0) {
                if let Some(&t) = attrs.get("addlightingmagic_v") {
                    let rolled = Self::roll_triple(t, seed ^ 0x3309);
                    passive_elem_dmg += rolled;
                    passive_channels[3] += rolled;
                }
            }
            // `CalcColdAttribDamage` (`0x08092810`), `CalcFireAttribDamage` (`0x08092c10`),
            // and `CalcLightAttribDamage` (`0x08092960`) all add Energy for inner skills.
            for (key, ch_idx) in [
                ("colddamage_v", 1usize),
                ("firedamage_v", 2usize),
                ("lightingdamage_v", 3usize),
            ] {
                if attrs.get(key).is_some_and(|(v1, _, _)| *v1 > 0) {
                    let e = energy.max(0);
                    passive_elem_dmg += e;
                    passive_channels[ch_idx] += e;
                }
            }
            if attrs.get("firedamage_v").is_some_and(|(v1, _, _)| *v1 > 0) {
                let f = attrs
                    .get("addfiremagic_v")
                    .map_or(0, |&t| Self::roll_triple(t, seed ^ 0x3306));
                passive_elem_dmg += f;
                passive_channels[2] += f;
            }
        }

        let mut poison_dmg = 0i32;
        let mut poison_ticks = 0u8;
        let mut poison_interval = 18u64;
        if let Some(&(v1, v2, v3)) = attrs.get("poisondamage_v") {
            if v1 > 0 {
                poison_dmg = v1;
                if v2 > 0 {
                    let step = v3.max(1) as u64;
                    poison_interval = step;
                    poison_ticks = ((v2 as u64).div_ceil(step)).clamp(1, 255) as u8;
                } else {
                    poison_interval = if v3 > 0 { v3 as u64 } else { 10 };
                    poison_ticks = 60u64.div_ceil(poison_interval).clamp(1, 255) as u8;
                }
                // Poison is damage-over-time (`poison_dmg` per `poison_interval` for `poison_ticks`);
                // outer poison skills must not fold a tick fraction into instant `elem_dmg`.
                if !is_outer {
                    elem_dmg += v1;
                    elem_channels[4] += v1;
                }
            }
        }
        // Keep outer (`addpoisondamage_v`) and inner (`addpoisonmagic_v`) strictly separated,
        // and mix into the skill's poison channel via Minh Phụng's `MixPoisonDamage`.
        let add_poison_key = if is_outer {
            "addpoisondamage_v"
        } else {
            "addpoisonmagic_v"
        };
        if let Some(&(v1, v2, v3)) = attrs.get(add_poison_key) {
            if v1 > 0 {
                let c2 = if v3 > 0 { v3 as u64 } else { 10 };
                let t2 = if v2 > 0 { v2 as u64 } else { 60 };
                if poison_dmg > 0 {
                    let c1 = poison_interval.max(1);
                    let t1 = (poison_ticks.max(1) as u64) * c1;
                    let (d, t, c) = mix_poison(poison_dmg as u64, t1, c1, v1 as u64, t2, c2);
                    poison_dmg = d.clamp(1, i32::MAX as u64) as i32;
                    poison_interval = c;
                    poison_ticks = t.div_ceil(c).clamp(1, 255) as u8;
                } else {
                    poison_dmg = v1;
                    poison_interval = c2;
                    poison_ticks = t2.div_ceil(c2).clamp(1, 255) as u8;
                }
                if !is_outer && elem_dmg > 0 {
                    elem_dmg = elem_dmg.max(poison_dmg);
                }
            }
        }

        let cold_enh = attrs
            .get("coldenhance_p")
            .map(|(v1, _, _)| (*v1).max(0))
            .unwrap_or(0);
        let mut slow_frames = attrs
            .get("colddamage_v")
            .and_then(|(_, v2, _)| (*v2 > 0).then_some(*v2 as u64))
            .unwrap_or(0);
        // `KNpc::CalcColdAttribDamage` (`0x08092810`):
        // - Skill part: `nValue[1] = skill.nValue[1] + m_CurrentColdEnhance` (even when `skill.nValue[1] == 0`).
        // - Outer part: `max(nValue[1], addcolddamage_time + m_CurrentColdEnhance)`.
        if has_skill_cold && cold_enh > 0 {
            slow_frames = slow_frames.saturating_add(cold_enh as u64);
        }
        if is_outer && passive_add_cold_time > 0 {
            let outer_t = passive_add_cold_time.saturating_add(cold_enh as u64);
            slow_frames = slow_frames.max(outer_t);
        }
        let stun_frames = attrs
            .get("stun_p")
            .or_else(|| attrs.get("stun_v"))
            .and_then(|(_, v2, _)| (*v2 > 0).then_some(*v2 as u64))
            .unwrap_or(0);

        let has_stun_only = stun_frames > 0
            || attrs.get("stun_p").is_some_and(|(v1, _, _)| *v1 > 0)
            || attrs.get("stun_v").is_some_and(|(v1, _, _)| *v1 > 0);
        let has_poison = poison_dmg > 0;
        if phys_dmg == 0 && elem_dmg == 0 && passive_elem_dmg == 0 && !has_stun_only && !has_poison {
            if elem.is_some() {
                elem_dmg = (lv * 10).max(1);
            } else {
                phys_dmg = base_dmg.max(1);
            }
        }
        if synergy_pct > 0 {
            let mult = 100 + synergy_pct;
            if phys_dmg > 0 {
                phys_dmg = (phys_dmg * mult / 100).max(1);
            }
            if elem_dmg > 0 {
                elem_dmg = (elem_dmg * mult / 100).max(1);
            }
            for ch in &mut elem_channels {
                if *ch > 0 {
                    *ch = (*ch * mult / 100).max(1);
                }
            }
            light_gap = light_gap * mult / 100;
            fire_max = fire_max * mult / 100;
            if poison_dmg > 0 {
                poison_dmg = (poison_dmg * mult / 100).max(1);
            }
        }
        if weapon_enh_phys != 0 {
            phys_dmg = (phys_dmg + weapon_enh_phys).max(1);
        }
        if passive_elem_dmg != 0 {
            elem_dmg = (elem_dmg + passive_elem_dmg).max(0);
        }
        for i in 0..5 {
            if passive_channels[i] != 0 {
                elem_channels[i] = (elem_channels[i] + passive_channels[i]).max(0);
            }
        }

        EvaluatedSkillDamage {
            phys_dmg,
            elem_dmg,
            elem,
            poison_dmg,
            poison_ticks,
            poison_interval,
            slow_frames,
            stun_frames,
            stun_pct: attrs.get("stun_p").map(|(v1, _, _)| *v1).unwrap_or(0),
            ar_pct,
            light_enh: attrs.get("lightingenhance_p").map(|(v1, _, _)| *v1).unwrap_or(0),
            light_gap,
            is_outer,
            has_skill_cold,
            cold_enh,
            add_cold_time: passive_add_cold_time,
            eq_fire: weapon_fire,
            eq_light: weapon_light,
            fire_enh: attrs.get("fireenhance_p").map_or(0, |&(value, _, _)| value),
            fire_max,
            ignore_def: attrs.get("ignoredefense_p").map(|(v1, _, _)| (*v1).clamp(0, 100)).unwrap_or(0),
            // Mirrors `jx_linux_y`: deadly strike only applies to physical/outer attacks.
            deadly_pct: if is_outer {
                attrs.get("deadlystrike_p").map(|(v1, _, _)| *v1).unwrap_or(0)
                    + attrs.get("deadlystrikeenhance_p").map(|(v1, _, _)| *v1).unwrap_or(0)
            } else {
                0
            },
            fatally_strike_pct: attrs.get("fatallystrike_p").map(|(v1, _, _)| (*v1).max(0)).unwrap_or(0),
            steal_life: attrs.get("steallife_p").map(|(v1, _, _)| *v1).unwrap_or(0),
            steal_mana: attrs.get("stealmana_p").map(|(v1, _, _)| *v1).unwrap_or(0),
            poison_enh: attrs.get("poisonenhance_p").map(|(v1, _, _)| *v1).unwrap_or(0),
            series: d.series,
            do_hurt: attrs
                .get("skill_dohurt")
                .map(|(v1, _, _)| (*v1).clamp(0, 100))
                .unwrap_or(d.do_hurt),
            series_damage_p: attrs.get("seriesdamage_p").map(|(v1, _, _)| *v1).unwrap_or(0),
            elem_channels,
            ..Default::default()
        }
    }
}

#[derive(Clone)]
pub struct PlayerTables {
    pub walk_speed: i32,
    pub run_speed: i32,
    pub attack_frame: i32,
    pub cast_frame: i32,
    /// `BaseValue.ini` `HurtFrame`: base stagger length of a player (`KNpc::Load` `0x080a0d40`).
    pub hurt_frame: i32,
    pub level_exp: Vec<i32>,
    pub series: [SeriesGrowth; 5],
    pub skills: HashMap<u16, SkillDef>,
    pub skill_by_name: HashMap<String, u16>,
    /// `level_lead_exp.txt` rows: (lead EXP threshold to leave the level, party member count).
    pub lead_levels: Vec<(i64, i32)>,
    /// `level_add.txt` `LeadExpShare` per series (KLevelAdd::GetLeadExpShare).
    pub lead_exp_share: [i32; 5],
    /// `PKRate.ini` and `PKPunish.txt`.
    pub pk: crate::pk::PkConfig,
}

/// `TASKVALUE_REPUTE` in `KTaskFuns.h`: the saved task value that holds the reputation.
pub const TASK_REPUTE: i32 = 100;
pub const MAX_LEVEL: i32 = 200;
/// `PLAYER_LEVEL_ADD_ATTRIBUTE`
const ATTR_POINTS_PER_LEVEL: i32 = 5;
/// Strength, dexterity, vitality and energy of a new character of each element
/// (`DoClearPropCore` in `路人_叛僧.lua`).
const BASE_STATS: [[i32; 4]; 5] = [[35, 25, 25, 15], [20, 35, 20, 25], [25, 25, 25, 25], [30, 20, 30, 20], [20, 15, 25, 40]];
/// Task value whose four bytes are the stats that a stat reset keeps.
const TASK_BONUS_STATS: i32 = 88;

/// `MAX_LEAD_LEVEL` in `KPlayerSet.h`.
pub const MAX_LEAD_LEVEL: i32 = 100;

/// Authentic JX1 `KNpc::DoSkill` / `KNpc::DoAttack` frame duration formula:
/// `nTotalFrame = base_frame * 100 / (100 + speed)` at 18 FPS.
pub fn action_total_frames(base_frame: i32, speed: i32) -> i32 {
    let base = i64::from(base_frame.max(1));
    let denom = (100 + i64::from(speed)).max(10);
    (base * 100 / denom).clamp(1, i64::from(i32::MAX)) as i32
}

impl PlayerTables {
    pub fn load(root: &DataRoot) -> Self {
        let (walk_speed, run_speed, attack_frame, cast_frame, hurt_frame) =
            match root.read_text(r"\settings\npc\player\BaseValue.ini") {
                Ok(txt) => {
                    let ini = IniFile::parse(&txt);
                    (
                        ini.get_int("Common", "WalkSpeed", 5).max(1),
                        ini.get_int("Common", "RunSpeed", 10).max(1),
                        ini.get_int("Common", "AttackFrame", 18).max(1),
                        ini.get_int("Common", "CastFrame", 18).max(1),
                        ini.get_int("Common", "HurtFrame", 12).max(1),
                    )
                }
                Err(_) => (5, 10, 18, 18, 12),
            };

        let mut level_exp = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_exp.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let need = tab.get_int(row, "升级需要经验", 0);
                if need > 0 {
                    level_exp.push(need);
                }
            }
        }
        if level_exp.is_empty() {
            level_exp.push(100);
        }

        let mut series: [SeriesGrowth; 5] = std::array::from_fn(|_| SeriesGrowth::default());
        let mut lead_exp_share = [25; 5];
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_add.txt") {
            let tab = TabFile::parse(&txt);
            for (idx, row) in (2..=tab.height()).take(5).enumerate() {
                lead_exp_share[idx] = tab.get_int(row, "LeadExpShare", 25);
                let fallback_stamina_per_level = tab.get_int(row, "StaminaPerLevel", 9);
                series[idx] = SeriesGrowth {
                    life_per_level: tab.get_int(row, "LifePerLevel", 3),
                    stamina_male_per_level: tab.get_int(
                        row,
                        "StaminaMalePerLevel",
                        fallback_stamina_per_level,
                    ),
                    stamina_female_per_level: tab.get_int(
                        row,
                        "StaminaFemalePerLevel",
                        tab.get_int(row, "StaminaPerLevel", 8),
                    ),
                    mana_per_level: tab.get_int(row, "ManaPerLevel", 2),
                    life_per_vitality: tab.get_int(row, "LifePerVitality", 5),
                    stamina_per_vitality: tab.get_int(row, "StaminaPerVitality", 0),
                    mana_per_energy: tab.get_int(row, "ManaPerEnergy", 3),
                    fire_res: tab.get_int(row, "fireres", 0),
                    cold_res: tab.get_int(row, "coldres", 0),
                    poison_res: tab.get_int(row, "poisonres", 0),
                    light_res: tab.get_int(row, "lightingres", 0),
                    physics_res: tab.get_int(row, "physicres", 0),
                };
            }
        }

        // KTeamLeadExp::Init: column 2 = EXP, column 3 = member count. Thresholds exceed i32.
        let mut lead_levels = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_lead_exp.txt") {
            let tab = TabFile::parse(&txt);
            for row in (2..=tab.height()).take(MAX_LEAD_LEVEL as usize) {
                let exp = tab
                    .get(row, "经验")
                    .and_then(|v| v.trim().parse::<i64>().ok())
                    .unwrap_or(0);
                lead_levels.push((exp, tab.get_int(row, "组队人数", 1)));
            }
        }

        let mut skills = HashMap::new();
        let mut skill_by_name = HashMap::new();
        let mut missle_meta: HashMap<i32, (i32, i32, u32, bool, bool, bool, bool, i32, i32, i32, i32, i32, i32)> =
            HashMap::new();
        if let Ok(txt) = root.read_text(r"\settings\Missles.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let mid = tab.get_int(row, "MissleId", 0);
                if mid <= 0 {
                    continue;
                }
                let dmg_range = tab.get_int(row, "DmgRange", 1).max(0);
                let collid_range = tab.get_int(row, "CollidRange", 1).max(1);
                let dmg_interval = tab.get_int(row, "DmgInterval", 0).max(0) as u32;
                let is_range_dmg = tab.get_int(row, "IsRangeDmg", 0) != 0;
                let col_vanish = tab.get_int(row, "ColVanish", 1) != 0;
                let col_follow_target = tab.get_int(row, "ColFollowTarget", 0) != 0;
                let auto_explode = tab.get_int(row, "AutoExplode", 0) != 0;
                let move_kind = tab.get_int(row, "MoveKind", 0);
                let speed = tab.get_int(row, "Speed", 0).max(0);
                let life_time = tab.get_int(row, "LifeTime", 0).max(0);
                let height = tab.get_int(row, "MissleHeight", 0);
                let z_speed = tab.get_int(row, "Zspeed", 0);
                let z_acc = tab.get_int(row, "Zacc", 0);
                missle_meta.insert(
                    mid,
                    (
                        dmg_range,
                        collid_range,
                        dmg_interval,
                        is_range_dmg,
                        col_vanish,
                        col_follow_target,
                        auto_explode,
                        move_kind,
                        speed,
                        life_time,
                        height,
                        z_speed,
                        z_acc,
                    ),
                );
            }
        }
        if let Ok(txt) = root.read_text(r"\settings\Skills.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let id = tab.get_int(row, "SkillId", 0);
                if id <= 0 || id > u16::MAX as i32 {
                    continue;
                }
                let sid = id as u16;
                let req_level = tab.get_int(row, "ReqLevel", 0).max(0);
                let raw_max = tab.get_int(row, "MaxLevel", 0);
                let max_level = if raw_max <= 0 { 20 } else { raw_max };
                let attack_radius = tab.get_int(row, "AttackRadius", 75).max(50);
                let eqt_limit = tab.get_int(row, "EqtLimit", -2);
                let horse_limit = tab.get_int(row, "HorseLimit", 0);
                let skill_style = tab.get_int(row, "SkillStyle", 0);
                let missles_form = tab.get_int(row, "MisslesForm", 0);
                let child_skill_id = tab.get_int(row, "ChildSkillId", 0);
                let child_skill_level = tab.get_int(row, "ChildSkillLevel", 0);
                let child_skill_num = tab.get_int(row, "ChildSkillNum", 1);
                let msls_generate = tab.get_int(row, "MslsGenerate", 0);
                let msls_generate_data = tab.get_int(row, "MslsGenerateData", 0).max(0);
                let wait_time = tab.get_int(row, "WaitTime", 0).max(0);
                let client_send = tab.get_int(row, "ClientSend", 0) != 0;
                let max_times = tab.get_int(row, "MaxTimes", 0).max(0);
                let stop_when_move = tab.get_int(row, "StopWhenMove", 0);
                let by_missle = tab.get_int(row, "ByMissle", 0) != 0;
                let event_skill_level = tab.get_int(row, "EventSkillLevel", 0);
                let start_event = tab.get_int(row, "StartEvent", 0) != 0;
                let start_skill_id = tab.get_int(row, "StartSkillId", 0).max(0) as u16;
                let fly_event = tab.get_int(row, "FlyEvent", 0) != 0;
                let fly_skill_id = tab.get_int(row, "FlySkillId", 0).max(0) as u16;
                let fly_event_time = tab.get_int(row, "FlyEventTime", 0).max(0);
                let collide_event = tab.get_int(row, "CollideEvent", 0) != 0;
                let collide_skill_id = tab.get_int(row, "CollidSkillId", 0).max(0) as u16;
                let vanished_event = tab.get_int(row, "VanishedEvent", 0) != 0;
                let vanished_skill_id = tab.get_int(row, "VanishedSkillId", 0).max(0) as u16;
                let param1 = tab.get_int(row, "Param1", 0);
                let param2 = tab.get_int(row, "Param2", 0);
                let (
                    missle_dmg_range,
                    missle_collid_range,
                    missle_dmg_interval,
                    missle_is_range_dmg,
                    missle_col_vanish,
                    missle_col_follow_target,
                    missle_auto_explode,
                    missle_move_kind,
                    missle_speed,
                    missle_life_time,
                    missle_height,
                    missle_z_speed,
                    missle_z_acc,
                ) = if skill_style == 1 {
                    // `KNpc::CastMeleeSkill` (`0x0809bfa0`): for `SkillStyle == 1`, `ChildSkillId`
                    // references a child skill in `Skills.txt`; missile data is resolved in pass 2.
                    (1, 1, 0, false, true, false, false, 0, 0, 0, 0, 0, 0)
                } else {
                    missle_meta
                        .get(&child_skill_id)
                        .copied()
                        .unwrap_or((1, 1, 0, false, true, false, false, 0, 0, 0, 0, 0, 0))
                };
                let is_physical = tab.get_int(row, "IsPhysical", 0) != 0;
                let is_melee = tab.get_int(row, "IsMelee", 0) != 0;
                let is_use_ar = tab.get_int(row, "IsUseAR", 0) != 0;
                let time_per_cast = tab.get_int(row, "TimePerCast", 0);
                let time_per_cast_on_horse = tab.get_int(row, "TimePerCastOnHorse", 0);
                let state_special_id = tab.get_int(row, "StateSpecialId", 0).max(0) as u16;
                let is_aura = tab.get_int(row, "IsAura", 0) != 0;
                let is_exp_skill = tab.get_int(row, "IsExpSkill", 0) != 0;
                let skill_cost_type = tab.get_int(row, "SkillCostType", 0).clamp(0, u8::MAX as i32) as u8;
                let cost_value = tab.get_int(row, "CostValue", 0);
                let series = tab.get_int(row, "Series", -1);
                let do_hurt = tab.get_int(row, "DoHurt", 100).clamp(0, 100);
                let target_self = tab.get_int(row, "TargetSelf", 0) != 0;
                let target_ally = tab.get_int(row, "TargetAlly", 0) != 0;
                let target_enemy = tab.get_int(row, "TargetEnemy", 1) != 0;
                let target_other = tab.get_int(row, "TargetOther", 0) != 0;
                let target_only = tab.get_int(row, "TargetOnly", 0) != 0;
                let target_no_npc = tab.get_int(row, "TargetNoNpc", 0) != 0;
                let lvl_set_script = tab.get(row, "LvlSetScript").unwrap_or("").trim().to_string();
                let level_up_script = tab.get(row, "LevelUpScript").unwrap_or("").trim().to_string();
                let mut lvl_settings = Vec::new();
                for idx in 1..=20 {
                    let s_col = format!("LvlSetting{idx}");
                    let d_col = format!("LvlData{idx}");
                    let setting = tab.get(row, &s_col).unwrap_or("").trim().to_string();
                    if !setting.is_empty() {
                        let data = tab.get(row, &d_col).unwrap_or("").trim().to_string();
                        lvl_settings.push((setting, data));
                    }
                }
                let name = tab.get(row, "SkillName").unwrap_or("").trim().to_string();
                if !name.is_empty() {
                    skill_by_name.insert(name, sid);
                }
                skills.insert(
                    sid,
                    SkillDef {
                        id: sid,
                        req_level,
                        max_level,
                        attack_radius,
                        eqt_limit,
                        horse_limit,
                        skill_style,
                        missles_form,
                        child_skill_id,
                        has_missile: skill_style == 0
                            && tab.get_int(row, "BaseSkill", 1) != 0
                            && missle_meta.contains_key(&child_skill_id),
                        child_skill_level,
                        child_skill_num,
                        missle_dmg_range,
                        missle_collid_range,
                        missle_dmg_interval,
                        missle_is_range_dmg,
                        missle_col_vanish,
                        missle_col_follow_target,
                        missle_auto_explode,
                        missle_move_kind,
                        missle_speed,
                        missle_life_time,
                        missle_height,
                        missle_z_speed,
                        missle_z_acc,
                        msls_generate,
                        msls_generate_data,
                        wait_time,
                        client_send,
                        max_times,
                        stop_when_move,
                        by_missle,
                        event_skill_level,
                        start_event,
                        start_skill_id,
                        fly_event,
                        fly_skill_id,
                        fly_event_time,
                        collide_event,
                        collide_skill_id,
                        vanished_event,
                        vanished_skill_id,
                        param1,
                        param2,
                        is_physical,
                        is_melee,
                        is_use_ar,
                        time_per_cast,
                        time_per_cast_on_horse,
                        state_special_id,
                        is_aura,
                        is_exp_skill,
                        do_hurt,
                        skill_cost_type,
                        cost_value,
                        target_self,
                        target_ally,
                        target_enemy,
                        target_other,
                        target_only,
                        target_no_npc,
                        series,
                        lvl_set_script,
                        level_up_script,
                        lvl_settings,
                    },
                );
            }
        }

        // Pass 2: for `SkillStyle == 1` melee skills, populate missile preview metadata from
        // the referenced child skill in `Skills.txt` while keeping `child_skill_id` as the child
        // skill ID (`has_missile` remains `false` so melee skills use `CastMeleeSkill` dispatch).
        let melee_updates: Vec<(u16, SkillDef)> = skills
            .iter()
            .filter_map(|(&sid, s)| {
                if s.skill_style != 1 || s.child_skill_id <= 0 {
                    return None;
                }
                let child = skills.get(&(s.child_skill_id as u16))?;
                if child.skill_style != 0 {
                    return None;
                }
                Some((sid, child.clone()))
            })
            .collect();
        for (sid, child) in melee_updates {
            if let Some(parent) = skills.get_mut(&sid) {
                parent.missle_dmg_range = child.missle_dmg_range;
                parent.missle_collid_range = child.missle_collid_range;
                parent.missle_dmg_interval = child.missle_dmg_interval;
                parent.missle_is_range_dmg = child.missle_is_range_dmg;
                parent.missle_col_vanish = child.missle_col_vanish;
                parent.missle_col_follow_target = child.missle_col_follow_target;
                parent.missle_auto_explode = child.missle_auto_explode;
                parent.missle_move_kind = child.missle_move_kind;
                parent.missle_speed = child.missle_speed;
                parent.missle_life_time = child.missle_life_time;
                parent.missle_height = child.missle_height;
                parent.missle_z_speed = child.missle_z_speed;
                parent.missle_z_acc = child.missle_z_acc;
            }
        }

        Self {
            walk_speed,
            run_speed,
            attack_frame,
            cast_frame,
            hurt_frame,
            level_exp,
            series,
            skills,
            skill_by_name,
            lead_levels,
            lead_exp_share,
            pk: crate::pk::PkConfig::load(root),
        }
    }

    /// Party members (leader excluded) a leader of `level` can lead (KTeamLeadExp::GetMemNumFromLevel).
    pub fn lead_member_count(&self, level: i32) -> i32 {
        if level < 1 {
            return 1;
        }
        self.lead_levels.get(level as usize - 1).map(|r| r.1).unwrap_or(1)
    }

    /// Lead EXP needed to leave `level` (KTeamLeadExp::GetLevelExp).
    pub fn lead_threshold(&self, level: i32) -> i64 {
        if level < 1 {
            return 0;
        }
        self.lead_levels.get(level as usize - 1).map(|r| r.0).unwrap_or(0)
    }

    /// First level whose threshold is above `exp` (KTeamLeadExp::GetLevel).
    pub fn lead_level_for(&self, exp: i64) -> i32 {
        if exp <= 0 {
            return 1;
        }
        self.lead_levels
            .iter()
            .position(|r| exp < r.0)
            .map(|i| i as i32 + 1)
            .unwrap_or(MAX_LEAD_LEVEL)
            .min(MAX_LEAD_LEVEL)
    }

    pub fn next_exp(&self, level: i32) -> i32 {
        let idx = level.saturating_sub(1) as usize;
        self.level_exp
            .get(idx)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or_else(|| self.level_exp.last().copied().unwrap_or(100))
    }

    pub fn skill_limits(&self, id: u16) -> (i32, i32) {
        self.skills
            .get(&id)
            .map(|d| (d.req_level, d.max_level))
            .unwrap_or((0, 1))
    }

    pub fn skill_id_by_name(&self, name: &str) -> Option<u16> {
        self.skill_by_name.get(name.trim()).copied()
    }

    pub fn skill_range(&self, id: u16) -> i32 {
        self.skills.get(&id).map(|d| d.attack_radius).unwrap_or(75)
    }

    /// Evaluates `skill_attackradius` from the skill's Lua level script when declared,
    /// falling back to the static `AttackRadius` column in `Skills.txt`.
    pub fn skill_range_at_level(&self, root: &DataRoot, id: u16, level: i32) -> i32 {
        let base = self.skill_range(id);
        let Some(def) = self.skills.get(&id) else {
            return base;
        };
        if !def
            .lvl_settings
            .iter()
            .any(|(name, _)| name.trim().eq_ignore_ascii_case("skill_attackradius"))
        {
            return base;
        }
        let attrs = eval_skill_script_attribs(root, &def.lvl_set_script, &def.lvl_settings, level.max(1));
        attrs
            .get("skill_attackradius")
            .map(|&(v1, _, _)| if v1 > 0 { v1 } else { base })
            .unwrap_or(base)
    }

    pub fn skill_def(&self, id: u16) -> Option<&SkillDef> {
        self.skills.get(&id)
    }
}

/// Canonical official VLTK 1 skill IDs for all 10 sects (matching `skills_table.lua` & F5 grid order).

/// Numeric faction id (`0..=9`, matching `KFaction::GetID` / `GetLastFactionNumber`), or `-1` if unknown.
pub fn faction_id(faction: &str) -> i32 {
    match faction.trim().to_ascii_lowercase().as_str() {
        "少林派" | "shaolin" => 0,
        "天王帮" | "tianwang" => 1,
        "唐门" | "tangmen" => 2,
        "五毒教" | "wudu" => 3,
        "峨嵋派" | "emei" => 4,
        "翠烟门" | "cuiyan" => 5,
        "丐帮" | "gaibang" => 6,
        "天忍教" | "tianren" => 7,
        "武当派" | "wudang" => 8,
        "昆仑派" | "kunlun" => 9,
        _ => -1,
    }
}

/// Checks `KPlayerFaction::AddFaction(series, faction_id)` (`0x080d9a10`):
/// `series` in `0..=4` and `series * 2 <= faction_id < series * 2 + 2`.
pub fn faction_matches_series(series: u8, fid: i32) -> bool {
    series <= 4 && (series as i32 * 2..series as i32 * 2 + 2).contains(&fid)
}

/// Alignment/camp from sect faction: 1 = Chính phái, 2 = Tà phái, 3 = Trung lập, 0 = chưa nhập phái.
pub fn faction_camp(faction: &str) -> i32 {
    match faction_id(faction) {
        0 | 4 | 6 | 8 => 1,
        3 | 7 => 2,
        1 | 2 | 5 | 9 => 3,
        _ => 0,
    }
}

pub fn sect_skill_list(faction: &str) -> &'static [u16] {
    match faction {
        // Thiếu Lâm (17 skills: 10x–90x + Khinh Công)
        "少林派" | "shaolin" | "thieulam" => &[
            14, 10, 8, 4, 6, 15, 16, 20, 271, 11, 19, 273, 21, 318, 319, 321, 210,
        ],
        // Thiên Vương (20 skills: 10x–90x + Khinh Công)
        "天王帮" | "tianwang" | "thienvuong" => &[
            34, 30, 29, 26, 23, 24, 33, 37, 35, 31, 40, 42, 32, 36, 41, 324, 322, 323, 325, 210,
        ],
        // Đường Môn (19 skills — exact VLTK 1 F5 grid order: 10x..60x + 5-element traps + 90x + Khinh Công)
        "唐门" | "tangmen" | "duongmon" => &[
            45, 43, 347, 303, 50,
            47, 54, 343, 345, 349,
            249, 341, 58, 48, 351,
            339, 342, 302, 210,
        ],
        // Ngũ Độc (21 skills: 10x–90x + Khinh Công)
        "五毒教" | "wudu" | "ngudoc" => &[
            63, 65, 62, 60, 67, 70, 66, 68, 384, 64, 69, 356, 73, 72, 71, 75, 74, 353, 355, 390, 210,
        ],
        // Nga Mi (18 skills: 10x–90x + Khinh Công)
        "峨嵋派" | "emei" | "ngami" => &[
            85, 80, 77, 79, 93, 385, 82, 89, 86, 92, 88, 252, 91, 282, 328, 380, 332, 210,
        ],
        // Thúy Yên (15 skills: 10x-90x + Khinh Công)
        "翠烟门" | "cuiyan" | "thuyyen" => &[
            99, 102, 95, 97, 269, 105, 113, 100, 109, 108, 114, 111, 336, 337, 210,
        ],
        // Cái Bang (15 skills: 10x–90x + Khinh Công)
        "丐帮" | "gaibang" | "caibang" => &[
            122, 119, 116, 115, 129, 274, 124, 277, 128, 125, 130, 360, 357, 359, 210,
        ],
        // Thiên Nhẫn (18 skills: 10x–90x + Khinh Công)
        "天忍教" | "tianren" | "thiennhan" => &[
            135, 145, 132, 131, 136, 137, 141, 138, 140, 364, 143, 142, 150, 148, 361, 362, 391, 210,
        ],
        // Võ Đang (15 skills: 10x-90x + Khinh Công)
        "武当派" | "wudang" | "vodang" => &[
            153, 155, 152, 151, 159, 164, 158, 160, 157, 165, 166, 267, 365, 368, 210,
        ],
        // Côn Lôn (22 skills: 10x–90x + Khinh Công)
        "昆仑派" | "kunlun" | "conlon" => &[
            169, 179, 167, 168, 392, 171, 174, 178, 172, 393, 173, 175, 181, 176, 90, 275, 182, 630, 372, 375, 394, 210,
        ],
        _ => &[210],
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveState {
    Stand,
    Walk,
    Run,
    Sit,
}

impl MoveState {
    pub fn parse(s: &str) -> Self {
        if s.eq_ignore_ascii_case("run") {
            Self::Run
        } else if s.eq_ignore_ascii_case("walk") {
            Self::Walk
        } else if s.eq_ignore_ascii_case("sit") {
            Self::Sit
        } else {
            Self::Stand
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatKind {
    Strength,
    Dexterity,
    Vitality,
    Energy,
}

impl StatKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "str" | "strength" => Some(Self::Strength),
            "dex" | "dexterity" => Some(Self::Dexterity),
            "vit" | "vitality" => Some(Self::Vitality),
            "eng" | "energy" | "engergy" => Some(Self::Energy),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerSkill {
    pub id: u16,
    pub level: i32,
    pub exp: i64,
}

pub fn skill_exp_to_next(level: i32) -> i64 {
    if level <= 0 || level >= 20 {
        0
    } else {
        (level as i64) * 100
    }
}

pub const GAME_UPDATE_TIME: i32 = 10;

/// Active potion HoT state matching `KState` (`m_LifeState` / `m_ManaState` in `KNpc.cpp` & `KNpcAttribModify.cpp`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PotionState {
    /// Amount restored every `GAME_UPDATE_TIME` (10) frames (`nValue[0]`).
    pub rate: i32,
    /// Remaining frames at 18 FPS (`nTime`).
    pub remaining_frames: i32,
}

impl PotionState {
    /// Exact `KNpcAttribModify::LifePotionV` / `ManaPotionV` stacking formula:
    /// `nTime = max(nY1, nY2); nValue[0] = (nX1 * nY1 + nX2 * nY2) / nTime;`
    pub fn apply(&mut self, add_rate: i32, add_frames: i32) {
        if add_rate <= 0 || add_frames <= 0 {
            return;
        }
        let x1 = self.rate as i64;
        let y1 = self.remaining_frames.max(0) as i64;
        let x2 = add_rate as i64;
        let y2 = add_frames as i64;
        let new_time = y1.max(y2);
        let new_rate = (x1 * y1 + x2 * y2) / new_time;
        self.remaining_frames = new_time as i32;
        self.rate = new_rate as i32;
    }

    /// Tick 1 server frame (18 FPS), matching `KNpc::ProcessState`:
    /// decrements `remaining_frames`; whenever `remaining_frames % 10 == 0`, returns `rate`.
    pub fn tick_frame(&mut self) -> (i32, bool) {
        if self.remaining_frames <= 0 {
            return (0, false);
        }
        self.remaining_frames -= 1;
        let heal = if self.remaining_frames % GAME_UPDATE_TIME == 0 {
            self.rate
        } else {
            0
        };
        let ended = if self.remaining_frames == 0 {
            self.rate = 0;
            true
        } else {
            false
        };
        (heal, ended)
    }

    pub fn clear(&mut self) {
        self.rate = 0;
        self.remaining_frames = 0;
    }
}

#[allow(dead_code)]
pub const STORE_BOX_CAPACITY: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillStateEntry {
    pub skill_id: u16,
    pub level: i32,
    pub remaining_frames: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AuraStateBonus {
    pub speed_pct: i32,
    pub life_max_pct: i32,
    pub all_res_p: i32,
    pub rphy: i32,
    pub rcold: i32,
    pub rfire: i32,
    pub rlight: i32,
    pub rpois: i32,
    pub hit_recover: i32,
    pub freeze_reduce: i32,
    pub poison_reduce: i32,
    pub stun_reduce: i32,
    pub add_def: i32,
    pub ar_pct: i32,
    pub attack_speed: i32,
    pub cast_speed: i32,
    pub add_fire_dmg: i32,
    pub add_fire_magic: i32,
    pub fire_enhance_p: i32,
    /// `meleedamagereturn_p` / `rangedamagereturn_p` (e.g. 100 Hộ Thể Hàn Băng).
    pub melee_ret_pct: i32,
    pub range_ret_pct: i32,
    /// `manashield_p` (e.g. 157 Tọa Vọng Vô Ngã).
    pub mana_shield_pct: i32,
    /// `dynamicmagicshield_v` / `magicshield` (e.g. 630 Huyền Thiên Vô Cực).
    pub dynamic_magic_shield: i32,
    /// `manamax_p` (e.g. 166 Thái Cực Thần Công).
    pub mana_max_pct: i32,
    /// `manareplenish_v` (from passive skills only; auras tick `heal_mana` on their own).
    pub mana_regen: i32,
    /// `returnres_p` (`KNpcAttribModify::ReturnresP`, `0xcd` = 205).
    pub return_res_p: i32,
    /// `fatallystrikeres_p` (`KNpcAttribModify::FatallyStrikeResP`, `0xad` = 173).
    pub fatally_strike_res: i32,
}

/// `KPlayer::m_sPortalPos` lifetime in frames (`0x708` = 1800 frames = 100s @ 18 FPS in `jx_linux_y`).
pub const TOWN_PORTAL_TIME_FRAMES: i32 = 0x708;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PortalPos {
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub remaining_frames: i32,
}

/// Session-only death/temporary revival point (`KPlayer::m_sDeathRevivalPos`).
/// Initialized from `rev_pos` on login; NOT persisted in `RoleData`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeathRevPos {
    pub world: i32,
    pub rev_id: i32,
    /// Resolved MPS `(x, y)` coordinates when set via `SetTempRevPos` or lookup.
    pub mps: Option<(i32, i32)>,
}

#[derive(Clone, Debug)]
pub struct CharacterStats {
    pub series: u8,
    pub level: i32,
    pub exp: i32,
    pub next_exp: i32,
    pub life: i32,
    pub life_max: i32,
    pub mana: i32,
    pub mana_max: i32,
    pub stamina: i32,
    pub stamina_max: i32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_points: i32,
    pub skill_points: i32,
    pub walk_speed: i32,
    pub run_speed: i32,
    pub move_state: MoveState,
    pub skills: Vec<PlayerSkill>,
    pub faction: String,
    /// Last joined faction id (`KPlayerFaction::m_nLastAddFaction` / `nLastSect`), `-1` if never joined.
    pub last_faction: i32,
    pub camp: i32,
    pub cur_camp: i32,
    pub rank: i32,
    /// Place in the world level ranking (`m_nWorldStat`), 0 when not ranked.
    pub world_stat: i32,
    pub sex: i32,
    pub cash: i32,
    pub rev_pos: (i32, i32),
    /// Session-only death revival point (`KPlayer::m_sDeathRevivalPos`); `None` uses `rev_pos`.
    pub death_rev_pos: Option<DeathRevPos>,
    pub fight_state: i32,
    /// PK mode (`m_nNormalPKFlag` / `camp_free`): `0` = Luyện công, `1` = Chiến đấu, `2` = Đồ sát.
    pub pk_mode: u8,
    /// PK value (`KPlayerPK::m_nPKValue`), 0 to 10.
    pub pk_value: i32,
    /// `KNpc::SetFightMode` ran since the last tick; it closes the revenge (`pk::tick`). Not saved.
    pub fight_mode_set: bool,
    pub tasks: HashMap<i32, i32>,
    pub task_temps: HashMap<i32, i32>,
    pub event_items: HashMap<String, i32>,
    pub notes: Vec<String>,
    pub equipped: [Option<ItemInstance>; EQUIP_SLOT_COUNT],
    pub bag: Vec<ItemInstance>,
    pub store_box: Vec<ItemInstance>,
    pub store_cash: i32,
    /// Visited coach stations (`AddStation` / `GetStation`).
    pub stations: Vec<i32>,
    /// Visited cave waypoints (`AddTermini` / `GetWayPoint`).
    pub waypoints: Vec<i32>,
    /// Saved return point from Town Portal (`KPlayer::m_sPortalPos`).
    pub portal_pos: Option<PortalPos>,
    /// Leadership level (统率等级); see `PlayerTables::lead_member_count`.
    pub lead_level: i32,
    /// Cumulative leadership EXP.
    pub lead_exp: i64,
    pub equip_hp_bonus: i32,
    pub equip_mp_bonus: i32,
    pub equip_sp_bonus: i32,
    pub equip_ws_bonus: i32,
    pub equip_speed_bonus: i32,
    pub horse: bool,
    pub quick_potions: jx_role::QuickPotions,
    pub life_potion: PotionState,
    pub mana_potion: PotionState,
    pub stamina_potion: PotionState,
    /// Persistent timed skill states (`AddSkillState`, e.g. 440 Tiên Thảo Lộ, 441 Thiên Sơn Bảo Lộ, 442 Bách Quả Lộ).
    pub skill_states: Vec<SkillStateEntry>,
    /// Runtime stat bonuses evaluated from skill Lua scripts (e.g. `emei.lua`), keyed by `skill_id`.
    pub aura_bonuses: Vec<(u16, AuraStateBonus)>,
    /// Permanent states of the learned passive skills: (skill, level, bonus).
    /// Not saved: see [`Self::refresh_passives`].
    pub passive_bonuses: Vec<(u16, i32, AuraStateBonus)>,
    /// Timed life recovery from healing missiles (269 Băng Tâm Trái Ảnh).
    pub(crate) life_replenish: crate::replenish::LifeReplenish,
    /// True while Town Portal (`Thổ Địa Phù`) is disabled (e.g. inside Đảo Tẩy Tủy `242..=248`).
    pub disabled_use_town_p: bool,
    /// `KPlayer::GetDisabledFuncFlag` bit `0x0400`: blocks `CreateTeam` / `InviteAdd`.
    pub disabled_team: bool,
    /// Active player `KTimerTaskFun` id (0 = none).
    pub timer_task_id: u32,
    /// Remaining frames (18 FPS) for the active player timer task.
    pub timer_rest_frames: u64,
    /// `SetLogoutRV(flag)`: whether disconnecting should send player back to revive point.
    pub logout_rv: bool,
    /// `SetDeathScript(path)`: script executed on player death (e.g. inside a mission).
    pub death_script: String,
    /// `SetPunish(flag)` (`0x081228f0`): whether death applies EXP/money/item penalties (`KNpc::DeathPunish`).
    pub death_punish: bool,
    /// `ForbidChangePK(flag)` (`0x08122a20`): blocks client-initiated PK mode changes (`KPlayerPK::SetNormalPKState`).
    pub forbid_change_pk: bool,
    /// `SetCreateTeam(flag)` (`0x0812e710`): whether the player may create/invite into a team.
    pub allow_create_team: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbradeKind {
    Attack,
    Defend,
    Move,
}

fn abrade_hash(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Default, Clone, Debug)]
pub struct EquipBonuses {
    pub base_min_dmg: i32,
    pub base_max_dmg: i32,
    pub base_defense: i32,
    pub hp: i32,
    /// `86` (`magic_lifemax_p`): max life `+%`.
    pub hp_pct: i32,
    pub mp: i32,
    /// `90` (`magic_manamax_p`): max mana `+%`.
    pub mp_pct: i32,
    pub sp: i32,
    /// `94` (`magic_staminamax_p`): max stamina `+%`.
    pub sp_pct: i32,
    pub hp_regen: i32,
    pub mp_regen: i32,
    pub sp_regen: i32,
    pub str_b: i32,
    pub dex_b: i32,
    pub vit_b: i32,
    pub eng_b: i32,
    pub ar: i32,
    /// `167`: base weapon accuracy % modifier (`magic_attackratingenhance_p`).
    pub ar_pct: i32,
    pub speed_pct: i32,
    pub attack_speed: i32,
    pub cast_speed: i32,
    pub dmg_pct: i32,
    pub flat_dmg: i32,
    pub fire_dmg: i32,
    pub cold_dmg: i32,
    pub light_dmg: i32,
    pub poison_dmg: i32,
    pub in_phys_dmg: i32,
    pub in_cold_dmg: i32,
    pub in_fire_dmg: i32,
    pub in_light_dmg: i32,
    pub in_poison_dmg: i32,
    pub def_flat: i32,
    /// `151` (`magic_adddefense_p`): defense `+%`.
    pub def_pct: i32,
    pub rphy: i32,
    pub rcold: i32,
    pub rlight: i32,
    pub rfire: i32,
    pub rpois: i32,
    /// `155..=160` (`magic_*resmax_p` / `magic_allresmax_p`): raise resist caps above 75%.
    pub rphy_max: i32,
    pub rcold_max: i32,
    pub rlight_max: i32,
    pub rfire_max: i32,
    pub rpois_max: i32,
    pub steal_life_pct: i32,
    pub steal_mana_pct: i32,
    /// `68` / `138` (`magic_stealstamina*_p`): steal stamina `+%`.
    pub steal_stamina_pct: i32,
    pub freeze_reduce: i32,
    /// `107` (`magic_burntimereduce_p`): burn duration reduction `+%`.
    pub burn_reduce: i32,
    pub poison_reduce: i32,
    /// `109` (`magic_poisondamagereduce_v`): flat poison tick damage reduction.
    pub poison_dmg_reduce: i32,
    pub stun_reduce: i32,
    /// `148` (`magic_badstatustimereduce_v`): general bad status time reduction.
    pub bad_status_reduce: i32,
    pub hit_recover: i32,
    pub dmg_to_mana: i32,
    /// `149` (`magic_manashield_p`): mana shield `%`.
    pub mana_shield_pct: i32,
    /// `181` (`magic_dynamicmagicshield_v` / `magicshield`): flat damage reduction per hit (not consumed).
    pub dynamic_magic_shield: i32,
    /// `129..=133` (`magic_*armor_v`): flat elemental damage absorption shields.
    pub physics_armor_v: i32,
    pub cold_armor_v: i32,
    pub fire_armor_v: i32,
    pub poison_armor_v: i32,
    pub light_armor_v: i32,
    pub melee_ret: i32,
    pub melee_ret_pct: i32,
    pub range_ret_pct: i32,
    /// `161..=163`: cold/fire/light enhance `+%`.
    pub cold_enhance: i32,
    pub fire_enhance: i32,
    pub light_enhance: i32,
    pub poison_enhance: i32,
    pub exp_pct: i32,
    pub range_ret: i32,
    /// `69` / `145` (`magic_knockback*_p`): knockback chance `+%`.
    pub knockback_pct: i32,
    pub deadly_strike: i32,
    /// `152` (`magic_fatallystrikeenhance_p`): fatal strike chance `+%`.
    pub fatally_strike: i32,
    /// `173` (`magic_fatallystrikeres_p`): fatal strike resistance `+%`.
    pub fatally_strike_res: i32,
    /// `205` (`magic_returnres_p`): damage return resistance `+%` (capped at 95%).
    pub return_res_p: i32,
    /// `72` / `147` (`magic_stun*_p`): stun chance `+%`.
    pub stun_pct: i32,
    /// `58` (`magic_ignoredefense_p`): ignore target defense `+%`.
    pub ignore_def: i32,
    /// `135` (`magic_lucky_v`): flat lucky points (`m_CurrentLucky`, capped at 100).
    pub lucky: i32,
    pub all_skill: i32,
    /// `140..=144`: Kim, Mộc, Thủy, Hỏa, Thổ.
    pub series_skill: [i32; 5],
    /// `139` with `param3 > 0`: per-skill level bonus (`(skill_id, bonus)`).
    pub specific_skills: Vec<(u16, i32)>,
}

impl EquipBonuses {
    pub fn specific_skill_bonus(&self, skill_id: u16) -> i32 {
        self.specific_skills
            .iter()
            .filter(|&&(sid, _)| sid == skill_id)
            .map(|&(_, v)| v)
            .sum()
    }
}

/// Maximum squared distance for `KTeam::GetAroundTeammateNum` (`0x080e4ee0`): `0xfffff` = 1,048,575.
pub const AROUND_TEAMMATE_DIST_SQ: i64 = 0xfffff;

impl CharacterStats {
    /// Wood-element (`木系`, `series = 1`) Lv 1 starter matching `NewPlayerIni02.ini`.
    pub fn new_wood(tables: &PlayerTables) -> Self {
        Self {
            series: 1,
            level: 1,
            exp: 0,
            next_exp: tables.next_exp(1),
            life: 41,
            life_max: 41,
            mana: 38,
            mana_max: 38,
            stamina: 100,
            stamina_max: 100,
            strength: 20,
            dexterity: 35,
            vitality: 20,
            energy: 25,
            attr_points: 0,
            skill_points: 0,
            walk_speed: tables.walk_speed,
            run_speed: tables.run_speed,
            move_state: MoveState::Stand,
            pk_mode: 0,
            pk_value: 0,
            fight_mode_set: false,
            skills: vec![
                PlayerSkill { id: 53, level: 1, exp: 0 }, // 短兵物理攻击
                PlayerSkill { id: 1, level: 1, exp: 0 },  // 长兵物理攻击
                PlayerSkill { id: 2, level: 1, exp: 0 },  // 远程物理攻击
            ],
            faction: String::new(),
            last_faction: -1,
            camp: 0,
            cur_camp: 0,
            rank: 0,
            world_stat: 0,
            sex: 0,
            cash: 0,
            rev_pos: (53, 0),
            death_rev_pos: None,
            fight_state: 0,
            tasks: HashMap::new(),
            task_temps: HashMap::new(),
            event_items: HashMap::new(),
            notes: Vec::new(),
            equipped: [const { None }; EQUIP_SLOT_COUNT],
            bag: Vec::new(),
            store_box: Vec::new(),
            store_cash: 0,
            stations: Vec::new(),
            waypoints: Vec::new(),
            portal_pos: None,
            lead_level: 1,
            lead_exp: 0,
            equip_hp_bonus: 0,
            equip_mp_bonus: 0,
            equip_sp_bonus: 0,
            equip_ws_bonus: 0,
            equip_speed_bonus: 0,
            horse: false,
            quick_potions: jx_role::starter_quick_potions(),
            life_potion: PotionState::default(),
            mana_potion: PotionState::default(),
            stamina_potion: PotionState::default(),
            skill_states: Vec::new(),
            aura_bonuses: Vec::new(),
            passive_bonuses: Vec::new(),
            life_replenish: Default::default(),
            disabled_use_town_p: false,
            disabled_team: false,
            timer_task_id: 0,
            timer_rest_frames: 0,
            logout_rv: false,
            death_script: String::new(),
            death_punish: true,
            forbid_change_pk: false,
            allow_create_team: true,
        }
    }

    pub fn is_basic_attack(skill_id: u16) -> bool {
        matches!(skill_id, 1 | 2 | 53)
    }

    /// Authentic Kingsoft weapon code (`-1` unarmed, `detail * 100 + particular` when equipped).
    pub fn equipped_weapon_code(&self) -> i32 {
        match &self.equipped[2] {
            None => -1,
            Some(w) => (w.detail as i32) * 100 + (w.particular as i32),
        }
    }

    pub fn is_dead(&self) -> bool {
        self.life <= 0
    }

    /// KPlayer::AddLeadExp: no gain at max level or while dead. Returns true when lead EXP changed.
    pub fn add_lead_exp(&mut self, amount: i64, tables: &PlayerTables) -> bool {
        if amount <= 0 || self.lead_level >= MAX_LEAD_LEVEL || self.is_dead() {
            return false;
        }
        self.lead_exp = self.lead_exp.saturating_add(amount);
        if self.lead_exp >= tables.lead_threshold(self.lead_level) {
            self.lead_level = tables.lead_level_for(self.lead_exp).max(self.lead_level);
        }
        true
    }

    /// Protocol line `lead <level> <exp> <next_threshold>`.
    pub fn lead_line(&self, tables: &PlayerTables) -> String {
        format!(
            "lead {} {} {}\n",
            self.lead_level,
            self.lead_exp,
            tables.lead_threshold(self.lead_level)
        )
    }

    /// Record a quest journal entry (`AddNote`), keeping the latest 30 distinct entries.
    pub fn add_note(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.notes.last().is_some_and(|last| last == trimmed) {
            return;
        }
        self.notes.push(trimmed.to_string());
        if self.notes.len() > 30 {
            let drop_n = self.notes.len() - 30;
            self.notes.drain(0..drop_n);
        }
    }

    /// `KNpc::SetFightMode`: also closes the revenge, even when the value stays the same.
    pub fn set_fight_state(&mut self, state: i32) {
        self.fight_state = state;
        self.fight_mode_set = true;
    }

    /// `KPlayerPK::SetPKValue`.
    pub fn set_pk_value(&mut self, value: i32) {
        self.pk_value = value.clamp(0, crate::pk::MAX_PK_VALUE);
    }

    /// Original `KNpc::DeathPunish(enumDEATH_MODE_NPC_KILL)`:
    /// - EXP loss: 2% of current level's `next_exp` if `level <= 10`, else 4% (clamped to `self.exp`, never de-levels).
    /// - Money loss: loses `cash / 2`; half of the lost amount (`lost_money / 2`) drops on the ground.
    /// Returns `(lost_exp, lost_money, dropped_money)`.
    pub fn apply_npc_death_punish(&mut self) -> (i32, i32, i32) {
        self.apply_npc_death_punish_with_team(0)
    }

    /// Mirrors `KNpc::DeathPunish` (`0x08098140`) for death caused by an NPC:
    /// - Level `<= 10`: loses `2%` of `next_exp`; level `>= 11`: loses `3%`.
    /// - Capped at `130_000` (`0x1fbd0`).
    /// - With `n` nearby teammates (`KTeam::GetAroundTeammateNum`, `0x080e4ee0`, excluding self),
    ///   multiplies loss by `(7 - n) / 7`.
    /// - Clamped to current `exp` (never de-levels).
    /// - Money loss: loses `cash / 2`; drops `lost_money / 2`.
    pub fn apply_npc_death_punish_with_team(&mut self, around_teammates: i32) -> (i32, i32, i32) {
        let lost_exp = if self.exp > 0 {
            let pct: i64 = if self.level <= 10 { 2 } else { 3 };
            let next = self.next_exp.max(0) as i64;
            let raw = if next > 99_999 {
                (next / 100) * pct
            } else {
                (next * pct) / 100
            };
            let mut sub = raw.min(130_000);
            let n = around_teammates.clamp(0, 7) as i64;
            if n > 0 {
                sub = sub * (7 - n) / 7;
            }
            let actual = self.exp.min(sub as i32);
            self.exp -= actual;
            actual
        } else {
            0
        };
        let lost_money = self.cash / 2;
        let dropped_money = if lost_money > 0 {
            self.cash -= lost_money;
            lost_money / 2
        } else {
            0
        };
        (lost_exp, lost_money, dropped_money)
    }

    pub fn learn_magic(&mut self, skill_id: u16, level: i32) {
        let lv = level.max(0);
        if let Some(entry) = self.skills.iter_mut().find(|s| s.id == skill_id) {
            entry.level = entry.level.max(lv);
        } else {
            self.skills.push(PlayerSkill { id: skill_id, level: lv, exp: 0 });
        }
    }

    pub fn del_magic(&mut self, skill_id: u16) {
        self.skills.retain(|s| s.id != skill_id);
    }

    pub fn have_magic(&self, skill_id: u16) -> i32 {
        self.skills
            .iter()
            .find(|s| s.id == skill_id)
            .map(|s| s.level)
            .unwrap_or(-1)
    }

    /// Learned level plus equipment `139` (all skills) and `140..=144` (matching series).
    /// Basic attacks stay at the learned level. Capped at `MAX_SKILLLEVEL - 1` (63).
    pub fn effective_skill_level(&self, skill_id: u16, tables: &PlayerTables) -> i32 {
        let learned = self.have_magic(skill_id);
        if learned < 1 || Self::is_basic_attack(skill_id) {
            return learned;
        }
        let eb = self.compute_equip_bonuses();
        let mut bonus = eb.all_skill.max(0) + eb.specific_skill_bonus(skill_id).max(0);
        if let Some(def) = tables.skill_def(skill_id) {
            if (0..=4).contains(&def.series) {
                bonus += eb.series_skill[def.series as usize].max(0);
            }
        }
        (learned + bonus).clamp(1, 63)
    }

    /// Skills contributing to damage and auras with the current equipment.
    /// Weapon changes must not modify the character's learned skills.
    pub fn skills_with_equip_bonus(&self, tables: &PlayerTables) -> Vec<PlayerSkill> {
        self.skills
            .iter()
            .map(|s| PlayerSkill {
                id: s.id,
                level: if s.level > 0 {
                    self.effective_skill_level(s.id, tables)
                } else {
                    s.level
                },
                exp: s.exp,
            })
            .collect()
    }

    /// Failure code for `KNpc::Cost` (`0x080903f0`) resource types.
    pub fn skill_cost_fail_code(cost_type: u8) -> &'static str {
        match cost_type {
            0 => "no_mana",
            1 => "no_stamina",
            2 => "no_hp",
            _ => "invalid_cost_type",
        }
    }

    /// Check-only `KNpc::Cost(type, cost, 1)` (`0x080903f0`).
    /// `0` = Mana (`+0x118c`), `1` = Stamina (`+0x1194`), `2` = Life (`+0x117c`).
    pub fn can_pay_skill_cost(&self, cost_type: u8, cost: i32) -> bool {
        match cost_type {
            0 => self.mana >= cost,
            1 => self.stamina >= cost,
            2 => self.life >= cost,
            _ => false,
        }
    }

    /// Check-and-deduct `KNpc::Cost(type, cost, 0)` (`0x080903f0`).
    /// Returns `true` and deducts only when `current >= cost`.
    pub fn try_pay_skill_cost(&mut self, cost_type: u8, cost: i32) -> bool {
        match cost_type {
            0 if self.mana >= cost => {
                self.mana -= cost;
                true
            }
            1 if self.stamina >= cost => {
                self.stamina -= cost;
                true
            }
            2 if self.life >= cost => {
                self.life -= cost;
                true
            }
            _ => false,
        }
    }

    /// Equipment steal (`136`/`137`/`138` and aliases `66`/`67`/`68`) plus any skill steal on this hit.
    /// `KNpc::ReceiveDamage` (`0x080a1dd0`): steal is computed strictly from the **physical** HP loss
    /// (clamped to the target's remaining HP before the hit), rounded down (may be `0`).
    pub fn apply_steal(&mut self, phys_hp_lost: i32, skill_life_pct: i32, skill_mana_pct: i32) {
        if phys_hp_lost <= 0 {
            return;
        }
        let eb = self.compute_equip_bonuses();
        let life_pct = eb.steal_life_pct + skill_life_pct.max(0);
        let mana_pct = eb.steal_mana_pct + skill_mana_pct.max(0);
        let stamina_pct = eb.steal_stamina_pct;
        if life_pct > 0 && self.life > 0 {
            let leech = phys_hp_lost * life_pct / 100;
            if leech > 0 {
                self.life = (self.life + leech).min(self.life_max);
            }
        }
        if mana_pct > 0 {
            let leech = phys_hp_lost * mana_pct / 100;
            if leech > 0 {
                self.mana = (self.mana + leech).min(self.mana_max);
            }
        }
        if stamina_pct > 0 {
            let leech = phys_hp_lost * stamina_pct / 100;
            if leech > 0 {
                self.stamina = (self.stamina + leech).min(self.stamina_max);
            }
        }
    }

    /// True when the player wears every distinct unbroken piece of any Hoàng Kim set
    /// (`m_nActiveAllEquip != -1` in `KItemList::GetEquipEnhance` `0x08078f20`).
    pub fn has_full_gold_set(&self) -> bool {
        let mut counts: Vec<(u16, u8, Vec<u16>)> = Vec::new();
        for item in self.equipped.iter().flatten() {
            if item.is_broken() || item.gold_set_id == 0 || item.gold_set_total == 0 || item.gold_id == 0 {
                continue;
            }
            if let Some((_, total, ids)) = counts.iter_mut().find(|(sid, _, _)| *sid == item.gold_set_id) {
                if !ids.contains(&item.gold_id) {
                    ids.push(item.gold_id);
                }
                if ids.len() >= *total as usize {
                    return true;
                }
            } else {
                let total = item.gold_set_total;
                if total <= 1 {
                    return true;
                }
                counts.push((item.gold_set_id, total, vec![item.gold_id]));
            }
        }
        false
    }

    /// Count how many hidden attributes (`0..=3`) on worn `slot` are unlocked via Five Elements,
    /// or all 3 for EVERY worn unbroken slot when wearing a complete Hoàng Kim set
    /// (`KItemList::GetEquipEnhance` `0x08078f20`).
    pub fn equip_active_count(&self, slot: usize) -> u8 {
        let Some(item) = self.equipped.get(slot).and_then(Option::as_ref) else {
            return 0;
        };
        if item.is_broken() {
            return 0;
        }
        // `KItemList::GetEquipEnhance` (`0x08078f20`, `0x08078f42..0x08078f4a` / `0x08078f69..0x08078f6f`):
        // horse slot (`itempart_horse == 10`) always returns 3 before reading `ms_ActivedEquip`.
        if slot == 10 {
            return 3;
        }
        if self.has_full_gold_set() {
            return 3;
        }
        let mut count = u8::from(accrues(self.series, item.series));
        for &act_slot in &ACTIVATED_BY[slot] {
            if let Some(other) = self.equipped.get(act_slot).and_then(Option::as_ref) {
                if !other.is_broken() && accrues(other.series, item.series) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn compute_equip_bonuses(&self) -> EquipBonuses {
        let mut b = EquipBonuses::default();
        let equipped_weapon = self.equipped[2].as_ref().filter(|w| !w.is_broken());
        for (slot, item_opt) in self.equipped.iter().enumerate() {
            if slot == 10 && !self.horse {
                continue;
            }
            let Some(item) = item_opt else { continue };
            if item.is_broken() {
                continue;
            }
            let active = self.equip_active_count(slot) as usize;
            b.base_min_dmg += item.min_dmg;
            b.base_max_dmg += item.max_dmg.max(item.min_dmg);
            b.base_defense += item.defense;
            b.ar_pct += item.attack_rating_pct;
            for (idx, line) in item.magic.iter().enumerate() {
                // Even indices (0,2,4) = dòng hiện; odd indices (1,3,5) = dòng ẩn unlocked by Five Elements.
                // Horses (`detail == 10`) store their always-active SHXT base attributes in `magic`.
                if item.detail != 10 && (idx & 1) == 1 && (idx >> 1) >= active {
                    continue;
                }
                match line.attr_id {
                    56 | 166 => b.ar += line.val,
                    57 | 167 => b.ar_pct += line.val,
                    58 => b.ignore_def += line.val,
                    66 | 136 => b.steal_life_pct += line.val,
                    67 | 137 => b.steal_mana_pct += line.val,
                    68 | 138 => b.steal_stamina_pct += line.val,
                    69 | 145 => b.knockback_pct += line.val,
                    70 | 146 => b.deadly_strike += line.val,
                    72 | 147 => b.stun_pct += line.val,
                    85 => b.hp += line.val,
                    86 => b.hp_pct += line.val,
                    88 => b.hp_regen += line.val,
                    89 => b.mp += line.val,
                    90 => b.mp_pct += line.val,
                    92 => b.mp_regen += line.val,
                    93 => b.sp += line.val,
                    94 => b.sp_pct += line.val,
                    96 => b.sp_regen += line.val,
                    97 => b.str_b += line.val,
                    98 => b.dex_b += line.val,
                    99 => b.vit_b += line.val,
                    100 => b.eng_b += line.val,
                    101 => b.rpois += line.val,
                    102 => b.rfire += line.val,
                    103 => b.rlight += line.val,
                    104 => b.rphy += line.val,
                    105 => b.rcold += line.val,
                    106 => b.freeze_reduce += line.val,
                    107 => b.burn_reduce += line.val,
                    108 => b.poison_reduce += line.val,
                    109 => b.poison_dmg_reduce += line.val,
                    110 => b.stun_reduce += line.val,
                    111 => b.speed_pct += line.val,
                    113 => b.hit_recover += line.val,
                    114 => {
                        b.rphy += line.val;
                        b.rcold += line.val;
                        b.rfire += line.val;
                        b.rlight += line.val;
                        b.rpois += line.val;
                    }
                    115 => b.attack_speed += line.val,
                    116 => b.cast_speed += line.val,
                    117 => b.melee_ret += line.val,
                    118 => b.melee_ret_pct += line.val,
                    119 => b.range_ret += line.val,
                    120 => b.range_ret_pct += line.val,
                    121 => b.flat_dmg += line.val,
                    122 => b.fire_dmg += line.val,
                    123 => b.cold_dmg += line.val,
                    124 => b.light_dmg += line.val,
                    125 => b.poison_dmg += line.val,
                    126 => {
                        // Mirrors `KNpcAttribModify::AddPhysicsDamageP` (`jx_linux_y` `0x080b18a0` / `minhphung:153`):
                        // `param3.abs()`: 6=all, 7=range, 8=melee, 9=unarmed, 0..=5=specific melee particular.
                        let weapon = equipped_weapon.map_or(-1, |_| self.equipped_weapon_code());
                        if weapon_matches_add_physics_damage_p(line.param3, weapon) {
                            b.dmg_pct += line.val;
                        }
                    }
                    129 => b.physics_armor_v += line.val,
                    130 => b.cold_armor_v += line.val,
                    131 => b.fire_armor_v += line.val,
                    132 => b.poison_armor_v += line.val,
                    133 => b.light_armor_v += line.val,
                    134 => b.dmg_to_mana += line.val,
                    135 => b.lucky += line.val,
                    139 => {
                        if line.param3 > 0 {
                            b.specific_skills.push((line.param3 as u16, line.val));
                        } else {
                            b.all_skill += line.val;
                        }
                    }
                    140 => b.series_skill[0] += line.val,
                    141 => b.series_skill[1] += line.val,
                    142 => b.series_skill[2] += line.val,
                    143 => b.series_skill[3] += line.val,
                    144 => b.series_skill[4] += line.val,
                    148 => b.bad_status_reduce += line.val,
                    149 => b.mana_shield_pct += line.val,
                    150 => b.def_flat += line.val,
                    151 => b.def_pct += line.val,
                    152 => b.fatally_strike += line.val,
                    155 => b.rphy_max += line.val,
                    156 => b.rcold_max += line.val,
                    157 => b.rfire_max += line.val,
                    158 => b.rlight_max += line.val,
                    159 => b.rpois_max += line.val,
                    160 => {
                        b.rphy_max += line.val;
                        b.rcold_max += line.val;
                        b.rfire_max += line.val;
                        b.rlight_max += line.val;
                        b.rpois_max += line.val;
                    }
                    161 => b.cold_enhance += line.val,
                    162 => b.fire_enhance += line.val,
                    163 => b.light_enhance += line.val,
                    164 => b.poison_enhance += line.val,
                    168 => b.in_phys_dmg += line.val,
                    169 => b.in_cold_dmg += line.val,
                    170 => b.in_fire_dmg += line.val,
                    171 => b.in_light_dmg += line.val,
                    172 => b.in_poison_dmg += line.val,
                    173 => b.fatally_strike_res += line.val,
                    176 => b.exp_pct += line.val,
                    181 => b.dynamic_magic_shield += line.val,
                    205 => b.return_res_p += line.val,
                    _ => {}
                }
            }
        }
        for ab in self.state_bonuses() {
            b.hit_recover += ab.hit_recover;
            b.freeze_reduce += ab.freeze_reduce;
            b.poison_reduce += ab.poison_reduce;
            b.stun_reduce += ab.stun_reduce;
            b.rphy += ab.all_res_p + ab.rphy;
            b.rcold += ab.all_res_p + ab.rcold;
            b.rfire += ab.all_res_p + ab.rfire;
            b.rlight += ab.all_res_p + ab.rlight;
            b.rpois += ab.all_res_p + ab.rpois;
            b.def_flat += ab.add_def;
            b.ar_pct += ab.ar_pct;
            b.attack_speed += ab.attack_speed;
            b.cast_speed += ab.cast_speed;
            b.fire_dmg += ab.add_fire_dmg;
            b.in_fire_dmg += ab.add_fire_magic;
            b.melee_ret_pct += ab.melee_ret_pct;
            b.range_ret_pct += ab.range_ret_pct;
            b.mana_shield_pct += ab.mana_shield_pct;
            b.dynamic_magic_shield += ab.dynamic_magic_shield;
            b.mp_pct += ab.mana_max_pct;
            b.mp_regen += ab.mana_regen;
            b.return_res_p += ab.return_res_p;
            b.fatally_strike_res += ab.fatally_strike_res;
        }
        b
    }

    /// True when wielding a non-broken ranged weapon (`detail == 1`: phi tiêu, phi đao, tụ tiễn).
    pub fn has_ranged_weapon(&self) -> bool {
        self.equipped[2]
            .as_ref()
            .is_some_and(|w| !w.is_broken() && w.detail == 1)
    }

    pub fn damage_min(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        // Mirrors `KPlayer::SetNpcPhysicsDamage` (`0x080c38a0`) + `KItemList::GetWeaponDamage` (`0x08077d70`):
        // ranged weapons add `m_nCurDexterity / 5`, melee & unarmed add `m_nCurStrength / 5` (no `+ 1`).
        // Percent scaling truncates toward zero (`/ 100`, no `+ 50`).
        let scaling_stat = if self.has_ranged_weapon() {
            self.dexterity + eb.dex_b
        } else {
            self.strength + eb.str_b
        };
        let eq = ((eb.base_min_dmg + eb.flat_dmg) * (100 + eb.dmg_pct)) / 100;
        scaling_stat / 5 + eq
    }

    pub fn damage_max(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        let scaling_stat = if self.has_ranged_weapon() {
            self.dexterity + eb.dex_b
        } else {
            self.strength + eb.str_b
        };
        let eq = ((eb.base_max_dmg + eb.flat_dmg) * (100 + eb.dmg_pct)) / 100;
        scaling_stat / 5 + eq
    }

    /// Mirrors `KNpc::AppendSkillEffect(bIsPhysical, ..)`: equipment elemental damage (attrs 122..125)
    /// is snapshotted into the missile at cast time, and only for physical (outer) skills.
    pub fn snapshot_equip_elem_damage(&self, eval: &mut EvaluatedSkillDamage) {
        let eb = self.compute_equip_bonuses();
        // `magic_ignoredefense_p` (58): equipment stacks with skill ignore-defense %, clamped 0..=100.
        eval.ignore_def = (eval.ignore_def + eb.ignore_def).clamp(0, 100);
        // `magic_poisonenhance_p` (164 + passive Ngũ Độc Kỳ Kinh): the poison interval becomes
        // `interval * (100 - enhance) / 100` while the total poison time stays, so poison ticks more often.
        let enh = (eval.poison_enh + eb.poison_enhance).clamp(0, 99);
        eval.poison_enh = enh;
        if enh > 0 && eval.poison_dmg > 0 {
            let c_old = eval.poison_interval.max(1);
            let total = (eval.poison_ticks.max(1) as u64) * c_old;
            let c_new = (c_old * (100 - enh) as u64 / 100).max(1);
            eval.poison_interval = c_new;
            eval.poison_ticks = total.div_ceil(c_new).clamp(1, 255) as u8;
        }
        eval.stun_pct += eb.stun_pct.max(0);
        eval.knockback_pct += eb.knockback_pct.max(0);
        eval.fatally_strike_pct += eb.fatally_strike.max(0);
        // `KNpc::CalcFireAttribDamage` (`0x08092c10`): `m_CurrentFireEnhance` boosts ONLY the
        // skill's own `firedamage_v` `max` (`nValue[2]`), NOT `min`, `addfiremagic_v`, Energy,
        // `addfiredamage_v`, or equipment fire damage.
        let fire_enh = i64::from(eval.fire_enh)
            + i64::from(eb.fire_enhance)
            + self.aura_bonuses.iter().map(|(_, ab)| i64::from(ab.fire_enhance_p)).sum::<i64>();
        if fire_enh > 0 && eval.fire_max > 0 {
            let bonus = i64::from(eval.fire_max).saturating_mul(fire_enh) / 100;
            eval.elem_dmg = (i64::from(eval.elem_dmg).saturating_add(bonus))
                .min(i64::from(i32::MAX)) as i32;
            if eval.elem_channels.iter().any(|&v| v > 0) {
                eval.elem_channels[2] = (i64::from(eval.elem_channels[2]).saturating_add(bonus))
                    .min(i64::from(i32::MAX)) as i32;
            }
        }
        let eq_cold_enh: i32 = eb.cold_enhance.max(0);
        let total_cold_enh: i32 = (eq_cold_enh + eval.cold_enh).max(0);
        // `KNpc::CalcLightAttribDamage` (`0x08092960`): `min += (max - min) * enhance / 100`.
        // For a value that is already rolled, this closes the same part of its distance to the maximum.
        let light_enh = eval.light_enh + eb.light_enhance;
        if light_enh > 0 && eval.elem == Some(SkillElement::Light) {
            let add = (eval.light_gap as i64 * light_enh as i64 / 100) as i32;
            eval.elem_dmg += add;
            if eval.elem_channels.iter().any(|&v| v > 0) {
                eval.elem_channels[3] += add;
            }
        }
        if !eval.is_outer {
            // Inner (nội công) skills: only the matching-element inner line adds to the skill's
            // own elemental damage (attrs 168..172: Kim=physics, Thủy=cold, Hỏa=fire, Thổ=light, Mộc=poison).
            if eval.elem_dmg > 0 {
                let (add, ch_idx) = match eval.elem {
                    None => (eb.in_phys_dmg, 0usize),
                    Some(SkillElement::Cold) => (eb.in_cold_dmg, 1usize),
                    Some(SkillElement::Fire) if eval.fire_max > 0 => (eb.in_fire_dmg, 2usize),
                    Some(SkillElement::Fire) => (0, 2usize),
                    Some(SkillElement::Light) => (eb.in_light_dmg, 3usize),
                    Some(SkillElement::Poison) => (eb.in_poison_dmg, 4usize),
                };
                let add = add.max(0);
                eval.elem_dmg += add;
                if eval.elem_channels.iter().any(|&v| v > 0) {
                    eval.elem_channels[ch_idx] += add;
                }
                // `CalcColdAttribDamage` (`0x08092810`): `cold_enhance` adds to slow frames (`nValue[1]`), NOT damage.
                // `CalcLightAttribDamage` (`0x08092960`): `light_enhance` pulls min toward max (`apply_light_enhance`), NOT flat %.
            }
            if eq_cold_enh > 0 && eval.has_skill_cold {
                eval.slow_frames = eval.slow_frames.saturating_add(eq_cold_enh as u64);
            }
            let eq_in_poison = eb.in_poison_dmg.max(0);
            if eq_in_poison > 0 && eval.elem == Some(SkillElement::Poison) && eval.poison_dmg > 0 {
                let c1 = eval.poison_interval.max(1);
                let t1 = (eval.poison_ticks.max(1) as u64) * c1;
                let (d, t, c) = mix_poison(eval.poison_dmg as u64, t1, c1, eq_in_poison as u64, 60, 10);
                eval.poison_dmg = d.clamp(1, i32::MAX as u64) as i32;
                eval.poison_interval = c;
                eval.poison_ticks = t.div_ceil(c).clamp(1, 255) as u8;
            }
            return;
        }
        eval.eq_fire = eval.eq_fire.saturating_add(eb.fire_dmg.max(0));
        eval.eq_cold = eb.cold_dmg.max(0);
        // `CalcColdAttribDamage` (`0x08092810`):
        // - Skill part: `nValue[1] = skill.nValue[1] + m_CurrentColdEnhance`.
        // - Outer part: `max(nValue[1], m_CurrentColdDamage.nValue[1] + m_CurrentColdEnhance)`.
        if eq_cold_enh > 0 && eval.has_skill_cold {
            eval.slow_frames = eval.slow_frames.saturating_add(eq_cold_enh as u64);
        }
        let eq_add_cold_time = cold_time_from_add_cold_damage_v(eval.eq_cold);
        let outer_cold_time = eval.add_cold_time.max(eq_add_cold_time);
        if outer_cold_time > 0 && (eval.has_skill_cold || eval.eq_cold > 0 || eval.add_cold_time > 0) {
            eval.slow_frames = eval
                .slow_frames
                .max(outer_cold_time.saturating_add(total_cold_enh as u64));
        }
        eval.eq_light = eval.eq_light.saturating_add(eb.light_dmg.max(0));
        let eq_poison = eb.poison_dmg.max(0);
        // `AppendSkillEffect` mixes equipment poison into the skill's own poison attrib at cast time
        // (`MixPoisonDamage`); without a skill poison it becomes the missile's poison on its own.
        if eq_poison > 0 && eval.elem == Some(SkillElement::Poison) && eval.poison_dmg > 0 {
            let c1 = eval.poison_interval.max(1);
            let t1 = (eval.poison_ticks.max(1) as u64) * c1;
            let (d, t, c) = mix_poison(eval.poison_dmg as u64, t1, c1, eq_poison as u64, 60, 10);
            eval.poison_dmg = d.clamp(1, i32::MAX as u64) as i32;
            eval.poison_interval = c;
            eval.poison_ticks = t.div_ceil(c).clamp(1, 255) as u8;
        } else {
            eval.eq_poison = eq_poison;
        }
    }

    /// `KNpc::SetImmediatelySkillEffect` / `ReceiveDamage`: capped by `FreezeTimeReduceMax = 77`.
    pub fn freeze_frames_after_reduce(&self, frames: u64) -> u64 {
        crate::combat::apply_freeze_time_reduce(frames, self.compute_equip_bonuses().freeze_reduce)
    }

    /// `KNpc::ReceiveDamage` (`0x080a1dd0`): capped at 75% (`frames / 4` at `>= 75%`).
    pub fn poison_frames_after_reduce(&self, frames: u64) -> u64 {
        crate::combat::apply_poison_or_stun_time_reduce(frames, self.compute_equip_bonuses().poison_reduce)
    }

    /// `KNpc::ReceiveDamage` (`0x080a1dd0`): capped at 75% (`frames / 4` at `>= 75%`).
    pub fn stun_frames_after_reduce(&self, frames: u64) -> u64 {
        crate::combat::apply_poison_or_stun_time_reduce(frames, self.compute_equip_bonuses().stun_reduce)
    }

    pub fn attack_rating(&self) -> i32 {
        self.attack_rating_with(0)
    }

    /// Attack rating of one skill: `KNpc::AppendSkillEffect` (`0x08092d30`) adds its `attackrating_p`.
    pub fn attack_rating_with(&self, skill_pct: i32) -> i32 {
        self.attack_rating_snapshot().with_skill(skill_pct)
    }

    pub(crate) fn attack_rating_snapshot(&self) -> AttackRatingSnapshot {
        let eb = self.compute_equip_bonuses();
        let dex = i64::from(self.dexterity) + i64::from(eb.dex_b);
        AttackRatingSnapshot {
            base: (dex * 4 - 28).max(0) + i64::from(eb.ar),
            percent: i64::from(eb.ar_pct),
        }
    }

    pub fn defense(&self) -> i32 {
        let eb = self.compute_equip_bonuses();
        let eff_dex = self.dexterity + eb.dex_b;
        let eq_def = eb.base_defense + eb.def_flat;
        let baiguolu = if self.has_skill_state(442) { 15 } else { 0 };
        let base = eff_dex / 4 + eq_def + baiguolu;
        if eb.def_pct != 0 {
            (base * (100 + eb.def_pct).max(0) / 100).max(0)
        } else {
            base
        }
    }

    /// Authentic `KNpc::SetStateSkillEffect` (`0x080a11b0`) semantics:
    /// - New `skill_id`: inserts when `frames > 0`.
    /// - Same `skill_id` & `frames == 0`: removes state.
    /// - Same `skill_id` & `state_type != 0`: replaces level and refreshes `remaining_frames`.
    /// - Same `skill_id` & `force == true` (`state_type == 0`): replaces level, keeps `remaining_frames`.
    /// - Same `skill_id` & same `level`: refreshes `remaining_frames`.
    /// - Same `skill_id` & higher `level`: replaces level, KEEPS existing `remaining_frames`.
    /// - Same `skill_id` & lower `level`: rejects (keeps existing level and `remaining_frames`).
    pub fn apply_skill_state(&mut self, skill_id: u16, level: i32, frames: i32) -> bool {
        self.apply_skill_state_ex(skill_id, level, frames, 0, false)
    }

    pub fn apply_skill_state_ex(
        &mut self,
        skill_id: u16,
        level: i32,
        frames: i32,
        state_type: i32,
        force: bool,
    ) -> bool {
        if skill_id == 0 || level <= 0 || frames < 0 {
            return false;
        }
        if let Some(idx) = self.skill_states.iter().position(|s| s.skill_id == skill_id) {
            if frames == 0 {
                self.skill_states.remove(idx);
                return true;
            }
            let existing = &mut self.skill_states[idx];
            if force || state_type != 0 {
                existing.level = level;
                if state_type != 0 {
                    existing.remaining_frames = frames;
                }
                return true;
            }
            if existing.level == level {
                existing.remaining_frames = frames;
                return true;
            }
            if existing.level < level {
                existing.level = level;
                return true;
            }
            return false;
        }
        if frames == 0 {
            return false;
        }
        self.skill_states.push(SkillStateEntry {
            skill_id,
            level,
            remaining_frames: frames,
        });
        true
    }

    /// Bonuses of the timed states and of the passive skills.
    fn state_bonuses(&self) -> impl Iterator<Item = &AuraStateBonus> {
        self.aura_bonuses.iter().map(|(_, b)| b).chain(self.passive_bonuses.iter().map(|(_, _, b)| b))
    }

    /// `KSkill::CastPassivitySkill` (`0x08100ab0`): a learned passive skill is a state without an end.
    /// Reads the scripts only when a passive skill or its level changed. Returns `true` for a change.
    pub fn refresh_passives<R>(&mut self, tables: &PlayerTables, root: impl FnOnce() -> R) -> bool
    where
        R: std::ops::Deref<Target = DataRoot>,
    {
        let now: Vec<(u16, i32)> = self
            .skills
            .iter()
            .filter(|s| s.level > 0 && tables.skill_def(s.id).is_some_and(|d| d.is_passive()))
            .map(|s| (s.id, self.effective_skill_level(s.id, tables)))
            .collect();
        if now.iter().copied().eq(self.passive_bonuses.iter().map(|&(id, lv, _)| (id, lv))) {
            return false;
        }
        let root = root();
        self.passive_bonuses = now
            .into_iter()
            .map(|(id, lv)| {
                let attrs = tables
                    .skill_def(id)
                    .map(|d| eval_skill_script_attribs(&root, &d.lvl_set_script, &d.lvl_settings, lv))
                    .unwrap_or_default();
                let (bonus, _) = crate::aura::extract_timed_bonus_from_attrs(&attrs);
                // `evaluate_skill_damage_with_passives_and_energy` already adds the damage lines.
                let bonus = AuraStateBonus {
                    add_fire_dmg: 0,
                    add_fire_magic: 0,
                    fire_enhance_p: 0,
                    mana_regen: attrs.get("manareplenish_v").map_or(0, |v| v.0),
                    ..bonus
                };
                (id, lv, bonus)
            })
            .collect();
        drop(root);
        self.recalc_equip_bonuses(tables);
        true
    }

    pub fn set_aura_bonus(&mut self, skill_id: u16, bonus: AuraStateBonus) {
        if let Some((_, existing)) = self.aura_bonuses.iter_mut().find(|(id, _)| *id == skill_id) {
            *existing = bonus;
        } else {
            self.aura_bonuses.push((skill_id, bonus));
        }
    }

    /// Tick all active timed skill states by 1 server frame (18 FPS).
    /// Returns `true` if any state expired on this tick.
    pub fn tick_skill_states(&mut self) -> bool {
        if let Some(ref mut p) = self.portal_pos {
            p.remaining_frames -= 1;
            if p.remaining_frames <= 0 {
                self.portal_pos = None;
            }
        }
        if self.skill_states.is_empty() {
            if !self.aura_bonuses.is_empty() {
                self.aura_bonuses.clear();
                return true;
            }
            return false;
        }
        let before = self.skill_states.len();
        for s in &mut self.skill_states {
            s.remaining_frames -= 1;
        }
        self.skill_states.retain(|s| s.remaining_frames > 0);
        let expired = self.skill_states.len() != before;
        if expired {
            let active: Vec<u16> = self.skill_states.iter().map(|s| s.skill_id).collect();
            self.aura_bonuses.retain(|(id, _)| active.contains(id));
        }
        expired
    }

    pub fn has_skill_state(&self, skill_id: u16) -> bool {
        self.skill_states
            .iter()
            .any(|s| s.skill_id == skill_id && s.remaining_frames > 0)
    }

    /// Total character Lucky (`m_CurrentLucky`, capped at 100):
    /// base task lucky + equipment `magic_lucky_v` (135) + 10 when skill 441 (Thiên Sơn Bảo Lộ) is active.
    pub fn lucky(&self) -> i32 {
        let base = self.tasks.get(&9991).copied().unwrap_or(0);
        let equip_bonus = self.compute_equip_bonuses().lucky;
        let state_bonus = if self.has_skill_state(441) { 10 } else { 0 };
        (base + equip_bonus + state_bonus).clamp(0, 100)
    }

    /// EXP multiplier from active skill states (2x when skill 440 Tiên Thảo Lộ is active).
    pub fn exp_multiplier(&self) -> i32 {
        if self.has_skill_state(440) { 2 } else { 1 }
    }

    /// SHXT extension attr `176` (G only): `+%` experience from kills. No Minh Phụng counterpart.
    pub fn exp_bonus_pct(&self) -> i32 {
        self.compute_equip_bonuses().exp_pct.max(0)
    }

    /// Uncapped `(base_res, max_res)` per channel `[phys, cold, light, fire, poison]`
    /// so `mitigate_channel` can apply `seriesdamage_p` BEFORE capping (matching `KNpc::ReceiveDamage`).
    pub fn resistances_raw_and_max(&self, tables: &PlayerTables) -> [(i32, i32); 5] {
        let [phys, cold, light, fire, poison] =
            tables.series[(self.series as usize).min(4)].base_resistances(self.level);
        let eb = self.compute_equip_bonuses();
        [
            (phys + eb.rphy, (75 + eb.rphy_max).clamp(0, 95)),
            (cold + eb.rcold, (75 + eb.rcold_max).clamp(0, 95)),
            (light + eb.rlight, (75 + eb.rlight_max).clamp(0, 95)),
            (fire + eb.rfire, (75 + eb.rfire_max).clamp(0, 95)),
            (poison + eb.rpois, (75 + eb.rpois_max).clamp(0, 95)),
        ]
    }

    pub fn resistances(&self, tables: &PlayerTables) -> (i32, i32, i32, i32, i32) {
        let [phys, cold, light, fire, poison] =
            tables.series[(self.series as usize).min(4)].base_resistances(self.level);
        let eb = self.compute_equip_bonuses();
        (
            (phys + eb.rphy).clamp(-100, (75 + eb.rphy_max).clamp(0, 100)),
            (cold + eb.rcold).clamp(-100, (75 + eb.rcold_max).clamp(0, 100)),
            (light + eb.rlight).clamp(-100, (75 + eb.rlight_max).clamp(0, 100)),
            (fire + eb.rfire).clamp(-100, (75 + eb.rfire_max).clamp(0, 100)),
            (poison + eb.rpois).clamp(-100, (75 + eb.rpois_max).clamp(0, 100)),
        )
    }

    pub fn recalc_equip_bonuses(&mut self, tables: &PlayerTables) {
        let g = &tables.series[(self.series as usize).min(4)];
        let eb = self.compute_equip_bonuses();
        let mut aura_life_max_pct = 0i32;
        let mut aura_speed_pct = 0i32;
        for ab in self.state_bonuses() {
            aura_speed_pct += ab.speed_pct;
            aura_life_max_pct += ab.life_max_pct;
        }
        // Khớp `jx_linux_y` 6.0 Bạch Kim: nhân % trên chỉ số gốc `m_LifeMax`/`m_ManaMax`/`m_StaminaMax`
        // (LifeMaxP `0x080ae440`, ManaMaxP `0x080ae2a0`, StaminaMaxP `0x080adeb0`).
        let base_life_no_eq = (self.life_max - self.equip_hp_bonus).max(1);
        let eq_hp = eb.hp + eb.vit_b * g.life_per_vitality;
        let new_hp = eq_hp + base_life_no_eq * (eb.hp_pct + aura_life_max_pct) / 100;
        let base_mana_no_eq = (self.mana_max - self.equip_mp_bonus).max(1);
        let eq_mp = eb.mp + eb.eng_b * g.mana_per_energy;
        let new_mp = eq_mp + base_mana_no_eq * eb.mp_pct / 100;
        let base_sp_no_eq = (self.stamina_max - self.equip_sp_bonus).max(1);
        let eq_sp = eb.sp + eb.vit_b * g.stamina_per_vitality;
        let new_sp = eq_sp + base_sp_no_eq * eb.sp_pct / 100;
        let total_speed_pct = eb.speed_pct + aura_speed_pct;
        let new_ws = if total_speed_pct > 0 {
            (tables.walk_speed * total_speed_pct / 100).max(1)
        } else {
            0
        };
        let new_rs = if total_speed_pct > 0 {
            (tables.run_speed * total_speed_pct / 100).max(1)
        } else {
            0
        };

        self.life_max = (self.life_max - self.equip_hp_bonus + new_hp).max(1);
        self.mana_max = (self.mana_max - self.equip_mp_bonus + new_mp).max(1);
        self.stamina_max = (self.stamina_max - self.equip_sp_bonus + new_sp).max(1);
        self.walk_speed = (self.walk_speed - self.equip_ws_bonus + new_ws).max(1);
        self.run_speed = (self.run_speed - self.equip_speed_bonus + new_rs).max(1);
        self.life = self.life.min(self.life_max);
        self.mana = self.mana.min(self.mana_max);
        self.stamina = self.stamina.min(self.stamina_max);

        self.equip_hp_bonus = new_hp;
        self.equip_mp_bonus = new_mp;
        self.equip_sp_bonus = new_sp;
        self.equip_ws_bonus = new_ws;
        self.equip_speed_bonus = new_rs;
    }

    /// Abrade worn equipment matching `data/client/settings/item/abraderate.ini`,
    /// `KItem::Abrade` (`0x08070380`) and `KItemSet::GetAbradeRange` (`0x08081de0`):
    /// - `[Attack]`: Weapon=256 (all others 0)
    /// - `[Defend]`: Head/Body/Belt/Cuff=320, Foot=0
    /// - `[Move]`: Foot=2560, Horse=5120 (only when mounted)
    /// - `[Repair]`: WarningBaseline=5
    /// Returns `(changed, notices)`.
    pub fn abrade_equipped(&mut self, kind: AbradeKind, seed: u64) -> (bool, Vec<String>) {
        let slots: &[(usize, u64)] = match kind {
            AbradeKind::Attack => &[(2, 256)],
            AbradeKind::Defend => &[(0, 320), (3, 320), (4, 320), (5, 320)],
            AbradeKind::Move => &[(9, 2560), (10, 5120)],
        };
        let is_mounted = self.horse;
        let mut changed = false;
        let mut notices = Vec::new();
        for &(slot, range) in slots {
            if range == 0 || (kind == AbradeKind::Move && slot == 10 && !is_mounted) {
                continue;
            }
            let Some(item) = self.equipped.get_mut(slot).and_then(Option::as_mut) else {
                continue;
            };
            if item.max_durability <= 0 || item.durability <= 0 || item.is_indestructible() {
                continue;
            }
            let roll = abrade_hash(seed ^ ((slot as u64).wrapping_add(1).wrapping_mul(0x517C_C1B7)));
            if roll % range == 0 {
                item.durability = (item.durability - 1).max(0);
                changed = true;
                if item.durability == 0 {
                    notices.push(format!(
                        "Trang bị [{}] đã hỏng (độ bền 0/{})!",
                        item.name, item.max_durability
                    ));
                } else if item.durability <= 5 {
                    notices.push(format!(
                        "Trang bị [{}] sắp hỏng (độ bền {}/{})!",
                        item.name, item.durability, item.max_durability
                    ));
                }
            }
        }
        (changed, notices)
    }

    pub fn ensure_grids_placed(&mut self) {
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        grid_ensure_all_placed(&mut self.store_box, STORE_BOX_TABS, STORE_BOX_GRID_W, STORE_BOX_GRID_H);
    }

    fn find_stack_target(items: &[ItemInstance], tab: u8, gx: u8, gy: u8, exclude_uid: Option<u32>, src: &ItemInstance) -> Option<usize> {
        if !src.is_stackable() {
            return None;
        }
        items.iter().position(|dst| {
            exclude_uid != Some(dst.uid)
                && dst.grid_tab == tab
                && dst.grid_x != u8::MAX
                && dst.grid_y != u8::MAX
                && gx >= dst.grid_x
                && gx < dst.grid_x.saturating_add(dst.width.max(1))
                && gy >= dst.grid_y
                && gy < dst.grid_y.saturating_add(dst.height.max(1))
                && dst.can_stack_with(src)
                && dst.count < POTION_MAX_STACK
        })
    }

    fn set_place(items: &mut [ItemInstance], uid: u32, (tab, gx, gy): (u8, u8, u8)) {
        if let Some(it) = items.iter_mut().find(|i| i.uid == uid) {
            (it.grid_tab, it.grid_x, it.grid_y) = (tab, gx, gy);
        }
    }

    /// Moves item `uid` from one room to a place in the other, and the item that was there back.
    fn exchange_between(
        source: &mut Vec<ItemInstance>,
        target: &mut Vec<ItemInstance>,
        uid: u32,
        to: (u8, u8, u8),
        (other, back): (u32, (u8, u8, u8)),
    ) {
        let (Some(i), Some(j)) =
            (source.iter().position(|it| it.uid == uid), target.iter().position(|it| it.uid == other))
        else {
            return;
        };
        std::mem::swap(&mut source[i], &mut target[j]);
        Self::set_place(source, other, back);
        Self::set_place(target, uid, to);
    }

    pub fn add_to_bag(&mut self, mut item: ItemInstance) -> Result<(u8, u8, u8), ItemInstance> {
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        if item.is_stackable() && item.count > 0 {
            let mut last_pos = None;
            for existing in &mut self.bag {
                if item.count == 0 {
                    break;
                }
                if existing.can_stack_with(&item) && existing.count < POTION_MAX_STACK {
                    let add = (POTION_MAX_STACK - existing.count).min(item.count);
                    existing.count += add;
                    item.count -= add;
                    last_pos = Some((existing.grid_tab, existing.grid_x, existing.grid_y));
                }
            }
            if item.count == 0 {
                return Ok(last_pos.unwrap_or((0, 0, 0)));
            }
        }
        let (w, h) = item.dims();
        let pref_tab = (item.grid_tab < BAG_TABS).then_some(item.grid_tab);
        let Some((tab, gx, gy)) = grid_find_first_fit(&self.bag, BAG_TABS, pref_tab, BAG_GRID_W, BAG_GRID_H, w, h, None)
        else {
            return Err(item);
        };
        item.grid_tab = tab;
        item.grid_x = gx;
        item.grid_y = gy;
        self.bag.push(item);
        Ok((tab, gx, gy))
    }

    /// Returns the item that made room, if there was one.
    pub fn move_in_bag(&mut self, uid: u32, tab: u8, gx: u8, gy: u8) -> Result<Option<u32>, &'static str> {
        if tab >= BAG_TABS {
            return Err("invalid_tab");
        }
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        let idx = self.bag.iter().position(|i| i.uid == uid).ok_or("no_item")?;
        if let Some(dst_idx) = Self::find_stack_target(&self.bag, tab, gx, gy, Some(uid), &self.bag[idx]) {
            let space = POTION_MAX_STACK.saturating_sub(self.bag[dst_idx].count);
            let transfer = space.min(self.bag[idx].count);
            self.bag[dst_idx].count += transfer;
            self.bag[idx].count -= transfer;
            if self.bag[idx].count == 0 {
                self.bag.remove(idx);
            }
            return Ok(None);
        }
        let (w, h) = self.bag[idx].dims();
        if !grid_can_place(&self.bag, tab, BAG_GRID_W, BAG_GRID_H, gx as usize, gy as usize, w, h, Some(uid)) {
            let (other, back) =
                plan_exchange(&self.bag, BAG_TABS, None, uid, (tab, gx, gy), BAG_GRID_W, BAG_GRID_H).ok_or("no_space")?;
            Self::set_place(&mut self.bag, uid, (tab, gx, gy));
            Self::set_place(&mut self.bag, other, back);
            return Ok(Some(other));
        }
        self.bag[idx].grid_tab = tab;
        self.bag[idx].grid_x = gx;
        self.bag[idx].grid_y = gy;
        Ok(None)
    }

    pub fn split_in_bag(
        &mut self,
        uid: u32,
        split_qty: u16,
        next_uid: &mut impl FnMut() -> u32,
    ) -> Result<u32, &'static str> {
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        let idx = self.bag.iter().position(|i| i.uid == uid).ok_or("no_item")?;
        if !self.bag[idx].is_stackable() {
            return Err("not_stackable");
        }
        let cur = self.bag[idx].count;
        if cur <= 1 || split_qty == 0 || split_qty >= cur {
            return Err("bad_qty");
        }
        let (w, h) = self.bag[idx].dims();
        let pref_tab = Some(self.bag[idx].grid_tab);
        let Some((tab, gx, gy)) = grid_find_first_fit(&self.bag, BAG_TABS, pref_tab, BAG_GRID_W, BAG_GRID_H, w, h, None)
        else {
            return Err("bag_full");
        };
        self.bag[idx].count -= split_qty;
        let mut split_item = self.bag[idx].clone();
        let new_uid = next_uid();
        split_item.uid = new_uid;
        split_item.count = split_qty;
        split_item.grid_tab = tab;
        split_item.grid_x = gx;
        split_item.grid_y = gy;
        self.bag.push(split_item);
        Ok(new_uid)
    }

    /// Returns the name of the item, and the item that came back in exchange.
    pub fn put_in_store_box(
        &mut self,
        uid: u32,
        target: Option<(u8, u8, u8)>,
    ) -> Result<(String, Option<u32>), &'static str> {
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        grid_ensure_all_placed(&mut self.store_box, STORE_BOX_TABS, STORE_BOX_GRID_W, STORE_BOX_GRID_H);
        let pos = self.bag.iter().position(|i| i.uid == uid).ok_or("no_item")?;
        let name = self.bag[pos].name.clone();
        if let Some((ttab, tx, ty)) = target {
            if ttab >= STORE_BOX_TABS {
                return Err("invalid_tab");
            }
            if let Some(dst_idx) = Self::find_stack_target(&self.store_box, ttab, tx, ty, None, &self.bag[pos]) {
                let space = POTION_MAX_STACK.saturating_sub(self.store_box[dst_idx].count);
                let transfer = space.min(self.bag[pos].count);
                self.store_box[dst_idx].count += transfer;
                self.bag[pos].count -= transfer;
                if self.bag[pos].count == 0 {
                    self.bag.remove(pos);
                }
                return Ok((name, None));
            }
        } else if self.bag[pos].is_stackable() {
            for dst in &mut self.store_box {
                if self.bag[pos].count == 0 {
                    break;
                }
                if dst.can_stack_with(&self.bag[pos]) && dst.count < POTION_MAX_STACK {
                    let add = (POTION_MAX_STACK - dst.count).min(self.bag[pos].count);
                    dst.count += add;
                    self.bag[pos].count -= add;
                }
            }
            if self.bag[pos].count == 0 {
                self.bag.remove(pos);
                return Ok((name, None));
            }
        }
        let (w, h) = self.bag[pos].dims();
        let (tab, gx, gy) = match target {
            Some((ttab, tx, ty)) => {
                if !grid_can_place(
                    &self.store_box,
                    ttab,
                    STORE_BOX_GRID_W,
                    STORE_BOX_GRID_H,
                    tx as usize,
                    ty as usize,
                    w,
                    h,
                    None,
                ) {
                    let exchange =
                        plan_exchange(&self.bag, BAG_TABS, Some(&self.store_box), uid, (ttab, tx, ty), BAG_GRID_W, BAG_GRID_H)
                            .ok_or("box_no_space")?;
                    Self::exchange_between(&mut self.bag, &mut self.store_box, uid, (ttab, tx, ty), exchange);
                    return Ok((name, Some(exchange.0)));
                }
                (ttab, tx, ty)
            }
            None => grid_find_first_fit(
                &self.store_box,
                STORE_BOX_TABS,
                None,
                STORE_BOX_GRID_W,
                STORE_BOX_GRID_H,
                w,
                h,
                None,
            )
            .ok_or("box_full")?,
        };
        let mut item = self.bag.remove(pos);
        item.grid_tab = tab;
        item.grid_x = gx;
        item.grid_y = gy;
        self.store_box.push(item);
        Ok((name, None))
    }

    /// Returns the name of the item, and the item that came back in exchange.
    pub fn take_from_store_box(
        &mut self,
        uid: u32,
        target: Option<(u8, u8, u8)>,
    ) -> Result<(String, Option<u32>), &'static str> {
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        grid_ensure_all_placed(&mut self.store_box, STORE_BOX_TABS, STORE_BOX_GRID_W, STORE_BOX_GRID_H);
        let pos = self.store_box.iter().position(|i| i.uid == uid).ok_or("no_item")?;
        let name = self.store_box[pos].name.clone();
        if let Some((ttab, tx, ty)) = target {
            if ttab >= BAG_TABS {
                return Err("invalid_tab");
            }
            if let Some(dst_idx) = Self::find_stack_target(&self.bag, ttab, tx, ty, None, &self.store_box[pos]) {
                let space = POTION_MAX_STACK.saturating_sub(self.bag[dst_idx].count);
                let transfer = space.min(self.store_box[pos].count);
                self.bag[dst_idx].count += transfer;
                self.store_box[pos].count -= transfer;
                if self.store_box[pos].count == 0 {
                    self.store_box.remove(pos);
                }
                return Ok((name, None));
            }
        } else if self.store_box[pos].is_stackable() {
            for dst in &mut self.bag {
                if self.store_box[pos].count == 0 {
                    break;
                }
                if dst.can_stack_with(&self.store_box[pos]) && dst.count < POTION_MAX_STACK {
                    let add = (POTION_MAX_STACK - dst.count).min(self.store_box[pos].count);
                    dst.count += add;
                    self.store_box[pos].count -= add;
                }
            }
            if self.store_box[pos].count == 0 {
                self.store_box.remove(pos);
                return Ok((name, None));
            }
        }
        let (w, h) = self.store_box[pos].dims();
        let (tab, gx, gy) = match target {
            Some((ttab, tx, ty)) => {
                if !grid_can_place(
                    &self.bag,
                    ttab,
                    BAG_GRID_W,
                    BAG_GRID_H,
                    tx as usize,
                    ty as usize,
                    w,
                    h,
                    None,
                ) {
                    let exchange =
                        plan_exchange(&self.store_box, STORE_BOX_TABS, Some(&self.bag), uid, (ttab, tx, ty), STORE_BOX_GRID_W, STORE_BOX_GRID_H)
                            .ok_or("bag_no_space")?;
                    Self::exchange_between(&mut self.store_box, &mut self.bag, uid, (ttab, tx, ty), exchange);
                    return Ok((name, Some(exchange.0)));
                }
                (ttab, tx, ty)
            }
            None => grid_find_first_fit(
                &self.bag,
                BAG_TABS,
                None,
                BAG_GRID_W,
                BAG_GRID_H,
                w,
                h,
                None,
            )
            .ok_or("bag_full")?,
        };
        let mut item = self.store_box.remove(pos);
        item.grid_tab = tab;
        item.grid_x = gx;
        item.grid_y = gy;
        self.bag.push(item);
        Ok((name, None))
    }

    /// Returns the item that made room, if there was one.
    pub fn move_in_store_box(&mut self, uid: u32, tab: u8, gx: u8, gy: u8) -> Result<Option<u32>, &'static str> {
        if tab >= STORE_BOX_TABS {
            return Err("invalid_tab");
        }
        grid_ensure_all_placed(&mut self.store_box, STORE_BOX_TABS, STORE_BOX_GRID_W, STORE_BOX_GRID_H);
        let idx = self.store_box.iter().position(|i| i.uid == uid).ok_or("no_item")?;
        if let Some(dst_idx) = Self::find_stack_target(&self.store_box, tab, gx, gy, Some(uid), &self.store_box[idx]) {
            let space = POTION_MAX_STACK.saturating_sub(self.store_box[dst_idx].count);
            let transfer = space.min(self.store_box[idx].count);
            self.store_box[dst_idx].count += transfer;
            self.store_box[idx].count -= transfer;
            if self.store_box[idx].count == 0 {
                self.store_box.remove(idx);
            }
            return Ok(None);
        }
        let (w, h) = self.store_box[idx].dims();
        if !grid_can_place(
            &self.store_box,
            tab,
            STORE_BOX_GRID_W,
            STORE_BOX_GRID_H,
            gx as usize,
            gy as usize,
            w,
            h,
            Some(uid),
        ) {
            let (other, back) =
                plan_exchange(&self.store_box, STORE_BOX_TABS, None, uid, (tab, gx, gy), STORE_BOX_GRID_W, STORE_BOX_GRID_H).ok_or("box_no_space")?;
            Self::set_place(&mut self.store_box, uid, (tab, gx, gy));
            Self::set_place(&mut self.store_box, other, back);
            return Ok(Some(other));
        }
        self.store_box[idx].grid_tab = tab;
        self.store_box[idx].grid_x = gx;
        self.store_box[idx].grid_y = gy;
        Ok(None)
    }

    pub fn split_in_store_box(
        &mut self,
        uid: u32,
        split_qty: u16,
        next_uid: &mut impl FnMut() -> u32,
    ) -> Result<u32, &'static str> {
        grid_ensure_all_placed(&mut self.store_box, STORE_BOX_TABS, STORE_BOX_GRID_W, STORE_BOX_GRID_H);
        let idx = self.store_box.iter().position(|i| i.uid == uid).ok_or("no_item")?;
        if !self.store_box[idx].is_stackable() {
            return Err("not_stackable");
        }
        let cur = self.store_box[idx].count;
        if cur <= 1 || split_qty == 0 || split_qty >= cur {
            return Err("bad_qty");
        }
        let (w, h) = self.store_box[idx].dims();
        let pref_tab = Some(self.store_box[idx].grid_tab);
        let Some((tab, gx, gy)) = grid_find_first_fit(
            &self.store_box,
            STORE_BOX_TABS,
            pref_tab,
            STORE_BOX_GRID_W,
            STORE_BOX_GRID_H,
            w,
            h,
            None,
        ) else {
            return Err("box_full");
        };
        self.store_box[idx].count -= split_qty;
        let mut split_item = self.store_box[idx].clone();
        let new_uid = next_uid();
        split_item.uid = new_uid;
        split_item.count = split_qty;
        split_item.grid_tab = tab;
        split_item.grid_x = gx;
        split_item.grid_y = gy;
        self.store_box.push(split_item);
        Ok(new_uid)
    }

    /// `KItemList::EnoughAttrib` (`0x080775d0`) + `KItemList::CanEquip` (`0x080777d0`).
    /// Checks all 8 SHXT requirement types (`32..=39`): current `str/dex/vit/eng >= req`,
    /// `level >= req_level`, `series == req_series`, `sex == req_sex`, `faction == req_faction`.
    /// Enum value `0` is valid for series (Kim), sex (Male), and faction (Thiếu Lâm).
    pub fn check_equip_requirements(&self, item: &ItemInstance) -> Result<(), &'static str> {
        if self.level < item.req_level {
            return Err("req_level");
        }
        if let Some(req_series) = item.req_series {
            if self.series != req_series {
                return Err("req_series");
            }
        }
        if let Some(req_sex) = item.req_sex {
            if self.sex != req_sex as i32 {
                return Err("req_sex");
            }
        }
        if let Some(req_fac) = item.req_faction {
            if faction_id_from_str(&self.faction) != Some(req_fac) {
                return Err("req_faction");
            }
        }
        if item.req_str > 0 || item.req_dex > 0 || item.req_vit > 0 || item.req_eng > 0 {
            let eb = self.compute_equip_bonuses();
            if item.req_str > 0 && self.strength + eb.str_b < item.req_str {
                return Err("req_str");
            }
            if item.req_dex > 0 && self.dexterity + eb.dex_b < item.req_dex {
                return Err("req_dex");
            }
            if item.req_vit > 0 && self.vitality + eb.vit_b < item.req_vit {
                return Err("req_vit");
            }
            if item.req_eng > 0 && self.energy + eb.eng_b < item.req_eng {
                return Err("req_eng");
            }
        }
        Ok(())
    }

    pub fn equip_from_bag(&mut self, uid: u32, tables: &PlayerTables) -> Result<String, &'static str> {
        self.equip_from_bag_slot(uid, None, tables)
    }

    pub fn equip_from_bag_slot(
        &mut self,
        uid: u32,
        target_slot: Option<usize>,
        tables: &PlayerTables,
    ) -> Result<String, &'static str> {
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        let idx = self
            .bag
            .iter()
            .position(|i| i.uid == uid)
            .ok_or("no_item")?;
        let item = &self.bag[idx];
        if item.genre == ITEM_GENRE_MEDICINE {
            return Err("is_medicine");
        }
        if item.genre != ITEM_GENRE_EQUIP {
            return Err("not_equip");
        }
        self.check_equip_requirements(item)?;
        let slots = equip_slots_for_detail(item.detail);
        let slot = if let Some(req_slot) = target_slot {
            if !slots.contains(&req_slot) {
                return Err("wrong_slot");
            }
            req_slot
        } else {
            *slots
                .iter()
                .find(|&&s| self.equipped[s].is_none())
                .or_else(|| slots.first())
                .ok_or("invalid_slot")?
        };

        // Check if swapping out an existing worn item will fit in the bag after removing `uid`.
        let swap_pos = if let Some(old_item) = &self.equipped[slot] {
            let (ow, oh) = old_item.dims();
            let pref = (item.grid_tab, item.grid_x, item.grid_y);
            if pref.1 != u8::MAX
                && pref.2 != u8::MAX
                && grid_can_place(
                    &self.bag,
                    pref.0,
                    BAG_GRID_W,
                    BAG_GRID_H,
                    pref.1 as usize,
                    pref.2 as usize,
                    ow,
                    oh,
                    Some(uid),
                )
            {
                Some(pref)
            } else {
                Some(
                    grid_find_first_fit(
                        &self.bag,
                        BAG_TABS,
                        Some(item.grid_tab),
                        BAG_GRID_W,
                        BAG_GRID_H,
                        ow,
                        oh,
                        Some(uid),
                    )
                    .ok_or("bag_full")?,
                )
            }
        } else {
            None
        };

        let mut new_item = self.bag.remove(idx);
        new_item.grid_x = u8::MAX;
        new_item.grid_y = u8::MAX;
        new_item.grid_tab = 0;
        let name = new_item.name.clone();
        if let Some(mut old_item) = self.equipped[slot].replace(new_item) {
            let (tab, gx, gy) = swap_pos.unwrap_or((0, 0, 0));
            old_item.grid_tab = tab;
            old_item.grid_x = gx;
            old_item.grid_y = gy;
            self.bag.insert(idx, old_item);
        }
        self.recalc_equip_bonuses(tables);
        Ok(name)
    }

    pub fn equip_from_store_box(
        &mut self,
        uid: u32,
        target_slot: Option<usize>,
        tables: &PlayerTables,
    ) -> Result<String, &'static str> {
        grid_ensure_all_placed(&mut self.store_box, STORE_BOX_TABS, STORE_BOX_GRID_W, STORE_BOX_GRID_H);
        let idx = self
            .store_box
            .iter()
            .position(|i| i.uid == uid)
            .ok_or("no_item")?;
        let item = &self.store_box[idx];
        if item.genre == ITEM_GENRE_MEDICINE {
            return Err("is_medicine");
        }
        if item.genre != ITEM_GENRE_EQUIP {
            return Err("not_equip");
        }
        self.check_equip_requirements(item)?;
        let slots = equip_slots_for_detail(item.detail);
        let slot = if let Some(req_slot) = target_slot {
            if !slots.contains(&req_slot) {
                return Err("wrong_slot");
            }
            req_slot
        } else {
            *slots
                .iter()
                .find(|&&s| self.equipped[s].is_none())
                .or_else(|| slots.first())
                .ok_or("invalid_slot")?
        };

        let swap_pos = if let Some(old_item) = &self.equipped[slot] {
            let (ow, oh) = old_item.dims();
            let pref = (item.grid_tab, item.grid_x, item.grid_y);
            if pref.1 != u8::MAX
                && pref.2 != u8::MAX
                && grid_can_place(
                    &self.store_box,
                    pref.0,
                    STORE_BOX_GRID_W,
                    STORE_BOX_GRID_H,
                    pref.1 as usize,
                    pref.2 as usize,
                    ow,
                    oh,
                    Some(uid),
                )
            {
                Some(pref)
            } else {
                Some(
                    grid_find_first_fit(
                        &self.store_box,
                        STORE_BOX_TABS,
                        Some(item.grid_tab),
                        STORE_BOX_GRID_W,
                        STORE_BOX_GRID_H,
                        ow,
                        oh,
                        Some(uid),
                    )
                    .ok_or("box_full")?,
                )
            }
        } else {
            None
        };

        let mut new_item = self.store_box.remove(idx);
        new_item.grid_x = u8::MAX;
        new_item.grid_y = u8::MAX;
        new_item.grid_tab = 0;
        let name = new_item.name.clone();
        if let Some(mut old_item) = self.equipped[slot].replace(new_item) {
            let (tab, gx, gy) = swap_pos.unwrap_or((0, 0, 0));
            old_item.grid_tab = tab;
            old_item.grid_x = gx;
            old_item.grid_y = gy;
            self.store_box.insert(idx, old_item);
        }
        self.recalc_equip_bonuses(tables);
        Ok(name)
    }

    pub fn unequip_slot(&mut self, slot: usize, tables: &PlayerTables) -> Result<String, &'static str> {
        self.unequip_slot_to(slot, None, tables)
    }

    /// `target` is the page and the cell of the bag; without it the item goes to the first free place.
    pub fn unequip_slot_to(
        &mut self,
        slot: usize,
        target: Option<(u8, u8, u8)>,
        tables: &PlayerTables,
    ) -> Result<String, &'static str> {
        if slot >= EQUIP_SLOT_COUNT {
            return Err("invalid_slot");
        }
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        let Some(ref worn) = self.equipped[slot] else {
            return Err("empty_slot");
        };
        let (w, h) = worn.dims();
        let (tab, gx, gy) = match target {
            Some((tab, ..)) if tab >= BAG_TABS => return Err("invalid_tab"),
            Some((tab, gx, gy)) => {
                if !grid_can_place(&self.bag, tab, BAG_GRID_W, BAG_GRID_H, gx as usize, gy as usize, w, h, None) {
                    return Err("bag_no_space");
                }
                (tab, gx, gy)
            }
            None => grid_find_first_fit(&self.bag, BAG_TABS, None, BAG_GRID_W, BAG_GRID_H, w, h, None)
                .ok_or("bag_full")?,
        };
        let mut item = self.equipped[slot].take().unwrap();
        if slot == 10 {
            self.horse = false;
        }
        let name = item.name.clone();
        item.grid_tab = tab;
        item.grid_x = gx;
        item.grid_y = gy;
        self.bag.push(item);
        self.recalc_equip_bonuses(tables);
        Ok(name)
    }

    pub fn remove_from_bag(&mut self, uid: u32) -> Option<ItemInstance> {
        let idx = self.bag.iter().position(|i| i.uid == uid)?;
        Some(self.bag.remove(idx))
    }

    pub fn clear_potion_states(&mut self) {
        self.life_potion.clear();
        self.mana_potion.clear();
        self.stamina_potion.clear();
    }

    /// Runs every server frame (18 FPS), applying `m_LifeState`/`m_ManaState` ticks every `GAME_UPDATE_TIME` (10) frames.
    pub fn tick_potions(&mut self) -> bool {
        if self.is_dead() {
            let had = self.life_potion.remaining_frames > 0
                || self.mana_potion.remaining_frames > 0
                || self.stamina_potion.remaining_frames > 0;
            self.clear_potion_states();
            return had;
        }
        let mut changed = false;
        let (hp_heal, hp_end) = self.life_potion.tick_frame();
        if hp_heal > 0 && self.life < self.life_max {
            self.life = (self.life + hp_heal).min(self.life_max);
            changed = true;
        } else if hp_end {
            changed = true;
        }
        let (mp_heal, mp_end) = self.mana_potion.tick_frame();
        if mp_heal > 0 && self.mana < self.mana_max {
            self.mana = (self.mana + mp_heal).min(self.mana_max);
            changed = true;
        } else if mp_end {
            changed = true;
        }
        let (sp_heal, sp_end) = self.stamina_potion.tick_frame();
        if sp_heal > 0 && self.stamina < self.stamina_max {
            self.stamina = (self.stamina + sp_heal).min(self.stamina_max);
            changed = true;
        } else if sp_end {
            changed = true;
        }
        changed
    }

    pub fn potion_count(&self, detail: u8, level: i32) -> i32 {
        self.bag
            .iter()
            .filter(|i| i.genre == ITEM_GENRE_MEDICINE && i.detail == detail as u16 && i.level == level)
            .map(|i| i.count as i32)
            .sum()
    }

    pub fn bag_genre_count(&self, genre: u8) -> i32 {
        self.bag
            .iter()
            .filter(|i| i.genre == genre)
            .map(|i| i.count as i32)
            .sum()
    }

    pub fn consume_bag_genre(&mut self, genre: u8) -> bool {
        let Some((idx, _)) = self
            .bag
            .iter()
            .enumerate()
            .filter(|(_, i)| i.genre == genre && i.count > 0)
            .min_by_key(|(_, i)| i.count)
        else {
            return false;
        };
        if self.bag[idx].count <= 1 {
            self.bag.remove(idx);
        } else {
            self.bag[idx].count -= 1;
        }
        true
    }

    pub fn bag_gdp_count(&self, genre: u8, detail: u16, particular: u16) -> i32 {
        self.bag
            .iter()
            .filter(|i| i.genre == genre && i.detail == detail && i.particular == particular)
            .map(|i| i.count as i32)
            .sum()
    }

    pub fn has_duplicate_quick_gdp(
        &self,
        exclude_slot_idx: usize,
        genre: u8,
        detail: u16,
        particular: u16,
    ) -> bool {
        self.quick_potions.iter().enumerate().any(|(idx, slot)| {
            idx != exclude_slot_idx
                && slot.is_some_and(|q| {
                    q.genre == genre && q.detail == detail && q.particular == particular
                })
        })
    }

    pub fn quick_potion_count(&self, slot_idx: usize) -> i32 {
        self.quick_potions
            .get(slot_idx)
            .and_then(|o| *o)
            .map(|q| match q.genre {
                ITEM_GENRE_MEDICINE => self.potion_count(q.detail as u8, q.level),
                ITEM_GENRE_TOWNPORTAL => self.bag_genre_count(ITEM_GENRE_TOWNPORTAL),
                ITEM_GENRE_MAGIC => self.bag_gdp_count(ITEM_GENRE_MAGIC, q.detail, q.particular),
                _ => 0,
            })
            .unwrap_or(0)
    }

    pub fn add_potion<'a>(
        &mut self,
        catalog: &'a ItemCatalog,
        detail: u8,
        level: i32,
        qty: u16,
        next_uid: &mut impl FnMut() -> u32,
    ) -> Result<&'a PotionTemplate, &'static str> {
        let tpl = catalog.potion(detail, level).ok_or("no_potion")?;
        if qty == 0 {
            return Err("bad_qty");
        }
        let existing_space: usize = self
            .bag
            .iter()
            .filter(|i| i.genre == ITEM_GENRE_MEDICINE && i.detail == detail as u16 && i.level == level)
            .map(|i| POTION_MAX_STACK.saturating_sub(i.count) as usize)
            .sum();
        grid_ensure_all_placed(&mut self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        let free_slots = grid_free_cells(&self.bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        if existing_space + free_slots * (POTION_MAX_STACK as usize) < qty as usize {
            return Err("bag_full");
        }

        let mut rem = qty;
        for it in &mut self.bag {
            if rem == 0 {
                break;
            }
            if it.genre == ITEM_GENRE_MEDICINE
                && it.detail == detail as u16
                && it.level == level
                && it.count < POTION_MAX_STACK
            {
                let add = (POTION_MAX_STACK - it.count).min(rem);
                it.count += add;
                rem -= add;
            }
        }
        while rem > 0 {
            let chunk = rem.min(POTION_MAX_STACK);
            if let Some(stack) = catalog.make_potion(next_uid(), detail, level, chunk) {
                if self.add_to_bag(stack).is_err() {
                    return Err("bag_full");
                }
            }
            rem -= chunk;
        }
        if detail <= 2 {
            let slot_idx = detail as usize;
            if (self.quick_potions[slot_idx].is_none() || self.quick_potion_count(slot_idx) == 0)
                && !self.has_duplicate_quick_gdp(slot_idx, ITEM_GENRE_MEDICINE, detail as u16, 0)
            {
                self.quick_potions[slot_idx] = Some(QuickPotionRef {
                    genre: ITEM_GENRE_MEDICINE,
                    detail: detail as u16,
                    particular: 0,
                    level,
                });
            }
        }
        Ok(tpl)
    }

    pub fn consume_potion(&mut self, detail: u8, level: i32) -> bool {
        let Some((idx, _)) = self
            .bag
            .iter()
            .enumerate()
            .filter(|(_, i)| {
                i.genre == ITEM_GENRE_MEDICINE
                    && i.detail == detail as u16
                    && i.level == level
                    && i.count > 0
            })
            .min_by_key(|(_, i)| i.count)
        else {
            return false;
        };
        self.bag[idx].count -= 1;
        if self.bag[idx].count == 0 {
            self.bag.remove(idx);
        }
        true
    }

    pub fn apply_potion_template(&mut self, tpl: &PotionTemplate) -> Result<(), &'static str> {
        if self.is_dead() {
            return Err("player_dead");
        }
        for eff in &tpl.effects {
            match eff.attr_id {
                153 => self.life_potion.apply(eff.rate, eff.frames),
                154 => self.mana_potion.apply(eff.rate, eff.frames),
                95 => self.stamina_potion.apply(eff.rate, eff.frames),
                109 => {}
                _ => {}
            }
        }
        if self.move_state == MoveState::Sit {
            self.move_state = MoveState::Stand;
        }
        Ok(())
    }

    pub fn inv_lines(&self) -> String {
        let mut out = String::new();
        for (slot, item_opt) in self.equipped.iter().enumerate() {
            if let Some(item) = item_opt {
                let act = self.equip_active_count(slot);
                out.push_str(&format!("eq {slot} {}\n", item.protocol_fields(act)));
            }
        }
        for (idx, item) in self.bag.iter().enumerate() {
            out.push_str(&format!("bag {idx} {}\n", item.protocol_fields(0)));
        }
        out.push_str(&self.skill_bonus_line());
        out.push_str("inv_end\n");
        out
    }

    /// Skill levels of the worn equipment, for the skill popup of the client:
    /// `skill_bonus <all> <Kim> <Mộc> <Thủy> <Hỏa> <Thổ> [<skill>:<levels>]...`
    pub fn skill_bonus_line(&self) -> String {
        let eb = self.compute_equip_bonuses();
        let [metal, wood, water, fire, earth] = eb.series_skill;
        let mut out = format!("skill_bonus {} {metal} {wood} {water} {fire} {earth}", eb.all_skill);
        for (id, levels) in &eb.specific_skills {
            out.push_str(&format!(" {id}:{levels}"));
        }
        out.push('\n');
        out
    }

    /// Runs every `GAME_UPDATE_TIME = 10` ticks (10/18s = 0.556s):
    /// Matches original `KNpc::DoRun()` where stamina loss is commented out (`PLAYER_STAMINA_LOSS` unused),
    /// so running does not drain stamina. Walking/running recover +1, standing/sitting recover +2.
    /// When sitting (`do_sit` in `KNpc::ProcessState`), recovers 0.3% max HP & MP (min 1) per tick.
    pub fn tick_update(&mut self) {
        if self.is_dead() {
            self.move_state = MoveState::Stand;
            return;
        }
        match self.move_state {
            MoveState::Run | MoveState::Walk => {
                self.stamina = (self.stamina + 1).min(self.stamina_max);
            }
            MoveState::Stand => {
                self.stamina = (self.stamina + 2).min(self.stamina_max);
            }
            MoveState::Sit => {
                self.stamina = (self.stamina + 2).min(self.stamina_max);
                if self.life > 0 && self.life < self.life_max {
                    let add = (self.life_max * 3 / 1000).max(1);
                    self.life = (self.life + add).min(self.life_max);
                }
                if self.mana < self.mana_max {
                    let add = (self.mana_max * 3 / 1000).max(1);
                    self.mana = (self.mana + add).min(self.mana_max);
                }
            }
        }
    }

    /// Runs every `GAME_UPDATE_TIME = 10` ticks (10/18s = 0.556s), matching `KNpc::ProcessState` (`0x0809f6f0`):
    /// - No base +1 HP/MP regen and no 54-frame combat gate in the original binary.
    /// - Only applies equipment `hp_regen` / `mp_regen` and equipment `sp_regen` (`sp_regen / 4` while running).
    /// - Never revives a dead player.
    pub fn tick_regen(&mut self, _in_combat: bool) -> bool {
        if self.is_dead() {
            return false;
        }
        let eb = self.compute_equip_bonuses();
        let mut changed = false;
        if eb.hp_regen != 0 && self.life > 0 {
            let next = (self.life + eb.hp_regen).clamp(0, self.life_max);
            if next != self.life {
                self.life = next;
                changed = true;
            }
        }
        if eb.mp_regen != 0 {
            let next = (self.mana + eb.mp_regen).clamp(0, self.mana_max);
            if next != self.mana {
                self.mana = next;
                changed = true;
            }
        }
        if eb.sp_regen > 0 && self.stamina < self.stamina_max {
            let gain = if self.move_state == MoveState::Run {
                eb.sp_regen / 4
            } else {
                eb.sp_regen
            };
            if gain > 0 {
                self.stamina = (self.stamina + gain).min(self.stamina_max);
                changed = true;
            }
        }
        changed
    }

    /// Exact match to `jx_linux_y::_CalcPlayerExpByLevel` (`0x080bf2b0`).
    pub fn calc_player_exp_by_level(raw_exp: i32, player_level: i32, target_level: i32) -> i32 {
        if raw_exp <= 0 {
            return 0;
        }
        if player_level >= 100 && target_level < 90 {
            return 1;
        }
        let d = player_level - target_level;
        let gained = if d <= -70 {
            raw_exp
        } else if d <= -55 {
            ((raw_exp as i64) * (-19 * d as i64 - 1030) / 300) as i32
        } else {
            let abs_d = d.abs();
            if abs_d <= 5 {
                raw_exp
            } else if abs_d <= 15 {
                ((raw_exp as i64) * (25 - abs_d as i64) / 20) as i32
            } else {
                raw_exp / 2
            }
        };
        gained.max(1)
    }

    pub fn add_combat_exp(&mut self, raw_exp: i32, target_level: i32, tables: &PlayerTables) -> (i32, i32) {
        if raw_exp <= 0 {
            return (0, 0);
        }
        let gained = Self::calc_player_exp_by_level(raw_exp, self.level, target_level);
        let levels = self.add_exp(gained, tables);
        (gained, levels)
    }

    /// Mirrors `KPlayer::AddSelfExp` (`0x080c9840`):
    /// - Grants no combat EXP when `fight_state == 0` or dead.
    /// - Applies `_CalcPlayerExpByLevel` FIRST, then `exp_mult` and `exp_bonus_pct`.
    pub fn add_combat_exp_boosted(
        &mut self,
        raw_exp: i32,
        target_level: i32,
        exp_mult: i32,
        exp_pct: i32,
        tables: &PlayerTables,
    ) -> (i32, i32) {
        if raw_exp <= 0 || self.fight_state == 0 || self.is_dead() {
            return (0, 0);
        }
        let by_lv = Self::calc_player_exp_by_level(raw_exp, self.level, target_level);
        let gained = ((by_lv.saturating_mul(exp_mult) as i64 * (100 + exp_pct) as i64) / 100)
            .max(1) as i32;
        let levels = self.add_exp(gained, tables);
        (gained, levels)
    }

    /// Mirrors `KPlayer::DirectAddExp` (`0x080c95e0`) + `KPlayer::LevelUp` (`0x080c8f30`):
    /// - Uses `i64` intermediates to avoid overflow on large grants.
    /// - Levels up at most ONCE per call and resets `exp` to `0` (overflow is dropped).
    /// - Clamps negative EXP debt at `-next_exp`; at `MAX_LEVEL`, positive EXP cannot push `exp > 0`.
    pub fn add_exp(&mut self, amount: i32, tables: &PlayerTables) -> i32 {
        if amount == 0 {
            return 0;
        }
        if amount > 0 && self.level >= MAX_LEVEL && self.exp >= 0 {
            return 0;
        }
        let next = self.next_exp.max(1) as i64;
        let max_exp = if self.level >= MAX_LEVEL { 0 } else { next };
        let new_exp = (self.exp as i64)
            .saturating_add(amount as i64)
            .clamp(-next, max_exp);
        if self.level < MAX_LEVEL && new_exp >= next {
            self.exp = 0;
            self.shift_level(1, tables);
            return 1;
        }
        self.exp = new_exp as i32;
        0
    }

    /// The level and what comes with it: points, maximums and the EXP of the next level.
    /// A gain fills life, mana and stamina.
    fn shift_level(&mut self, delta: i32, tables: &PlayerTables) {
        let growth = &tables.series[(self.series as usize).min(4)];
        let stamina = if self.sex == 1 { growth.stamina_female_per_level } else { growth.stamina_male_per_level };
        self.level += delta;
        self.attr_points = self.attr_points.saturating_add(ATTR_POINTS_PER_LEVEL * delta).max(0);
        self.skill_points = self.skill_points.saturating_add(delta).max(0);
        self.life_max = (self.life_max + growth.life_per_level * delta).max(1);
        self.stamina_max = (self.stamina_max + stamina * delta).max(1);
        self.mana_max = (self.mana_max + growth.mana_per_level * delta).max(1);
        if delta > 0 {
            self.life = self.life_max;
            self.mana = self.mana_max;
            self.stamina = self.stamina_max;
        } else {
            self.life = self.life.min(self.life_max);
            self.mana = self.mana.min(self.mana_max);
            self.stamina = self.stamina.min(self.stamina_max);
        }
        self.next_exp = tables.next_exp(self.level);
    }

    /// Moves the character to `level` (kept in `1..=MAX_LEVEL`) with no EXP in it. Returns false
    /// when it is there already.
    ///
    /// Going down takes back the points of the lost levels, so all skills go to level 0 and, when
    /// the free attribute points are too few, the attributes go back to their base. Skills do not
    /// tell if they were paid with points, so they give back at most what the new level is worth.
    pub fn set_level(&mut self, level: i32, tables: &PlayerTables) -> bool {
        let delta = level.clamp(1, MAX_LEVEL) - self.level;
        if delta == 0 {
            return false;
        }
        if delta < 0 {
            let free = self.skill_points;
            let refund = self.reset_skill_levels();
            if self.attr_points < ATTR_POINTS_PER_LEVEL * -delta {
                self.reset_stats(tables);
            }
            self.shift_level(delta, tables);
            let most = free.saturating_add(self.level - 1);
            self.skill_points = free.saturating_add(refund).saturating_add(delta).clamp(0, most);
        } else {
            self.shift_level(delta, tables);
        }
        self.exp = 0;
        true
    }

    /// `KSkillList::ClearSkillLevel`: every skill but the basic attacks stays learned at level 0.
    /// Returns the sum of the levels.
    pub fn reset_skill_levels(&mut self) -> i32 {
        let mut sum: i32 = 0;
        for s in self.skills.iter_mut().filter(|s| !Self::is_basic_attack(s.id)) {
            sum = sum.saturating_add(s.level.max(0));
            s.level = 0;
        }
        sum
    }

    /// `DoClearPropCore`: the attributes go back to their base and give their points back.
    fn reset_stats(&mut self, tables: &PlayerTables) {
        let bonus = self.tasks.get(&TASK_BONUS_STATS).copied().unwrap_or(0).to_le_bytes();
        let base = BASE_STATS[(self.series as usize).min(4)];
        let now = [
            (StatKind::Strength, self.strength),
            (StatKind::Dexterity, self.dexterity),
            (StatKind::Vitality, self.vitality),
            (StatKind::Energy, self.energy),
        ];
        for (i, (kind, value)) in now.into_iter().enumerate() {
            self.adjust_stat_delta(kind, (base[i] + i32::from(bonus[i]) - value).min(0), tables);
        }
    }

    pub fn repute(&self) -> i32 {
        self.tasks.get(&TASK_REPUTE).copied().unwrap_or(0)
    }

    /// `LuaModifyRepute`
    pub fn add_repute(&mut self, amount: i32) {
        self.tasks.insert(TASK_REPUTE, self.repute().saturating_add(amount));
    }

    pub fn add_stat(&mut self, kind: StatKind, amount: i32, tables: &PlayerTables) -> Result<(), &'static str> {
        if amount <= 0 || amount > self.attr_points {
            return Err("no_points");
        }
        let growth = &tables.series[(self.series as usize).min(4)];
        match kind {
            StatKind::Strength => self.strength += amount,
            StatKind::Dexterity => self.dexterity += amount,
            StatKind::Vitality => {
                self.vitality += amount;
                self.life_max += growth.life_per_vitality * amount;
                self.stamina_max += growth.stamina_per_vitality * amount;
            }
            StatKind::Energy => {
                self.energy += amount;
                self.mana_max += growth.mana_per_energy * amount;
            }
        }
        self.attr_points -= amount;
        Ok(())
    }

    /// Lua `AddStrg`/`AddDex`/`AddVit`/`AddEng` signed stat adjustment (used by Đảo Tẩy Tủy `DoClearPropCore`
    /// with negative deltas to refund `attr_points`, and positive deltas to allocate free `attr_points`).
    pub fn adjust_stat_delta(&mut self, kind: StatKind, delta: i32, tables: &PlayerTables) -> i32 {
        if delta == 0 {
            return 0;
        }
        let actual = if delta > 0 {
            delta.min(self.attr_points.max(0))
        } else {
            let cur = match kind {
                StatKind::Strength => self.strength,
                StatKind::Dexterity => self.dexterity,
                StatKind::Vitality => self.vitality,
                StatKind::Energy => self.energy,
            };
            // Never drop a base stat below 1.
            delta.max(-(cur - 1).max(0))
        };
        if actual == 0 {
            return 0;
        }
        let growth = &tables.series[(self.series as usize).min(4)];
        match kind {
            StatKind::Strength => self.strength += actual,
            StatKind::Dexterity => self.dexterity += actual,
            StatKind::Vitality => {
                self.vitality += actual;
                self.life_max = (self.life_max + growth.life_per_vitality * actual).max(1);
                self.stamina_max = (self.stamina_max + growth.stamina_per_vitality * actual).max(1);
                self.life = self.life.min(self.life_max);
                self.stamina = self.stamina.min(self.stamina_max);
            }
            StatKind::Energy => {
                self.energy += actual;
                self.mana_max = (self.mana_max + growth.mana_per_energy * actual).max(1);
                self.mana = self.mana.min(self.mana_max);
            }
        }
        self.attr_points = (self.attr_points - actual).max(0);
        actual
    }

    pub fn add_skill(&mut self, skill_id: u16, tables: &PlayerTables) -> Result<i32, &'static str> {
        if Self::is_basic_attack(skill_id) {
            return Err("cannot_upgrade_basic");
        }
        if tables.skill_def(skill_id).is_some_and(|d| d.is_exp_skill) {
            return Err("is_exp_skill");
        }
        let Some(entry) = self.skills.iter_mut().find(|s| s.id == skill_id) else {
            return Err("not_learned");
        };
        if self.skill_points < 1 {
            return Err("no_skill_point");
        }
        let (req_level, max_level) = tables.skill_limits(skill_id);
        let next_lv = entry.level + 1;
        if next_lv > max_level {
            return Err("max_level");
        }
        if self.level < req_level || next_lv > self.level - req_level + 1 {
            return Err("req_level");
        }
        self.skill_points -= 1;
        entry.level = next_lv;
        Ok(entry.level)
    }

    /// Gain practice EXP for `IsExpSkill == 1` skills (9x offensive skills).
    /// Returns `Some((new_level, leveled_up))` if EXP changed.
    pub fn add_skill_exp(
        &mut self,
        skill_id: u16,
        amount: i64,
        tables: &PlayerTables,
    ) -> Option<(i32, bool)> {
        self.add_skill_exp_inner(skill_id, amount, tables, None)
    }

    /// Gain practice EXP using `skill_skillexp_v` from the skill's Lua script when available.
    pub fn add_skill_exp_with_root(
        &mut self,
        skill_id: u16,
        amount: i64,
        tables: &PlayerTables,
        root: &DataRoot,
    ) -> Option<(i32, bool)> {
        self.add_skill_exp_inner(skill_id, amount, tables, Some(root))
    }

    fn add_skill_exp_inner(
        &mut self,
        skill_id: u16,
        amount: i64,
        tables: &PlayerTables,
        root: Option<&DataRoot>,
    ) -> Option<(i32, bool)> {
        let sdef = tables.skill_def(skill_id)?;
        if amount <= 0 || !sdef.is_exp_skill {
            return None;
        }
        let (_, max_level) = tables.skill_limits(skill_id);
        let cap = max_level.clamp(1, 20);
        let entry = self.skills.iter_mut().find(|s| s.id == skill_id)?;
        if entry.level <= 0 || entry.level >= cap {
            return None;
        }
        entry.exp = entry.exp.saturating_add(amount);
        let mut leveled = false;
        while entry.level < cap {
            let need = match root {
                Some(r) => sdef.skill_exp_to_next_at_level(r, entry.level),
                None => skill_exp_to_next(entry.level),
            };
            if need <= 0 || entry.exp < need {
                break;
            }
            entry.exp -= need;
            entry.level += 1;
            leveled = true;
        }
        if entry.level >= cap {
            entry.exp = 0;
        }
        Some((entry.level, leveled))
    }

    /// Authentic JX1 per-attack/cast cycle duration in milliseconds (`nTotalFrame * 1000 / 18`).
    pub fn attack_interval_ms(&self, tables: &PlayerTables, skill_id: u16) -> u128 {
        let is_phys = Self::is_basic_attack(skill_id)
            || tables.skill_def(skill_id).map(|d| d.is_physical).unwrap_or(true);
        let eb = self.compute_equip_bonuses();
        let frames = if is_phys {
            action_total_frames(tables.attack_frame, eb.attack_speed)
        } else {
            action_total_frames(tables.cast_frame, eb.cast_speed)
        };
        (frames as u128 * 1000) / 18
    }

    pub fn stat_line(&self, tables: &PlayerTables) -> String {
        self.stat_line_with_curse(tables, 0)
    }

    pub fn stat_line_with_curse(&self, tables: &PlayerTables, curse_walk_speed_p: i32) -> String {
        let eb = self.compute_equip_bonuses();
        let (rphy, rcold, rlight, rfire, rpois) = self.resistances(tables);
        let eff_str = self.strength + eb.str_b;
        let eff_dex = self.dexterity + eb.dex_b;
        let eff_vit = self.vitality + eb.vit_b;
        let eff_eng = self.energy + eb.eng_b;
        let run = if self.move_state == MoveState::Run && (self.fight_state == 0 || self.stamina > 0) { 1 } else { 0 };
        let sit = if self.move_state == MoveState::Sit { 1 } else { 0 };
        let faction = if self.faction.is_empty() {
            "none".to_string()
        } else {
            self.faction.replace(' ', "_")
        };
        let qpot = |opt: Option<QuickPotionRef>| -> String {
            match opt {
                Some(q) if q.genre == ITEM_GENRE_MEDICINE && q.particular == 0 => {
                    format!("{}:{}", q.detail, q.level)
                }
                Some(q) if q.genre == ITEM_GENRE_TOWNPORTAL && q.particular == 0 => {
                    format!("{}:{}:{}", q.genre, q.detail, q.level)
                }
                Some(q) => format!("{}:{}:{}:{}", q.genre, q.detail, q.particular, q.level),
                None => "none".to_string(),
            }
        };
        let sstates = if self.skill_states.is_empty() {
            "none".to_string()
        } else {
            self.skill_states
                .iter()
                .filter(|s| s.remaining_frames > 0)
                .map(|s| format!("{}:{}:{}", s.skill_id, s.level, s.remaining_frames))
                .collect::<Vec<_>>()
                .join(",")
        };
        let sstates = if sstates.is_empty() { "none".to_string() } else { sstates };
        let slots: String = self
            .quick_potions
            .iter()
            .enumerate()
            .map(|(i, q)| format!(" pot{n}={} qpot{n}={}", self.quick_potion_count(i), qpot(*q), n = i + 1))
            .collect();
        format!(
            "stat series={} level={} exp={} next={} hp={} hpmax={} mp={} mpmax={} sp={} spmax={} str={} dex={} vit={} eng={} attr={} spoint={} ws={} rs={} af={} cf={} as={} cs={} dmg={} dmgmax={} ar={} def={} rphy={} rcold={} rlight={} rfire={} rpois={} run={} sit={} fight={} pk={} pkv={} sex={} faction={} cash={} camp={} curcamp={} horse={}{} hpot={} mpot={} portals={} lucky={} repute={} wrank={} sstates={}\n",
            self.series,
            self.level,
            self.exp,
            self.next_exp,
            self.life,
            self.life_max,
            self.mana,
            self.mana_max,
            self.stamina,
            self.stamina_max,
            eff_str,
            eff_dex,
            eff_vit,
            eff_eng,
            self.attr_points,
            self.skill_points,
            (self.walk_speed * (100 + curse_walk_speed_p).clamp(10, 300) / 100).max(1),
            (self.run_speed * (100 + curse_walk_speed_p).clamp(10, 300) / 100).max(1),
            tables.attack_frame,
            tables.cast_frame,
            eb.attack_speed,
            eb.cast_speed,
            self.damage_min(),
            self.damage_max(),
            self.attack_rating(),
            self.defense(),
            rphy,
            rcold,
            rlight,
            rfire,
            rpois,
            run,
            sit,
            self.fight_state,
            self.pk_mode,
            self.pk_value,
            self.sex,
            faction,
            self.cash,
            self.camp,
            self.cur_camp,
            if self.horse { 1 } else { 0 },
            slots,
            self.life_potion.remaining_frames.max(0),
            self.mana_potion.remaining_frames.max(0),
            self.bag_genre_count(ITEM_GENRE_TOWNPORTAL),
            self.lucky(),
            self.repute(),
            self.world_stat,
            sstates,
        )
    }

    pub fn skill_lines(&self, tables: &PlayerTables) -> String {
        let mut out = String::new();
        for sk in &self.skills {
            let (req, max) = tables.skill_limits(sk.id);
            out.push_str(&format!("skill {} {} {} {}\n", sk.id, sk.level, max, req));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ITEM_GENRE_EQUIP;
    use std::path::Path;

    fn load_tables() -> Option<PlayerTables> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok().map(|r| PlayerTables::load(&r))
    }

    #[test]
    fn emei_skill_list_stops_at_shxt_90_vuwa() {
        let expected = [
            85, 80, 77, 79, 93, 385, 82, 89, 86, 92, 88, 252, 91, 282, 328, 380, 332, 210,
        ];
        for faction in ["峨嵋派", "emei", "ngami"] {
            assert_eq!(sect_skill_list(faction), expected, "{faction}");
        }
    }

    #[test]
    fn tianren_skill_list_stops_at_shxt_90_u33b() {
        let expected = [
            135, 145, 132, 131, 136, 137, 141, 138, 140, 364, 143, 142, 150, 148,
            361, 362, 391, 210,
        ];
        for faction in ["天忍教", "tianren", "thiennhan"] {
            assert_eq!(sect_skill_list(faction), expected, "{faction}");
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn leadership_table_matches_level_lead_exp() {
        let Some(tables) = load_tables() else { return };
        assert_eq!(tables.lead_member_count(1), 3);
        assert_eq!(tables.lead_member_count(5), 3);
        assert_eq!(tables.lead_member_count(6), 4);
        assert_eq!(tables.lead_member_count(12), 5);
        assert_eq!(tables.lead_member_count(19), 6);
        assert_eq!(tables.lead_member_count(27), 7);
        assert_eq!(tables.lead_member_count(100), 7);
        // Out of range falls back to 1 (KTeamLeadExp::GetMemNumFromLevel).
        assert_eq!(tables.lead_member_count(0), 1);
        assert_eq!(tables.lead_threshold(1), 100);
        assert_eq!(tables.lead_threshold(100), 4_139_977_600);
        assert_eq!(tables.lead_exp_share, [25; 5]);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn add_lead_exp_levels_up_like_kplayer_add_lead_exp() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!((stats.lead_level, stats.lead_exp), (1, 0));
        assert!(stats.add_lead_exp(99, &tables));
        assert_eq!((stats.lead_level, stats.lead_exp), (1, 99));
        assert!(stats.add_lead_exp(1, &tables));
        assert_eq!(stats.lead_level, 2);
        // One big gain skips several levels: 18_000 is the level-6 threshold.
        stats.add_lead_exp(18_000 - 100, &tables);
        assert_eq!((stats.lead_level, stats.lead_exp), (7, 18_000));
        stats.add_lead_exp(10_000_000_000, &tables);
        assert_eq!(stats.lead_level, 100);
        // Max level: no more gain.
        let before = stats.lead_exp;
        assert!(!stats.add_lead_exp(5, &tables));
        assert_eq!(stats.lead_exp, before);
        // Dead role gains nothing.
        let mut dead = CharacterStats::new_wood(&tables);
        dead.life = 0;
        assert!(!dead.add_lead_exp(500, &tables));
        assert_eq!((dead.lead_level, dead.lead_exp), (1, 0));
        assert!(!dead.add_lead_exp(0, &tables));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wood_starter_stats_match_original_tables() {
        let Some(tables) = load_tables() else { return };
        assert_eq!(tables.walk_speed, 5);
        assert_eq!(tables.run_speed, 10);
        assert_eq!(tables.next_exp(1), 100);
        assert_eq!(tables.series[1].life_per_level, 3);
        assert_eq!(tables.series[1].life_per_vitality, 5);
        assert_eq!(tables.series[1].mana_per_energy, 3);
        assert_eq!(tables.series[1].light_res, 25);
        assert_eq!(tables.series[1].physics_res, -15);

        let stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.series, 1);
        assert_eq!(stats.level, 1);
        assert_eq!(stats.strength, 20);
        assert_eq!(stats.dexterity, 35);
        assert_eq!(stats.vitality, 20);
        assert_eq!(stats.energy, 25);
        assert_eq!(stats.life_max, 41);
        assert_eq!(stats.mana_max, 38);
        assert_eq!(stats.stamina_max, 100);
        assert_eq!(stats.damage_min(), 4);
        assert_eq!(stats.damage_max(), 4);
        assert_eq!(stats.attack_rating(), 112);
        assert_eq!(stats.defense(), 8);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn level_up_and_stat_allocation_follow_wood_formulas() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.skills.iter().map(|s| s.id).collect::<Vec<_>>(), vec![53, 1, 2]);
        stats.life = 10;
        stats.mana = 5;
        stats.stamina = 20;

        let gained = stats.add_exp(150, &tables);
        assert_eq!(gained, 1);
        assert_eq!(stats.level, 2);
        assert_eq!(stats.exp, 0, "KPlayer::LevelUp resets m_nExp to 0 and drops overflow");
        assert_eq!(stats.next_exp, 500);
        assert_eq!(stats.attr_points, 5);
        assert_eq!(stats.skill_points, 1);
        assert_eq!(stats.life_max, 44);
        assert_eq!(stats.mana_max, 40);
        assert_eq!(stats.stamina_max, 109);
        assert_eq!(stats.life, 44);
        assert_eq!(stats.mana, 40);
        assert_eq!(stats.stamina, 109);

        stats.add_stat(StatKind::Vitality, 2, &tables).unwrap();
        assert_eq!(stats.vitality, 22);
        assert_eq!(stats.life_max, 54);
        assert_eq!(stats.stamina_max, 109);
        stats.add_stat(StatKind::Energy, 2, &tables).unwrap();
        assert_eq!(stats.energy, 27);
        assert_eq!(stats.mana_max, 46);
        assert_eq!(stats.attr_points, 1);

        // Cannot upgrade basic attacks or unlearned faction skills
        assert_eq!(stats.add_skill(53, &tables), Err("cannot_upgrade_basic"));
        assert_eq!(stats.add_skill(45, &tables), Err("not_learned"));

        // At Lv 10 after Lua AddMagic(45), player can upgrade 45 from 0 -> 1,
        // and a second point at Lv 10 fails with req_level (needs Lv 11 for skill Lv 2).
        stats.level = 10;
        stats.skill_points = 2;
        stats.learn_magic(45, 0);
        assert_eq!(stats.add_skill(45, &tables), Ok(1));
        assert_eq!(stats.skill_points, 1);
        assert_eq!(stats.add_skill(45, &tables), Err("req_level"));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn set_level_up_gives_what_the_levels_give() {
        let Some(tables) = load_tables() else { return };
        let mut by_exp = CharacterStats::new_wood(&tables);
        while by_exp.level < MAX_LEVEL {
            by_exp.exp = 0;
            by_exp.add_exp(by_exp.next_exp, &tables);
        }
        let mut stats = CharacterStats::new_wood(&tables);
        stats.exp = 40;
        assert!(stats.set_level(MAX_LEVEL + 10, &tables));
        assert_eq!((stats.level, stats.exp, stats.next_exp), (200, 0, by_exp.next_exp));
        assert_eq!((stats.attr_points, stats.skill_points), (199 * 5, 199));
        assert_eq!((stats.life_max, stats.mana_max, stats.stamina_max), (by_exp.life_max, by_exp.mana_max, by_exp.stamina_max));
        assert_eq!((stats.life, stats.mana), (stats.life_max, stats.mana_max));

        stats.exp = 7;
        assert!(!stats.set_level(210, &tables), "there is no level above 200");
        assert_eq!((stats.level, stats.exp), (200, 7));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn set_level_down_and_up_again_leaves_no_extra_points() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        let fresh = (stats.life_max, stats.mana_max, stats.stamina_max);
        stats.set_level(100, &tables);
        let full = (stats.life_max, stats.mana_max, stats.stamina_max);
        stats.add_stat(StatKind::Vitality, 300, &tables).unwrap();
        stats.add_stat(StatKind::Energy, 190, &tables).unwrap();
        stats.learn_magic(63, 40);
        stats.skill_points -= 40;

        assert!(stats.set_level(60, &tables));
        assert_eq!((stats.attr_points, stats.skill_points), (59 * 5, 59));
        assert_eq!((stats.vitality, stats.energy), (20, 25));
        assert_eq!((stats.have_magic(63), stats.have_magic(53)), (0, 1));
        assert!(stats.life <= stats.life_max && stats.mana <= stats.mana_max);

        assert!(stats.set_level(100, &tables));
        assert_eq!((stats.attr_points, stats.skill_points), (99 * 5, 99));
        assert_eq!((stats.life_max, stats.mana_max, stats.stamina_max), full);
        assert!(stats.set_level(-5, &tables));
        assert_eq!((stats.level, stats.attr_points, stats.skill_points), (1, 0, 0));
        assert_eq!((stats.life_max, stats.mana_max, stats.stamina_max), fresh);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn set_level_down_keeps_spent_attributes_when_free_points_are_enough() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.set_level(100, &tables);
        stats.add_stat(StatKind::Strength, 50, &tables).unwrap();
        stats.set_level(90, &tables);
        assert_eq!((stats.strength, stats.attr_points), (70, 89 * 5 - 50));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn set_level_down_keeps_bonus_stats_and_limits_the_points_of_free_skills() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.set_level(100, &tables);
        stats.tasks.insert(TASK_BONUS_STATS, 5);
        stats.strength += 5;
        stats.add_stat(StatKind::Dexterity, 99 * 5, &tables).unwrap();
        stats.skill_points = 0;
        // More skill levels than a level 100 character can pay for.
        for id in [63, 64, 339, 342, 710] {
            stats.learn_magic(id, 60);
        }
        stats.set_level(60, &tables);
        assert_eq!(stats.skill_points, 59);
        assert_eq!((stats.strength, stats.dexterity, stats.attr_points), (25, 35, 59 * 5));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn stamina_drains_on_run_and_forces_walk_at_zero() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);

        // In town / safe zone (fight_state == 0): running never drains stamina, recovers +1.
        stats.fight_state = 0;
        stats.stamina = 98;
        stats.move_state = MoveState::Run;
        stats.tick_update();
        assert_eq!(stats.stamina, 99);
        assert_eq!(stats.move_state, MoveState::Run);
        stats.stamina = 0;
        stats.tick_update();
        assert_eq!(stats.stamina, 1);
        assert_eq!(stats.move_state, MoveState::Run);

        // Outside town / combat zone (fight_state == 1): matches KNpc::DoRun() — running does NOT drain stamina, recovers +1.
        stats.fight_state = 1;
        stats.stamina = 5;
        stats.move_state = MoveState::Run;
        stats.tick_update();
        assert_eq!(stats.stamina, 6);
        assert_eq!(stats.move_state, MoveState::Run);

        stats.move_state = MoveState::Walk;
        stats.tick_update();
        assert_eq!(stats.stamina, 7);

        stats.move_state = MoveState::Stand;
        stats.tick_update();
        assert_eq!(stats.stamina, 9);

        // Meditation (do_sit): recovers HP & MP by max(max*3/1000, 1) and stamina +2
        stats.life = 10;
        stats.mana = 5;
        stats.move_state = MoveState::Sit;
        stats.tick_update();
        assert_eq!(stats.life, 11);
        assert_eq!(stats.mana, 6);
        assert_eq!(stats.stamina, 11);

        stats.life_max = 1000;
        stats.mana_max = 1000;
        stats.life = 500;
        stats.mana = 500;
        stats.tick_update();
        assert_eq!(stats.life, 503);
        assert_eq!(stats.mana, 503);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn equip_and_unequip_applies_and_reverts_stats() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        let base_hp = stats.life_max;
        let base_dmg = stats.damage_min();
        let base_def = stats.defense();
        let base_spd = stats.run_speed;

        stats.bag.push(ItemInstance {
            uid: 101,
            name: "铁匕首".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 0,
            particular: 0,
            series: 3, // Hỏa (được Mộc của nhân vật kích 1 dòng ẩn!)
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
            price: 100,
            icon: "\\spr\\item\\equip\\closeweapon\\obj-sword01.spr".into(),
            obj_idx: 9,
            min_dmg: 4,
            max_dmg: 7,
            defense: 0,
            attack_rating_pct: 0,
            durability: 20,
            max_durability: 20,
            width: 1,
            height: 2,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![MagicLine { attr_id: 85, val: 15, param3: 0 }],
            magic_times: Vec::new(),
        });
        stats.bag.push(ItemInstance {
            uid: 102,
            name: "草鞋".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 5,
            particular: 0,
            series: 0,
            level: 2,
            req_level: 1,
            req_sex: Some(0),
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 1,
            price: 200,
            icon: "\\spr\\item\\equip\\boots\\obj-shoes01.spr".into(),
            obj_idx: 28,
            min_dmg: 0,
            max_dmg: 0,
            defense: 12,
            attack_rating_pct: 0,
            durability: 20,
            max_durability: 20,
            width: 2,
            height: 2,
            grid_x: 1,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![MagicLine { attr_id: 111, val: 15, param3: 0 }], // +15% walk/run speed -> +1..+2
            magic_times: Vec::new(),
        });

        stats.equip_from_bag(101, &tables).expect("equip weapon");
        assert_eq!(stats.bag.len(), 1);
        assert_eq!(stats.damage_min(), base_dmg + 4);
        assert_eq!(stats.damage_max(), base_dmg + 7);
        assert_eq!(stats.life_max, base_hp + 15);
        assert_eq!(stats.defense(), base_def);

        stats.equip_from_bag(102, &tables).expect("equip boots");
        assert!(stats.bag.is_empty());
        assert_eq!(stats.defense(), base_def + 12);
        assert_eq!(stats.run_speed, base_spd + 1);

        stats.unequip_slot(2, &tables).expect("unequip weapon");
        stats.unequip_slot(9, &tables).expect("unequip boots");
        assert_eq!(stats.bag.len(), 2);
        assert_eq!(stats.damage_min(), base_dmg);
        assert_eq!(stats.life_max, base_hp);
        assert_eq!(stats.run_speed, base_spd);
        assert_eq!(stats.defense(), base_def);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn five_elements_hidden_lines_activate_and_deactivate_accurately() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        // Player is Wood (series = 1). Wood accrues Fire (3), NOT Earth (4).
        let mut stats = CharacterStats::new_wood(&tables);
        let (_, _, _, base_fire, base_poison) = stats.resistances(&tables);
        let base_hp = stats.life_max;

        // Armor (slot 3) of Metal (0), activated by: player's Earth? No -> active_count = 0 initially;
        // ACTIVATED_BY[3] = [7 (Nhẫn 2), 4 (Đai lưng)], needing Earth (4) to activate Metal (0).
        stats.bag.push(ItemInstance {
            uid: 201,
            name: "测试铁甲".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 2, // armor -> slot 3
            particular: 0,
            series: 0, // Metal
            level: 1,
            req_level: 1,
            req_sex: Some(0),
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 1,
            price: 100,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 40,
            attack_rating_pct: 0,
            durability: 15,
            max_durability: 15,
            width: 2,
            height: 3,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![
                MagicLine { attr_id: 85, val: 20, param3: 0 },  // idx 0: Dòng hiện -> Sinh +20 (always active)
                MagicLine { attr_id: 101, val: 15, param3: 0 }, // idx 1: Dòng ẩn 1 -> Kháng độc +15%
                MagicLine { attr_id: 89, val: 30, param3: 0 },  // idx 2: Dòng hiện -> Nội +30 (always active)
                MagicLine { attr_id: 102, val: 18, param3: 0 }, // idx 3: Dòng ẩn 2 -> Kháng hỏa +18%
            ],
            magic_times: Vec::new(),
        });
        // Belt (slot 4) of Earth (4) activates Armor's 1st hidden line (Earth -> Metal).
        stats.bag.push(ItemInstance {
            uid: 202,
            name: "测试腰带".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 6, // belt -> slot 4
            particular: 0,
            series: 4, // Earth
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
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 5,
            attack_rating_pct: 0,
            durability: 15,
            max_durability: 15,
            width: 2,
            height: 1,
            grid_x: 2,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![],
            magic_times: Vec::new(),
        });
        // Ring (detail 3 -> fills slot 6 Nhẫn 1 first; second ring goes into slot 7 Nhẫn 2!) of Earth (4).
        stats.bag.push(ItemInstance {
            uid: 203,
            name: "测试绿戒1".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 3,
            particular: 0,
            series: 2,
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
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 1,
            height: 1,
            grid_x: 4,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![],
            magic_times: Vec::new(),
        });
        stats.bag.push(ItemInstance {
            uid: 204,
            name: "测试土戒2".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 3,
            particular: 0,
            series: 4, // Earth in slot 7 activates Armor's 2nd hidden line!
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
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 1,
            height: 1,
            grid_x: 5,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![],
            magic_times: Vec::new(),
        });

        stats.equip_from_bag(201, &tables).unwrap();
        assert_eq!(stats.equip_active_count(3), 0);
        assert_eq!(stats.life_max, base_hp + 20); // visible active
        assert_eq!(stats.resistances(&tables).4, base_poison); // hidden 1 inactive
        assert_eq!(stats.resistances(&tables).3, base_fire);   // hidden 2 inactive

        stats.equip_from_bag(202, &tables).unwrap(); // equips Belt (slot 4, Earth)
        assert_eq!(stats.equip_active_count(3), 1);
        assert_eq!(stats.resistances(&tables).4, base_poison + 15); // hidden 1 unlocked!
        assert_eq!(stats.resistances(&tables).3, base_fire);        // hidden 2 still locked

        stats.equip_from_bag(203, &tables).unwrap(); // Nhẫn 1
        stats.equip_from_bag(204, &tables).unwrap(); // Nhẫn 2 (Earth)
        assert_eq!(stats.equip_active_count(3), 2);
        assert_eq!(stats.resistances(&tables).4, base_poison + 15);
        assert_eq!(stats.resistances(&tables).3, base_fire + 18); // hidden 2 unlocked!

        // Remove Belt -> active drops back to 1 (hidden 2 turns off cleanly)
        stats.unequip_slot(4, &tables).unwrap();
        assert_eq!(stats.equip_active_count(3), 1);
        assert_eq!(stats.resistances(&tables).4, base_poison + 15);
        assert_eq!(stats.resistances(&tables).3, base_fire);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn male_character_cannot_equip_female_only_item() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.sex, 0); // Male

        stats.bag.push(ItemInstance {
            uid: 301,
            name: "铜项链".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 4, // amulet -> slot 1
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: Some(1), // Female only
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 5,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 2,
            height: 1,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![],
            magic_times: Vec::new(),
        });
        stats.bag.push(ItemInstance {
            uid: 302,
            name: "沙弥服".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 2, // armor -> slot 3
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: Some(0), // Male only
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 0,
            price: 50,
            icon: String::new(),
            obj_idx: 22,
            min_dmg: 0,
            max_dmg: 0,
            defense: 10,
            attack_rating_pct: 0,
            durability: 15,
            max_durability: 15,
            width: 2,
            height: 3,
            grid_x: 2,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![],
            magic_times: Vec::new(),
        });

        assert_eq!(stats.equip_from_bag(301, &tables), Err("req_sex"));
        assert!(stats.equipped[1].is_none());
        assert!(stats.bag.iter().any(|i| i.uid == 301));

        assert_eq!(stats.equip_from_bag(302, &tables), Ok("沙弥服".to_string()));
        assert!(stats.equipped[3].is_some());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn equipment_durability_abrades_and_broken_gear_loses_bonuses() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        let base_dmg = stats.damage_min();
        let base_hp = stats.life_max;

        stats.bag.push(ItemInstance {
            uid: 401,
            name: "铁匕首".into(),
            genre: ITEM_GENRE_EQUIP,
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
            price: 100,
            icon: String::new(),
            obj_idx: 9,
            min_dmg: 10,
            max_dmg: 15,
            defense: 0,
            attack_rating_pct: 0,
            durability: 1,
            max_durability: 20,
            width: 1,
            height: 2,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![MagicLine { attr_id: 85, val: 50, param3: 0 }],
            magic_times: Vec::new(),
        });
        stats.equip_from_bag(401, &tables).unwrap();
        assert_eq!(stats.damage_min(), base_dmg + 10);
        assert_eq!(stats.life_max, base_hp + 50);

        // Abrade until weapon durability hits 0 (1/256 per attack)
        let mut broke = false;
        for seed in 0..5000u64 {
            let (changed, notices) = stats.abrade_equipped(AbradeKind::Attack, seed);
            if changed {
                broke = notices.iter().any(|n| n.contains("đã hỏng"));
                break;
            }
        }
        assert!(broke, "expected weapon to abrade to 0 durability");
        assert_eq!(stats.equipped[2].as_ref().unwrap().durability, 0);
        assert!(stats.equipped[2].as_ref().unwrap().is_broken());
        stats.recalc_equip_bonuses(&tables);
        assert_eq!(stats.damage_min(), base_dmg);
        assert_eq!(stats.life_max, base_hp);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn npc_death_punish_matches_original_minhphung_formula() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        // Level <= 10: loses 2% of next_exp, loses 50% cash, drops half of lost cash
        stats.level = 5;
        stats.next_exp = 1000;
        stats.exp = 500;
        stats.cash = 400;
        let (lost_exp, lost_money, dropped_money) = stats.apply_npc_death_punish();
        assert_eq!((lost_exp, lost_money, dropped_money), (20, 200, 100));
        assert_eq!(stats.exp, 480);
        assert_eq!(stats.cash, 200);

        // Level > 10: loses 3% of next_exp (not 4%), clamped at 0 exp (never de-levels)
        stats.level = 15;
        stats.next_exp = 10000;
        stats.exp = 150;
        stats.cash = 3; // lost = 1, dropped = 0
        let (lost_exp, lost_money, dropped_money) = stats.apply_npc_death_punish();
        assert_eq!((lost_exp, lost_money, dropped_money), (150, 1, 0));
        assert_eq!(stats.exp, 0);
        assert_eq!(stats.cash, 2);
    }

    #[test]
    fn npc_death_punish_347_rates_cap_and_party_reduction() {
        let dir = std::env::temp_dir().join(format!("jx-dp-347-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let root = DataRoot::open(&dir).expect("temp root");
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);

        // Level 10: 2% of 100_000 = 2_000
        stats.level = 10;
        stats.next_exp = 100_000;
        stats.exp = 50_000;
        let (lost, _, _) = stats.apply_npc_death_punish_with_team(0);
        assert_eq!(lost, 2_000);

        // Level 11: 3% of 100_000 = 3_000 (not 4%)
        stats.level = 11;
        stats.next_exp = 100_000;
        stats.exp = 50_000;
        let (lost, _, _) = stats.apply_npc_death_punish_with_team(0);
        assert_eq!(lost, 3_000);

        // High level: 3% of 10_000_000 = 300_000 -> capped at 130_000
        stats.level = 90;
        stats.next_exp = 10_000_000;
        stats.exp = 5_000_000;
        let (lost, _, _) = stats.apply_npc_death_punish_with_team(0);
        assert_eq!(lost, 130_000);

        // Party with 2 nearby teammates: 130_000 * (7 - 2) / 7 = 92_857
        stats.exp = 5_000_000;
        let (lost, _, _) = stats.apply_npc_death_punish_with_team(2);
        assert_eq!(lost, 130_000 * 5 / 7);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn potion_hot_and_stacking_merge_match_original_minhphung_formula() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let catalog = ItemCatalog::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        stats.life_max = 10_000;
        stats.mana_max = 10_000;
        stats.life = 100;
        stats.mana = 50;

        let mut next_uid = 1u32;
        stats
            .add_potion(&catalog, 0, 1, 5, &mut || {
                let id = next_uid;
                next_uid += 1;
                id
            })
            .unwrap();
        assert_eq!(stats.quick_potion_count(0), 5);
        assert!(stats.consume_potion(0, 1));
        assert_eq!(stats.quick_potion_count(0), 4);

        let hp1 = catalog.potion(0, 1).unwrap();
        stats.move_state = MoveState::Sit;
        stats.apply_potion_template(hp1).unwrap();
        // Sitting canceled on potion drink (KItemList.cpp:1077-1080)
        assert_eq!(stats.move_state, MoveState::Stand);
        // No instant heal on drink
        assert_eq!(stats.life, 100);

        // Tick 20 frames -> 2 ticks * 10 HP = +20 HP, 80 frames left
        for _ in 0..20 {
            stats.tick_potions();
        }
        assert_eq!(stats.life, 120);
        assert_eq!(stats.life_potion.remaining_frames, 80);

        // Drink 2nd Kim Sáng Tiểu at 80 frames left:
        // nTime = max(80, 100) = 100; nRate = (10*80 + 10*100) / 100 = 18
        stats.apply_potion_template(hp1).unwrap();
        assert_eq!(stats.life_potion.remaining_frames, 100);
        assert_eq!(stats.life_potion.rate, 18);
        for _ in 0..100 {
            stats.tick_potions();
        }
        assert_eq!(stats.life, 120 + 180);
        assert_eq!(stats.life_potion.remaining_frames, 0);

        // Ngũ Hoa Ngọc Lộ Hoàn heals both HP and MP over 100 frames (500 per 10 frames)
        let y5 = catalog.potion(2, 5).unwrap();
        stats.apply_potion_template(y5).unwrap();
        for _ in 0..100 {
            stats.tick_potions();
        }
        assert_eq!(stats.life, 300 + 5000);
        assert_eq!(stats.mana, 50 + 5000);

        // Dead player cannot drink and dying clears active HoT states
        stats.apply_potion_template(y5).unwrap();
        assert!(stats.life_potion.remaining_frames > 0);
        stats.life = 0;
        assert_eq!(stats.apply_potion_template(hp1), Err("player_dead"));
        stats.tick_potions();
        assert_eq!(stats.life_potion.remaining_frames, 0);
        assert_eq!(stats.mana_potion.remaining_frames, 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn ranged_weapon_scales_with_dexterity_and_energy_gear_scales_mana() {
        use crate::item::MagicLine;

        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        // Wood starter: str=20 (20/5=4), dex=35 (35/5=7), eng=25, mana_max=38, mana_per_energy=3
        assert_eq!(stats.damage_min(), 20 / 5);
        assert_eq!(stats.mana_max, 38);

        // Equip ranged weapon (detail = 1, phi tiêu) with min=10, max=14 and +10 Nội công (attr 100)
        stats.bag.push(ItemInstance {
            uid: 501,
            name: "飞镖".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 1, // ranged weapon -> slot 2
            particular: 0,
            series: 1,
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
            price: 100,
            icon: String::new(),
            obj_idx: 9,
            min_dmg: 10,
            max_dmg: 14,
            defense: 0,
            attack_rating_pct: 0,
            durability: 20,
            max_durability: 20,
            width: 1,
            height: 2,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![MagicLine { attr_id: 100, val: 10, param3: 0 }],
            magic_times: Vec::new(),
        });
        stats.equip_from_bag(501, &tables).unwrap();

        assert!(stats.has_ranged_weapon());
        // Ranged weapon scales with dex / 5 (= 7), not str / 5 (= 4)
        assert_eq!(stats.damage_min(), 35 / 5 + 10);
        assert_eq!(stats.damage_max(), 35 / 5 + 14);
        // +10 Nội công -> +30 mana_max for Wood (mana_per_energy = 3) and eng=35 in stat_line
        assert_eq!(stats.mana_max, 38 + 30);
        assert!(stats.stat_line(&tables).contains("eng=35 "));

        // Adding 5 dex points increases ranged damage by +1 (5 / 5)
        stats.attr_points = 5;
        stats.add_stat(StatKind::Dexterity, 5, &tables).unwrap();
        assert_eq!(stats.damage_min(), 40 / 5 + 10);
        assert_eq!(stats.damage_max(), 40 / 5 + 14);

        // Unequip reverts to unarmed (str / 5) and base mana_max
        stats.unequip_slot(2, &tables).unwrap();
        assert!(!stats.has_ranged_weapon());
        assert_eq!(stats.damage_min(), 20 / 5);
        assert_eq!(stats.mana_max, 38);
        assert!(stats.stat_line(&tables).contains("eng=25 "));
    }

    /// `KNpc::CalcColdAttribDamage` (`0x08092810`): inner cold skills add Energy after the synergy percent.
    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn inner_cold_skills_add_energy_after_synergy() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        if !path.exists() {
            return;
        }
        let root = DataRoot::open(path).expect("open server DataRoot");
        let tables = PlayerTables::load(&root);
        let gain = |id: u16, lv: i32, learned: &[PlayerSkill]| {
            let eval = |energy: i32| {
                SkillDef::evaluate_skill_damage_with_passives_and_energy(
                    &root,
                    Some(&tables),
                    learned,
                    tables.skill_def(id),
                    id,
                    100,
                    lv,
                    energy,
                    42,
                )
            };
            let (without, with) = (eval(0), eval(500));
            assert_eq!(with.phys_dmg, without.phys_dmg, "skill {id} lv {lv}: Energy is not physical damage");
            (without.elem_dmg, with.elem_dmg - without.elem_dmg)
        };
        for lv in [1, 10, 20] {
            // Nga My, then 113 Phù Vân Tán Tuyết of Thúy Yên.
            for id in [80, 82, 243, 91, 380, 331, 113] {
                assert_eq!(gain(id, lv, &[]).1, 500, "inner skill {id} lv {lv}");
            }
            for id in [85, 88, 328, 385] {
                assert_eq!(gain(id, lv, &[]).1, 0, "outer skill {id} lv {lv}");
            }
        }
        // 91 gives 380 a synergy percent. It multiplies the skill damage, not the Energy.
        let learned = [PlayerSkill { id: 91, level: 20, exp: 0 }];
        let (plain, _) = gain(380, 20, &[]);
        let (boosted, energy) = gain(380, 20, &learned);
        assert!(boosted > plain, "synergy of 91 applies to 380");
        assert_eq!(energy, 500);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn split_skill_damage_distinguishes_inner_and_outer_skills() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);
        // Độc Sa chưởng (63): inner/elemental poison skill (IsPhysical=0)
        let inner_def = tables.skill_def(63);
        // Huyết Đao Độc Sát (65): outer poison skill (IsPhysical=1)
        let outer_def = tables.skill_def(65);
        // Ngũ Độc Chưởng Pháp (62): inner palm passive/martial art (IsPhysical=0)
        let palm_def = tables.skill_def(62).expect("skill 62");
        assert!(!palm_def.is_outer_attack(), "Ngũ Độc Chưởng Pháp (62) must be inner");

        let ev_inner = SkillDef::evaluate_skill_damage(&root, inner_def, 63, 100, 5, 42);
        let ev_outer = SkillDef::evaluate_skill_damage(&root, outer_def, 65, 100, 5, 42);

        assert_eq!(ev_inner.elem, Some(SkillElement::Poison));
        assert_eq!(ev_outer.elem, Some(SkillElement::Poison));
        assert!(!ev_inner.is_outer);
        assert!(ev_outer.is_outer);
        assert_eq!(ev_inner.phys_dmg, 0, "inner skill should not scale outer physical weapon damage");
        assert!(ev_outer.phys_dmg > 0, "outer skill should scale physical weapon damage");
        assert!(ev_inner.elem_dmg > 0);
        assert!(ev_outer.poison_dmg > 0 && ev_outer.poison_ticks > 0);
        assert_eq!(ev_outer.elem_dmg, 0, "outer poison must be DoT only, not added to instant elem_dmg");
        // In SHXT 2006 wudu.lua (`dusha_zhang`), poisondamage_v interpolates from {1,2} to {20,26} => floor(2 + 24*4/19) = 7 at lv.5
        assert_eq!(ev_inner.poison_dmg, 7);

        let mut npc = crate::combat::NpcInstance {
            id: 1,
            world: 1,
            template: 0,
            name: "TestNpc".into(),
            base_name: "TestNpc".into(),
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
            exp: 0,
            ar: 0,
            def: 0,
            min_dmg: 0,
            max_dmg: 0,
            walk_speed: 0,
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
            base_elem_damage: crate::combat::NpcBaseElemDamage::default(),
            phys_res: 80,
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
            base_exp: 0,
            base_ar: 0,
            base_def: 0,
            base_min_dmg: 0,
            base_max_dmg: 0,
            base_walk_speed: 0,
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
            revive_ticks: 960,
            has_drops: false,
            drop_rate_file: String::new(),
            state: crate::combat::NpcState::Stand,
            aggro: None,
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 0,
            status: crate::combat::CombatStatus::default(),
            death_calc_exp: Default::default(),
            cur_camp: None,
        };

        // High physical resistance (80%) penalizes outer physical skill while inner poison skill keeps full poison channel
        let dmg_inner = npc.apply_split_resist(ev_inner.phys_dmg, ev_inner.elem_dmg, ev_inner.elem);
        let dmg_outer = npc.apply_split_resist(ev_outer.phys_dmg, ev_outer.elem_dmg, ev_outer.elem);
        assert!(dmg_inner > 0 && dmg_outer > 0);

        npc.phys_res = 0;
        npc.poison_res = 80;
        let dmg_inner_high_pois_res = npc.apply_split_resist(ev_inner.phys_dmg, ev_inner.elem_dmg, ev_inner.elem);
        assert!(dmg_inner_high_pois_res < dmg_inner);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn missles_txt_aoe_matches_wudu_dusha_vs_u_minh_and_chu_cap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);

        let dusha = tables.skills.get(&63).expect("skill 63 Độc Sa Chưởng");
        assert_eq!(dusha.missle_dmg_range, 1);
        assert!(!dusha.missle_is_range_dmg);
        assert!(dusha.missle_col_vanish);
        assert_eq!(dusha.aoe_cells(), 0, "Độc Sa Chưởng is single-target");

        let u_minh = tables.skills.get(&68).expect("skill 68 U Minh Khô Lâu");
        assert_eq!(u_minh.missle_dmg_range, 1);
        assert!(!u_minh.missle_is_range_dmg);

        let chu_cap = tables.skills.get(&74).expect("skill 74 Chu Cáp Thanh Minh");
        assert_eq!(chu_cap.missle_dmg_range, 2);
        assert!(chu_cap.missle_is_range_dmg);
        assert_eq!(chu_cap.child_skill_num, 2);
        assert!(chu_cap.aoe_cells() > 0, "Chu Cáp Thanh Minh has DmgRange=2 & IsRangeDmg=true in SHXT 2006");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn non_equip_items_cannot_be_equipped_into_weapon_or_any_slot() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 50;

        let mk_item = |uid: u32, genre: u8, detail: u16, particular: u16| ItemInstance {
            uid,
            name: format!("Item {genre}:{detail}:{particular}"),
            genre,
            count: 1,
            detail,
            particular,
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
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            price: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: Vec::new(),
            magic_times: Vec::new(),
        };

        // MagicScript (6,1,131) Túi thư của Long Ngũ has detail=1 which matches range weapon if genre is unchecked
        let bag_cases = [
            (101, crate::item::ITEM_GENRE_MAGIC, 1, 131, "not_equip"),
            (102, crate::item::ITEM_GENRE_QUEST, 1, 1, "not_equip"),
            (103, ITEM_GENRE_TOWNPORTAL, 0, 0, "not_equip"),
            (104, ITEM_GENRE_MEDICINE, 0, 1, "is_medicine"),
        ];
        for (uid, genre, detail, particular, expected_err) in bag_cases {
            stats.add_to_bag(mk_item(uid, genre, detail, particular)).unwrap();
            assert_eq!(
                stats.equip_from_bag_slot(uid, None, &tables),
                Err(expected_err),
                "bag equip should reject genre={genre} detail={detail}"
            );
            assert_eq!(
                stats.equip_from_bag_slot(uid, Some(2), &tables),
                Err(expected_err),
                "bag equip into weapon slot 2 should reject genre={genre}"
            );
            assert!(stats.equipped[2].is_none(), "weapon slot must remain empty");
        }

        // Same enforcement for store_box -> equip
        stats.store_box.push(mk_item(201, crate::item::ITEM_GENRE_MAGIC, 1, 131));
        assert_eq!(stats.equip_from_store_box(201, None, &tables), Err("not_equip"));
        assert_eq!(stats.equip_from_store_box(201, Some(2), &tables), Err("not_equip"));
        assert!(stats.equipped[2].is_none());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn attack_and_cast_speed_follow_base_value_and_equip_attrs() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        assert_eq!(tables.attack_frame, 18);
        assert_eq!(tables.cast_frame, 18);

        // Authentic JX1 formula: nTotalFrame = base * 100 / (100 + speed)
        assert_eq!(action_total_frames(18, 0), 18);
        assert_eq!(action_total_frames(18, 20), 15);
        assert_eq!(action_total_frames(18, 30), 13);
        assert_eq!(action_total_frames(18, 50), 12);
        assert_eq!(action_total_frames(18, 100), 9);

        let mut stats = CharacterStats::new_wood(&tables);
        // Basic attack (53) with 0% attack speed -> 18 frames = 1000 ms
        assert_eq!(stats.attack_interval_ms(&tables, 53), 1000);
        assert!(stats.stat_line(&tables).contains("af=18 cf=18 as=0 cs=0 "));

        // Equip weapon with +30% attack speed (attr 115, dòng hiện) and +20% cast speed (attr 116, dòng hiện at idx 2)
        stats.equipped[2] = Some(ItemInstance {
            uid: 9001,
            name: "Fast Blade".into(),
            genre: 0,
            detail: 0,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 5,
            max_dmg: 10,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 1,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![
                crate::item::MagicLine { attr_id: 115, val: 30, param3: 0 },
                crate::item::MagicLine { attr_id: 115, val: 10, param3: 0 }, // hidden idx 1, inactive (same series Wood does not accrue Wood)
                crate::item::MagicLine { attr_id: 116, val: 20, param3: 0 },
            ],
            magic_times: Vec::new(),
        });
        let eb = stats.compute_equip_bonuses();
        assert_eq!(eb.attack_speed, 30);
        assert_eq!(eb.cast_speed, 20);
        // 18 * 100 / 130 = 13 frames -> 13 * 1000 / 18 = 722 ms
        assert_eq!(stats.attack_interval_ms(&tables, 53), 722);
        assert!(stats.stat_line(&tables).contains("af=18 cf=18 as=30 cs=20 "));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn projectile_flight_frames_delays_ranged_but_not_melee_or_stationary() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);

        // Melee basic attacks (53 short, 1 long) -> instant (0 frames)
        assert_eq!(tables.skill_def(53).unwrap().projectile_flight_frames(53, 60.0), 0);
        assert_eq!(tables.skill_def(1).unwrap().projectile_flight_frames(1, 90.0), 0);

        // Ranged basic throw / phi tiêu (2 -> Missle 65: MoveKind=1, Speed=16 -> 288 px/s)
        let s2 = tables.skill_def(2).unwrap();
        assert_eq!(s2.missle_move_kind, 1);
        assert_eq!(s2.missle_speed, 16);
        let f_near = s2.projectile_flight_frames(2, 100.0);
        let f_far = s2.projectile_flight_frames(2, 320.0);
        assert!(f_near >= 3 && f_near < f_far, "near={f_near}, far={f_far}");
        assert_eq!(f_far, 15, "320px at 288px/s clamps to 0.85s -> 15 frames");

        // Stationary / instant AoE (302 Bạo Vũ Lê Hoa: MoveKind=0, Speed=0) -> 0 frames
        let s302 = tables.skill_def(302).unwrap();
        assert_eq!(s302.projectile_flight_frames(302, 300.0), 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn skill_states_follow_knpc_set_state_skill_effect_no_stacking_and_bonuses() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);

        assert_eq!(stats.lucky(), 0);
        assert_eq!(stats.exp_multiplier(), 1);
        let base_def = stats.defense();
        assert!(stats.stat_line(&tables).contains("lucky=0 repute=0 wrank=0 sstates=none"));

        // Apply Thiên Sơn Bảo Lộ (441, lv 1, 64800 frames = 1 hour)
        assert!(stats.apply_skill_state(441, 1, 64800));
        assert_eq!(stats.lucky(), 10);
        assert!(stats.stat_line(&tables).contains("lucky=10 repute=0 wrank=0 sstates=441:1:64800"));

        // Tick 100 frames, then re-apply same skill/level -> resets to 64800, does NOT stack time or lucky
        for _ in 0..100 {
            assert!(!stats.tick_skill_states());
        }
        assert_eq!(stats.skill_states[0].remaining_frames, 64700);
        assert!(stats.apply_skill_state(441, 1, 64800));
        assert_eq!(stats.skill_states.len(), 1);
        assert_eq!(stats.skill_states[0].remaining_frames, 64800);
        assert_eq!(stats.lucky(), 10);

        // Higher level (normal) replaces level but KEEPS existing remaining_frames (`KNpc::SetStateSkillEffect` `0x080a11b0`).
        assert!(stats.apply_skill_state(441, 2, 1000));
        assert_eq!(stats.skill_states[0].level, 2);
        assert_eq!(stats.skill_states[0].remaining_frames, 64800);
        // Lower level is rejected and does NOT overwrite level or remaining_frames
        assert!(!stats.apply_skill_state(441, 1, 1000));
        assert_eq!(stats.skill_states[0].level, 2);
        assert_eq!(stats.skill_states[0].remaining_frames, 64800);
        // `force = true` with `state_type = 0` replaces level while keeping remaining_frames
        assert!(stats.apply_skill_state_ex(441, 1, 500, 0, true));
        assert_eq!(stats.skill_states[0].level, 1);
        assert_eq!(stats.skill_states[0].remaining_frames, 64800);
        // `state_type != 0` replaces level AND updates remaining_frames
        assert!(stats.apply_skill_state_ex(441, 3, 1000, 1, false));
        assert_eq!(stats.skill_states[0].level, 3);
        assert_eq!(stats.skill_states[0].remaining_frames, 1000);
        // Negative duration is rejected
        assert!(!stats.apply_skill_state(441, 3, -5));
        assert_eq!(stats.skill_states[0].remaining_frames, 1000);

        // Distinct skills 440 (Tiên Thảo Lộ) & 442 (Bách Quả Lộ) coexist
        assert!(stats.apply_skill_state(440, 1, 2));
        assert!(stats.apply_skill_state(442, 1, 2));
        assert_eq!(stats.exp_multiplier(), 2);
        assert_eq!(stats.defense(), base_def + 15);

        // Expire 440 & 442 after 2 ticks
        assert!(!stats.tick_skill_states());
        assert!(stats.tick_skill_states());
        assert_eq!(stats.exp_multiplier(), 1);
        assert_eq!(stats.defense(), base_def);
        assert_eq!(stats.lucky(), 10);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn magic_150_adds_flat_defense_and_114_adds_all_five_resists() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        let base_def = stats.defense();
        stats.equipped[3] = Some(ItemInstance {
            uid: 9002,
            name: "Test Armor".into(),
            genre: 0,
            detail: 2,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 0,
            max_dmg: 0,
            defense: 100,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 2,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![
                crate::item::MagicLine { attr_id: 114, val: 7, param3: 0 },
                crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 },
                crate::item::MagicLine { attr_id: 150, val: 25, param3: 0 },
            ],
            magic_times: Vec::new(),
        });
        let eb = stats.compute_equip_bonuses();
        assert_eq!(eb.def_flat, 25);
        assert_eq!((eb.rphy, eb.rcold, eb.rfire, eb.rlight, eb.rpois), (7, 7, 7, 7, 7));
        assert_eq!(stats.defense(), base_def + 125);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn magic_122_125_are_split_elemental_channels_snapshotted_only_for_outer_skills() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        let filler = crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 };
        stats.equipped[2] = Some(ItemInstance {
            uid: 9003,
            name: "Elem Blade".into(),
            genre: 0,
            detail: 0,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 5,
            max_dmg: 10,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 1,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![
                crate::item::MagicLine { attr_id: 122, val: 11, param3: 0 },
                filler.clone(),
                crate::item::MagicLine { attr_id: 123, val: 12, param3: 0 },
                filler.clone(),
                crate::item::MagicLine { attr_id: 124, val: 13, param3: 0 },
                filler,
                crate::item::MagicLine { attr_id: 125, val: 14, param3: 0 },
            ],
            magic_times: Vec::new(),
        });
        let eb = stats.compute_equip_bonuses();
        assert_eq!((eb.fire_dmg, eb.cold_dmg, eb.light_dmg, eb.poison_dmg), (11, 12, 13, 14));
        assert_eq!(eb.flat_dmg, 0, "elemental lines must not merge into physical flat damage");

        let mut outer = EvaluatedSkillDamage { is_outer: true, ..Default::default() };
        stats.snapshot_equip_elem_damage(&mut outer);
        assert_eq!((outer.eq_fire, outer.eq_cold, outer.eq_light, outer.eq_poison), (11, 12, 13, 14));

        let mut inner = EvaluatedSkillDamage::default();
        stats.snapshot_equip_elem_damage(&mut inner);
        assert_eq!((inner.eq_fire, inner.eq_cold, inner.eq_light, inner.eq_poison), (0, 0, 0, 0));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn magic_168_172_add_only_to_matching_element_inner_skills() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        let f = || crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 };
        let l = |attr_id, val| crate::item::MagicLine { attr_id, val, param3: 0 };
        stats.equipped[2] = Some(ItemInstance {
            uid: 9004,
            name: "Inner Blade".into(),
            genre: 0,
            detail: 0,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 5,
            max_dmg: 10,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 1,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![l(168, 1), f(), l(169, 2), f(), l(170, 3), f(), l(171, 4), f(), l(172, 5)],
            magic_times: Vec::new(),
        });
        let eb = stats.compute_equip_bonuses();
        assert_eq!((eb.in_phys_dmg, eb.in_cold_dmg, eb.in_fire_dmg, eb.in_light_dmg, eb.in_poison_dmg), (1, 2, 3, 4, 5));

        let run = |elem, outer| {
            let fire_max = if elem == Some(SkillElement::Fire) { 100 } else { 0 };
            let mut e = EvaluatedSkillDamage {
                elem_dmg: 100,
                fire_max,
                elem,
                is_outer: outer,
                ..Default::default()
            };
            stats.snapshot_equip_elem_damage(&mut e);
            e.elem_dmg
        };
        assert_eq!(run(None, false), 101);
        assert_eq!(run(Some(SkillElement::Cold), false), 102);
        assert_eq!(run(Some(SkillElement::Fire), false), 103);
        assert_eq!(run(Some(SkillElement::Light), false), 104);
        assert_eq!(run(Some(SkillElement::Poison), false), 105);
        assert_eq!(run(Some(SkillElement::Cold), true), 100, "outer skills never take inner lines");
    }

    #[test]
    fn resist_at_level_scales_and_rounds_toward_zero_297() {
        // KLevelAdd::GetFireResist 0x080db5a0: table * level / 100.
        for (per_100, level, want) in [
            (25, 1, 0), (25, 3, 0), (25, 4, 1), (25, 7, 1), (25, 8, 2), (25, 50, 12), (25, 99, 24), (25, 100, 25),
            (25, 120, 30), (25, 121, 30), (25, 124, 31), (25, 200, 50),
            (-25, 3, 0), (-25, 4, -1), (-25, 7, -1), (-25, 99, -24), (-25, 120, -30), (-25, 124, -30), (-25, 200, -30),
            (15, 6, 0), (15, 7, 1), (-15, 6, 0), (-15, 7, -1), (-15, 90, -13),
            (0, 100, 0), (25, 0, 0), (25, -1, 0), (25, 201, 0), (-25, 201, 0),
        ] {
            assert_eq!(resist_at_level(per_100, level), want, "{per_100} at level {level}");
        }
    }

    fn check_series_resistances(data: &str) {
        let tables = PlayerTables::load(&DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(data)).unwrap());
        assert_eq!((tables.attack_frame, tables.cast_frame, tables.hurt_frame), (18, 18, 12));
        // [phys, cold, light, fire, poison] of Kim, Mộc, Thủy, Hỏa, Thổ.
        let want = [
            (1, [[0; 5]; 5]),
            (10, [[0, 0, 0, -2, 2], [-1, 0, 2, 0, 0], [0, 0, -2, 2, 0], [1, -2, 0, 0, 0], [0, 2, 0, 0, -2]]),
            (90, [[0, 0, 0, -22, 22], [-13, 0, 22, 0, 0], [0, 0, -22, 22, 0], [13, -22, 0, 0, 0], [0, 22, 0, 0, -22]]),
            (100, [[0, 0, 0, -25, 25], [-15, 0, 25, 0, 0], [0, 0, -25, 25, 0], [15, -25, 0, 0, 0], [0, 25, 0, 0, -25]]),
        ];
        let mut stats = CharacterStats::new_wood(&tables);
        for (level, rows) in want {
            for (series, row) in rows.into_iter().enumerate() {
                (stats.series, stats.level) = (series as u8, level);
                let r = stats.resistances(&tables);
                assert_eq!([r.0, r.1, r.2, r.3, r.4], row, "series {series} level {level}");
                assert_eq!(stats.resistances_raw_and_max(&tables), row.map(|v| (v, 75)), "series {series} level {level}");
            }
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn base_resistances_follow_the_client_table_297() {
        check_series_resistances("../../data/client");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn base_resistances_follow_the_level_and_add_bonuses_before_the_cap_297() {
        check_series_resistances("../../data/server");
        let tables = PlayerTables::load(&DataRoot::open("../../data/server").unwrap());
        let mut stats = CharacterStats::new_wood(&tables);
        let light = |s: &CharacterStats| s.resistances(&tables).2;
        stats.set_level(100, &tables);
        assert_eq!(light(&stats), 25);
        // Magic attribute 103 is light resistance: 25 + 60 goes over the cap of 75, and level 40 brings it under it.
        let mut worn = crate::pk::tests::item(9297, 0);
        worn.magic = vec![crate::item::MagicLine { attr_id: 103, val: 60, param3: 0 }];
        stats.equipped[2] = Some(worn);
        assert_eq!(light(&stats), 75);
        assert_eq!(stats.resistances_raw_and_max(&tables)[2], (85, 75));
        stats.set_level(40, &tables);
        assert_eq!(light(&stats), 70);
        stats.set_level(41, &tables);
        assert_eq!(light(&stats), 70);
        stats.set_level(44, &tables);
        assert_eq!(light(&stats), 71);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn status_time_reduction_and_hit_recover_follow_knpc_formulas() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.freeze_frames_after_reduce(60), 60);
        let l = |attr_id, val| crate::item::MagicLine { attr_id, val, param3: 0 };
        let f = || l(0, 0);
        stats.equipped[2] = Some(ItemInstance {
            uid: 9005,
            name: "Calm Blade".into(),
            genre: 0,
            detail: 0,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 5,
            max_dmg: 10,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 1,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![l(106, 25), f(), l(108, 50), f(), l(110, 10), f(), l(113, 40)],
            magic_times: Vec::new(),
        });
        assert_eq!(stats.freeze_frames_after_reduce(60), 45);
        assert_eq!(stats.poison_frames_after_reduce(60), 30);
        assert_eq!(stats.stun_frames_after_reduce(60), 54);
        assert_eq!(stats.compute_equip_bonuses().hit_recover, 40);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn phase4_bonuses_parse_and_poison_enhance_shortens_interval() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        let l = |attr_id, val| crate::item::MagicLine { attr_id, val, param3: 0 };
        let f = || l(0, 0);
        stats.equipped[2] = Some(ItemInstance {
            uid: 9006,
            name: "Phase4 Blade".into(),
            genre: 0,
            detail: 0,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 5,
            max_dmg: 10,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 1,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![
                l(117, 3), f(), l(118, 10), f(), l(120, 7), f(), l(134, 20), f(), l(164, 50), f(), l(176, 15),
            ],
            magic_times: Vec::new(),
        });
        let eb = stats.compute_equip_bonuses();
        assert_eq!(
            (eb.melee_ret, eb.melee_ret_pct, eb.range_ret_pct, eb.dmg_to_mana, eb.poison_enhance, eb.exp_pct),
            (3, 10, 7, 20, 50, 15)
        );
        assert_eq!(stats.exp_bonus_pct(), 15);

        // Skill poison: 6 ticks x 10 frames = 60 frames; enhance 50% -> interval 5, 12 ticks.
        let mut ev = EvaluatedSkillDamage {
            poison_dmg: 10,
            poison_ticks: 6,
            poison_interval: 10,
            ..Default::default()
        };
        stats.snapshot_equip_elem_damage(&mut ev);
        assert_eq!((ev.poison_interval, ev.poison_ticks, ev.poison_enh), (5, 12, 50));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn phase4_deadly_skill_bonus_and_steal_helpers() {
        let root = DataRoot::open("../../data/server").unwrap();
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        let l = |attr_id, val| crate::item::MagicLine { attr_id, val, param3: 0 };
        let f = || l(0, 0);
        stats.equipped[2] = Some(ItemInstance {
            uid: 9007,
            name: "Phase4b Blade".into(),
            genre: 0,
            detail: 0,
            particular: 1,
            series: 1,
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
            price: 100,
            count: 1,
            min_dmg: 5,
            max_dmg: 10,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 1,
            height: 3,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![l(119, 4), f(), l(139, 2), f(), l(141, 1), f(), l(146, 25)],
            magic_times: Vec::new(),
        });
        let eb = stats.compute_equip_bonuses();
        assert_eq!((eb.range_ret, eb.all_skill, eb.series_skill[1], eb.deadly_strike), (4, 2, 1, 25));
        // The client shows these levels in the skill popup.
        assert!(stats.inv_lines().ends_with("\nskill_bonus 2 0 1 0 0 0\ninv_end\n"), "{}", stats.inv_lines());

        stats.learn_magic(45, 5); // Tích Lịch đơn, hệ Mộc
        let metal_id = tables
            .skills
            .iter()
            .find(|(_, d)| d.series == 0)
            .map(|(id, _)| *id)
            .expect("a metal skill");
        stats.learn_magic(metal_id, 4);
        assert_eq!(stats.effective_skill_level(53, &tables), 1);
        assert_eq!(stats.effective_skill_level(45, &tables), 8); // +2 all +1 wood
        assert_eq!(stats.effective_skill_level(metal_id, &tables), 6); // +2 all only

        stats.life = 10;
        stats.life_max = 100;
        stats.mana = 10;
        stats.mana_max = 100;
        stats.apply_steal(50, 10, 4);
        assert_eq!(stats.life, 15);
        assert_eq!(stats.mana, 12);

        assert_eq!(crate::combat::apply_deadly_strike(40, 0, 1), 40);
        let mut doubled = 0;
        for seed in 0..200u64 {
            if crate::combat::apply_deadly_strike(40, 100, seed) == 80 {
                doubled += 1;
            }
        }
        assert_eq!(doubled, 200);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn gold_equip_reqs_base_167_param3_skill_and_full_set_activation() {
        let root = DataRoot::open(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/server"),
        )
        .unwrap();
        let tables = PlayerTables::load(&root);
        let cat = crate::item::ItemCatalog::load(&root);

        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 100;
        stats.sex = 0;

        // 1. req_faction & req_str enforcement on gold_id 6 (Shaolin weapon, base_prop 167 = -10%)
        let staff = cat.make_gold_equip_by_id(6, 700, 1).expect("gold_id 6");
        let staff_skill_id = staff
            .magic
            .iter()
            .find(|m| m.attr_id == 139 && m.param3 > 0)
            .expect("139+param3")
            .param3 as u16;
        let staff_skill_bonus = staff
            .magic
            .iter()
            .find(|m| m.attr_id == 139 && m.param3 > 0)
            .unwrap()
            .val;
        let staff_ar_flat: i32 = staff
            .magic
            .iter()
            .enumerate()
            .filter(|&(idx, m)| (idx & 1) == 0 && m.attr_id == 166)
            .map(|(_, m)| m.val)
            .sum();
        stats.add_to_bag(staff).unwrap();

        // Wrong faction -> blocked
        stats.faction = "wudu".into();
        stats.strength = 500;
        assert_eq!(stats.equip_from_bag(700, &tables), Err("req_faction"));

        // Right faction, insufficient strength -> blocked
        stats.faction = "shaolin".into();
        stats.strength = 10;
        assert_eq!(stats.equip_from_bag(700, &tables), Err("req_str"));

        // Meets all reqs -> equips, applies base 167 (-10% AR) and param3 specific skill bonus
        stats.strength = 500;
        let ar_before = stats.attack_rating();
        assert!(stats.equip_from_bag(700, &tables).is_ok());
        assert_eq!(stats.attack_rating(), (ar_before + staff_ar_flat) * 90 / 100);

        // 2. Full set activation: equip all 4 pieces of Định Quốc (set 37: IDs 186..=189)
        let mut set_stats = CharacterStats::new_wood(&tables);
        set_stats.level = 100;
        set_stats.sex = 0;
        set_stats.strength = 500;
        set_stats.dexterity = 500;
        set_stats.series = 0; // Kim
        for (i, gid) in (186..=189).enumerate() {
            let mut piece = cat.make_gold_equip_by_id(gid, 800 + i as u32, 42).unwrap();
            // Force non-accruing series to prove full-set unlocks all 3 hidden lines regardless of Five Elements
            piece.series = 0;
            piece.req_sex = None;
            let uid = piece.uid;
            set_stats.add_to_bag(piece).unwrap();
            set_stats.equip_from_bag(uid, &tables).unwrap();
        }
        let worn_set_slots: Vec<usize> = set_stats
            .equipped
            .iter()
            .enumerate()
            .filter_map(|(s, o)| o.as_ref().filter(|it| it.gold_set_id == 37).map(|_| s))
            .collect();
        assert_eq!(worn_set_slots.len(), 4);
        for s in &worn_set_slots {
            assert_eq!(set_stats.equip_active_count(*s), 3, "slot {s} should be fully active");
        }

        // Remove 1 piece -> no longer full set -> drops back to normal Five Elements activation (0)
        set_stats.unequip_slot(worn_set_slots[0], &tables).unwrap();
        assert_eq!(set_stats.equip_active_count(worn_set_slots[1]), 0);

        // Verify param3 specific skill bonus applies only to matching skill_id when active
        stats.learn_magic(staff_skill_id, 5);
        stats.learn_magic(45, 5);
        // Activate weapon slot's hidden lines by setting full set on staff for this check
        if let Some(w) = stats.equipped[2].as_mut() {
            w.gold_set_id = 999;
            w.gold_set_total = 1;
        }
        assert_eq!(
            stats.effective_skill_level(staff_skill_id, &tables),
            5 + staff_skill_bonus
        );
        assert_eq!(stats.effective_skill_level(45, &tables), 5);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn skill_def_loads_kmissle_fields_and_generate_styles() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);

        // Liệt Hỏa Tình Thiên (141) -> M56: radial ring, IsUseAR=0, AutoExplode=0, ColVanish=1
        let s141 = tables.skill_def(141).expect("skill 141");
        assert_eq!(s141.missles_form, 3);
        assert_eq!(s141.child_skill_num, 16);
        assert_eq!(s141.missle_speed, 18);
        assert_eq!(s141.missle_life_time, 16);
        assert!(s141.missle_col_vanish);
        assert!(!s141.missle_auto_explode);
        assert!(!s141.is_use_ar);

        // Verify KSkill::GetMissleGenerateTime styles
        let mut s = s141.clone();
        s.wait_time = 5;
        s.msls_generate_data = 4;
        s.child_skill_num = 5;

        s.msls_generate = 0; // NULL
        assert_eq!(s.missle_generate_time(3, 42), 5);

        s.msls_generate = 1; // SAMETIME
        assert_eq!(s.missle_generate_time(3, 42), 9);

        s.msls_generate = 2; // ORDER
        assert_eq!(s.missle_generate_time(0, 42), 5);
        assert_eq!(s.missle_generate_time(3, 42), 17);

        s.msls_generate = 5; // CENTEREXTENDLINE (center = 2)
        assert_eq!(s.missle_generate_time(2, 42), 5);
        assert_eq!(s.missle_generate_time(1, 42), 9);
        assert_eq!(s.missle_generate_time(4, 42), 13);

        // Verify event_skill_for (including EventSkillLevel == -1 inheriting parent level
        // and StartEvent returning None per `jx_linux_y::KSkill::OnMissleEvent` at 0x081057e0)
        s.event_skill_level = 10;
        s.start_event = true;
        s.start_skill_id = 145;
        s.collide_event = true;
        s.collide_skill_id = 145;
        assert_eq!(s.event_skill_for(MissleEventKind::Start, 18), None);
        assert_eq!(s.event_skill_for(MissleEventKind::Collide, 18), Some((145, 10)));
        assert_eq!(s.event_skill_for(MissleEventKind::Fly, 18), None);
        s.event_skill_level = -1;
        assert_eq!(s.event_skill_for(MissleEventKind::Collide, 18), Some((145, 18)));
        s.event_skill_level = 0;
        assert_eq!(s.event_skill_for(MissleEventKind::Collide, 18), None);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn active_skills_do_not_grant_hardcoded_bonuses_in_compute_equip_bonuses() {
        let Some(tables) = load_tables() else { return };
        let mut st = CharacterStats::new_wood(&tables);
        for id in [10u16, 20, 29, 172, 42, 86, 710] {
            st.skills.push(PlayerSkill { id, level: 20, exp: 0 });
        }
        let eb = st.compute_equip_bonuses();
        assert_eq!(eb.dmg_pct, 0);
        assert_eq!(eb.ar, 0);
        assert_eq!(eb.hp, 0);
        assert_eq!(eb.mp, 0);
        assert_eq!(eb.rphy, 0);
        assert_eq!(eb.speed_pct, 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn phien_vu_attributes_apply_only_while_mounted() {
        let Some(tables) = load_tables() else { return };
        let mut st = CharacterStats::new_wood(&tables);
        let mut horse = crate::item::ItemCatalog::make_horse(7, "Phiên Vũ", 10, "horse012.spr");
        horse.particular = 7;
        horse.magic = vec![
            crate::item::MagicLine { attr_id: 111, val: 100, param3: 0 },
            crate::item::MagicLine { attr_id: 93, val: 1000, param3: 0 },
            crate::item::MagicLine { attr_id: 85, val: 500, param3: 0 },
            crate::item::MagicLine { attr_id: 150, val: 500, param3: 0 },
            crate::item::MagicLine { attr_id: 114, val: 10, param3: 0 },
        ];
        st.equipped[10] = Some(horse);
        let dismounted = st.compute_equip_bonuses();
        st.horse = true;
        let mounted = st.compute_equip_bonuses();
        assert_eq!(dismounted.speed_pct, 0);
        assert_eq!(mounted.speed_pct, 100);
        assert_eq!(mounted.hp, dismounted.hp + 500);
        assert_eq!(mounted.sp, dismounted.sp + 1000);
        assert_eq!(mounted.rphy, dismounted.rphy + 10);
        assert_eq!(mounted.rpois, dismounted.rpois + 10);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn new_magic_attrib_codes_parse_and_apply() {
        let Some(tables) = load_tables() else { return };
        let mut st = CharacterStats::new_wood(&tables);
        let base_life = st.life_max;
        let base_mana = st.mana_max;
        let base_sp = st.stamina_max;
        let base_def = st.defense();
        let line = |attr_id: u16, val: i32| crate::item::MagicLine { attr_id, val, param3: 0 };
        let make_eq = |uid: u32, defense: i32, magic: Vec<crate::item::MagicLine>| ItemInstance {
            uid,
            name: "Test".into(),
            genre: ITEM_GENRE_EQUIP,
            detail: 7,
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
            quality: 2,
            price: 100,
            base_price: 100,
            magic_level_sum: 0,
            icon: String::new(),
            obj_idx: 0,
            width: 1,
            height: 1,
            count: 1,
            durability: 100,
            max_durability: 100,
            min_dmg: 0,
            max_dmg: 0,
            defense,
            attack_rating_pct: 0,
            magic,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: uid as u16,
            ma_levels: [0; 6],
            gold_set_id: 1,
            gold_set_total: 1,
            magic_times: Vec::new(),
        };
        st.equipped[0] = Some(make_eq(999, 100, vec![
            line(86, 20),  // lifemax_p +20%
            line(90, 25),  // manamax_p +25%
            line(94, 50),  // staminamax_p +50%
            line(107, 30), // burntimereduce_p
            line(109, 12), // poisondamagereduce_v
            line(138, 10), // stealstaminaenhance_p
        ]));
        st.equipped[1] = Some(make_eq(1000, 0, vec![
            line(145, 15), // knockbackenhance_p
            line(147, 20), // stunenhance_p
            line(148, 8),  // badstatustimereduce_v
            line(149, 18), // manashield_p
            line(151, 50), // adddefense_p +50%
            line(152, 5),  // fatallystrikeenhance_p
        ]));
        st.equipped[3] = Some(make_eq(1001, 0, vec![
            line(160, 10),  // allresmax_p +10 -> cap 85%
            line(104, 100), // physicsres_p +100 -> clamped to 85%
            line(161, 11),  // coldenhance_p
            line(162, 12),  // fireenhance_p
            line(163, 13),  // lightingenhance_p
            line(56, 40),   // magic_attackrating_v alias
        ]));
        st.equipped[4] = Some(make_eq(1002, 0, vec![
            line(57, 10),   // magic_attackrating_p alias
        ]));
        let eb = st.compute_equip_bonuses();
        assert_eq!(eb.hp_pct, 20);
        assert_eq!(eb.mp_pct, 25);
        assert_eq!(eb.sp_pct, 50);
        assert_eq!(eb.burn_reduce, 30);
        assert_eq!(eb.poison_dmg_reduce, 12);
        assert_eq!(eb.steal_stamina_pct, 10);
        assert_eq!(eb.knockback_pct, 15);
        assert_eq!(eb.stun_pct, 20);
        assert_eq!(eb.bad_status_reduce, 8);
        assert_eq!(eb.mana_shield_pct, 18);
        assert_eq!(eb.def_pct, 50);
        assert_eq!(eb.fatally_strike, 5);
        assert_eq!(eb.rphy_max, 10);
        assert_eq!(eb.cold_enhance, 11);
        assert_eq!(eb.fire_enhance, 12);
        assert_eq!(eb.light_enhance, 13);
        assert_eq!(eb.ar, 40);
        assert_eq!(eb.ar_pct, 10);

        st.recalc_equip_bonuses(&tables);
        assert_eq!(st.life_max, base_life + base_life * 20 / 100);
        assert_eq!(st.mana_max, base_mana + base_mana * 25 / 100);
        assert_eq!(st.stamina_max, base_sp + base_sp * 50 / 100);
        assert_eq!(st.defense(), (base_def + 100) * 150 / 100);
        let (rphy, _, _, _, _) = st.resistances(&tables);
        assert_eq!(rphy, 85);

        st.stamina = 0;
        st.apply_steal(100, 0, 0);
        assert_eq!(st.stamina, 10);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn issue96_elemental_armor_and_enhance_snapshot() {
        let Some(tables) = load_tables() else { return };
        let mut st = CharacterStats::new_wood(&tables);
        let make_line = |attr_id, val| crate::item::MagicLine {
            attr_id,
            val,
            param3: 0,
        };
        let make_eq = |uid: u32, magic: Vec<crate::item::MagicLine>| {
            Some(crate::item::ItemInstance {
                uid,
                genre: 0,
                detail: 0,
                particular: 0,
                series: 0,
                level: 1,
                name: "Trang bị test".into(),
                icon: String::new(),
                width: 1,
                height: 1,
                grid_x: 0,
                grid_y: 0,
                grid_tab: 0,
                count: 1,
                price: 100,
                base_price: 100,
                durability: 10,
                max_durability: 10,
                quality: 1,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                min_dmg: 10,
                max_dmg: 20,
                defense: 0,
                attack_rating_pct: 0,
                gold_id: 0,
                ma_levels: [0; 6],
                gold_set_id: 0,
                gold_set_total: 0,
                magic_level_sum: 0,
                magic_times: Vec::new(),
                obj_idx: 0,
                magic,
            })
        };
        // Even indices (0, 2, 4) are always active without needing five-element activation.
        st.equipped[0] = make_eq(
            1,
            vec![
                make_line(123, 100), // cold_dmg (active)
                make_line(0, 0),
                make_line(124, 100), // light_dmg (active)
                make_line(0, 0),
                make_line(161, 20),  // cold_enhance +20% (active)
            ],
        );
        st.equipped[1] = make_eq(
            2,
            vec![
                make_line(163, 30),  // light_enhance +30% (active)
                make_line(0, 0),
                make_line(129, 50),  // physics_armor_v (active)
                make_line(0, 0),
                make_line(130, 60),  // cold_armor_v (active)
            ],
        );
        st.equipped[2] = make_eq(
            3,
            vec![
                make_line(131, 70),  // fire_armor_v (active)
                make_line(0, 0),
                make_line(132, 80),  // poison_armor_v (active)
                make_line(0, 0),
                make_line(133, 90),  // light_armor_v (active)
            ],
        );
        st.equipped[3] = make_eq(
            4,
            vec![
                make_line(72, 15),   // stun_pct (active)
                make_line(0, 0),
                make_line(69, 10),   // knockback_pct (active)
                make_line(0, 0),
                make_line(152, 8),   // fatally_strike (active)
            ],
        );
        let eb = st.compute_equip_bonuses();
        assert_eq!(
            (
                eb.physics_armor_v,
                eb.cold_armor_v,
                eb.fire_armor_v,
                eb.poison_armor_v,
                eb.light_armor_v,
            ),
            (50, 60, 70, 80, 90)
        );
        let mut eval = EvaluatedSkillDamage {
            is_outer: true,
            elem: Some(SkillElement::Cold),
            has_skill_cold: true,
            elem_dmg: 50,
            slow_frames: 15,
            ..Default::default()
        };
        st.snapshot_equip_elem_damage(&mut eval);
        // `CalcColdAttribDamage` (0x08092810) + `AddColdDamageV` (0x080ae930):
        // skill: 15 + 20 = 35; outer eq_cold=100 -> min((100/10)*4+10, 54) = 50 + 20 = 70; max(35, 70) = 70.
        assert_eq!(eval.eq_cold, 100);
        assert_eq!(eval.elem_dmg, 50);
        assert_eq!(eval.slow_frames, 70);
        // `CalcLightAttribDamage` (0x08092960): light_enhance pulls min toward max (not flat %).
        assert_eq!(eval.eq_light, 100);
        assert_eq!(eval.stun_pct, 15);
        assert_eq!(eval.knockback_pct, 10);
        assert_eq!(eval.fatally_strike_pct, 8);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn direct_add_exp_and_level_up_drop_overflow_like_original_292() {
        let Some(tables) = load_tables() else { return };
        let mut s = CharacterStats::new_wood(&tables);
        let next1 = s.next_exp;

        // 0 EXP: no change.
        assert_eq!(s.add_exp(0, &tables), 0);
        assert_eq!((s.level, s.exp), (1, 0));

        // Missing 1 EXP: no level up.
        assert_eq!(s.add_exp(next1 - 1, &tables), 0);
        assert_eq!((s.level, s.exp), (1, next1 - 1));

        // Exact threshold: +1 level, exp reset to 0.
        assert_eq!(s.add_exp(1, &tables), 1);
        assert_eq!((s.level, s.exp), (2, 0));
        assert_eq!(s.attr_points, 5);
        assert_eq!(s.skill_points, 1);

        // Huge grant spanning many levels (i32::MAX): levels up ONLY ONCE and drops overflow.
        s.life = 1;
        s.mana = 1;
        s.stamina = 1;
        assert_eq!(s.add_exp(i32::MAX, &tables), 1);
        assert_eq!((s.level, s.exp), (3, 0));
        assert_eq!(s.attr_points, 10);
        assert_eq!(s.skill_points, 2);
        assert_eq!(s.life, s.life_max);
        assert_eq!(s.mana, s.mana_max);
        assert_eq!(s.stamina, s.stamina_max);

        // Negative EXP clamps floor at -next_exp.
        let next3 = s.next_exp;
        assert_eq!(s.add_exp(-50, &tables), 0);
        assert_eq!(s.exp, -50);
        assert_eq!(s.add_exp(-100_000_000, &tables), 0);
        assert_eq!(s.exp, -next3);

        // At MAX_LEVEL: negative debt recovers up to 0, positive EXP cannot exceed 0.
        s.level = MAX_LEVEL;
        s.next_exp = tables.next_exp(MAX_LEVEL);
        s.exp = -50;
        assert_eq!(s.add_exp(200, &tables), 0);
        assert_eq!((s.level, s.exp), (MAX_LEVEL, 0));
        assert_eq!(s.add_exp(10_000, &tables), 0);
        assert_eq!((s.level, s.exp), (MAX_LEVEL, 0));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn per_element_resist_splits_351_48_and_117_328() {
        let Ok(root) = DataRoot::open("../../data/server") else { return };
        let tables = PlayerTables::load(&root);
        let mut npc = crate::aura::tests::make_test_npc(1, 53, 1000, 1000, 10_000);
        npc.phys_res = 0;
        npc.cold_res = 0;
        npc.fire_res = 0;
        npc.light_res = 0;
        npc.poison_res = 50;

        // 1) Skill 351 (Loạn Hoàn Kích): has all 5 elements. Monster with ONLY 50% poison resist
        //    must reduce ONLY the poison channel, leaving physics/cold/fire/light at 100%.
        let s351 = tables.skill_def(351).expect("skill 351");
        let e351 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s351), 351, 100, 1, 0, 1,
        );
        let ch = e351.elem_channels;
        assert!(ch[0] > 0 && ch[1] > 0 && ch[2] > 0 && ch[3] > 0 && ch[4] > 0, "351 channels: {ch:?}");
        let (_, m_elem) = npc.apply_split_resist_eval(
            e351.phys_dmg, e351.elem_dmg, e351.elem, ch, e351.series, e351.series_damage_p,
        );
        let expected_351 = ch[0] + ch[1] + ch[2] + ch[3] + (ch[4] * 50 / 100).max(1);
        assert_eq!(m_elem, expected_351);

        // 2) Passive 48 (Tâm Nhãn) with an outer poison skill (339 Nhiếp Hồn Nguyệt Ảnh):
        //    cold added by 48 sits in channel 1 (cold), NOT reduced by 50% poison resist.
        let s339 = tables.skill_def(339).expect("skill 339");
        let passives = [PlayerSkill { id: 48, level: 10, exp: 0 }];
        let e48 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &passives, Some(s339), 339, 100, 1, 0, 1,
        );
        assert!(e48.elem_channels[1] > 0, "48 must add cold channel: {:?}", e48.elem_channels);
        let (_, m48) = npc.apply_split_resist_eval(
            e48.phys_dmg, e48.elem_dmg, e48.elem, e48.elem_channels, e48.series, e48.series_damage_p,
        );
        let expected_48 = e48.elem_channels[0]
            + e48.elem_channels[1]
            + e48.elem_channels[2]
            + e48.elem_channels[3]
            + if e48.elem_channels[4] > 0 { (e48.elem_channels[4] * 50 / 100).max(1) } else { 0 };
        assert_eq!(m48, expected_48);

        // 3) Inner physics+element split: skills 111 (Bích Hải Triều Sinh) and 337 (Băng Tâm Tiên Tử)
        //    have real LvlData in skills.txt; 50% cold resist reduces ONLY cold (ch[1]), not physics (ch[0]).
        npc.poison_res = 0;
        npc.cold_res = 50;
        for sid in [111u16, 337] {
            let sdef = tables.skill_def(sid).unwrap_or_else(|| panic!("skill {sid}"));
            let ev = SkillDef::evaluate_skill_damage_with_passives_and_energy(
                &root, Some(&tables), &[], Some(sdef), sid, 100, 1, 0, 1,
            );
            assert!(ev.elem_channels[0] > 0 && ev.elem_channels[1] > 0, "{sid} channels: {:?}", ev.elem_channels);
            let (_, m_dmg) = npc.apply_split_resist_eval(
                ev.phys_dmg, ev.elem_dmg, ev.elem, ev.elem_channels, ev.series, ev.series_damage_p,
            );
            assert_eq!(m_dmg, ev.elem_channels[0] + (ev.elem_channels[1] * 50 / 100).max(1), "skill {sid}");
        }

        // Note: skill 117 has empty LvlData in data/server/settings/skills.txt; after #302 removed
        // ID-based element fallback, it evaluates as physical without panicking.
        let s117 = tables.skill_def(117).expect("skill 117");
        let e117 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s117), 117, 100, 1, 0, 1,
        );
        assert_eq!(e117.elem, None);
        assert_eq!(e117.elem_dmg, 0);
        assert!(e117.phys_dmg > 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn exp_by_level_and_add_self_exp_match_original_363() {
        let Some(tables) = load_tables() else { return };
        let f = CharacterStats::calc_player_exp_by_level;
        // Boundary checks for `d = player_level - target_level` with raw_exp = 1000.
        assert_eq!(f(1000, 10, 80), 1000); // d = -70
        assert_eq!(f(1000, 11, 80), (1000i64 * (-19 * -69 - 1030) / 300) as i32); // d = -69
        assert_eq!(f(1000, 25, 80), (1000i64 * (-19 * -55 - 1030) / 300) as i32); // d = -55
        assert_eq!(f(1000, 26, 80), 500); // d = -54
        assert_eq!(f(1000, 64, 80), 500); // d = -16
        assert_eq!(f(1000, 65, 80), 500); // d = -15 -> (25-15)/20 = 50%
        assert_eq!(f(1000, 74, 80), 950); // d = -6  -> (25-6)/20 = 95%
        assert_eq!(f(1000, 75, 80), 1000); // d = -5
        assert_eq!(f(1000, 85, 80), 1000); // d = 5
        assert_eq!(f(1000, 86, 80), 950); // d = 6
        assert_eq!(f(1000, 95, 80), 500); // d = 15
        assert_eq!(f(1000, 96, 80), 500); // d = 16

        // Level 99/100 vs monster level 89/90.
        assert_eq!(f(1000, 99, 89), 750); // d = 10 -> 15/20 = 75%
        assert_eq!(f(1000, 99, 90), 800); // d = 9  -> 16/20 = 80%
        assert_eq!(f(1000, 100, 89), 1);  // >=100 vs <90 -> 1
        assert_eq!(f(1000, 100, 90), 750); // d = 10 -> 75%

        // Non-combat state grants 0; combat state applies level diff FIRST then multiplier/bonus.
        let mut s = CharacterStats::new_wood(&tables);
        s.level = 10;
        s.next_exp = 100_000;
        s.fight_state = 0;
        assert_eq!(s.add_combat_exp_boosted(100, 10, 2, 50, &tables), (0, 0));
        s.fight_state = 1;
        // raw=101, d=16 (lv 26 vs 10): by_lv = 101 / 2 = 50 -> 50 * 2 * 150 / 100 = 150
        // (reversed order would have given 101 * 2 * 150 / 100 = 303 -> 303 / 2 = 151)
        s.level = 26;
        assert_eq!(s.add_combat_exp_boosted(101, 10, 2, 50, &tables), (150, 0));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn buff_42_and_passive_66_per_element_resist_323() {
        let Ok(root) = DataRoot::open("../../data/client") else { return };
        let tables = PlayerTables::load(&root);
        let mut s = CharacterStats::new_wood(&tables);
        let base_res = s.resistances(&tables);

        // 1) Skill 42 (Kim Chung Tráo) at lv 1 and lv 20.
        let s42 = tables.skill_def(42).expect("skill 42");
        for (lv, exp_phy, exp_cold, exp_fire) in [(1, 12, 7, -5), (20, 50, 45, -15)] {
            let attrs = eval_skill_script_attribs(&root, &s42.lvl_set_script, &s42.lvl_settings, lv);
            let (bonus, dur) = crate::aura::extract_timed_bonus_from_attrs(&attrs);
            assert!(dur > 0, "lv {lv} must have duration");
            assert_eq!((bonus.rphy, bonus.rcold, bonus.rfire), (exp_phy, exp_cold, exp_fire), "lv={lv}");
            s.set_aura_bonus(42, bonus);
            let active = s.resistances(&tables);
            assert_eq!(active.0, (base_res.0 + exp_phy).clamp(-100, 75), "phy lv={lv}");
            assert_eq!(active.1, (base_res.1 + exp_cold).clamp(-100, 75), "cold lv={lv}");
            assert_eq!(active.3, (base_res.3 + exp_fire).clamp(-100, 75), "fire lv={lv}");
            // Damage taken changes during buff and reverts after expiry.
            let dmg_before = crate::combat::mitigate_channel(1000, base_res.0, 0, 0, -150, 75);
            let dmg_during = crate::combat::mitigate_channel(1000, active.0, 0, 0, -150, 75);
            assert!(dmg_during < dmg_before, "lv={lv}: {dmg_during} < {dmg_before}");
            s.set_aura_bonus(42, AuraStateBonus::default());
            assert_eq!(s.resistances(&tables), base_res, "reverts after buff expires");
        }

        // 2) Passive 66 (Tạp Nan Dược Kinh) adds poisonres_p.
        let s66 = tables.skill_def(66).expect("skill 66");
        let attrs66 = eval_skill_script_attribs(&root, &s66.lvl_set_script, &s66.lvl_settings, 1);
        let (bonus66, _) = crate::aura::extract_timed_bonus_from_attrs(&attrs66);
        assert!(bonus66.rpois > 0, "66 must grant poisonres_p: {bonus66:?}");
        s.set_aura_bonus(66, bonus66);
        assert_eq!(s.resistances(&tables).4, (base_res.4 + bonus66.rpois).clamp(-100, 75));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn lightning_enhance_and_add_light_sources_289() {
        let Some(tables) = load_tables() else { return };
        let mut st = CharacterStats::new_wood(&tables);
        st.equipped[0] = Some(crate::item::ItemInstance {
            uid: 1,
            name: "Simulated Light Blade".into(),
            genre: 0,
            count: 1,
            detail: 0,
            particular: 0,
            series: 4,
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
            price: 100,
            base_price: 100,
            icon: String::new(),
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: 100,
            max_durability: 100,
            width: 1,
            height: 2,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            magic_times: Vec::new(),
            obj_idx: 0,
            magic: vec![
                crate::item::MagicLine { attr_id: 124, val: 40, param3: 0 }, // light_dmg (active)
                crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 },
                crate::item::MagicLine { attr_id: 163, val: 25, param3: 0 }, // light_enhance +25% (active)
            ],
        });

        // 1) Skill WITH lightning damage & gap, WITH passive addlightingdamage_v (eq_light) and light_enh:
        //    - light_enh = 25 (equip) + 25 (skill) = 50%
        //    - closes 50% of light_gap (80 -> +40) ONLY on skill's elem_dmg
        //    - eq_light separates passive (30) + equip (40) = 70, unaffected by light_enh
        let mut light_with_enh = EvaluatedSkillDamage {
            phys_dmg: 10,
            elem_dmg: 100,
            elem: Some(SkillElement::Light),
            is_outer: true,
            light_enh: 25,
            light_gap: 80,
            eq_light: 30,
            ..Default::default()
        };
        st.snapshot_equip_elem_damage(&mut light_with_enh);
        assert_eq!(light_with_enh.elem_dmg, 140);
        assert_eq!(light_with_enh.eq_light, 70);

        // 2) Same skill WITHOUT light_enh from skill (only equip 25%):
        //    - closes 25% of light_gap (80 -> +20)
        //    - eq_light still 30 + 40 = 70
        let mut light_no_skill_enh = EvaluatedSkillDamage {
            phys_dmg: 10,
            elem_dmg: 100,
            elem: Some(SkillElement::Light),
            is_outer: true,
            light_enh: 0,
            light_gap: 80,
            eq_light: 30,
            ..Default::default()
        };
        st.snapshot_equip_elem_damage(&mut light_no_skill_enh);
        assert_eq!(light_no_skill_enh.elem_dmg, 120);
        assert_eq!(light_no_skill_enh.eq_light, 70);

        // 3) Non-lightning skill (Fire): light_enhance does NOT affect fire elem_dmg or eq_fire,
        //    and equipment/passive lightning remains separated in eq_light.
        let mut fire_skill = EvaluatedSkillDamage {
            phys_dmg: 10,
            elem_dmg: 100,
            elem: Some(SkillElement::Fire),
            is_outer: true,
            fire_max: 100,
            light_enh: 50,
            light_gap: 80,
            eq_fire: 20,
            eq_light: 30,
            ..Default::default()
        };
        st.snapshot_equip_elem_damage(&mut fire_skill);
        assert_eq!(fire_skill.elem_dmg, 100);
        assert_eq!(fire_skill.eq_fire, 20);
        assert_eq!(fire_skill.eq_light, 70);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn full_gold_set_activates_all_worn_slots_including_non_set_and_two_rings_352() {
        let Some(tables) = load_tables() else { return };
        let mut s = CharacterStats::new_wood(&tables);
        let mk = |uid: u32, gold_id: u16, set_id: u16, total: u8, series: u8| {
            crate::item::ItemInstance {
                uid,
                name: format!("g_{gold_id}"),
                genre: 0,
                count: 1,
                detail: 0,
                particular: 0,
                series,
                level: 1,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: if set_id > 0 { 2 } else { 0 },
                price: 100,
                base_price: 100,
                icon: String::new(),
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
                gold_id,
                ma_levels: [0; 6],
                gold_set_id: set_id,
                gold_set_total: total,
                magic_level_sum: 0,
                magic_times: Vec::new(),
                obj_idx: 0,
                magic: Vec::new(),
            }
        };

        // Suite 39 with two distinct rings (gold_id 201, 202) and one non-set item (slot 0).
        s.series = 0; // Metal
        s.equipped[0] = Some(mk(1, 0, 0, 0, 3)); // non-set Fire helm (Metal does NOT accrue Fire)
        s.equipped[6] = Some(mk(2, 201, 39, 2, 3)); // ring 1 of suite 39
        s.equipped[7] = Some(mk(3, 202, 39, 2, 3)); // ring 2 of suite 39
        assert!(s.has_full_gold_set());
        assert_eq!(s.equip_active_count(0), 3, "non-set slot gets 3 hidden lines when full set is worn");
        assert_eq!(s.equip_active_count(6), 3);
        assert_eq!(s.equip_active_count(7), 3);

        // Wearing two identical rings (same gold_id) must NOT count as completing a 2-piece set.
        s.equipped[7] = Some(mk(4, 201, 39, 2, 3));
        assert!(!s.has_full_gold_set());
        assert_eq!(s.equip_active_count(0), 0, "falls back to five-element activation");

        // Removing one piece also falls back to five-element activation.
        s.equipped[7] = None;
        assert!(!s.has_full_gold_set());
        assert_eq!(s.equip_active_count(0), 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn horse_activation_matches_get_equip_enhance_310() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);

        // Horse slot 10 always activates 3 lines regardless of player series, horse series, armor (3), or boots (9).
        let mut horse = crate::item::ItemCatalog::make_horse(9001, "Test Horse", 50, "");
        horse.magic = vec![
            crate::item::MagicLine { attr_id: 111, val: 50, param3: 0 }, // speed_p (even, visible)
            crate::item::MagicLine { attr_id: 85, val: 200, param3: 0 }, // life_max_v (odd, hidden)
        ];
        for (p_series, h_series) in [(0u8, 1u8), (1, 0), (2, 3), (4, 4)] {
            stats.series = p_series;
            horse.series = h_series;
            stats.equipped[3] = None;
            stats.equipped[9] = None;
            stats.equipped[10] = Some(horse.clone());
            assert_eq!(stats.equip_active_count(10), 3, "p={p_series} h={h_series} without armor/boots");
        }

        // Unmounted horse grants no bonus even though equip_active_count(10) == 3.
        stats.horse = false;
        let unmounted = stats.compute_equip_bonuses();
        assert_eq!(unmounted.speed_pct, 0);
        assert_eq!(unmounted.hp, 0);

        // Mounted, unbroken horse grants both visible and hidden lines.
        stats.horse = true;
        let mounted = stats.compute_equip_bonuses();
        assert_eq!(mounted.speed_pct, 50);
        assert_eq!(mounted.hp, 200);

        // Broken horse returns 0 active lines and grants no bonus even while mounted.
        horse.durability = 0;
        horse.max_durability = 100;
        stats.equipped[10] = Some(horse);
        assert_eq!(stats.equip_active_count(10), 0);
        let broken = stats.compute_equip_bonuses();
        assert_eq!(broken.speed_pct, 0);
        assert_eq!(broken.hp, 0);
    }


    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn regen_and_tick_update_match_process_state_309() {
        let Some(tables) = load_tables() else { return };
        let mut s = CharacterStats::new_wood(&tables);
        s.life_max = 1000;
        s.mana_max = 1000;
        s.stamina_max = 100;

        // 1) No base +1 HP/MP regen when standing with no regen gear (even out of combat).
        s.life = 500;
        s.mana = 500;
        s.stamina = 50;
        s.move_state = MoveState::Stand;
        s.tick_update();
        assert!(!s.tick_regen(false));
        assert_eq!((s.life, s.mana, s.stamina), (500, 500, 52));

        // 2) Sitting recovers 0.3% max HP/MP (min 1) and +2 stamina, without extra base +1.
        s.move_state = MoveState::Sit;
        s.tick_update();
        assert!(!s.tick_regen(true));
        assert_eq!((s.life, s.mana, s.stamina), (503, 503, 54));

        // 3) Walk/Run stamina recovery +1.
        s.move_state = MoveState::Walk;
        s.tick_update();
        assert_eq!(s.stamina, 55);
        s.move_state = MoveState::Run;
        s.tick_update();
        assert_eq!(s.stamina, 56);

        // 4) Equipment hp_regen/mp_regen applies even when in_combat == true (no 54-frame gate).
        s.equipped[0] = Some(crate::item::ItemInstance {
            uid: 1,
            name: "Regen Ring".into(),
            genre: 0,
            count: 1,
            detail: 3,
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
            price: 100,
            base_price: 100,
            icon: String::new(),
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
            magic_times: Vec::new(),
            obj_idx: 0,
            magic: vec![
                crate::item::MagicLine { attr_id: 88, val: 7, param3: 0 }, // lifereplenish_v
                crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 },
                crate::item::MagicLine { attr_id: 92, val: 5, param3: 0 }, // manareplenish_v
            ],
        });
        s.move_state = MoveState::Stand;
        s.life = 500;
        s.mana = 500;
        assert!(s.tick_regen(true));
        assert_eq!((s.life, s.mana), (507, 505));

        // 5) Dead player never regenerates or revives.
        s.life = 0;
        s.mana = 0;
        s.stamina = 0;
        s.tick_update();
        assert!(!s.tick_regen(false));
        assert_eq!((s.life, s.mana, s.stamina), (0, 0, 0));
    }



    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn steal_uses_physical_hp_loss_and_rounds_down_to_zero_345() {
        let Some(tables) = load_tables() else { return };
        let mut s = CharacterStats::new_wood(&tables);
        s.life_max = 1000;
        s.mana_max = 1000;
        s.stamina_max = 100;
        s.life = 100;
        s.mana = 100;
        s.stamina = 10;
        s.equipped[0] = Some(crate::item::ItemInstance {
            uid: 1,
            name: "Steal Ring".into(),
            genre: 0,
            count: 1,
            detail: 3,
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
            price: 100,
            base_price: 100,
            icon: String::new(),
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
            magic_times: Vec::new(),
            obj_idx: 0,
            magic: vec![
                crate::item::MagicLine { attr_id: 136, val: 5, param3: 0 }, // steal life 5%
                crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 },
                crate::item::MagicLine { attr_id: 137, val: 5, param3: 0 }, // steal mana 5%
                crate::item::MagicLine { attr_id: 0, val: 0, param3: 0 },
                crate::item::MagicLine { attr_id: 138, val: 5, param3: 0 }, // steal stamina 5%
            ],
        });

        // 1) Elemental-only / 0 physical HP loss -> steals 0.
        s.apply_steal(0, 10, 10);
        assert_eq!((s.life, s.mana, s.stamina), (100, 100, 10));

        // 2) Small physical HP loss (10 * 5% = 0.5) -> rounds down to 0 (no forced min 1).
        s.apply_steal(10, 0, 0);
        assert_eq!((s.life, s.mana, s.stamina), (100, 100, 10));

        // 3) Sufficient physical HP loss (40 * 5% = 2).
        s.apply_steal(40, 0, 0);
        assert_eq!((s.life, s.mana, s.stamina), (102, 102, 12));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn skill_dohurt_loads_47_and_lua_override_249_327() {
        let Ok(root) = DataRoot::open("../../data/client") else { return };
        let tables = PlayerTables::load(&root);
        let s47 = tables.skill_def(47).expect("skill 47");
        assert_eq!(s47.do_hurt, 80, "skill 47 DoHurt in skills.txt");
        let e47 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s47), 47, 100, 1, 0, 1,
        );
        assert_eq!(e47.do_hurt, 80);

        let s249 = tables.skill_def(249).expect("skill 249");
        let e249_lv1 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s249), 249, 100, 1, 0, 1,
        );
        let e249_lv20 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s249), 249, 100, 20, 0, 1,
        );
        assert_eq!(e249_lv1.do_hurt, 10, "skill 249 skill_dohurt lv1");
        assert_eq!(e249_lv20.do_hurt, 60, "skill 249 skill_dohurt lv20");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn abrade_matches_client_abraderate_ini_296() {
        let Some(tables) = load_tables() else { return };
        let mut s = CharacterStats::new_wood(&tables);
        let mk = |uid: u32, dur: i32| crate::item::ItemInstance {
            uid,
            name: format!("eq_{uid}"),
            genre: 0,
            count: 1,
            detail: 2,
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
            price: 100,
            base_price: 100,
            icon: String::new(),
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: dur,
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
            magic_times: Vec::new(),
            obj_idx: 0,
            magic: Vec::new(),
        };

        // Foot (slot 9) must NEVER abrade on Defend (Foot=0 in abraderate.ini).
        s.equipped[9] = Some(mk(9, 10));
        for seed in 0..2000u64 {
            assert!(!s.abrade_equipped(AbradeKind::Defend, seed).0, "Foot must not abrade on Defend");
        }
        assert_eq!(s.equipped[9].as_ref().unwrap().durability, 10);

        // Horse (slot 10) must NOT abrade on Move when unmounted.
        s.equipped[10] = Some(mk(10, 10));
        s.horse = false;
        s.equipped[9] = None;
        for seed in 0..6000u64 {
            assert!(!s.abrade_equipped(AbradeKind::Move, seed).0, "unmounted horse must not abrade");
        }

        // Foot (slot 9) MUST abrade on Move (range 2560).
        s.equipped[9] = Some(mk(9, 10));
        let mut foot_wore = false;
        for seed in 0..20_000u64 {
            if s.abrade_equipped(AbradeKind::Move, seed).0 {
                foot_wore = true;
                break;
            }
        }
        assert!(foot_wore, "Foot must abrade on Move with range 2560");
        assert!(s.equipped[9].as_ref().unwrap().durability < 10);

        // Horse (slot 10) MUST abrade on Move when mounted (range 5120).
        s.equipped[9] = None;
        s.equipped[10] = Some(mk(10, 10));
        s.horse = true;
        let mut horse_wore = false;
        for seed in 0..40_000u64 {
            if s.abrade_equipped(AbradeKind::Move, seed).0 {
                horse_wore = true;
                break;
            }
        }
        assert!(horse_wore, "mounted horse must abrade on Move with range 5120");
        assert!(s.equipped[10].as_ref().unwrap().durability < 10);

        // Defend abrading Head (slot 0) from 1 -> 0 emits broken notice and marks zero durability.
        s.equipped[0] = Some(mk(0, 1));
        let mut broke = false;
        for seed in 0..5000u64 {
            let (ch, notices) = s.abrade_equipped(AbradeKind::Defend, seed);
            if ch {
                assert!(notices.iter().any(|n| n.contains("đã hỏng")));
                broke = true;
                break;
            }
        }
        assert!(broke, "Head must abrade with range 320");
        assert_eq!(s.equipped[0].as_ref().unwrap().durability, 0);
        assert!(s.equipped[0].as_ref().unwrap().is_broken());

        // Indestructible (-1) never abrading.
        let mut ind = mk(2, -1);
        ind.max_durability = 100;
        s.equipped[2] = Some(ind);
        for seed in 0..2000u64 {
            assert!(!s.abrade_equipped(AbradeKind::Attack, seed).0);
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn cold_slow_duration_matches_jx_linux_y_7hc7() {
        assert_eq!(cold_time_from_add_cold_damage_v(0), 0);
        assert_eq!(cold_time_from_add_cold_damage_v(1), 10);
        assert_eq!(cold_time_from_add_cold_damage_v(10), 14);
        assert_eq!(cold_time_from_add_cold_damage_v(70), 38);
        assert_eq!(cold_time_from_add_cold_damage_v(100), 50);
        assert_eq!(cold_time_from_add_cold_damage_v(146), 54);
        assert_eq!(cold_time_from_add_cold_damage_v(315), 54);

        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let tables = PlayerTables::load(&root);
        let Some(s80) = tables.skill_def(80) else { return };
        let Some(s85) = tables.skill_def(85) else { return };

        // Without passive 252 or cold gear, Nga My inner (80) and outer (85) skills have 0 slow frames.
        let ev80_none = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s80), 80, 10, 10, 0, 1,
        );
        let ev85_none = SkillDef::evaluate_skill_damage_with_passives_and_energy(
            &root, Some(&tables), &[], Some(s85), 85, 10, 10, 0, 1,
        );
        assert_eq!(ev80_none.slow_frames, 0, "skill 80 must not slow without 252");
        assert_eq!(ev85_none.slow_frames, 0, "skill 85 must not slow without 252");

        // With passive 252 (Phật Pháp Vô Biên) at levels 1, 10, 20, 30:
        // coldenhance_p = 8, 17, 27, 37; addcolddamage_v time = 38, 54, 54, 54
        let mut expected_inner = Vec::new();
        let mut expected_outer = Vec::new();
        for lv in [1, 10, 20, 30] {
            let learned = [PlayerSkill { id: 252, level: lv, exp: 0 }];
            let ev80 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
                &root, Some(&tables), &learned, Some(s80), 80, 10, 10, 0, 1,
            );
            let ev85 = SkillDef::evaluate_skill_damage_with_passives_and_energy(
                &root, Some(&tables), &learned, Some(s85), 85, 10, 10, 0, 1,
            );
            expected_inner.push(ev80.slow_frames);
            expected_outer.push(ev85.slow_frames);
            assert!(ev80.slow_frames > 0, "skill 80 should slow with 252 lv {lv}");
            assert!(ev85.slow_frames > ev80.slow_frames, "skill 85 outer should include addcolddamage_v time at lv {lv}");
        }
        assert_eq!(expected_inner, vec![8, 17, 27, 37]);
        assert_eq!(expected_outer, vec![46, 71, 81, 91]);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn cell_range_to_scene_px_matches_get_next_npc_round_oqhc() {
        // KMissle::GetNpcSearcher (0x0808bb00) + KRegionSearcher::GetNextNpcRound (0x0810a4c0):
        // full `nRange` cells at 32 px/cell, no `/ 2`.
        assert_eq!(cell_range_to_scene_px(0), 0.0);
        assert_eq!(cell_range_to_scene_px(1), 32.0);
        assert_eq!(cell_range_to_scene_px(2), 64.0);
        assert_eq!(cell_range_to_scene_px(3), 96.0);
        assert_eq!(cell_range_to_scene_px(4), 128.0);

        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let tables = PlayerTables::load(&root);
        if let Some(s82) = tables.skill_def(82) {
            assert_eq!(s82.aoe_cells(), s82.missle_dmg_range);
        }
        if let Some(s91) = tables.skill_def(91) {
            assert_eq!(s91.aoe_cells(), s91.missle_dmg_range);
        }
        if let Some(s380) = tables.skill_def(380) {
            assert_eq!(s380.aoe_cells(), s380.missle_dmg_range);
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn missle_lifecycle_events_match_jx_linux_y_woee() {
        // KSkill::OnMissleEvent (0x081057e0): Start returns None; Fly/Collide/Vanish check flag + id + 1..64 level.
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let tables = PlayerTables::load(&root);
        let Some(base) = tables.skill_def(141) else {
            return;
        };
        let mut s = base.clone();
        s.event_skill_level = -1;
        s.fly_event = true;
        s.fly_skill_id = 192;
        s.collide_event = true;
        s.collide_skill_id = 329;
        s.vanished_event = true;
        s.vanished_skill_id = 363;

        assert_eq!(s.event_skill_for(MissleEventKind::Start, 10), None);
        assert_eq!(s.event_skill_for(MissleEventKind::Fly, 10), Some((192, 10)));
        assert_eq!(s.event_skill_for(MissleEventKind::Collide, 15), Some((329, 15)));
        assert_eq!(s.event_skill_for(MissleEventKind::Vanish, 20), Some((363, 20)));

        // Out-of-range levels (< 1 or >= 64) are rejected.
        assert_eq!(s.event_skill_for(MissleEventKind::Vanish, 0), None);
        assert_eq!(s.event_skill_for(MissleEventKind::Vanish, 64), None);

        // Explicit EventSkillLevel overrides parent level.
        s.event_skill_level = 5;
        assert_eq!(s.event_skill_for(MissleEventKind::Fly, 20), Some((192, 5)));

        // Disabled event flags return None even when skill IDs are non-zero.
        s.fly_event = false;
        s.collide_event = false;
        s.vanished_event = false;
        assert_eq!(s.event_skill_for(MissleEventKind::Fly, 10), None);
        assert_eq!(s.event_skill_for(MissleEventKind::Collide, 10), None);
        assert_eq!(s.event_skill_for(MissleEventKind::Vanish, 10), None);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn addphysicsmagic_v_requires_physical_damage_and_z_speed_loads_m9vk() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);

        // Thúy Yên 114 (Băng Cốt Tuyết Tâm) has cold damage only (no physicsdamage_v),
        // so `addphysicsmagic_v` must NOT be added (`KNpc::CalcPhysicsAttribDamage`, 0x080925f0).
        let mut s114 = tables.skill_def(114).expect("skill 114").clone();
        s114.lvl_settings.retain(|(k, _)| !k.eq_ignore_ascii_case("physicsdamage_v"));
        let base_ev = SkillDef::evaluate_skill_damage(&root, Some(&s114), 114, 100, 20, 42);
        s114.lvl_settings.push(("addphysicsmagic_v".to_string(), "".to_string()));
        let ev_no_phys = SkillDef::evaluate_skill_damage(&root, Some(&s114), 114, 100, 20, 42);
        assert_eq!(ev_no_phys.elem_dmg, base_ev.elem_dmg);

        // Sky-drop / arc missile skills must load exact Zspeed from Missles.txt.
        let s105 = tables.skill_def(105).expect("skill 105");
        let s362 = tables.skill_def(362).expect("skill 362");
        let s45 = tables.skill_def(45).expect("skill 45");
        assert_eq!((s105.missle_height, s105.missle_z_speed, s105.missle_z_acc), (450, 0, 1024));
        assert_eq!((s362.missle_height, s362.missle_z_speed, s362.missle_z_acc), (320, -40960, 1024));
        assert_eq!((s45.missle_height, s45.missle_z_speed, s45.missle_z_acc), (10, 10240, 5120));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn cuiyan_9x_req_level_is_80() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);
        for sid in [336u16, 337, 338] {
            let sdef = tables.skill_def(sid).unwrap_or_else(|| panic!("skill {sid}"));
            assert_eq!(sdef.req_level, 80, "skill {sid} ReqLevel must be 80 (SHXT #131)");
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn uses_server_missiles_selects_real_skills_across_ten_sects_252() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);

        // Representative SkillStyle=0 missile skills across all 10 SHXT sects (up to 9x):
        // Thiếu Lâm (321), Thiên Vương (none missile 9x — 322/323/325 are SkillStyle=1),
        // Đường Môn (302, 339, 342), Ngũ Độc (353, 355), Nga Mi (328, 380),
        // Thúy Yên (336, 337, 382), Cái Bang (357, 359), Thiên Nhẫn (361, 362),
        // Võ Đang (365, 368, 371), Côn Lôn (372, 375).
        for id in [
            321, // Thiếu Lâm: Vô Tướng Trảm
            302, 339, 342, // Đường Môn
            353, 355, // Ngũ Độc
            328, 380, // Nga Mi
            336, 337, 382, // Thúy Yên
            357, 359, // Cái Bang
            138, 148, 361, 362, // Thiên Nhẫn
            365, 368, 371, // Võ Đang
            372, 375, // Côn Lôn
        ] {
            let sdef = tables.skill_def(id).unwrap_or_else(|| panic!("missing skill {id}"));
            assert!(
                sdef.uses_server_missiles(),
                "skill {id} (style={}, form={}, child={}) should use shared server missiles",
                sdef.skill_style,
                sdef.missles_form,
                sdef.child_skill_id
            );
        }

        // Excluded by `KSkill::Cast` (`0x08105b70`): non-missile SkillStyle (1, 2, 3, 13) and curses.
        assert!(!tables.skill_def(400).unwrap().uses_server_missiles(), "skill 400 has SkillStyle=13");
        assert!(!tables.skill_def(318).unwrap().uses_server_missiles(), "skill 318 is SkillStyle=1 melee (#318)");
        assert!(!tables.skill_def(322).unwrap().uses_server_missiles(), "skill 322 is SkillStyle=1 melee (#318)");
        assert!(!tables.skill_def(160).unwrap().uses_server_missiles(), "passive must be excluded");
        // Curse/debuff keeps its dedicated curse dispatch path.
        let curse = tables.skill_def(67).unwrap();
        assert!(curse.is_curse() && !curse.uses_server_missiles());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn melee_skills_resolve_child_skills_and_missiles_318() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);
        let txt = root.read_text(r"\settings\missles.txt").expect("missles.txt");
        let tab = TabFile::parse(&txt);
        let mut by_id: HashMap<i32, (i32, i32, i32)> = HashMap::new();
        for row in 2..=tab.height() {
            let mid = tab.get_int(row, "MissleId", -1);
            if mid >= 0 {
                by_id.insert(
                    mid,
                    (
                        tab.get_int(row, "MoveKind", 0),
                        tab.get_int(row, "Speed", 0),
                        tab.get_int(row, "LifeTime", 0),
                    ),
                );
            }
        }
        // (parent_id, strikes, child_skill_id, expected_missle_id, child_num, child_form)
        let cases: &[(u16, i32, u16, i32, i32, i32)] = &[
            (10, 1, 216, 63, 1, 1),
            (29, 1, 405, 63, 1, 1),
            (30, 2, 219, 63, 1, 1),
            (31, 1, 406, 63, 1, 1),
            (32, 1, 220, 63, 1, 1),
            (34, 1, 404, 63, 1, 1),
            (35, 3, 221, 63, 1, 1),
            (37, 1, 222, 63, 1, 1),
            (40, 1, 224, 63, 1, 1),
            (41, 4, 225, 63, 1, 1),
            (271, 2, 272, 113, 1, 1),
            (318, 2, 317, 134, 1, 1),
            (322, 1, 326, 138, 3, 0),
            (323, 5, 327, 139, 1, 1),
            (324, 1, 407, 140, 1, 1),
            (325, 1, 408, 141, 3, 2),
        ];
        for &(pid, strikes, cid, mid, cnum, cform) in cases {
            let parent = tables.skill_def(pid).unwrap_or_else(|| panic!("missing parent {pid}"));
            assert_eq!(parent.skill_style, 1, "skill {pid} must be SkillStyle=1");
            assert_eq!(parent.child_skill_num, strikes, "skill {pid} strike count");
            let child = parent
                .melee_child_skill(&tables)
                .unwrap_or_else(|| panic!("skill {pid} missing child {cid}"));
            assert_eq!(child.id, cid, "skill {pid} child id");
            assert_eq!(child.child_skill_num, cnum, "child {cid} missile count");
            assert_eq!(child.missles_form, cform, "child {cid} form");
            assert_eq!(child.child_skill_id, mid, "child {cid} missile id");
            let expected = by_id[&mid];
            assert_eq!(
                (parent.missle_move_kind, parent.missle_speed, parent.missle_life_time),
                expected,
                "parent {pid} preview missile must come from child {cid} (M{mid})"
            );
            assert!(!parent.uses_server_missiles(), "SkillStyle=1 {pid} must use melee dispatch");
        }
        // Child 326 must NOT inherit parent 322's `attackrating_p`.
        let s322 = tables.skill_def(322).unwrap();
        let s326 = tables.skill_def(326).unwrap();
        assert!(s322.lvl_settings.iter().any(|(k, _)| k.eq_ignore_ascii_case("attackrating_p")));
        assert!(!s326.lvl_settings.iter().any(|(k, _)| k.eq_ignore_ascii_case("attackrating_p")));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn can_cast_target_matrix_and_weapon_horse_gates_249() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);
        let base = tables.skill_def(339).expect("skill 339").clone();

        // 1. TargetOnly + !TargetSelf rejects coordinate casts; TargetSelf rewrites Coord -> Self_.
        let mut s = base.clone();
        s.target_self = false;
        s.target_only = true;
        assert_eq!(s.check_target(SkillTarget::Coord), Err("target_only"));
        s.target_only = false;
        assert_eq!(s.check_target(SkillTarget::Coord), Ok(SkillTarget::Coord));
        s.target_self = true;
        assert_eq!(
            s.check_target(SkillTarget::Coord),
            Ok(SkillTarget::Entity {
                is_player: true,
                is_dialoger: false,
                relation: SkillRelation::Self_,
            })
        );

        // 2. TargetNoNpc blocks non-player NPCs but allows players.
        let mut s = base.clone();
        s.target_self = false;
        s.target_enemy = true;
        s.target_no_npc = true;
        assert_eq!(
            s.check_target(SkillTarget::Entity {
                is_player: false,
                is_dialoger: false,
                relation: SkillRelation::Enemy,
            }),
            Err("target_no_npc")
        );
        assert!(s
            .check_target(SkillTarget::Entity {
                is_player: true,
                is_dialoger: false,
                relation: SkillRelation::Enemy,
            })
            .is_ok());

        // 3. Ally / Dialoger / Neutral (`TargetOther`).
        let mut s = base.clone();
        s.target_self = false;
        s.target_enemy = false;
        s.target_ally = true;
        s.target_other = false;
        assert!(s
            .check_target(SkillTarget::Entity {
                is_player: true,
                is_dialoger: false,
                relation: SkillRelation::Ally,
            })
            .is_ok());
        assert_eq!(
            s.check_target(SkillTarget::Entity {
                is_player: false,
                is_dialoger: true,
                relation: SkillRelation::Ally,
            }),
            Err("invalid_target")
        );
        assert_eq!(
            s.check_target(SkillTarget::Entity {
                is_player: true,
                is_dialoger: false,
                relation: SkillRelation::None,
            }),
            Err("invalid_target")
        );
        s.target_other = true;
        assert!(s
            .check_target(SkillTarget::Entity {
                is_player: true,
                is_dialoger: false,
                relation: SkillRelation::None,
            })
            .is_ok());

        // 4. HorseLimit (0 any, 1 forbid mounted, 2 require mounted, other rejected).
        let mut s = base.clone();
        s.horse_limit = 0;
        assert!(s.check_horse(false).is_ok() && s.check_horse(true).is_ok());
        s.horse_limit = 1;
        assert!(s.check_horse(false).is_ok() && s.check_horse(true).is_err());
        s.horse_limit = 2;
        assert!(s.check_horse(false).is_err() && s.check_horse(true).is_ok());
        s.horse_limit = 9;
        assert!(s.check_horse(false).is_err() && s.check_horse(true).is_err());

        // 5. Range check bitmask (`KSkill::CanCastSkill` `0x08101010`).
        let mut s = base.clone();
        s.skill_style = 0;
        s.missles_form = 0;
        assert!(s.checks_cast_range(false));
        s.missles_form = 1;
        s.target_only = false;
        assert!(!s.checks_cast_range(true));
        s.target_only = true;
        assert!(s.checks_cast_range(true) && !s.checks_cast_range(false));
        s.missles_form = 3;
        s.param1 = 0;
        assert!(!s.checks_cast_range(false));
        s.param1 = 1;
        assert!(s.checks_cast_range(false));
        s.skill_style = 2;
        assert!(s.checks_cast_range(false));
        s.skill_style = 3;
        assert!(!s.checks_cast_range(true));

        // 6. Real Skills.txt loads `TargetOnly` / `TargetNoNpc` flags.
        let target_only_count = tables.skills.values().filter(|sk| sk.target_only).count();
        let target_no_npc_count = tables.skills.values().filter(|sk| sk.target_no_npc).count();
        assert!(target_only_count > 100, "expected >100 TargetOnly rows, got {target_only_count}");
        assert!(target_no_npc_count >= 1, "expected >=1 TargetNoNpc row, got {target_no_npc_count}");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn fire_inner_145_and_outer_361_levels_1_10_20_300() {
        let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"))
            .expect("open server DataRoot");
        let tables = PlayerTables::load(&root);
        let s145 = tables.skill_def(145).expect("skill 145 (Đơn Chỉ Liệt Diệm)");
        let s361 = tables.skill_def(361).expect("skill 361 (Vân Long Kích)");
        assert!(!s145.is_physical, "145 must be inner (bIsPhysical == 0)");
        assert!(s361.is_physical, "361 must be outer (bIsPhysical != 0)");

        let mut prev_145 = 0;
        let mut prev_361 = 0;
        for lv in [1, 10, 20] {
            let ev145 = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
                &root,
                Some(&tables),
                &[],
                Some(s145),
                145,
                100,
                lv,
                200, // energy -> GetEngergyDamage() > 0
                Some(-1),
                42,
            );
            assert_eq!(ev145.elem, Some(SkillElement::Fire), "145 Lv.{lv} must be Fire");
            assert!(!ev145.is_outer, "145 Lv.{lv} must be inner");
            assert!(ev145.fire_max > 0, "145 Lv.{lv} must have firedamage_v > 0");
            assert!(ev145.elem_dmg > prev_145, "145 fire dmg must scale up at Lv.{lv}");
            prev_145 = ev145.elem_dmg;

            // `fireenhance_p` boosts `fire_max` only (`KNpc::CalcFireAttribDamage` 0x08092c10).
            let mut enhanced = ev145.clone();
            let mut stats = CharacterStats::new_wood(&tables);
            stats.equipped[2] = Some(ItemInstance {
                uid: 9901,
                name: "Fire Enhance Staff".into(),
                genre: 0,
                detail: 0,
                particular: 3,
                series: 3,
                level: 1,
                req_level: 1,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_sex: None,
                req_faction: None,
                quality: 1,
                price: 100,
                count: 1,
                min_dmg: 5,
                max_dmg: 10,
                defense: 0,
                attack_rating_pct: 0,
                durability: 30,
                max_durability: 30,
                width: 1,
                height: 3,
                grid_tab: 0,
                gold_id: 0,
                ma_levels: [0; 6],
                gold_set_id: 0,
                gold_set_total: 0,
                magic_level_sum: 0,
                base_price: 0,
                grid_x: 0,
                grid_y: 0,
                obj_idx: 0,
                icon: String::new(),
                magic: vec![crate::item::MagicLine { attr_id: 170, val: 50, param3: 0 }],
                magic_times: Vec::new(),
            });
            stats.snapshot_equip_elem_damage(&mut enhanced);
            assert_eq!(enhanced.elem_dmg, ev145.elem_dmg + 50, "145 Lv.{lv} adds in_fire_dmg when fire_max > 0");

            // Outer 361 (Vân Long Kích): must NOT receive `in_fire_dmg` (170).
            let ev361 = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
                &root,
                Some(&tables),
                &[],
                Some(s361),
                361,
                100,
                lv,
                200,
                Some(3),
                42,
            );
            assert!(ev361.is_outer, "361 Lv.{lv} must be outer");
            assert!(ev361.phys_dmg + ev361.elem_dmg > prev_361, "361 total dmg must scale up at Lv.{lv}");
            prev_361 = ev361.phys_dmg + ev361.elem_dmg;
            let mut ev361_enh = ev361.clone();
            stats.snapshot_equip_elem_damage(&mut ev361_enh);
            assert_eq!(ev361_enh.elem_dmg, ev361.elem_dmg, "outer 361 Lv.{lv} must ignore inner fireenhance line 170");
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn skill_fatallystrike_p_loads_and_stacks_with_equipment() {
        let Some(root) = DataRoot::open("data/server").ok() else {
            return;
        };
        let tables = PlayerTables::load(&root);
        let s148 = tables.skill_def(148).expect("skill 148 Ma Diệm Thất Sát");
        let ev1 = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
            &root,
            Some(&tables),
            &[],
            Some(s148),
            148,
            100,
            1,
            200,
            None,
            42,
        );
        let ev20 = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
            &root,
            Some(&tables),
            &[],
            Some(s148),
            148,
            100,
            20,
            200,
            None,
            42,
        );
        assert_eq!(ev1.fatally_strike_pct, 12, "148 Lv.1 fatallystrike_p");
        assert_eq!(ev20.fatally_strike_pct, 50, "148 Lv.20 fatallystrike_p");

        // Stacks with equipment line `152` (`magic_fatallystrikeenhance_p`).
        let mut stats = CharacterStats::new_wood(&tables);
        stats.equipped[0] = Some(ItemInstance {
            uid: 9902,
            name: "Fatal Strike Hat".into(),
            genre: 0,
            detail: 7,
            particular: 0,
            series: 3,
            level: 1,
            req_level: 1,
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_sex: None,
            req_faction: None,
            quality: 1,
            price: 100,
            count: 1,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 30,
            width: 2,
            height: 2,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            grid_x: 0,
            grid_y: 0,
            obj_idx: 0,
            icon: String::new(),
            magic: vec![crate::item::MagicLine { attr_id: 152, val: 8, param3: 0 }],
            magic_times: Vec::new(),
        });
        let mut stacked = ev20.clone();
        stats.snapshot_equip_elem_damage(&mut stacked);
        assert_eq!(stacked.fatally_strike_pct, 58, "skill 50% + equip 8% = 58%");
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn all_six_tangmen_traps_including_343_are_recognized_326() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);
        for (trap_id, child_id, expected_mid) in [
            (303u16, 304u16, 127i32),
            (343, 344, 153),
            (345, 346, 155),
            (347, 348, 157),
            (349, 350, 159),
            (351, 352, 161),
        ] {
            assert!(is_trap_skill(trap_id), "trap {trap_id} must be recognized");
            let d = tables.skill_def(trap_id).expect("trap def");
            assert_eq!(d.missles_form, 7);
            assert_eq!(d.child_skill_id, expected_mid);
            assert_eq!(d.collide_skill_id, child_id);
            let cd = tables.skill_def(child_id).expect("trap child def");
            assert_eq!(cd.missles_form, 6);
            assert_eq!(cd.child_skill_num, 4);
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn emei_child_skills_243_329_331_match_spec_107() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        // 82 -> 243 always at level 1
        let s82 = tables.skill_def(82).expect("skill 82").resolved_at_level(&root, 15);
        assert_eq!(s82.start_event_skill_for(15), Some((243, 1)));

        // 328 -> 329 off at level 10, on at level 11 and 20 (same level as parent)
        let s328_10 = tables.skill_def(328).expect("skill 328").resolved_at_level(&root, 10);
        let s328_11 = tables.skill_def(328).expect("skill 328").resolved_at_level(&root, 11);
        let s328_20 = tables.skill_def(328).expect("skill 328").resolved_at_level(&root, 20);
        assert_eq!(s328_10.start_event_skill_for(10), None);
        assert_eq!(s328_11.start_event_skill_for(11), Some((329, 11)));
        assert_eq!(s328_20.start_event_skill_for(20), Some((329, 20)));

        // 380 -> 331 off at level 10, on at level 11 and 20 (same level as parent)
        let s380_10 = tables.skill_def(380).expect("skill 380").resolved_at_level(&root, 10);
        let s380_11 = tables.skill_def(380).expect("skill 380").resolved_at_level(&root, 11);
        let s380_20 = tables.skill_def(380).expect("skill 380").resolved_at_level(&root, 20);
        assert_eq!(s380_10.start_event_skill_for(10), None);
        assert_eq!(s380_11.start_event_skill_for(11), Some((331, 11)));
        assert_eq!(s380_20.start_event_skill_for(20), Some((331, 20)));

        // 331 missile count: 1 at lv 11, 2 at lv 15, 3 at lv 20
        let s331 = tables.skill_def(331).expect("skill 331");
        assert_eq!(s331.resolved_at_level(&root, 11).child_skill_num, 1);
        assert_eq!(s331.resolved_at_level(&root, 15).child_skill_num, 2);
        assert_eq!(s331.resolved_at_level(&root, 20).child_skill_num, 3);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn kunlun_zone_skills_179_182_375_and_collide_387_340() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        for (sid, expect_side, expect_gen, expect_gen_data) in [
            (179u16, 1i32, 0i32, 0i32),
            (182, 4, 3, 5),
            (375, 4, 3, 5),
            (387, 1, 0, 0),
        ] {
            let d = tables.skill_def(sid).unwrap_or_else(|| panic!("missing skill {sid}"));
            assert!(d.uses_server_missiles(), "skill {sid} must use server missiles");
            assert_eq!(d.missles_form, 6, "skill {sid} must be MisslesForm=6 (CastZone)");
            assert_eq!(d.child_skill_num, expect_side, "skill {sid} grid side");
            assert_eq!(d.msls_generate, expect_gen, "skill {sid} MslsGenerate");
            assert_eq!(d.msls_generate_data, expect_gen_data, "skill {sid} MslsGenerateData");
        }

        // 375 -> 387 CollideEvent: off at lv 10, on at lv 11 and 20 with parent level
        let s375 = tables.skill_def(375).expect("skill 375");
        assert_eq!(
            s375.resolved_at_level(&root, 10).event_skill_for(MissleEventKind::Collide, 10),
            None
        );
        assert_eq!(
            s375.resolved_at_level(&root, 11).event_skill_for(MissleEventKind::Collide, 11),
            Some((387, 11))
        );
        assert_eq!(
            s375.resolved_at_level(&root, 20).event_skill_for(MissleEventKind::Collide, 20),
            Some((387, 20))
        );
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn kunlun_curses_175_392_393_394_and_stun_181_match_spec_339() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        let mut status = crate::combat::CombatStatus::default();
        for sid in [175u16, 392, 393, 394] {
            let def = tables.skill_def(sid).unwrap_or_else(|| panic!("missing skill {sid}"));
            assert!(def.is_curse(), "skill {sid} must be is_curse()");
            for lv in [1, 20] {
                let c = def.evaluate_curse(&root, sid, lv);
                assert!(c.duration_frames > 0);
                status.apply_curse(100, &c);
            }
        }
        assert!(status.curse_cast_speed_v(101) < 0, "175 must reduce cast speed");
        assert!(status.curse_range_return_p(101) < 0, "392/394 must reduce ranged damage return");
        assert!(status.curse_life_replenish_v(101) < 0, "393/394 must reduce life replenish");
        assert!(status.curse_mana_replenish_v(101) < 0, "393/394 must reduce mana replenish");
        // Expired curses return 0
        assert_eq!(status.curse_cast_speed_v(u64::MAX / 2), 0);
        assert_eq!(status.curse_range_return_p(u64::MAX / 2), 0);
        assert_eq!(status.curse_life_replenish_v(u64::MAX / 2), 0);
        assert_eq!(status.curse_mana_replenish_v(u64::MAX / 2), 0);

        // Skill 181 (Khí Tâm Phù): stun only, ZERO damage even with passives 168 and 275 learned
        let s181 = tables.skill_def(181).expect("skill 181");
        let skills = vec![
            PlayerSkill { id: 168, level: 20, exp: 0 },
            PlayerSkill { id: 275, level: 20, exp: 0 },
            PlayerSkill { id: 181, level: 20, exp: 0 },
        ];
        let eval = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
            &root,
            Some(&tables),
            &skills,
            Some(s181),
            181,
            100,
            20,
            500,
            None,
            0x181,
        );
        assert_eq!(eval.phys_dmg, 0, "181 must deal 0 phys damage");
        assert_eq!(eval.elem_dmg, 0, "181 must deal 0 lightning damage even with 168/275");
        assert!(eval.stun_pct > 0 && eval.stun_frames > 0, "181 must still apply stun");
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn shaolin_at_firer_skills_11_14_20_319_and_child_22_319() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        for (sid, expect_mid, expect_wait, expect_ar) in [
            (11u16, 86i32, 0i32, true),
            (14, 66, 5, false),
            (20, 77, 5, false),
            (319, 135, 5, true),
        ] {
            let d = tables.skill_def(sid).unwrap_or_else(|| panic!("missing skill {sid}"));
            assert!(d.uses_server_missiles(), "skill {sid} must use server missiles");
            assert_eq!(d.missles_form, 7, "skill {sid} must be MisslesForm=7 (AtFirer)");
            assert_eq!(d.child_skill_id, expect_mid, "skill {sid} ChildSkillId");
            assert_eq!(d.wait_time, expect_wait, "skill {sid} WaitTime");
            assert_eq!(d.is_use_ar, expect_ar, "skill {sid} IsUseAR");
        }

        // 20 -> 22 always at level 1 (32 visual ring missiles)
        let s20 = tables.skill_def(20).expect("skill 20").resolved_at_level(&root, 20);
        assert_eq!(s20.start_event_skill_for(20), Some((22, 1)));
        let s22 = tables.skill_def(22).expect("skill 22");
        assert_eq!(s22.missles_form, 3);
        assert_eq!(s22.child_skill_num, 32);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn wudu_zone_skills_71_353_vanished_354_and_orbit_384_331() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        for (sid, expect_form, expect_mid) in [
            (71u16, 6i32, 33i32),
            (353, 6, 163),
            (354, 0, 164),
            (384, 7, 190),
        ] {
            let d = tables.skill_def(sid).unwrap_or_else(|| panic!("missing skill {sid}"));
            assert!(d.uses_server_missiles(), "skill {sid} must use server missiles");
            assert_eq!(d.missles_form, expect_form, "skill {sid} MisslesForm");
            assert_eq!(d.child_skill_id, expect_mid, "skill {sid} ChildSkillId");
        }

        // 353 -> 354 VanishedEvent: off at lv 10, on at lv 11 and 20 with parent level
        let s353 = tables.skill_def(353).expect("skill 353");
        assert_eq!(
            s353.resolved_at_level(&root, 10).event_skill_for(MissleEventKind::Vanish, 10),
            None
        );
        assert_eq!(
            s353.resolved_at_level(&root, 11).event_skill_for(MissleEventKind::Vanish, 11),
            Some((354, 11))
        );
        assert_eq!(
            s353.resolved_at_level(&root, 20).event_skill_for(MissleEventKind::Vanish, 20),
            Some((354, 20))
        );
    }

    #[test]
    fn issue_302_detect_element_uses_attrs_not_skill_id() {
        // Skill ID 153 (traditionally lightning) with NO element attributes must return None.
        let empty = HashMap::new();
        assert_eq!(SkillDef::detect_element_from_attrs(&empty, 153), None);
        assert_eq!(SkillDef::detect_element_from_attrs(&empty, 63), None);
        assert_eq!(SkillDef::detect_element_from_attrs(&empty, 116), None);

        // Missing SkillDef must not guess element from skill ID either.
        let root = DataRoot::open(std::env::temp_dir()).expect("open temp DataRoot");
        let ev = SkillDef::evaluate_skill_damage(&root, None, 63, 40, 5, 1);
        assert_eq!(ev.elem, None);
        assert_eq!(ev.elem_dmg, 0);
        assert_eq!(ev.phys_dmg, 40 + 5 * 8);
        assert_eq!(ev.stun_pct, 0);
        assert_eq!(ev.stun_frames, 0);

        // Attribute-driven detection still works regardless of skill ID.
        let mut attrs = HashMap::new();
        attrs.insert("poisondamage_v".to_string(), (10, 50, 10));
        assert_eq!(SkillDef::detect_element_from_attrs(&attrs, 9999), Some(SkillElement::Poison));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn base_damage_and_attack_rating_match_jx_linux_y_268() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);
        let mut st = CharacterStats::new_wood(&tables);
        st.strength = 27; // 27 / 5 = 5 (no +1)
        st.dexterity = 20; // AR = 20*4 - 28 = 52
        assert_eq!(st.damage_min(), 5);
        assert_eq!(st.damage_max(), 5);
        assert_eq!(st.attack_rating(), 52);

        // Melee weapon with non-divisible % scaling: (11 + 2) * (100 + 15) / 100 = 1495 / 100 = 14 (trunc, NOT 15)
        st.equipped[2] = Some(crate::item::ItemInstance {
            uid: 9101,
            name: "test blade".into(),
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
            price: 100,
            icon: String::new(),
            obj_idx: 0,
            min_dmg: 11,
            max_dmg: 17,
            defense: 0,
            attack_rating_pct: 0,
            durability: 10,
            max_durability: 10,
            width: 1,
            height: 2,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![
                crate::item::MagicLine { attr_id: 121, val: 2, param3: 0 },
                crate::item::MagicLine { attr_id: 126, val: 15, param3: 6 },
                crate::item::MagicLine { attr_id: 166, val: 13, param3: 0 },
                crate::item::MagicLine { attr_id: 167, val: 25, param3: 0 },
            ],
            magic_times: Vec::new(),
        });
        // Full gold set (1/1) activates all 4 magic lines without needing extra armor pieces.
        if let Some(w) = st.equipped[2].as_mut() {
            w.gold_id = 1;
            w.gold_set_id = 1;
            w.gold_set_total = 1;
        }
        assert_eq!(st.damage_min(), 5 + 14);
        // (17 + 2) * 115 / 100 = 2185 / 100 = 21 (trunc, NOT 22)
        assert_eq!(st.damage_max(), 5 + 21);
        // AR = (52 + 13) * 125 / 100 = 8125 / 100 = 81
        assert_eq!(st.attack_rating(), 81);

        // Broken weapon does not contribute dmg or ranged scaling
        if let Some(w) = st.equipped[2].as_mut() {
            w.detail = 1;
            w.durability = 0;
        }
        assert!(!st.has_ranged_weapon());
        assert_eq!(st.damage_min(), 5);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn skill_cost_types_boundaries_and_lua_eval_248() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        // Skill 210 (Khinh công): SkillCostType = 1 (Stamina), CostValue = 50
        let s210 = tables.skill_def(210).expect("skill 210");
        assert_eq!(s210.skill_cost_type, 1);
        assert_eq!(s210.cost_value, 50);
        assert_eq!(s210.skill_cost_at_level(&root, 1), (1, 50));

        // Skill 32 (Vô Tâm Trảm, Thiên Vương): SkillCostType = 2 (Life)
        let s32 = tables.skill_def(32).expect("skill 32");
        assert_eq!(s32.skill_cost_type, 2);
        let (t1, c1) = s32.skill_cost_at_level(&root, 1);
        let (t10, c10) = s32.skill_cost_at_level(&root, 10);
        let (t20, c20) = s32.skill_cost_at_level(&root, 20);
        assert_eq!((t1, t10, t20), (2, 2, 2));
        assert!(c1 >= 0 && c10 >= c1 && c20 >= c10);

        // Skill 17 has duplicate `skill_cost_v` entries in skills.txt; evaluates cleanly (last wins)
        let s17 = tables.skill_def(17).expect("skill 17");
        let (t17, c17) = s17.skill_cost_at_level(&root, 1);
        assert_eq!(t17, 0);
        assert!(c17 >= 0);

        // KNpc::Cost boundary checks: `<` fails without deducting, `==` and `>` succeed, `0` succeeds
        let mut st = CharacterStats::new_wood(&tables);
        st.mana = 49;
        assert!(!st.try_pay_skill_cost(0, 50));
        assert_eq!(st.mana, 49);
        st.mana = 50;
        assert!(st.try_pay_skill_cost(0, 50));
        assert_eq!(st.mana, 0);
        assert!(st.try_pay_skill_cost(0, 0));
        assert_eq!(st.mana, 0);

        st.stamina = 49;
        assert!(!st.try_pay_skill_cost(1, 50));
        assert_eq!(st.stamina, 49);
        st.stamina = 50;
        assert!(st.try_pay_skill_cost(1, 50));
        assert_eq!(st.stamina, 0);

        st.life = 19;
        assert!(!st.try_pay_skill_cost(2, 20));
        assert_eq!(st.life, 19);
        st.life = 25;
        assert!(st.try_pay_skill_cost(2, 20));
        assert_eq!(st.life, 5);

        // Invalid cost type always fails without deducting
        assert!(!st.try_pay_skill_cost(9, 1));
        assert_eq!(st.life, 5);
        assert_eq!(CharacterStats::skill_cost_fail_code(0), "no_mana");
        assert_eq!(CharacterStats::skill_cost_fail_code(1), "no_stamina");
        assert_eq!(CharacterStats::skill_cost_fail_code(2), "no_hp");
        assert_eq!(CharacterStats::skill_cost_fail_code(9), "invalid_cost_type");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn tianren_buff_150_and_six_curses_evaluate_correctly_284() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);

        // Buff 150 (Thiên Ma Giải Thể): all attributes parsed via extract_timed_bonus_from_attrs
        let s150 = tables.skill_def(150).expect("skill 150");
        assert_eq!(s150.skill_style, 2);
        let attrs150 = eval_skill_script_attribs(&root, &s150.lvl_set_script, &s150.lvl_settings, 20);
        let (bonus, frames) = crate::aura::extract_timed_bonus_from_attrs(&attrs150);
        assert!(frames > 0, "150 must have positive duration");
        assert!(bonus.add_fire_dmg != 0 || bonus.add_fire_magic != 0 || bonus.fire_enhance_p != 0);
        assert!(bonus.attack_speed != 0 || bonus.cast_speed != 0);
        assert!(bonus.add_def > 0, "150 adds defense per tianren.lua");
        assert!(bonus.ar_pct > 0, "150 adds AR% per tianren.lua");
        assert!(bonus.hit_recover > 0, "150 adds hit recover per tianren.lua");

        // All 6 Thiên Nhẫn curses (`is_curse() == true`, evaluate at lv 1/10/20, store in CombatStatus)
        let mut status = crate::combat::CombatStatus::default();
        for sid in [136u16, 137, 140, 143, 364, 391] {
            let def = tables.skill_def(sid).unwrap_or_else(|| panic!("missing skill {sid}"));
            assert!(def.is_curse(), "skill {sid} must be is_curse()");
            for lv in [1, 10, 20] {
                let c = def.evaluate_curse(&root, sid, lv);
                assert_eq!(c.skill_id, sid);
                assert_eq!(c.level, lv);
                assert!(c.duration_frames > 0);
                let has_effect = c.melee_return_p != 0
                    || c.ar_pct != 0
                    || c.def_add != 0
                    || c.phys_dmg_p != 0
                    || c.hit_recover_v != 0
                    || c.life_replenish_v != 0
                    || c.deadly_strike_p != 0;
                assert!(has_effect, "curse {sid} lv {lv} must carry at least one non-zero modifier");
                status.apply_curse(100, &c);
            }
        }
        assert!(status.curse_melee_return_p(101) != 0);
        assert!(status.curse_ar_pct(101) != 0);
        assert!(status.curse_def_add(101) != 0);
        assert!(status.curse_phys_dmg_p(101) != 0);
        assert!(status.curse_hit_recover_v(101) != 0);
        assert!(status.curse_life_replenish_v(101) != 0);
        assert!(status.curse_deadly_strike_p(101) != 0);
        // After expiry, all modifiers return 0
        assert_eq!(status.curse_def_add(u64::MAX / 2), 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn equip_requirements_all_eight_types_and_bag_store_287() {
        let root = DataRoot::open(std::path::Path::new("../../data/client")).expect("data/client");
        let tables = PlayerTables::load(&root);
        let catalog = crate::item::ItemCatalog::load(&root);

        // Client templates load req_str, req_series (type 37 = 4 Thổ in armor.txt), req_faction (type 39 = 6 in armor.txt) and req_sex (0 = Male)
        assert!(catalog.templates.iter().any(|t| t.req_str > 0), "expected req_str > 0");
        assert!(catalog.templates.iter().any(|t| t.req_series == Some(4)), "expected req_series = Some(4) Tho");
        assert!(catalog.templates.iter().any(|t| t.req_faction == Some(6)), "expected req_faction = Some(6)");
        assert!(catalog.templates.iter().any(|t| t.req_sex == Some(0)), "expected req_sex = Some(0) Male");

        let mut st = CharacterStats::new_wood(&tables);
        st.level = 50;
        st.series = 0; // Kim
        st.sex = 0; // Male
        st.faction = "shaolin".to_string(); // 0
        st.strength = 40;
        st.dexterity = 30;
        st.vitality = 25;
        st.energy = 20;

        let mut item = crate::item::ItemInstance {
            uid: 9001,
            name: "test".to_string(),
            genre: 0,
            count: 1,
            detail: 2,
            particular: 0,
            series: 0,
            level: 1,
            req_level: 50,
            req_sex: Some(0),
            req_str: 40,
            req_dex: 30,
            req_vit: 25,
            req_eng: 20,
            req_series: Some(0),
            req_faction: Some(0),
            quality: 0,
            price: 100,
            icon: String::new(),
            obj_idx: 0,
            min_dmg: 0,
            max_dmg: 0,
            defense: 10,
            attack_rating_pct: 0,
            durability: 10,
            max_durability: 10,
            width: 2,
            height: 2,
            grid_x: 0,
            grid_y: 0,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: Vec::new(),
            magic_times: Vec::new(),
        };
        assert_eq!(st.check_equip_requirements(&item), Ok(()));

        // Vitality below threshold
        item.req_vit = 26;
        assert_eq!(st.check_equip_requirements(&item), Err("req_vit"));
        item.req_vit = 25;

        // Energy below threshold
        item.req_eng = 21;
        assert_eq!(st.check_equip_requirements(&item), Err("req_eng"));
        item.req_eng = 20;

        // Series mismatch (0 is Kim; 1 is Mộc)
        item.req_series = Some(1);
        assert_eq!(st.check_equip_requirements(&item), Err("req_series"));
        item.req_series = Some(0);

        // Failed equip from bag leaves bag & equipped unchanged
        item.req_vit = 99;
        st.bag.push(item.clone());
        assert_eq!(st.equip_from_bag(9001, &tables), Err("req_vit"));
        assert_eq!(st.bag.len(), 1);
        assert!(st.equipped[2].is_none());

        // Failed equip from store_box leaves store_box & equipped unchanged
        st.bag.clear();
        st.store_box.push(item);
        assert_eq!(st.equip_from_store_box(9001, None, &tables), Err("req_vit"));
        assert_eq!(st.store_box.len(), 1);
        assert!(st.equipped[2].is_none());
    }
}
