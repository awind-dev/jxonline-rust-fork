//! PK rules between players: relation by camp, revenge (cừu sát), damage, PK value and the
//! death penalty. Ported from `KPlayerPK.cpp`, `KNpcSet.cpp` and `KNpc.cpp`.
//!
//! Lock order: `accounts` -> `trades` -> `ground_items`.

use std::collections::HashMap;
use std::sync::atomic::Ordering;

use jx_data::{DataRoot, IniFile, TabFile};

use crate::combat::{
    apply_deadly_strike, apply_elemental_armor, apply_fatally_strike, apply_mana_shield,
    attack_connects, roll_knockback, scene_dist,
};
use crate::item::{GroundItem, GroundKind, ITEM_GENRE_QUEST};
use crate::listen::{clear_role_effects_on_death, hit_deadly_pct, Account, Role, World};
use crate::player::{
    faction_camp, series_counters, AbradeKind, CharacterStats, EvaluatedSkillDamage, MoveState, PlayerTables,
    SkillElement,
};
use crate::team::{around, fnv1a, wire_name};

/// `NPCCAMP` in `GameDataDef.h`.
const CAMP_BEGIN: i32 = 0;
const CAMP_FREE: i32 = 4;
const CAMP_EVENT: i32 = 6;

/// `MAX_DEATH_PUNISH_PK_VALUE`.
pub const MAX_PK_VALUE: i32 = 10;
/// `PK_ANMITY_TIME`: 10 seconds at 18 ticks per second.
pub const REVENGE_COUNTDOWN: u64 = 180;
/// `g_nEquipPower` in the slot order of this server (`EQUIP_SLOT_NAMES`); the horse never falls.
const EQUIP_DROP_WEIGHT: [u64; crate::item::EQUIP_SLOT_COUNT] = [2, 1, 4, 4, 2, 1, 1, 1, 1, 1, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    None,
    Ally,
    Enemy,
}

/// One row of `PKPunish.txt`. All columns are in 1/1000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Punish {
    pub exp: i32,
    pub money: i32,
    /// Chance of each bag item.
    pub item: i32,
    /// Chance that one worn item falls.
    pub equip: i32,
    /// `死亡掉落经验上限` (`0` = no cap).
    pub max_exp_loss: i32,
}

/// `PKRate.ini` and `PKPunish.txt`.
#[derive(Clone, Debug)]
pub struct PkConfig {
    /// `rate`: damage between players, in percent.
    pub rate: i32,
    pub faction_add: i32,
    pub killer_add: i32,
    pub enmity_add: i32,
    pub be_killed_add: i32,
    pub butcher_pk_exercise: i32,
    pub not_sub_pk_exp_pct: i32,
    pub not_enmity_exp_pct: i32,
    pub not_fight_exp_pct: i32,
    pub punish: [Punish; MAX_PK_VALUE as usize + 1],
}

impl PkConfig {
    pub fn load(root: &DataRoot) -> Self {
        let ini = IniFile::parse(&root.read_text(r"\settings\npc\PKRate.ini").unwrap_or_default());
        let mut punish = [Punish::default(); MAX_PK_VALUE as usize + 1];
        match root.read_text(r"\settings\npc\player\PKPunish.txt") {
            Ok(txt) => {
                let tab = TabFile::parse(&txt);
                for (i, p) in punish.iter_mut().enumerate() {
                    let col = |name| tab.get_int(i + 2, name, 0).clamp(0, 1000);
                    *p = Punish {
                        exp: col("升级经验"),
                        money: col("携带金钱"),
                        item: col("道具物品"),
                        equip: col("身上装备"),
                        max_exp_loss: tab.get_int(i + 2, "死亡掉落经验上限", 0).max(0),
                    };
                }
            }
            Err(err) => eprintln!("PKPunish.txt: {err}"),
        }
        Self {
            rate: ini.get_int("PK", "rate", 20).max(0),
            faction_add: ini.get_int("PK", "FactionPKFaction", 1),
            killer_add: ini.get_int("PK", "KillerPKFaction", 1),
            enmity_add: ini.get_int("PK", "EnmityPK", 2),
            be_killed_add: ini.get_int("PK", "BeKilled", -1),
            butcher_pk_exercise: ini.get_int("PK", "ButcherPKExercise", 1),
            not_sub_pk_exp_pct: ini.get_int("PK", "NotSubPKExpPercent", -50),
            not_enmity_exp_pct: ini.get_int("PK", "NotEnmityExpPercent", -50),
            not_fight_exp_pct: ini.get_int("PK", "NotFightExpPercent", -80),
            punish,
        }
    }

