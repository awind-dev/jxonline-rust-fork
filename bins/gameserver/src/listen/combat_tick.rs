use super::*;
use crate::combat::attack_connects;
use crate::player::AttackRatingSnapshot;

#[derive(Clone, Debug)]
pub(crate) struct PendingProjectile {
    pub acct: String,
    pub world_id: i32,
    pub npc_id: u32,
    pub skill_lv: i32,
    pub impact_tick: u64,
    pub player_ar: i32,
    pub seed: u64,
    pub aoe_cells: i32,
    pub uses_ar: bool,
    pub phys_base: i32,
    pub elem_base: i32,
    pub elem: Option<crate::player::SkillElement>,
    pub eval_dmg: crate::player::EvaluatedSkillDamage,
    pub prev_temps: [i32; 3],
}

/// `MISSLE_MMK_Follow` in `eMissleMoveKind` (DWARF of `jx_linux_y`).
const MOVE_FOLLOW: i32 = 5;
/// `MISSLE_MMK_Parabola` in `eMissleMoveKind` (DWARF of `jx_linux_y`).
const MOVE_PARABOLA: i32 = 7;
/// `MISSLE_MMK_RollBack` in `eMissleMoveKind` (DWARF of `jx_linux_y`).
const MOVE_ROLL_BACK: i32 = 100;

/// Map cell of a scene position (32 x 32 px).
fn cell_of(x: f64, y: f64) -> (i32, i32) {
    ((x.round() as i32).div_euclid(32), (y.round() as i32).div_euclid(32))
}

/// Source of the missile ids in `mnew` and `mend`; `0` marks a missile that is not announced.
static NEXT_MISSILE_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

/// A trap on the ground: the `mnew` line without its times, and the time it was laid.
#[derive(Clone, Debug)]
pub(crate) struct LaidTrap {
    world_id: i32,
    line: String,
    laid_at: u64,
    delay: u32,
    life: u32,
}

/// `mnew` lines for the traps of map `world_id`, with the ticks they have left.
pub(super) fn laid_trap_lines(world: &World, world_id: i32, now: u64) -> String {
    let traps = world.laid_traps.lock().expect("laid_traps");
    let mut out = String::new();
    for t in traps.values().filter(|t| t.world_id == world_id) {
        let age = now.saturating_sub(t.laid_at).min(u32::MAX as u64) as u32;
        let delay = t.delay.saturating_sub(age);
        let life = t.life.saturating_sub(age.saturating_sub(t.delay));
        if life > 0 {
            out.push_str(&format!("{} {delay} {life} 0\n", t.line));
        }
    }
    out
}

/// Id, world and `mend <mid> <x> <y> <hit|expire|gone>` line of an announced missile.
fn missile_end(m: &ActiveMissile, x: i32, y: i32, reason: &str) -> Option<(u32, i32, String)> {
    (m.mid != 0).then(|| (m.mid, m.world_id, format!("mend {} {x} {y} {reason}\n", m.mid)))
}

/// Active missile simulated tick-by-tick at 18 FPS (mirrors `KMissle::Activate` / `CheckCollision`).
#[derive(Clone, Debug)]
pub(crate) struct ActiveMissile {
    pub mid: u32,
    pub stationary_area_cells: Option<i32>,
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
    /// Skill data at the cast level, for a configured server missile. These missiles
    /// follow the `KMissle` timing and event rules exactly.
    pub exact: Option<std::sync::Arc<crate::player::SkillDef>>,
    /// Camp and PK mode of the caster (`m_btOwerCamp`, `m_btOwerPKFlag`), read on the first tick.
    pub owner_state: Option<(i32, u8)>,
    /// Movement steps done since `start_life_time`.
    pub flown: u32,
    /// `m_nHeight`, `m_nHeightSpeed` and `m_nZAcceleration` (1/1024 units).
    pub height: i32,
    pub height_speed: i32,
    pub z_acc: i32,
    pub target_npc_id: Option<u32>,
    pub stop_when_move: i32,
    pub start_life_time: u32,
    pub age: u32,
    pub life_time: u32,
    pub life_left: u32,
    pub collid_cells: i32,
    pub dmg_cells: i32,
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
    /// Player accounts already struck during the current `DmgInterval` (`#253`).
    pub hit_players: Vec<String>,
    pub player_ar: i32,
    attack_rating: AttackRatingSnapshot,
    pub seed: u64,
    pub uses_ar: bool,
    pub phys_base: i32,
    pub elem_base: i32,
    pub elem: Option<crate::player::SkillElement>,
    pub eval_dmg: crate::player::EvaluatedSkillDamage,
    pub prev_temps: [i32; 3],
}