    /// `KNpc::CalcDamage`: damage between players times `rate`. A hit takes at least 1.
    pub fn scale(&self, dmg: i32) -> i32 {
        ((dmg as i64 * self.rate as i64 / 100) as i32).max(1)
    }
}

/// `KPlayerPK` revenge state of one person. The aim has a matching one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revenge {
    /// Account of the other person.
    pub aim: String,
    /// This person declared it.
    pub launcher: bool,
    pub start_tick: u64,
    /// `enumPK_ENMITY_STATE_PKING`. The original has no working time limit after this.
    pub active: bool,
}

/// Camp without the PK mode: the current camp, then the own camp, then the camp of the sect.
pub fn base_camp(s: &CharacterStats) -> i32 {
    if s.cur_camp != 0 {
        s.cur_camp
    } else if s.camp != 0 {
        s.camp
    } else {
        faction_camp(&s.faction)
    }
}

/// `KNpcSet::GenOneRelation` for two players.
pub fn camp_relation(a: i32, b: i32) -> Relation {
    if a == CAMP_EVENT || b == CAMP_EVENT {
        Relation::None
    } else if a == CAMP_BEGIN || b == CAMP_BEGIN {
        Relation::Ally
    } else if a == CAMP_FREE || b == CAMP_FREE || a != b {
        Relation::Enemy
    } else {
        Relation::Ally
    }
}

/// Relation of attacker `a` to target `b` (account `b_acct`).
///
/// The C++ source has only a PK switch (on or off). The three modes follow `GetRelation` in
/// `CoreServer.dll` of VLOFFLINE, in the same order:
/// 1. An active revenge is always a fight.
/// 2. Đồ sát attacks every other camp, also people in Luyện công.
/// 3. Party members are allies.
/// 4. Else the camp table decides, and both people must have left Luyện công.
pub fn relation(a: &Role, b: &Role, b_acct: &str) -> Relation {
    if a.revenge.as_ref().is_some_and(|r| r.active && r.aim == b_acct) {
        return Relation::Enemy;
    }
    let (ca, cb) = (base_camp(&a.stats), base_camp(&b.stats));
    let fighting = a.stats.fight_state != 0 && b.stats.fight_state != 0;
    if a.stats.pk_mode == 2 && fighting && ca != CAMP_BEGIN && cb != CAMP_BEGIN && ca != cb {
        return Relation::Enemy;
    }
    if a.team_id != 0 && a.team_id == b.team_id {
        return Relation::Ally;
    }
    match camp_relation(ca, cb) {
        Relation::Enemy if !fighting || a.stats.pk_mode == 0 || b.stats.pk_mode == 0 => Relation::None,
        r => r,
    }
}

/// `Ok` when `a` can attack `b`, else the reason for the player.
pub fn can_attack(a: &Role, b: &Role, b_acct: &str) -> Result<(), &'static str> {
    if relation(a, b, b_acct) == Relation::Enemy {
        return Ok(());
    }
    let (ca, cb) = (base_camp(&a.stats), base_camp(&b.stats));
    Err(if ca == CAMP_BEGIN || cb == CAMP_BEGIN {
        "Không thể tấn công người chơi chữ trắng (tân thủ)!"
    } else if a.stats.pk_mode == 0 {
        "Bạn đang ở chế độ Luyện công, không thể tấn công người chơi khác!"
    } else if a.team_id != 0 && a.team_id == b.team_id {
        "Không thể tấn công đồng đội!"
    } else if ca == cb && ca != CAMP_FREE {
        "Hai người cùng màu không thể tấn công nhau!"
    } else if a.stats.pk_mode == 1 && b.stats.pk_mode == 0 {
        "Đối phương đang ở chế độ Luyện công, không thể tấn công ở chế độ Chiến đấu!"
    } else {
        "Không thể tấn công người chơi này!"
    })
}

fn role<'a>(accounts: &'a HashMap<String, Account>, acct: &str) -> Option<&'a Role> {
    accounts.get(acct)?.role.as_ref()
}

fn role_mut<'a>(accounts: &'a mut HashMap<String, Account>, acct: &str) -> Option<&'a mut Role> {
    accounts.get_mut(acct)?.role.as_mut()
}

// ---- revenge ----

/// `pk_revenge <state> <player_id> <name>`: 0 closed, 1 countdown, 2 active.
pub fn revenge_line(accounts: &HashMap<String, Account>, acct: &str) -> String {
    role(accounts, acct)
        .and_then(|r| r.revenge.as_ref())
        .and_then(|rv| {
            let state = if rv.active { 2 } else { 1 };
            Some(format!("pk_revenge {state} {} {}", fnv1a(&rv.aim), wire_name(&role(accounts, &rv.aim)?.name)))
        })
        .unwrap_or_else(|| "pk_revenge 0 0 -".to_string())
}

/// `KPlayerPK::EnmityPKClose`: closes the revenge of `acct` for both people.
pub fn close_revenge(accounts: &mut HashMap<String, Account>, acct: &str) {
    let Some(rv) = role_mut(accounts, acct).and_then(|r| r.revenge.take()) else {
        return;
    };
    let mut people = vec![acct];
    if let Some(aim) = role_mut(accounts, &rv.aim) {
        if aim.revenge.as_ref().is_some_and(|r| r.aim == acct) {
            aim.revenge = None;
            people.push(&rv.aim);
        }
    }
    for p in people {
        if let Some(r) = role_mut(accounts, p) {
            r.pending_events.push("pk_revenge 0 0 -".to_string());
            r.pending_msgs.push("Cừu sát đã kết thúc!".to_string());
        }
    }
}

/// `KPlayerPK::EnmityPKOpen`. The checks run in the order of the original.
pub fn open_revenge(
    accounts: &mut HashMap<String, Account>,
    acct: &str,
    aim: &str,
    now: u64,
) -> Result<(), &'static str> {
    let (Some(me), Some(other)) = (role(accounts, acct), role(accounts, aim)) else {
        return Err("Không tìm thấy người chơi đó.");
    };
    if acct == aim {
        return Err("Không thể cừu sát chính mình!");
    }
    if !around((me.world, me.x, me.y), (other.world, other.x, other.y)) {
        return Err("Người chơi đó ở quá xa.");
    }
    if me.stats.fight_state == 0 {
        return Err("Bạn đang ở trạng thái phi chiến đấu!");
    }
    if other.stats.fight_state == 0 {
        return Err("Đối phương đang ở trạng thái phi chiến đấu!");
    }
    // `m_Camp`: the own camp, not the camp of the party.
    let own_camp = |s: &CharacterStats| if s.camp != 0 { s.camp } else { faction_camp(&s.faction) };
    if own_camp(&me.stats) == CAMP_BEGIN {
        return Err("Người mới không thể cừu sát!");
    }
    if me.revenge.is_some() {
        return Err("Bạn đang cừu sát với người khác!");
    }
    if own_camp(&other.stats) == CAMP_BEGIN {
        return Err("Bạn không thể cừu sát người mới!");
    }
    if me.stats.is_dead() || other.stats.is_dead() {
        return Err("Không thể cừu sát lúc này!");
    }
    let names = [other.name.clone(), me.name.clone()];
    close_revenge(accounts, aim);
    for (i, (who, with)) in [(acct, aim), (aim, acct)].into_iter().enumerate() {
        if let Some(r) = role_mut(accounts, who) {
            r.revenge = Some(Revenge { aim: with.to_string(), launcher: i == 0, start_tick: now + REVENGE_COUNTDOWN, active: false });
            // `SetFightMode` before the declaration does not close it.
            r.stats.fight_mode_set = false;
            r.pending_msgs.push(format!("Bạn và [{}] đã kết cừu sát!", names[i]));
            r.pending_msgs.push("Sau 10 giây cừu sát bắt đầu!".to_string());
        }
        let line = revenge_line(accounts, who);
        if let Some(r) = role_mut(accounts, who) {
            r.pending_events.push(line);
        }
    }
    Ok(())
}