/// Runs the NPC's `OnDeath` Lua script (if any) without holding `accounts` or `npcs` locks,
/// commits the resulting `stats` snapshot back to the killer's role, forwards any script
/// broadcasts (`Msg2SubWorld` / `AddGlobalNews` / `AddGlobalCountNews`), emits fallback boss
/// death news for Hoàng Kim bosses (`npc_elite >= 2`) when the script did not emit global news,
/// and returns any death messages plus whether learned skills changed.
pub(super) fn run_ondeath_script(world: &World, ev: &NpcDeathEvent) -> (Vec<String>, bool) {
    let mut death_msgs = Vec::new();
    let mut death_skills_changed = false;
    let mut script_announced_news = false;
    if !ev.script.is_empty() {
        if let Ok((outcome, snap)) = run_role_script(world, &ev.acct, &ev.script, "OnDeath") {
            script_announced_news = outcome.has_global_news();
            // `run_role_script` already forwards `outcome.broadcasts` via `apply_mission_and_npc_ops_depth`.
            death_msgs = outcome.messages;
            death_skills_changed = outcome.skills_changed;
            let other_deliveries = {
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
                apply_other_script_players_locked(world, &mut accounts, &ev.script, snap.others)
            };
            deliver_other_script_players(world, other_deliveries);
        }
    }
    if ev.npc_elite >= 2 && !script_announced_news {
        let killer_name = {
            let accounts = world.accounts.lock().expect("accounts");
            accounts
                .get(&ev.acct)
                .and_then(|a| a.role.as_ref())
                .map(|r| r.name.clone())
                .unwrap_or_else(|| ev.acct.clone())
        };
        let display_npc = {
            let root = world.root.lock().expect("root");
            crate::combat::translate_npc_name_vi(&root, &ev.npc_name)
        };
        let msg = boss_death_news_msg(world, ev.npc_world, &killer_name, &display_npc);
        broadcast_global_news(world, &msg);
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
pub(super) fn party_key(world: &World, acct: &str) -> String {
    let teams = world.teams.lock().expect("teams");
    teams
        .team_of(acct)
        .map(|t| t.leader.clone())
        .unwrap_or_else(|| acct.to_string())
}

/// Unified post-death rewards for any kill path (direct hit, AOE splash, or Poison DoT):
/// awards combat EXP + level-ups, Dã Tẩu progress, money/equip drops, `OnDeath` messages,
/// updated skill list, and F12 quest guide lines. Caller holds `accounts` lock (`npcs` unlocked).
pub(super) fn apply_npc_death_rewards(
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
pub(super) fn distribute_npc_death_exp(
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
        let (gained, levels) = role.stats.add_combat_exp_boosted(
            share_exp,
            ev.npc_level as i32,
            exp_mult,
            exp_pct,
            &world.player_tables,
        );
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
pub(super) fn finalize_background_npc_death(world: &World, now: u64, ev: &NpcDeathEvent) {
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
pub(super) fn apply_skill_element_effect(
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
pub(super) fn apply_equip_elem_effect(
    target: &mut crate::combat::NpcInstance,
    now: u64,
    caster_acct: &str,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
) -> i32 {
    use crate::player::SkillElement;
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
    }
    if eval_dmg.slow_frames > 0 && now >= target.status.slow_until {
        let cold_dur = target.scale_freeze_time(eval_dmg.slow_frames, now);
        if cold_dur > 0 {
            target.status.slow_until = now + cold_dur;
        }
    }
    if eval_dmg.eq_poison > 0 {
        let d2 = target.apply_resist(eval_dmg.eq_poison, Some(SkillElement::Poison));
        let c2 = (POISON_INTERVAL * (100 - eval_dmg.poison_enh.clamp(0, 99)) as u64 / 100).max(1);
        let ticks = POISON_TIME.div_ceil(c2).clamp(1, 2000) as u16;
        target
            .status
            .apply_poison_mix(now, caster_acct, d2, ticks, c2, 0);
    }
    extra
}

#[inline]
pub(crate) fn apply_curse_phys_dmg(phys: i32, status: &crate::combat::CombatStatus, now: u64) -> i32 {
    let p = status.curse_phys_dmg_p(now);
    if p != 0 && phys > 0 {
        (phys as i64 * (100 + p as i64).max(0) / 100) as i32
    } else {
        phys
    }
}

#[inline]
pub(crate) fn apply_curse_ar_snapshot(
    mut ar: AttackRatingSnapshot,
    status: &crate::combat::CombatStatus,
    now: u64,
) -> AttackRatingSnapshot {
    ar.percent += i64::from(status.curse_ar_pct(now));
    ar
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
pub(super) fn compute_npc_hit_damage_split(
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
) -> (crate::combat::HitResult, i32) {
    let channels = if eval_dmg.elem_dmg > 0 && elem_base != eval_dmg.elem_dmg {
        eval_dmg
            .elem_channels
            .map(|c| (c as i64 * elem_base as i64 / eval_dmg.elem_dmg as i64) as i32)
    } else {
        eval_dmg.elem_channels
    };
    let (m_phys, m_elem) = npc.apply_split_resist_eval(
        phys_base,
        elem_base,
        elem,
        channels,
        eval_dmg.series,
        eval_dmg.series_damage_p,
    );
    let crit_phys = apply_deadly_strike(m_phys, hit_deadly_pct(stats, eval_dmg), seed);
    let crit = crit_phys > m_phys;
    let phys_hp_lost = crit_phys.clamp(0, npc.hp.max(0));
    let fatal_extra = crate::combat::apply_fatally_strike(
        npc.hp,
        eval_dmg.fatally_strike_pct,
        npc.fatally_strike_res,
        seed ^ 0xFA7A,
    );
    let fatal = fatal_extra > 0;
    let total = (crit_phys + m_elem + fatal_extra).max(1);
    let dmg = apply_skill_element_effect(npc, now, caster_acct, skill_lv, eval_dmg, elem, total).max(1);
    let hit = crate::combat::HitResult {
        dmg,
        elem: if m_elem > 0 {
            crate::combat::HitResult::elem_token(elem)
        } else {
            "phys"
        },
        crit,
        fatal,
    };
    (hit, phys_hp_lost)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn compute_npc_hit_damage(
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
) -> crate::combat::HitResult {
    compute_npc_hit_damage_split(
        npc, now, caster_acct, skill_lv, stats, eval_dmg, phys_base, elem_base, elem, seed,
    )
    .0
}

pub(super) fn apply_skill_element_effect_inner(
    target: &mut crate::combat::NpcInstance,
    now: u64,
    caster_acct: &str,
    skill_lv: i32,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    elem: Option<crate::player::SkillElement>,
    base: i32,
) -> i32 {
    crate::combat::apply_hit_element_effects(
        &mut target.status,
        now,
        caster_acct,
        eval_dmg,
        elem,
        skill_lv,
        0,
        0,
        0,
        0,
        0,
        4,
        18,
        22,
        now ^ target.id as u64,
    );
    base
}

/// Resolves in-flight ranged/thrown projectiles whose `impact_tick <= now`.
pub(super) fn tick_projectiles(world: &World, now: u64) {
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
            let mut primary_phys_lost: Option<i32> = None;
            {
                let npc = &mut npcs[primary_idx];
                let was_unaggroed = npc.aggro.is_none();
                if attack_connects(
                    proj.uses_ar,
                    proj.player_ar,
                    (npc.def + npc.status.curse_def_add(now)).max(0),
                    proj.eval_dmg.ignore_def,
                    proj.seed,
                ) {
                    let eff_phys = apply_curse_phys_dmg(proj.phys_base, &role.status, now);
                    let mut eff_eval = proj.eval_dmg.clone();
                    eff_eval.deadly_pct = (eff_eval.deadly_pct + role.status.curse_deadly_strike_p(now)).max(0);
                    let (hit_res, phys_lost) = compute_npc_hit_damage_split(
                        npc,
                        now,
                        &proj.acct,
                        proj.skill_lv,
                        &role.stats,
                        &eff_eval,
                        eff_phys,
                        proj.elem_base,
                        proj.elem,
                        proj.seed ^ 0xC817,
                    );
                    primary_phys_lost = Some(phys_lost);
                    let dmg = hit_res.dmg;
                    let tokens = hit_res.tokens();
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
                            .push(format!("hit {} {} 0 {} {tokens}", proj.npc_id, dmg, hp_max));
                    } else {
                        if !matches!(npc.state, NpcState::Attack { .. }) {
                            npc.try_do_hurt_with_chance(now, proj.eval_dmg.do_hurt, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                        }
                        if was_unaggroed {
                            npc.next_attack_tick = now + 8;
                        }
                        npc.aggro = Some(proj.acct.clone());
                        role.pending_events.push(format!(
                            "hit {} {} {} {} {tokens}",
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

            if let Some(phys_lost) = primary_phys_lost {
                role.stats
                    .apply_steal(phys_lost, proj.eval_dmg.steal_life, proj.eval_dmg.steal_mana);
                role.stat_dirty = true;
            }

            if proj.aoe_cells > 0 {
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
                    if !crate::combat::in_skill_cells((tx, ty), (other.x, other.y), proj.aoe_cells) {
                        continue;
                    }
                    let eff_s_phys = apply_curse_phys_dmg(splash_phys, &role.status, now);
                    let mut eff_s_eval = proj.eval_dmg.clone();
                    eff_s_eval.deadly_pct = (eff_s_eval.deadly_pct + role.status.curse_deadly_strike_p(now)).max(0);
                    let (hit_res, s_phys_lost) = compute_npc_hit_damage_split(
                        other,
                        now,
                        &proj.acct,
                        proj.skill_lv,
                        &role.stats,
                        &eff_s_eval,
                        eff_s_phys,
                        splash_elem,
                        proj.elem,
                        proj.seed ^ 0xC817 ^ (other.id as u64),
                    );
                    let sdmg = hit_res.dmg;
                    let tokens = hit_res.tokens();
                    other.record_damage(&proj_key, sdmg);
                    other.hp = (other.hp - sdmg).max(0);
                    role.stats
                        .apply_steal(s_phys_lost, proj.eval_dmg.steal_life, proj.eval_dmg.steal_mana);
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
                            .push(format!("hit {} {} 0 {} {tokens}", other.id, sdmg, hp_max));
                    } else {
                        if !matches!(other.state, NpcState::Attack { .. }) {
                            other.try_do_hurt_with_chance(now, proj.eval_dmg.do_hurt, now ^ ((other.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                        }
                        if other.aggro.is_none() {
                            other.next_attack_tick = now + 10;
                        }
                        other.aggro = Some(proj.acct.clone());
                        role.pending_events.push(format!(
                            "hit {} {} {} {} {tokens}",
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
/// `KNpc::OnSkill` (`0x0809bdb0`) + `KNpc::IsReachFrame` (`0x080904d0`):
/// missiles are released when `nCurrentFrame == (60 * nTotalFrame) / 100`.
pub(super) fn skill_release_delay_frames(interval_ms: u128) -> u32 {
    let total_frames = ((interval_ms * 18) / 1000).max(1) as u32;
    (60 * total_frames) / 100
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_skill_missiles(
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
    attack_rating: AttackRatingSnapshot,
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
    spawn_skill_missiles_delayed(
        world,
        acct,
        world_id,
        skill_id,
        launcher_x,
        launcher_y,
        origin_x,
        origin_y,
        aim_x,
        aim_y,
        target_npc_id,
        skill_lv,
        sdef,
        attack_rating,
        seed,
        uses_ar,
        phys_base,
        elem_base,
        elem,
        eval_dmg,
        prev_temps,
        event_depth,
        0,
        now,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_skill_missiles_delayed(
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
    attack_rating: AttackRatingSnapshot,
    seed: u64,
    uses_ar: bool,
    phys_base: i32,
    elem_base: i32,
    elem: Option<crate::player::SkillElement>,
    eval_dmg: &crate::player::EvaluatedSkillDamage,
    prev_temps: [i32; 3],
    event_depth: u8,
    cast_delay: u32,
    now: u64,
) {
    let exact = sdef.uses_server_missiles().then(|| std::sync::Arc::new(sdef.clone()));
    let side = sdef.child_skill_num.max(1) as usize;
    // `KSkill::CastZone` (`0x08107340`): `ChildSkillNum` is the side of a square of cells.
    let is_grid = exact.is_some() && matches!(sdef.missles_form, 5..=7);
    let count = if is_grid { side * side } else { side };
    let speed = sdef.missle_speed.max(0) as f64;
    let base_life = sdef.missle_life_time.max(1) as u32;
    // In `jx_linux_y`, `Param2 == 65537` (`0x0001_0001`) encodes two 16-bit flags for
    // `CastWall`/`CastLine` (launch from caster, aim toward target), not a 65537px step.
    let first_step = if sdef.param2 > 0 && sdef.param2 < 10_000 {
        sdef.param2 as f64
    } else {
        0.0
    };
    let dx = f64::from(aim_x) - f64::from(origin_x);
    let dy = f64::from(aim_y) - f64::from(origin_y);
    let base_angle = if dx != 0.0 || dy != 0.0 {
        dy.atan2(dx)
    } else {
        0.0
    };
    let collid_cells = sdef.missle_collid_range.max(0);
    let dmg_cells = sdef.missle_dmg_range.max(0);
    let dmg_interval = sdef.missle_dmg_interval;
    let stationary_area_cells = sdef.is_stationary_area_missile().then_some(sdef.missle_dmg_range);
    // `KSkill::CastExtractiveLineMissle` (`0x08106c30`): the arc comes down at the aim point.
    // For other move kinds, initialize from `Zspeed` (`KMissle::OnFly` `0x0808d8e0` integrates height
    // whenever `m_nZAcceleration != 0`).
    let height_speed = if sdef.missle_move_kind == MOVE_PARABOLA && sdef.missle_speed > 0 {
        ((dx.hypot(dy).round() as i32) / sdef.missle_speed - 1) * sdef.missle_z_acc / 2
    } else {
        sdef.missle_z_speed
    };
    let drawn = exact.is_some();
    let caster = crate::team::fnv1a(acct);
    let mut announce: Vec<String> = Vec::new();
    let is_trap = crate::player::is_trap_skill(skill_id);
    let mut missiles = world.missiles.lock().expect("missiles");
    for i in 0..count {
        let mseed = seed ^ (i as u64).wrapping_mul(0x9E37_79B9);
        let start_life_time = sdef.missle_generate_time(i, mseed).saturating_add(cast_delay);
        let total_life = base_life.saturating_add(start_life_time);
        let (sx, sy, angle, cx, cy, orbit_r) = match sdef.missles_form {
            form if is_grid => {
                let (rx, ry) = if form == 7 { (origin_x, origin_y) } else { (aim_x, aim_y) };
                let half = if side == 1 { 0 } else { side as i32 * 32 / 2 };
                let px = (rx - half + (i % side) as i32 * 32) as f64;
                let py = (ry - half + (i / side) as i32 * 32) as f64;
                (px, py, base_angle, px, py, 0.0)
            }
            // 0: SKILL_MF_Wall — perpendicular wall across aim direction
            0 => {
                let perp = base_angle + std::f64::consts::FRAC_PI_2;
                let step = (sdef.param1.abs().max(24)) as f64;
                let offset = (i as f64 - (count as f64 - 1.0) * 0.5) * step;
                let (anchor_x, anchor_y) = if stationary_area_cells.is_some() {
                    (aim_x, aim_y)
                } else {
                    (origin_x, origin_y)
                };
                let px = anchor_x as f64 + perp.cos() * offset;
                let py = anchor_y as f64 + perp.sin() * offset;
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
            // `KSkill::CastSpread` (`0x08105f00`): integer `count / 2` center, `Param1` steps of 1/64 turn.
            2 => {
                let step_rad = sdef.param1 as f64 * std::f64::consts::TAU / 64.0;
                let offset = (i as i32 - (count as i32 / 2)) as f64 * step_rad;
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
        let mid = if drawn { NEXT_MISSILE_ID.fetch_add(1, Ordering::Relaxed) } else { 0 };
        if drawn {
            let line = format!(
                "mnew {mid} {caster} {skill_id} {skill_lv} {} {} {:.2} {:.2} {}",
                sx.round() as i32,
                sy.round() as i32,
                ca * speed,
                sa * speed,
                sdef.missle_move_kind,
            );
            // What the client needs to fly the same path: whom to follow, or how fast to rise.
            let arg = match sdef.missle_move_kind {
                MOVE_FOLLOW => target_npc_id.unwrap_or(0) as i64,
                MOVE_PARABOLA => height_speed as i64,
                _ => 0,
            };
            announce.push(format!("{line} {start_life_time} {base_life} {arg}\n"));
            if is_trap {
                world.laid_traps.lock().expect("laid_traps").insert(
                    mid,
                    LaidTrap {
                        world_id,
                        line,
                        laid_at: now,
                        delay: start_life_time,
                        life: base_life,
                    },
                );
            }
        }
        missiles.push(ActiveMissile {
            mid,
            stationary_area_cells,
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
            exact: exact.clone(),
            owner_state: None,
            flown: 0,
            height: sdef.missle_height << 10,
            height_speed,
            z_acc: sdef.missle_z_acc,
            target_npc_id,
            stop_when_move: sdef.stop_when_move,
            start_life_time,
            age: 0,
            life_time: total_life,
            life_left: total_life,
            collid_cells,
            dmg_cells,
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
            hit_players: Vec::new(),
            player_ar: attack_rating.with_skill(eval_dmg.ar_pct),
            attack_rating,
            seed: mseed,
            uses_ar,
            phys_base,
            elem_base,
            elem,
            eval_dmg: eval_dmg.clone(),
            prev_temps,
        });
    }
    drop(missiles);
    for line in &announce {
        push_to_world_others(world, "", world_id, line);
    }
    // `KSkill::CastMissles` (`0x081039e0`) calls `KSkill::OnStartEvent` (`0x08107780`) right
    // after spawning the parent missiles, passing the same launcher and target parameters.
    if event_depth < 2 {
        if let Some((esid, elv)) = sdef.start_event_skill_for(skill_lv) {
            if let Some(esdef) = world.player_tables.skill_def(esid) {
                let resolved = {
                    let root = world.root.lock().expect("root");
                    esdef.resolved_at_level(&root, elv)
                };
                let eseed = seed ^ ((esid as u64) << 16) ^ 0x51A7;
                let child_eval = {
                    let accounts = world.accounts.lock().expect("accounts");
                    accounts.get(acct).and_then(|a| a.role.as_ref()).and_then(|role| {
                        if role.world != world_id {
                            return None;
                        }
                        let base_dmg = damage_roll(
                            role.stats.damage_min(),
                            role.stats.damage_max(),
                            eseed ^ 0xA55A,
                        );
                        let root = world.root.lock().expect("root");
                        let boosted = role.stats.skills_with_equip_bonus(&world.player_tables);
                        let mut dmg = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_weapon(
                            &root,
                            Some(&world.player_tables),
                            &boosted,
                            Some(&resolved),
                            esid,
                            base_dmg,
                            elv,
                            role.stats.energy,
                            Some(role.stats.equipped_weapon_code()),
                            eseed ^ 0x5A5A,
                        );
                        role.stats.snapshot_equip_elem_damage(&mut dmg);
                        let ar = apply_curse_ar_snapshot(role.stats.attack_rating_snapshot(), &role.status, now);
                        Some((dmg, ar))
                    })
                };
                if let Some((cdmg, car)) = child_eval {
                    spawn_skill_missiles(
                        world,
                        acct,
                        world_id,
                        esid,
                        launcher_x,
                        launcher_y,
                        origin_x,
                        origin_y,
                        aim_x,
                        aim_y,
                        target_npc_id,
                        elv,
                        &resolved,
                        car,
                        eseed,
                        resolved.is_use_ar,
                        cdmg.phys_dmg,
                        cdmg.elem_dmg,
                        cdmg.elem,
                        &cdmg,
                        prev_temps,
                        event_depth + 1,
                        now,
                    );
                }
            }
        }
    }
}

/// Scheduled targeted NPC skill cast released at `IsReachFrame(60)` (`KNpc::OnSkill` `0x0809bdb0`),
/// re-reading the caster's and target's live positions at release time instead of frame 0.
#[derive(Clone, Debug)]
pub(crate) struct PendingSkillCast {
    pub acct: String,
    pub world_id: i32,
    pub skill_id: u16,
    pub skill_lv: i32,
    pub resolved: crate::player::SkillDef,
    pub target_npc_id: u32,
    pub aim_x: i32,
    pub aim_y: i32,
    pub attack_rating: AttackRatingSnapshot,
    pub seed: u64,
    pub uses_ar: bool,
    pub phys_base: i32,
    pub elem_base: i32,
    pub elem: Option<crate::player::SkillElement>,
    pub eval_dmg: crate::player::EvaluatedSkillDamage,
    pub prev_temps: [i32; 3],
    pub fire_tick: u64,
}

/// Fires any due `PendingSkillCast` using the caster's and target's **live** positions
/// at `IsReachFrame(60)`, matching `KNpc::OnSkill` (`0x0809bdb0`).
pub(super) fn tick_pending_casts(world: &World, now: u64) {
    let due: Vec<PendingSkillCast> = {
        let mut guard = world.pending_casts.lock().expect("pending_casts");
        if guard.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut keep = Vec::new();
        for c in guard.drain(..) {
            if now >= c.fire_tick {
                ready.push(c);
            } else {
                keep.push(c);
            }
        }
        *guard = keep;
        ready
    };

    for c in due {
        let caster_pos = {
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&c.acct).and_then(|a| a.role.as_ref()) else {
                continue;
            };
            if role.stats.is_dead() || role.world != c.world_id {
                continue;
            }
            (role.x, role.y)
        };
        let (tx, ty) = {
            let npcs = world.npcs.lock().expect("npcs");
            npcs.iter()
                .find(|n| n.id == c.target_npc_id && n.world == c.world_id && !n.state.is_dead())
                .map(|n| (n.x, n.y))
                .unwrap_or((c.aim_x, c.aim_y))
        };
        spawn_skill_missiles(
            world,
            &c.acct,
            c.world_id,
            c.skill_id,
            caster_pos.0,
            caster_pos.1,
            caster_pos.0,
            caster_pos.1,
            tx,
            ty,
            Some(c.target_npc_id),
            c.skill_lv,
            &c.resolved,
            c.attack_rating,
            c.seed,
            c.uses_ar,
            c.phys_base,
            c.elem_base,
            c.elem,
            &c.eval_dmg,
            c.prev_temps,
            0,
            now,
        );
    }
}

/// Scheduled child-skill strike for `SkillStyle == 1` melee skills:
/// - `MisslesForm == 8`: `DoBlurAttack` (`0x0809bed0`) / `OnSpecial1` (`0x0809cae0`)
/// - `MisslesForm == 11`: `OnRunAttack` (`0x0809b880`)
/// - `MisslesForm == 12`: `DoManyAttack` (`0x0809bb10`) / `OnManyAttack` (`0x0809c680`)
#[derive(Clone, Debug)]
pub(crate) struct PendingMeleeStrike {
    pub acct: String,
    pub world_id: i32,
    pub child_skill_id: u16,
    pub skill_lv: i32,
    pub target_npc_id: u32,
    pub aim_x: i32,
    pub aim_y: i32,
    pub fire_tick: u64,
    pub seed: u64,
}

/// Fires any due `PendingMeleeStrike` using the **child skill's** own attributes,
/// missile layout, `IsUseAR`, and damage roll at the **parent skill's** level.
pub(super) fn tick_pending_melee(world: &World, now: u64) {
    let due: Vec<PendingMeleeStrike> = {
        let mut guard = world.pending_melee.lock().expect("pending_melee");
        if guard.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut keep = Vec::new();
        for s in guard.drain(..) {
            if now >= s.fire_tick {
                ready.push(s);
            } else {
                keep.push(s);
            }
        }
        *guard = keep;
        ready
    };

    for s in due {
        let Some(child_def) = world.player_tables.skill_def(s.child_skill_id) else {
            continue;
        };
        let resolved = {
            let root = world.root.lock().expect("root");
            child_def.resolved_at_level(&root, s.skill_lv)
        };
        let (lx, ly, player_ar, prev_temps, eval_dmg) = {
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&s.acct).and_then(|a| a.role.as_ref()) else {
                continue;
            };
            if role.stats.is_dead() || role.world != s.world_id {
                continue;
            }
            let prev_temps = [
                role.stats.task_temps.get(&28).copied().unwrap_or(0),
                role.stats.task_temps.get(&29).copied().unwrap_or(0),
                role.stats.task_temps.get(&30).copied().unwrap_or(0),
            ];
            let base_dmg = damage_roll(
                role.stats.damage_min(),
                role.stats.damage_max(),
                s.seed ^ 0xA55A,
            );
            let root = world.root.lock().expect("root");
            let boosted = role.stats.skills_with_equip_bonus(&world.player_tables);
            let mut ev = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_weapon(
                &root,
                Some(&world.player_tables),
                &boosted,
                Some(&resolved),
                s.child_skill_id,
                base_dmg,
                s.skill_lv,
                role.stats.energy,
                Some(role.stats.equipped_weapon_code()),
                s.seed ^ 0x5A5A,
            );
            role.stats.snapshot_equip_elem_damage(&mut ev);
            (role.x, role.y, apply_curse_ar_snapshot(role.stats.attack_rating_snapshot(), &role.status, now), prev_temps, ev)
        };
        let (tx, ty, target_opt) = {
            let npcs = world.npcs.lock().expect("npcs");
            match npcs.iter().find(|n| {
                n.id == s.target_npc_id && n.world == s.world_id && !n.state.is_dead()
            }) {
                Some(npc) => (npc.x, npc.y, Some(npc.id)),
                None => (s.aim_x, s.aim_y, None),
            }
        };
        spawn_skill_missiles(
            world,
            &s.acct,
            s.world_id,
            s.child_skill_id,
            lx,
            ly,
            lx,
            ly,
            tx,
            ty,
            target_opt,
            s.skill_lv,
            &resolved,
            player_ar,
            s.seed,
            resolved.is_use_ar,
            eval_dmg.phys_dmg,
            eval_dmg.elem_dmg,
            eval_dmg.elem,
            &eval_dmg,
            prev_temps,
            0,
            now,
        );
    }
}

/// Spawns radial ring (`MisslesForm == 3`, `KSkill::CastCircle`) active missiles
/// simulated tick-by-tick at 18 FPS for any sect/skill.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_ring_missiles(
    world: &World,
    acct: &str,
    world_id: i32,
    skill_id: u16,
    cx: i32,
    cy: i32,
    skill_lv: i32,
    sdef: &crate::player::SkillDef,
    attack_rating: AttackRatingSnapshot,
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
        attack_rating,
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

/// `KMissle::CheckBeyondRegion` (`0x0808c1d0`): returns `false` when `(x, y)` lies outside
/// every loaded region of `world_id`.
pub(super) fn is_in_loaded_region(
    obstacles: &HashMap<(i32, i32, i32), jx_data::Obstacles>,
    world_id: i32,
    x: i32,
    y: i32,
) -> bool {
    let ((rx, ry), _, _, _) = jx_data::locate_with_offset(x, y);
    obstacles.contains_key(&(world_id, rx, ry))
}

#[derive(Clone)]
pub(super) struct PendingMissleEvent {
    acct: String,
    world_id: i32,
    event_skill_id: u16,
    event_skill_lv: i32,
    launcher_x: i32,
    launcher_y: i32,
    origin_x: i32,
    origin_y: i32,
    target_npc_id: Option<u32>,
    attack_rating: AttackRatingSnapshot,
    seed: u64,
    prev_temps: [i32; 3],
    event_depth: u8,
}

/// Advances active missiles by 1 tick (18 FPS) and resolves movement, barriers,
/// periodic `DmgInterval`, collisions, and child-skill events (`Start`/`Fly`/`Collide`/`Vanish`).
pub(super) fn tick_missiles(world: &World, now: u64) {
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
    let mut ends: Vec<(u32, i32, String)> = Vec::new();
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
        let Some(sdef) =
            m.exact.as_deref().or_else(|| world.player_tables.skill_def(m.skill_id))
        else {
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
            attack_rating: m.attack_rating,
            seed: m.seed ^ ((esid as u64) << 8) ^ now,
            prev_temps: m.prev_temps,
            event_depth: m.event_depth + 1,
        });
    };
    let mut pvp_strikes: Vec<(
        String,
        String,
        i32,
        u16,
        i32,
        crate::player::EvaluatedSkillDamage,
        i32,
        bool,
        bool,
        u32,
        bool,
        u64,
    )> = Vec::new();
    let mut world_pushes: Vec<(i32, String)> = Vec::new();
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        let mut npcs = world.npcs.lock().expect("npcs");
        for mut m in missiles.drain(..) {
            m.age = m.age.saturating_add(1);
            m.life_left = m.life_left.saturating_sub(1);

            let (at_x, at_y) = (m.x.round() as i32, m.y.round() as i32);
            // Marks lines whose effect the client draws from the missile itself.
            let srv = if m.mid != 0 { " srv" } else { "" };
            let owner_info = accounts.get(&m.acct).and_then(|a| a.role.as_ref()).map(|r| {
                (r.world, r.x, r.y, r.stats.cur_camp, r.stats.pk_mode, r.stats.is_dead())
            });
            let Some((role_world, role_x, role_y, o_camp, o_pk, _o_dead)) = owner_info else {
                ends.extend(missile_end(&m, at_x, at_y, "gone"));
                continue;
            };
            // `KSkill::OnMissleEvent` (`0x081057e0`): skip missile events/collisions if launcher left the map.
            if role_world != m.world_id {
                ends.extend(missile_end(&m, at_x, at_y, "gone"));
                continue;
            }
            // `KMissle::Activate` (`0x0808de30`): `DoVanish(0)`, no event, when the caster
            // changes camp or PK mode.
            let owner_state = (o_camp, o_pk);
            if m.exact.is_some() && *m.owner_state.get_or_insert(owner_state) != owner_state {
                ends.extend(missile_end(&m, at_x, at_y, "gone"));
                continue;
            }
            // Snapshot candidate player targets eligible under `pk::can_attack` (`#253`).
            let player_targets: Vec<(String, i32, i32)> = accounts
                .get(&m.acct)
                .and_then(|a| a.role.as_ref())
                .map(|attacker| {
                    accounts
                        .iter()
                        .filter_map(|(tk, ta)| {
                            if tk == &m.acct || m.hit_players.contains(tk) {
                                return None;
                            }
                            let tr = ta.role.as_ref()?;
                            if tr.world != m.world_id
                                || tr.stats.is_dead()
                                || tr.stats.fight_state == 0
                            {
                                return None;
                            }
                            if crate::pk::can_attack(attacker, tr, tk).is_err() {
                                return None;
                            }
                            Some((tk.clone(), tr.x, tr.y))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let Some(role) = accounts.get_mut(&m.acct).and_then(|a| a.role.as_mut()) else {
                ends.extend(missile_end(&m, at_x, at_y, "gone"));
                continue;
            };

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
                ends.extend(missile_end(&m, at_x, at_y, "expire"));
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
            // `KMissle::OnFly` (`0x0808d8e0`): integrate Z height for any move kind when `z_acc != 0`.
            if m.z_acc != 0 {
                m.height = (m.height + m.height_speed).max(0);
                m.height_speed -= m.z_acc;
            }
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
                // 4: Helix — expanding spiral around `(center_x, center_y)` (`StepFly` `0x0808cbd0`).
                4 => {
                    let step = std::f64::consts::TAU / 64.0;
                    m.angle += step;
                    let r = m.orbit_radius + (m.age as f64) * (m.speed.max(1.0) * 0.25);
                    let (sa, ca) = m.angle.sin_cos();
                    m.x = m.center_x + ca * r;
                    m.y = m.center_y + sa * r;
                }
                // 5: Follow / homing toward `target_npc_id`
                MOVE_FOLLOW => {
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
                // `KMissle::StepFly` (`0x0808cbd0`): turns round once, halfway through its flight.
                MOVE_ROLL_BACK => {
                    let flight = m.life_time - m.start_life_time;
                    if !m.rolled_back && m.flown >= flight / 2 {
                        m.vx = -m.vx;
                        m.vy = -m.vy;
                        m.rolled_back = true;
                        // A target in the cell of the turning point was hit on the way out, and
                        // `m_nLastDamageMapX/Y` keeps that cell from counting twice in a row.
                        let turn = cell_of(m.x, m.y);
                        m.hit_ids.retain(|id| {
                            npcs.iter()
                                .any(|n| n.id == *id && cell_of(n.x as f64, n.y as f64) == turn)
                        });
                    }
                    m.x += m.vx;
                    m.y += m.vy;
                }
                // `KMissle::OnFly` (`0x0808d8e0`): straight on the map (Z already updated above).
                MOVE_PARABOLA => {
                    m.x += m.vx;
                    m.y += m.vy;
                }
                // 1: Line, default: straight motion
                _ => {
                    m.x += m.vx;
                    m.y += m.vy;
                }
            }
            m.flown += 1;
            // A missile flies for `LifeTime` ticks, whatever its `StartLifeTime`.
            if (m.exact.is_some() || m.move_kind == MOVE_ROLL_BACK)
                && m.flown >= m.life_time - m.start_life_time
            {
                m.life_left = 0;
            }

            let mx = m.x.round() as i32;
            let my = m.y.round() as i32;
            let mut vanished = false;

            // `KMissle::CheckBeyondRegion` (`0x0808c1d0`): drop missile silently if it leaves loaded map regions.
            if m.move_kind != 0 && !is_in_loaded_region(&world.obstacles, m.world_id, mx, my) {
                ends.extend(missile_end(&m, at_x, at_y, "gone"));
                continue;
            }

            // `TestBarrier`: moving non-orbit missiles stop on map obstacles.
            if matches!(m.move_kind, 1 | 4 | 5 | MOVE_PARABOLA | MOVE_ROLL_BACK)
                && m.speed > 0.0
                && !is_walkable_pos(&world.obstacles, m.world_id, mx, my)
            {
                vanished = true;
            }

            // `KMissle::CheckCollision` (`0x0808ca60`): no collision above `Z = 20`; below `Z = 1`
            // the missile is on the ground and ends, with an explosion only when `AutoExplode`.
            // Applies to any missile whose Z height is simulated (`MOVE_PARABOLA` or `z_acc != 0`).
            let map_z = m.height >> 10;
            let has_z = m.move_kind == MOVE_PARABOLA || m.z_acc != 0;
            let landed = has_z && !vanished && map_z < 1;
            let in_reach = !has_z || (1..=20).contains(&map_z);

            // `KMissle::ProcessCollision` (`0x0808c950`): when `m_ulDamageInterval != 0`,
            // skip damage for the entire tick until `now >= m_ulNextCalDamageTime`.
            let can_damage = if m.dmg_interval > 0 {
                if now >= m.next_dmg_tick {
                    m.hit_ids.clear();
                    m.hit_players.clear();
                    if m.exact.is_none() {
                        m.next_dmg_tick = now + m.dmg_interval as u64;
                    }
                    true
                } else {
                    false
                }
            } else {
                true
            };

            // Periodic `FlyEvent` every `FlyEventTime` ticks after `start_life_time`.
            // `KMissle::Activate` (`0x0808de30`) also fires it on the first flying tick.
            let fly_event_due = m.fly_event_time > 0
                && if m.exact.is_some() {
                    (m.flown - 1) % m.fly_event_time == 0
                } else {
                    m.age > m.start_life_time
                        && (m.age - m.start_life_time) % m.fly_event_time == 0
                };
            if !vanished && fly_event_due {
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
            let mut collided_player: Option<(String, i32, i32)> = None;
            let mut collided_pos: Option<(i32, i32)> = None;
            // `KMissle::DoCollision` (`0x0808c670`) runs once per collision step. A piercing
            // missile takes one step for each cell with a target: `(cell, contact point, target)`.
            let steps_by_cell =
                m.exact.is_some() && m.move_kind != 0 && !m.col_vanish && m.collid_cells < 2;
            let mut steps: Vec<((i32, i32), (i32, i32), u32)> = Vec::new();
            // Mirrors `KMissle::ProcessCollision()` (`0x0808ca10`): only resolve server collision
            // when `m_byClientSend == 0`, and respect `m_ulDamageInterval` (`0x0808c950`).
            let expiry_only =
                m.exact.is_none() && m.stationary_area_cells.is_some() && !m.is_range_dmg;
            if !vanished && !m.client_send && can_damage && in_reach && !expiry_only {
                for npc in npcs.iter_mut() {
                    if npc.world != m.world_id || npc.kind != 0 || npc.state.is_dead() {
                        continue;
                    }
                    if m.hit_ids.contains(&npc.id) {
                        continue;
                    }
                    let Some((cx_pt, cy_pt)) = crate::combat::skill_cell_contact(
                        (prev_x, prev_y), (m.x, m.y), (npc.x, npc.y), m.collid_cells,
                    ) else {
                        continue;
                    };
                    m.hit_ids.push(npc.id);
                    collided_npc = Some(npc.id);
                    collided_pos = Some((npc.x, npc.y));
                    if steps_by_cell {
                        let cell = cell_of(npc.x as f64, npc.y as f64);
                        if !steps.iter().any(|s| s.0 == cell) {
                            let contact = (cx_pt.round() as i32, cy_pt.round() as i32);
                            steps.push((cell, contact, npc.id));
                        }
                    }
                    let tseed = m.seed ^ 0xC817 ^ (npc.id as u64);
                    if attack_connects(
                        m.uses_ar,
                        m.player_ar,
                        (npc.def + npc.status.curse_def_add(now)).max(0),
                        m.eval_dmg.ignore_def,
                        tseed,
                    ) {
                        let eff_phys = apply_curse_phys_dmg(m.phys_base, &role.status, now);
                        let mut eff_eval = m.eval_dmg.clone();
                        eff_eval.deadly_pct = (eff_eval.deadly_pct + role.status.curse_deadly_strike_p(now)).max(0);
                        let (hit_res, phys_lost) = compute_npc_hit_damage_split(
                            npc,
                            now,
                            &m.acct,
                            m.skill_lv,
                            &role.stats,
                            &eff_eval,
                            eff_phys,
                            m.elem_base,
                            m.elem,
                            tseed,
                        );
                        let dmg = hit_res.dmg;
                        let tokens = hit_res.tokens();
                        if crate::player::roll_skill_exp_gain(tseed) {
                            if let Some(msdef) = world.player_tables.skill_def(m.skill_id) {
                                let leveled = {
                                    let root = world.root.lock().expect("root");
                                    let gain = msdef.skill_exp_gain_at_level(&root, m.skill_lv);
                                    role.stats.add_skill_exp_with_root(
                                        m.skill_id,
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
                        }
                        npc.record_damage(crate::combat::party_key_from(&team_leaders, &m.acct), dmg);
                        npc.hp = (npc.hp - dmg).max(0);
                        // An announced missile that ends at its hit shows that hit with `mend`.
                        if m.mid == 0 || !m.col_vanish {
                            hit_fx.push((
                                m.world_id,
                                format!("mhit {} {} {}{srv}\n", m.skill_id, npc.x, npc.y),
                            ));
                        }
                        role.stats
                            .apply_steal(phys_lost, m.eval_dmg.steal_life, m.eval_dmg.steal_mana);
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
                                format!("hit {} {} 0 {} {tokens}{srv}\n", npc.id, dmg, hp_max),
                            ));
                        } else {
                            if !matches!(npc.state, NpcState::Attack { .. }) {
                                npc.try_do_hurt_with_chance(now, m.eval_dmg.do_hurt, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                            }
                            if crate::combat::roll_knockback(m.eval_dmg.knockback_pct, tseed ^ 0x4B42) {
                                let (nx, ny) = crate::combat::knockback_pos(
                                    npc.x,
                                    npc.y,
                                    m.x as i32,
                                    m.y as i32,
                                    64,
                                    npc.world,
                                    &world.obstacles,
                                );
                                npc.x = nx;
                                npc.y = ny;
                            }
                            if npc.aggro.is_none() {
                                npc.next_attack_tick = now + 10;
                            }
                            npc.aggro = Some(m.acct.clone());
                            caster_pushes.push((
                                m.acct.clone(),
                                format!("hit {} {} {} {} {tokens}{srv}\n", npc.id, dmg, npc.hp, npc.hp_max),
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
                // Player collision (`#253`): uses `pk::can_attack` snapshot + `pk::strike` (`q32w`).
                if !vanished {
                    for (t_acct, tx, ty) in &player_targets {
                        if m.hit_players.contains(t_acct) {
                            continue;
                        }
                        let Some((cx_pt, cy_pt)) = crate::combat::skill_cell_contact(
                            (prev_x, prev_y),
                            (m.x, m.y),
                            (*tx, *ty),
                            m.collid_cells,
                        ) else {
                            continue;
                        };
                        m.hit_players.push(t_acct.clone());
                        collided_player = Some((t_acct.clone(), *tx, *ty));
                        if collided_pos.is_none() {
                            collided_pos = Some((*tx, *ty));
                        }
                        let tseed = m.seed ^ 0xC817 ^ (crate::team::fnv1a(t_acct) as u64);
                        pvp_strikes.push((
                            m.acct.clone(),
                            t_acct.clone(),
                            m.world_id,
                            m.skill_id,
                            m.skill_lv,
                            m.eval_dmg.clone(),
                            m.player_ar,
                            m.uses_ar,
                            m.col_vanish,
                            m.mid,
                            m.move_kind == 0,
                            tseed,
                        ));
                        let contact = (cx_pt.round() as i32, cy_pt.round() as i32);
                        queue_event(
                            &mut events,
                            &m,
                            crate::player::MissleEventKind::Collide,
                            contact.0,
                            contact.1,
                            None,
                            role_x,
                            role_y,
                        );
                        if m.col_vanish {
                            vanished = true;
                            break;
                        }
                    }
                }
            }

            if let Some(hid) = collided_npc {
                if !steps_by_cell {
                    steps.push(((0, 0), (mx, my), hid));
                }
                for (_, (ex, ey), id) in steps {
                    queue_event(
                        &mut events,
                        &m,
                        crate::player::MissleEventKind::Collide,
                        ex,
                        ey,
                        Some(id),
                        role_x,
                        role_y,
                    );
                }
                // `KMissle::ProcessCollision` (`0x0808c950`): the timer starts at a hit, and
                // `m_nLoopRate <= m_ulNextCalDamageTime` still blocks tick `now + interval`.
                if m.exact.is_some() && m.dmg_interval > 0 {
                    m.next_dmg_tick = now + m.dmg_interval as u64 + 1;
                }
            } else if collided_player.is_some() && m.exact.is_some() && m.dmg_interval > 0 {
                m.next_dmg_tick = now + m.dmg_interval as u64 + 1;
            }

            if landed {
                m.life_left = 0;
                if m.auto_explode {
                    queue_event(
                        &mut events,
                        &m,
                        crate::player::MissleEventKind::Collide,
                        mx,
                        my,
                        None,
                        role_x,
                        role_y,
                    );
                }
            }

            // The original explodes one tick after the last flying tick, under the same timer.
            let explode_ready =
                m.exact.is_none() || m.dmg_interval == 0 || now + 1 >= m.next_dmg_tick;
            if m.exact.is_some()
                && m.dmg_interval > 0
                && explode_ready
                && collided_npc.is_none()
                && collided_player.is_none()
            {
                m.hit_ids.clear();
                m.hit_players.clear();
            }

            // Explode on collision or expiry according to the projectile flags.
            if !m.client_send
                && ((vanished
                    && (m.is_range_dmg || collided_npc.is_some() || collided_player.is_some()))
                    || (!vanished && m.life_left == 0 && m.auto_explode && explode_ready))
            {
                let (ex_x, ex_y) = if m.dmg_cells == 1 {
                    collided_pos.unwrap_or((mx, my))
                } else {
                    (mx, my)
                };
                for npc in npcs.iter_mut() {
                    if npc.world != m.world_id || npc.kind != 0 || npc.state.is_dead() {
                        continue;
                    }
                    if m.hit_ids.contains(&npc.id) {
                        continue;
                    }
                    if !crate::combat::in_missile_damage_cells((ex_x, ex_y), (npc.x, npc.y), m.dmg_cells, collided_pos.is_some()) {
                        continue;
                    }
                    m.hit_ids.push(npc.id);
                    let tseed = m.seed ^ 0xD1B5 ^ (npc.id as u64);
                    if attack_connects(
                        m.uses_ar,
                        m.player_ar,
                        (npc.def + npc.status.curse_def_add(now)).max(0),
                        m.eval_dmg.ignore_def,
                        tseed,
                    ) {
                        let eff_phys = apply_curse_phys_dmg(m.phys_base, &role.status, now);
                        let mut eff_eval = m.eval_dmg.clone();
                        eff_eval.deadly_pct = (eff_eval.deadly_pct + role.status.curse_deadly_strike_p(now)).max(0);
                        let (hit_res, phys_lost) = compute_npc_hit_damage_split(
                            npc,
                            now,
                            &m.acct,
                            m.skill_lv,
                            &role.stats,
                            &eff_eval,
                            eff_phys,
                            m.elem_base,
                            m.elem,
                            tseed,
                        );
                        let dmg = hit_res.dmg;
                        let tokens = hit_res.tokens();
                        if crate::player::roll_skill_exp_gain(tseed) {
                            if let Some(msdef) = world.player_tables.skill_def(m.skill_id) {
                                let leveled = {
                                    let root = world.root.lock().expect("root");
                                    let gain = msdef.skill_exp_gain_at_level(&root, m.skill_lv);
                                    role.stats.add_skill_exp_with_root(
                                        m.skill_id,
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
                        }
                        npc.record_damage(crate::combat::party_key_from(&team_leaders, &m.acct), dmg);
                        npc.hp = (npc.hp - dmg).max(0);
                        // An announced missile that ends at its hit shows that hit with `mend`.
                        if m.mid == 0 || !m.col_vanish {
                            hit_fx.push((
                                m.world_id,
                                format!("mhit {} {} {}{srv}\n", m.skill_id, npc.x, npc.y),
                            ));
                        }
                        role.stats
                            .apply_steal(phys_lost, m.eval_dmg.steal_life, m.eval_dmg.steal_mana);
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
                                .push(format!("hit {} {} 0 {} {tokens}{srv}", npc.id, dmg, hp_max));
                        } else {
                            if !matches!(npc.state, NpcState::Attack { .. }) {
                                npc.try_do_hurt_with_chance(now, m.eval_dmg.do_hurt, now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
                            }
                            if crate::combat::roll_knockback(m.eval_dmg.knockback_pct, tseed ^ 0x4B42) {
                                let (nx, ny) = crate::combat::knockback_pos(
                                    npc.x,
                                    npc.y,
                                    m.x as i32,
                                    m.y as i32,
                                    64,
                                    npc.world,
                                    &world.obstacles,
                                );
                                npc.x = nx;
                                npc.y = ny;
                            }
                            if npc.aggro.is_none() {
                                npc.next_attack_tick = now + 10;
                            }
                            npc.aggro = Some(m.acct.clone());
                            role.pending_events.push(format!(
                                "hit {} {} {} {} {tokens}{srv}",
                                npc.id, dmg, npc.hp, npc.hp_max
                            ));
                        }
                        role.stat_dirty = true;
                    } else {
                        role.pending_events.push(format!("miss {}", npc.id));
                    }
                }
                // Player explosion (`#253`): hit players inside `m.dmg_cells` not yet in `m.hit_players`.
                for (t_acct, tx, ty) in &player_targets {
                    if m.hit_players.contains(t_acct) {
                        continue;
                    }
                    if !crate::combat::in_missile_damage_cells(
                        (ex_x, ex_y),
                        (*tx, *ty),
                        m.dmg_cells,
                        collided_pos.is_some(),
                    ) {
                        continue;
                    }
                    m.hit_players.push(t_acct.clone());
                    let tseed = m.seed ^ 0xD1B5 ^ (crate::team::fnv1a(t_acct) as u64);
                    pvp_strikes.push((
                        m.acct.clone(),
                        t_acct.clone(),
                        m.world_id,
                        m.skill_id,
                        m.skill_lv,
                        m.eval_dmg.clone(),
                        m.player_ar,
                        m.uses_ar,
                        m.col_vanish,
                        m.mid,
                        m.move_kind == 0,
                        tseed,
                    ));
                }
            }

            if vanished || m.life_left == 0 {
                let hit = vanished && (collided_npc.is_some() || collided_player.is_some());
                let (ex, ey) = collided_pos.filter(|_| hit && m.move_kind != 0).unwrap_or((mx, my));
                ends.extend(missile_end(&m, ex, ey, if hit { "hit" } else { "expire" }));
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
        drop(npcs);
        // Resolve queued PvP missile hits using `pk::strike` (`q32w` mitigation/status/reflect).
        for (
            a_acct,
            t_acct,
            wid,
            skill_id,
            skill_lv,
            eval_dmg,
            attack_rating,
            uses_ar,
            col_vanish,
            mid,
            is_melee_mk,
            tseed,
        ) in pvp_strikes
        {
            let [a_opt, t_opt] = accounts.get_disjoint_mut([a_acct.as_str(), t_acct.as_str()]);
            let (Some(a_acc), Some(t_acc)) = (a_opt, t_opt) else {
                continue;
            };
            let (Some(attacker), Some(target)) = (a_acc.role.as_mut(), t_acc.role.as_mut()) else {
                continue;
            };
            if attacker.world != wid || target.world != wid || target.stats.is_dead() {
                continue;
            }
            if crate::pk::can_attack(attacker, target, &t_acct).is_err() {
                continue;
            }
            let blow = crate::pk::Blow {
                eval: &eval_dmg,
                attack_rating,
                is_melee: is_melee_mk
                    && world
                        .player_tables
                        .skill_def(skill_id)
                        .map(|d| d.is_melee)
                        .unwrap_or(false),
                uses_ar,
                now,
                seed: tseed,
            };
            let struck = crate::pk::strike(
                &world.player_tables,
                attacker,
                &a_acct,
                target,
                &t_acct,
                &blow,
            );
            if let Some(dmg) = struck {
                if crate::player::roll_skill_exp_gain(tseed) {
                    if let Some(msdef) = world.player_tables.skill_def(skill_id) {
                        let root = world.root.lock().expect("root");
                        let gain = msdef.skill_exp_gain_at_level(&root, skill_lv);
                        if let Some((new_lv, true)) = attacker.stats.add_skill_exp_with_root(
                            skill_id,
                            gain,
                            &world.player_tables,
                            &root,
                        ) {
                            attacker
                                .pending_msgs
                                .push(format!("Chúc mừng! Kỹ năng đã tăng lên cấp {new_lv}!"));
                            attacker.stat_dirty = true;
                        }
                    }
                }
                let t_hash = crate::team::fnv1a(&t_acct);
                let (tx, ty) = (target.x, target.y);
                let srv = if mid != 0 { " srv" } else { "" };
                if mid == 0 || !col_vanish {
                    world_pushes.push((wid, format!("mhit {skill_id} {tx} {ty}{srv}\n")));
                }
                world_pushes.push((
                    wid,
                    format!(
                        "phit {t_hash} {dmg} {} {}\n",
                        target.stats.life, target.stats.life_max
                    ),
                ));
                if attacker.stats.is_dead() {
                    crate::pk::settle_death(world, &mut accounts, &a_acct, &t_acct, now);
                } else if target.stats.is_dead() {
                    crate::pk::settle_death(world, &mut accounts, &t_acct, &a_acct, now);
                }
            }
        }
    }
    for (wid, line) in &world_pushes {
        push_to_world_others(world, "", *wid, line);
    }
    if !survivors.is_empty() {
        let mut guard = world.missiles.lock().expect("missiles");
        guard.extend(survivors);
    }
    for (acct, line) in &caster_pushes {
        push_to_account(world, acct, line);
    }
    if !ends.is_empty() {
        let mut traps = world.laid_traps.lock().expect("laid_traps");
        for (mid, _, _) in &ends {
            traps.remove(mid);
        }
    }
    for (_, wid, line) in &ends {
        push_to_world_others(world, "", *wid, line);
    }
    // Spawn queued child-skill events (`StartEvent`/`FlyEvent`/`CollideEvent`/`VanishedEvent`).
    for ev in events {
        let Some(esdef) = world.player_tables.skill_def(ev.event_skill_id) else {
            continue;
        };
        let resolved = {
            let root = world.root.lock().expect("root");
            esdef.resolved_at_level(&root, ev.event_skill_lv)
        };
        let esdef = &resolved;
        let eval_dmg = {
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&ev.acct).and_then(|a| a.role.as_ref()) else {
                continue;
            };
            if role.world != ev.world_id {
                continue;
            }
            let base_dmg = damage_roll(
                role.stats.damage_min(),
                role.stats.damage_max(),
                ev.seed ^ 0xA55A,
            );
            let root = world.root.lock().expect("root");
            let boosted = role.stats.skills_with_equip_bonus(&world.player_tables);
            let mut dmg = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_weapon(
                &root,
                Some(&world.player_tables),
                &boosted,
                Some(esdef),
                ev.event_skill_id,
                base_dmg,
                ev.event_skill_lv,
                role.stats.energy,
                Some(role.stats.equipped_weapon_code()),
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
            ev.attack_rating,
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