/// Every tick: closes the revenge of people who died, changed fight mode or left, and starts the
/// ones whose countdown is over (`KPlayerPK::EnmityPKCountDown`).
pub fn tick(accounts: &mut HashMap<String, Account>, now: u64) {
    let mut close = Vec::new();
    let mut start = Vec::new();
    for (acct, acc) in accounts.iter_mut() {
        let Some(r) = acc.role.as_mut() else { continue };
        let fight_mode_set = std::mem::take(&mut r.stats.fight_mode_set);
        if let Some(rv) = r.revenge.as_ref() {
            if fight_mode_set || r.stats.is_dead() {
                close.push(acct.clone());
            } else if !rv.active && now >= rv.start_tick {
                start.push(acct.clone());
            }
        }
    }
    for (acct, acc) in accounts.iter() {
        if let Some(rv) = acc.role.as_ref().and_then(|r| r.revenge.as_ref()) {
            let paired = role(accounts, &rv.aim).and_then(|r| r.revenge.as_ref()).is_some_and(|o| &o.aim == acct);
            if !paired {
                close.push(acct.clone());
            }
        }
    }
    for acct in close {
        close_revenge(accounts, &acct);
    }
    for acct in start {
        let Some(rv) = role_mut(accounts, &acct).and_then(|r| r.revenge.as_mut()) else {
            continue;
        };
        rv.active = true;
        let line = revenge_line(accounts, &acct);
        if let Some(r) = role_mut(accounts, &acct) {
            r.pending_events.push(line);
            r.pending_msgs.push("Cừu sát bắt đầu!".to_string());
        }
    }
}

// ---- damage ----

/// One attack of a player on players, evaluated once and used on each person that it hits.
pub struct Blow<'a> {
    pub eval: &'a EvaluatedSkillDamage,
    pub attack_rating: i32,
    pub is_melee: bool,
    pub uses_ar: bool,
    pub now: u64,
    pub seed: u64,
}

/// `KNpc::ReceiveDamage` and `KNpc::CalcDamage` between two players.
/// Returns the damage, `None` for a miss. The caller settles the deaths.
pub fn strike(tables: &PlayerTables, attacker: &mut Role, a_acct: &str, target: &mut Role, t_acct: &str, blow: &Blow) -> Option<i32> {
    strike_detailed(tables, attacker, a_acct, target, t_acct, blow).map(|r| r.dmg)
}

/// Same as [`strike`], preserving element/crit/fatal metadata for floating damage text.
pub fn strike_detailed(
    tables: &PlayerTables,
    attacker: &mut Role,
    a_acct: &str,
    target: &mut Role,
    t_acct: &str,
    blow: &Blow,
) -> Option<crate::combat::HitResult> {
    let Blow { eval, now, seed, .. } = *blow;
    target.last_combat_tick = now;
    let eff_def = (target.stats.defense() + target.status.curse_def_add(now)).max(0);
    if !attack_connects(blow.uses_ar, blow.attack_rating, eff_def, eval.ignore_def, seed ^ 0x7711) {
        target.pending_events.push(format!("pmiss {}", fnv1a(a_acct)));
        return None;
    }
    let res_pairs = target.stats.resistances_raw_and_max(tables);
    let tb = target.stats.compute_equip_bonuses();
    // `seriesdamage_p`: the countering element lowers every resistance AND max resistance (`series_delta / 7`).
    let series_delta = if eval.series_damage_p > 0 && series_counters(eval.series, target.stats.series as i32) {
        -eval.series_damage_p
    } else {
        0
    };
    let mitigate = |amount: i32, elem: Option<SkillElement>| -> i32 {
        if amount <= 0 {
            return 0;
        }
        let ((base, max_res), armor) = match elem {
            None => (res_pairs[0], tb.physics_armor_v),
            Some(SkillElement::Cold) => (res_pairs[1], tb.cold_armor_v),
            Some(SkillElement::Light) => (res_pairs[2], tb.light_armor_v),
            Some(SkillElement::Fire) => (res_pairs[3], tb.fire_armor_v),
            Some(SkillElement::Poison) => (res_pairs[4], tb.poison_armor_v),
        };
        let res_delta = target.status.curse_res_delta(now, elem);
        let after_res = crate::combat::mitigate_channel(
            amount,
            base,
            res_delta,
            series_delta,
            crate::combat::MIN_RESIST_FLOOR,
            max_res,
        );
        apply_elemental_armor(after_res, armor).0
    };
    // Deadly strike doubles only the physical part.
    let m_phys = mitigate(eval.phys_dmg, None);
    let phys = apply_deadly_strike(m_phys, hit_deadly_pct(&attacker.stats, eval), seed ^ 0xC817);
    let crit = phys > m_phys;
    let m_skill_elem_channels = if eval.elem_channels.iter().any(|&v| v > 0) {
        [
            mitigate(eval.elem_channels[0], None),
            mitigate(eval.elem_channels[1], Some(SkillElement::Cold)),
            mitigate(eval.elem_channels[2], Some(SkillElement::Fire)),
            mitigate(eval.elem_channels[3], Some(SkillElement::Light)),
            mitigate(eval.elem_channels[4], Some(SkillElement::Poison)),
        ]
    } else {
        [mitigate(eval.elem_dmg, eval.elem), 0, 0, 0, 0]
    };
    let m_skill_elem: i32 = m_skill_elem_channels.iter().sum();
    let m_eq_fire = mitigate(eval.eq_fire, Some(SkillElement::Fire));
    let m_eq_cold = mitigate(eval.eq_cold, Some(SkillElement::Cold));
    let m_eq_light = mitigate(eval.eq_light, Some(SkillElement::Light));
    let m_eq_poison = mitigate(eval.eq_poison, Some(SkillElement::Poison));
    let sum = phys + m_skill_elem + m_eq_fire + m_eq_cold + m_eq_light + m_eq_poison;
    let full = sum.max(1);
    let scaled_dmg = tables.pk.scale(full);

    crate::combat::apply_hit_element_effects(
        &mut target.status,
        now,
        a_acct,
        eval,
        eval.elem,
        1,
        tb.freeze_reduce,
        tb.stun_reduce,
        tb.poison_reduce,
        tb.poison_dmg_reduce,
        eval.eq_poison,
        1,
        1,
        0,
        seed,
    );

    let hp_before = target.stats.life.max(0);
    let (dmg, new_mana) = apply_mana_shield(scaled_dmg, target.stats.mana, tb.mana_shield_pct);
    let (phys_after_shield, _) =
        apply_mana_shield(tables.pk.scale(phys), target.stats.mana, tb.mana_shield_pct);
    let phys_hp_lost = phys_after_shield.clamp(0, hp_before);
    target.stats.mana = new_mana;
    target.stats.life = (target.stats.life - dmg).max(0);
    let fatal_extra = apply_fatally_strike(
        target.stats.life,
        eval.fatally_strike_pct,
        tb.fatally_strike_res,
        seed ^ 0xFA7A,
    );
    if fatal_extra > 0 {
        target.stats.life = (target.stats.life - fatal_extra).max(0);
    }
    if target.stats.life > 0
        && eval.do_hurt > 0
        && (eval.do_hurt >= 100 || crate::combat::rng_percent(seed ^ 0xD048_5552) < eval.do_hurt)
    {
        target
            .status
            .try_do_hurt(now, 10, tb.hit_recover, false, seed ^ 0x4855_5254);
    }
    if roll_knockback(eval.knockback_pct, seed ^ 0x4B42) {
        let dx = target.x - attacker.x;
        let dy = target.y - attacker.y;
        let len = ((dx as f64).hypot(dy as f64)).max(1.0);
        target.x += (dx as f64 / len * 64.0) as i32;
        target.y += (dy as f64 / len * 64.0) as i32;
    }
    attacker.stats.apply_steal(phys_hp_lost, eval.steal_life, eval.steal_mana);
    if tb.dmg_to_mana > 0 {
        target.stats.mana = (target.stats.mana + tb.dmg_to_mana * dmg / 100).min(target.stats.mana_max);
    }
    // The returned part comes from each non-zero damage channel before `rate`, then passes
    // through the attacker's `returnres_p` (max 95%), PK `rate`, and `manashield_p`.
    let (flat, pct) = if blow.is_melee { (tb.melee_ret, tb.melee_ret_pct) } else { (tb.range_ret, tb.range_ret_pct) };
    let mut ret_channels = [0i32; 10];
    ret_channels[0] = phys;
    ret_channels[1] = m_skill_elem_channels[0];
    ret_channels[2] = m_skill_elem_channels[1];
    ret_channels[3] = m_skill_elem_channels[2];
    ret_channels[4] = m_skill_elem_channels[3];
    ret_channels[5] = m_skill_elem_channels[4];
    ret_channels[6] = m_eq_fire;
    ret_channels[7] = m_eq_cold;
    ret_channels[8] = m_eq_light;
    ret_channels[9] = m_eq_poison;
    let ab = attacker.stats.compute_equip_bonuses();
    let returned_raw = crate::combat::calc_return_damage_mitigated(
        flat,
        pct,
        &ret_channels,
        ab.return_res_p,
        tables.pk.rate,
    );
    if returned_raw > 0 {
        let (returned, new_atk_mana) =
            apply_mana_shield(returned_raw, attacker.stats.mana, ab.mana_shield_pct);
        attacker.stats.mana = new_atk_mana;
        if returned > 0 {
            attacker.stats.life = (attacker.stats.life - returned).max(0);
            attacker.pending_events.push(format!("phit {} {returned}", fnv1a(t_acct)));
        }
        attacker.stat_dirty = true;
    }
    let (worn, notices) = target.stats.abrade_equipped(AbradeKind::Defend, seed ^ 0x4445_4641);
    if worn {
        target.inv_dirty = true;
        target.pending_msgs.extend(notices);
    }
    target.stat_dirty = true;
    target.pending_events.push(format!("phit {} {dmg}", fnv1a(a_acct)));
    Some(crate::combat::HitResult {
        dmg,
        elem: if m_skill_elem > 0 {
            crate::combat::HitResult::elem_token(eval.elem)
        } else {
            "phys"
        },
        crit,
        fatal: fatal_extra > 0,
    })
}

/// Area part of an attack on `main`: other enemies near it, as against monsters.
/// Returns the accounts that were hit.
pub fn splash(
    tables: &PlayerTables,
    accounts: &mut HashMap<String, Account>,
    a_acct: &str,
    main: &str,
    cells: i32,
    blow: &Blow,
) -> Vec<String> {
    let (Some(attacker), Some(center)) = (role(accounts, a_acct), role(accounts, main)) else {
        return Vec::new();
    };
    if cells <= 0 {
        return Vec::new();
    }
    let mut near: Vec<(f64, String)> = accounts
        .iter()
        .filter_map(|(k, a)| Some((k, a.role.as_ref()?)))
        .filter(|(k, r)| {
            *k != a_acct
                && *k != main
                && r.world == center.world
                && !r.stats.is_dead()
                && r.stats.fight_state != 0
                && relation(attacker, r, k) == Relation::Enemy
        })
        .filter(|(_, r)| crate::combat::in_skill_cells((center.x, center.y), (r.x, r.y), cells))
        .map(|(k, r)| (scene_dist(r.x, r.y, center.x, center.y), k.clone()))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    // `KMissle::ProcessDamage` (`0x0808c720`): every target in the area takes 100% damage with no count cap.
    let eval = blow.eval.clone();
    let mut hit = Vec::new();
    for (_, acct) in near {
        let [Some(a), Some(t)] = accounts.get_disjoint_mut([a_acct, acct.as_str()]) else {
            continue;
        };
        let (Some(a), Some(t)) = (a.role.as_mut(), t.role.as_mut()) else {
            continue;
        };
        if a.stats.is_dead() {
            break;
        }
        let one = Blow { eval: &eval, uses_ar: false, seed: blow.seed ^ fnv1a(&acct) as u64, ..*blow };
        if let Some(res) = strike_detailed(tables, a, a_acct, t, &acct, &one) {
            let tokens = res.tokens();
            a.pending_events.push(format!("hit {} {} {} {} {tokens}", fnv1a(&acct), res.dmg, t.stats.life, t.stats.life_max));
        }
        hit.push(acct);
    }
    hit
}

// ---- death ----

fn roll(seed: u64, n: u64) -> u64 {
    // splitmix64
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) % n.max(1)
}

/// `KPlayer::GetExpPercent` (`0x080bf7f0`): percent in `-100..=100`.
pub fn exp_percent(exp: i32, next_exp: i32) -> i32 {
    if next_exp <= 0 {
        return 0;
    }
    ((exp as i64 * 100) / next_exp as i64).clamp(-100, 100) as i32
}

/// `KNpc::DeathCalcPKValue` (`0x080948c0`): PK value that `killer` gets for the death of `victim`.
fn killer_gain(cfg: &PkConfig, victim: &Role, killer: &Role, k_acct: &str) -> i32 {
    if victim.revenge.as_ref().is_some_and(|r| r.active && r.aim == k_acct) {
        let launcher = killer.revenge.as_ref().is_some_and(|r| r.launcher);
        return if launcher { cfg.enmity_add } else { 0 };
    }
    // Butcher (Đồ sát, mode 2) killing a Luyện công (mode 0) player grants `ButcherPKExercise` at ANY level.
    if killer.stats.pk_mode == 2 && victim.stats.pk_mode == 0 {
        return cfg.butcher_pk_exercise;
    }
    0
}

/// `KNpc::DeathPunish(enumDEATH_MODE_PLAYER_PUNISH)`. Returns `(lost_exp, lost_money, ground)`.
fn punish(r: &mut Role, row: Punish, trading: bool, seed: u64) -> (i32, i32, Vec<GroundKind>) {
    let s = &mut r.stats;
    let part = |v: i32, permille: i32| (v.max(0) as i64 * permille as i64 / 1000) as i32;
    // `KPlayer::DirectAddExp`: EXP can go down to `-next_exp`. The level stays.
    let before = s.exp;
    let mut loss = part(s.next_exp, row.exp);
    if row.max_exp_loss > 0 {
        loss = loss.min(row.max_exp_loss);
    }
    s.exp = (s.exp - loss).max(-s.next_exp);
    let lost_exp = before - s.exp;
    let lost_money = part(s.cash, row.money);
    s.cash -= lost_money;
    let mut ground = Vec::new();
    if lost_money / 2 > 0 {
        ground.push(GroundKind::Money(lost_money / 2));
    }

    let mut items = Vec::new();
    if !trading && row.item > 0 {
        let mut i = 0;
        s.bag.retain(|it| {
            i += 1;
            let falls = it.genre != ITEM_GENRE_QUEST && roll(seed ^ (i << 20), 1000) < row.item as u64;
            if falls {
                items.push(it.clone());
            }
            !falls
        });
    }
    if roll(seed ^ 0xE901, 1000) < row.equip as u64 {
        let worn = |s: &CharacterStats, i: usize| if s.equipped[i].is_some() { EQUIP_DROP_WEIGHT[i] } else { 0 };
        let total: u64 = (0..EQUIP_DROP_WEIGHT.len()).map(|i| worn(s, i)).sum();
        if total > 0 {
            let mut pick = roll(seed ^ 0xE902, total);
            for i in 0..EQUIP_DROP_WEIGHT.len() {
                let w = worn(s, i);
                if pick < w {
                    items.extend(s.equipped[i].take());
                    break;
                }
                pick -= w;
            }
        }
    }
    // The next flush sends the bag and recalculates the bonuses of worn items.
    r.inv_dirty |= !items.is_empty();
    for it in items {
        r.pending_msgs.push(format!("Bạn đã đánh rơi [{}]!", it.name));
        ground.push(GroundKind::Item(it));
    }
    (lost_exp, lost_money, ground)
}

/// Death of `victim` by the player `killer`: PK value, penalty and end of the revenge.
/// Returns what falls on the ground. `trading` keeps the bag (`CheckTrading`).
fn settle(
    accounts: &mut HashMap<String, Account>,
    tables: &PlayerTables,
    victim: &str,
    killer: &str,
    trading: bool,
    seed: u64,
) -> Vec<GroundKind> {
    let cfg = &tables.pk;
    let Some(v) = role(accounts, victim) else {
        return Vec::new();
    };
    // `DeathCalcPKValue`: outside fight mode the death counts as one by a monster.
    let by_player = v.stats.fight_state != 0;
    if by_player {
        let gain = role(accounts, killer).map(|k| killer_gain(cfg, v, k, killer)).unwrap_or(0);
        if let Some(k) = role_mut(accounts, killer).filter(|_| gain != 0) {
            k.stats.set_pk_value(k.stats.pk_value + gain);
            k.stat_dirty = true;
        }
    }
    let Some(v) = role_mut(accounts, victim) else {
        return Vec::new();
    };
    clear_role_effects_on_death(v);
    let (lost_exp, lost_money, ground) = if by_player {
        let row = cfg.punish[v.stats.pk_value.clamp(0, MAX_PK_VALUE) as usize];
        let out = punish(v, row, trading, seed);
        let pct_after = exp_percent(v.stats.exp, v.stats.next_exp);
        if pct_after > cfg.not_sub_pk_exp_pct {
            v.stats.set_pk_value(v.stats.pk_value + cfg.be_killed_add);
        }
        if pct_after <= cfg.not_fight_exp_pct {
            v.stats.pk_mode = 0;
        }
        out
    } else {
        let (exp, money, dropped) = v.stats.apply_npc_death_punish();
        (exp, money, if dropped > 0 { vec![GroundKind::Money(dropped)] } else { Vec::new() })
    };
    v.stats.move_state = MoveState::Stand;
    v.dialog = None;
    v.stat_dirty = true;
    v.pending_events.push(format!("pdead {lost_exp} {lost_money} {}", match ground.first() {
        Some(GroundKind::Money(m)) => *m,
        _ => 0,
    }));
    close_revenge(accounts, victim);
    ground
}

/// [`settle`] with the trade and ground locks. The caller holds `accounts`.
pub fn settle_death(world: &World, accounts: &mut HashMap<String, Account>, victim: &str, killer: &str, now: u64) {
    let trading = crate::trade::is_trading(world, victim);
    let seed = now ^ (fnv1a(victim) as u64) << 21 ^ fnv1a(killer) as u64;
    let falls = settle(accounts, &world.player_tables, victim, killer, trading, seed);
    crate::trade::close_for_player_locked(world, accounts, victim, "dead");
    let Some(v) = role(accounts, victim) else { return };
    let mut ground = world.ground_items.lock().expect("ground_items");
    for kind in falls {
        ground.push(GroundItem {
            id: world.next_uid.fetch_add(1, Ordering::Relaxed),
            world: v.world,
            x: v.x,
            y: v.y,
            spawned_tick: now,
            owner: None,
            belong_until: 0,
            life_ticks: crate::item::DEFAULT_GROUND_LIFE_TICKS,
            kind,
        });
    }
}

#[cfg(test)]
#[path = "pk_tests.rs"]
pub(crate) mod tests;
