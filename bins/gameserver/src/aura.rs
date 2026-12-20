//! Data-driven aura/light-ring support modeled after Minh Phụng `KNpc::SetAuraSkill`
//! & `m_ActiveAuraID -> GetChildSkillId() -> Cast()`, reading skill/script parameters
//! from `Skills.txt` + Lua level scripts rather than hardcoding per-skill IDs.

use std::collections::{HashMap, HashSet};

use crate::combat::{scene_dist, NpcDeathEvent, NpcInstance, NpcState};
use crate::listen::Account;
use crate::player::{PlayerTables, SkillDef, SkillElement};

/// Interval (in 18-FPS server ticks) between aura pulses, matching Minh Phụng `GAME_UPDATE_TIME` (`KNpc.cpp:63,618`).
pub const AURA_PULSE_INTERVAL_TICKS: u64 = 10;

#[derive(Clone, Debug, Default)]
struct AuraEffectSpec {
    radius: f64,
    target_enemy: bool,
    target_ally: bool,
    target_self: bool,
    poison_dmg: i32,
    poison_ticks: u8,
    poison_interval: u64,
    heal_life: i32,
    heal_mana: i32,
}

fn resolve_aura_spec(
    tables: &PlayerTables,
    root: &jx_data::DataRoot,
    stats: &crate::player::CharacterStats,
    aura_id: u16,
    level: i32,
) -> Option<AuraEffectSpec> {
    let aura_def = tables.skill_def(aura_id)?;
    if !aura_def.is_aura || level <= 0 {
        return None;
    }

    let child_def: Option<&SkillDef> = if aura_def.child_skill_id > 0 {
        tables.skill_def(aura_def.child_skill_id as u16)
    } else {
        None
    };

    let mut radius = aura_def.attack_radius.max(0) as f64;
    if let Some(c) = child_def {
        if c.attack_radius > 0 {
            radius = c.attack_radius as f64;
        }
    }
    if radius <= 1.0 {
        radius = 400.0;
    }

    let target_enemy = aura_def.target_enemy || child_def.is_some_and(|c| c.target_enemy);
    let target_ally = aura_def.target_ally || child_def.is_some_and(|c| c.target_ally);
    let target_self = aura_def.target_self
        || child_def.is_some_and(|c| c.target_self)
        || (!target_enemy && !target_ally);

    let mut attrs: HashMap<String, (i32, i32, i32)> = HashMap::new();
    let boosted_skills = stats.skills_with_equip_bonus(tables);
    // Normalize script path separators so both `\script\skill\wudu\无形蛊.lua`
    // and `/script/skill/wudu/无形蛊.lua` resolve consistently across platforms.
    for def in std::iter::once(Some(aura_def)).chain(std::iter::once(child_def)).flatten() {
        let norm_script = def.lvl_set_script.replace('/', "\\");
        let mut eval = crate::player::SkillDef::evaluate_skill_damage_with_passives(
            root,
            Some(tables),
            &boosted_skills,
            Some(&SkillDef {
                lvl_set_script: norm_script.clone(),
                ..def.clone()
            }),
            def.child_skill_id.max(0) as u16,
            10,
            level,
            (aura_id as u64) ^ ((level as u64) << 16),
        );
        stats.snapshot_equip_elem_damage(&mut eval);
        if eval.poison_dmg > 0 {
            let entry = attrs.entry("poison".to_string()).or_insert((0, 0, 0));
            entry.0 = entry.0.max(eval.poison_dmg);
            let t = if eval.poison_ticks > 0 { eval.poison_ticks } else { 3 };
            entry.1 = entry.1.max(t as i32);
            let iv = if eval.poison_interval > 0 { eval.poison_interval } else { 18 };
            entry.2 = iv as i32;
        }
        for (k, v) in crate::lua_vm::eval_skill_script_attribs(
            root,
            &norm_script,
            &def.lvl_settings,
            level,
        ) {
            attrs.entry(k).or_insert(v);
        }
    }

    let mut poison_dmg = 0;
    let mut poison_ticks = 0u8;
    let mut poison_interval = 18u64;
    if let Some(&(pd, pt, pi)) = attrs.get("poison") {
        poison_dmg = pd;
        poison_ticks = pt.clamp(1, 255) as u8;
        poison_interval = (pi.max(1)) as u64;
    }
    if poison_dmg <= 0 {
        if let Some(&(v1, v2, v3)) = attrs.get("poisondamage_v") {
            poison_dmg = v1.max(1);
            poison_ticks = if v2 > 0 { v2.clamp(1, 255) as u8 } else { 3 };
            poison_interval = if v3 > 0 { v3 as u64 } else { 18 };
        }
    }

    let heal_life = attrs
        .get("lifereplenish_v")
        .or_else(|| attrs.get("addlife_v"))
        .map(|&(v, _, _)| v.max(0))
        .unwrap_or(0);
    let heal_mana = attrs
        .get("manareplenish_v")
        .or_else(|| attrs.get("addmana_v"))
        .map(|&(v, _, _)| v.max(0))
        .unwrap_or(0);

    Some(AuraEffectSpec {
        radius,
        target_enemy,
        target_ally,
        target_self,
        poison_dmg,
        poison_ticks,
        poison_interval,
        heal_life,
        heal_mana,
    })
}

fn apply_aura_poison(
    npc: &mut NpcInstance,
    now: u64,
    caster_acct: &str,
    dmg: i32,
    ticks: u8,
    interval: u64,
) {
    if dmg <= 0 || ticks == 0 {
        return;
    }
    let iv = interval.max(1);
    let t2 = (ticks as u64).saturating_mul(iv).max(iv);
    // Mirrors `KNpc::ReceiveDamage` (`KNpc.cpp:2413-2435`): mix raw incoming poison first,
    // THEN scale combined `nTime` by `(100 - m_CurrentPoisonTimeReducePercent) / 100`.
    let (final_d, raw_t, final_c) = if npc.poison_ticks > 0 && npc.poison_dmg > 0 {
        let d1 = npc.poison_dmg as u64;
        let c1 = (if npc.poison_interval > 0 { npc.poison_interval } else { iv }).clamp(1, 120);
        let t1 = (npc.poison_ticks as u64).saturating_mul(c1).max(c1);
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
    let scaled_t = npc.scale_poison_time(raw_t, now);
    npc.poison_dmg = final_d.clamp(1, i32::MAX as u64) as i32;
    npc.poison_ticks = scaled_t.div_ceil(final_c).clamp(1, 2000) as u16;
    npc.poison_interval = final_c;
    npc.next_poison_tick = if npc.next_poison_tick > now {
        npc.next_poison_tick.min(now + final_c)
    } else {
        now + final_c
    };
    npc.poison_caster = Some(caster_acct.to_string());
    if npc.aggro.is_none() {
        npc.aggro = Some(caster_acct.to_string());
    }
}

/// Advances active auras for all online roles each tick:
/// - Deactivates auras when dead or inside a safe zone (matching `KNpc::SetAuraSkill` lifecycle).
/// - Applies enemy aura effects (e.g. poison DoT via `wuxing-gu.lua`) within `AttackRadius`.
/// - Applies self/ally support aura effects (e.g. life/mana recovery) within `AttackRadius`.
fn npc_missing_poison(
    npcs: &[NpcInstance],
    world: i32,
    x: i32,
    y: i32,
    tables: &PlayerTables,
    root: &jx_data::DataRoot,
    stats: &crate::player::CharacterStats,
    aura_id: u16,
    level: i32,
) -> bool {
    let Some(spec) = resolve_aura_spec(tables, root, stats, aura_id, level) else {
        return false;
    };
    if !spec.target_enemy || spec.poison_dmg <= 0 {
        return false;
    }
    npcs.iter().any(|n| {
        n.world == world && n.kind == 0 && !n.state.is_dead() && n.poison_ticks == 0 && scene_dist(x, y, n.x, n.y) <= spec.radius
    })
}

pub fn tick_auras(
    now: u64,
    root: &jx_data::DataRoot,
    tables: &PlayerTables,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
) -> Vec<NpcDeathEvent> {
    struct PulseJob {
        caster_acct: String,
        world: i32,
        x: i32,
        y: i32,
        camp: i32,
        spec: AuraEffectSpec,
    }

    let mut jobs: Vec<PulseJob> = Vec::new();
    let mut ally_positions: Vec<(String, i32, i32, i32)> = Vec::new();

    for (acct, acc) in accounts.iter_mut() {
        let Some(role) = acc.role.as_mut() else {
            continue;
        };
        let Some((aura_sid, aura_lv)) = role.active_aura else {
            continue;
        };
        if role.stats.is_dead() {
            role.active_aura = None;
            continue;
        }
        let in_safe = safe_zones
            .get(&role.world)
            .is_some_and(|s| s.contains(&(role.x.div_euclid(32), role.y.div_euclid(32))));
        if role.stats.fight_state == 0 || in_safe {
            // Pause aura inside safe zones / non-combat without clearing `active_aura`,
            // so stepping back out of town automatically resumes the aura.
            continue;
        }
        ally_positions.push((acct.clone(), role.world, role.x, role.y));
        let pulse_due = now % AURA_PULSE_INTERVAL_TICKS == 0 || npc_missing_poison(npcs, role.world, role.x, role.y, tables, root, &role.stats, aura_sid, aura_lv);
        if !pulse_due {
            continue;
        }

        if let Some(spec) = resolve_aura_spec(tables, root, &role.stats, aura_sid, aura_lv) {
            jobs.push(PulseJob {
                caster_acct: acct.clone(),
                world: role.world,
                x: role.x,
                y: role.y,
                camp: role.stats.cur_camp,
                spec,
            });
        }
    }

    let mut deaths: Vec<NpcDeathEvent> = Vec::new();
    for job in &jobs {
        if job.spec.target_enemy && job.spec.poison_dmg > 0 {
            for npc in npcs.iter_mut() {
                if npc.world != job.world || npc.kind != 0 || npc.state.is_dead() {
                    continue;
                }
                if scene_dist(job.x, job.y, npc.x, npc.y) <= job.spec.radius {
                    // Immediate poison hit matching KNpc::ReceiveDamage (`KNpc.cpp:2412`)
                    let imm_dmg = npc.apply_resist(job.spec.poison_dmg, Some(SkillElement::Poison));
                    npc.hp = (npc.hp - imm_dmg).max(0);
                    if npc.aggro.is_none() {
                        npc.aggro = Some(job.caster_acct.clone());
                    }
                    if let Some(role) = accounts.get_mut(&job.caster_acct).and_then(|a| a.role.as_mut()) {
                        role.pending_events
                            .push(format!("hit {} {} {} {}", npc.id, imm_dmg, npc.hp, npc.hp_max));
                    }
                    if npc.hp <= 0 {
                        npc.state = NpcState::Dead {
                            death_tick: now,
                            revive_at: now + npc.revive_ticks,
                        };
                        npc.aggro = None;
                        npc.poison_ticks = 0;
                        npc.poison_dmg = 0;
                        npc.poison_interval = 0;
                        let prev_temps = accounts
                            .get(&job.caster_acct)
                            .and_then(|a| a.role.as_ref())
                            .map(|r| {
                                [
                                    r.stats.task_temps.get(&28).copied().unwrap_or(0),
                                    r.stats.task_temps.get(&29).copied().unwrap_or(0),
                                    r.stats.task_temps.get(&30).copied().unwrap_or(0),
                                ]
                            })
                            .unwrap_or([0, 0, 0]);
                        deaths.push(NpcDeathEvent {
                            acct: job.caster_acct.clone(),
                            npc_id: npc.id,
                            exp: npc.exp,
                            npc_level: npc.level,
                            npc_elite: npc.elite,
                            npc_name: npc.name.clone(),
                            npc_world: npc.world,
                            npc_x: npc.x,
                            npc_y: npc.y,
                            has_drops: npc.has_drops,
                            drop_rate_file: npc.drop_rate_file.clone(),
                            script: npc.script.clone(),
                            prev_temps,
                        });
                        npc.recover_gold_data();
                        continue;
                    }
                    apply_aura_poison(
                        npc,
                        now,
                        &job.caster_acct,
                        job.spec.poison_dmg,
                        job.spec.poison_ticks,
                        job.spec.poison_interval,
                    );
                }
            }
        }

        if job.spec.target_enemy && job.spec.poison_dmg > 0 {
            // Mirror hostile aura effects (e.g. Vô Hình Độc 69) onto PK-eligible players as well as NPCs.
            let caster_stats_opt = accounts
                .get(&job.caster_acct)
                .and_then(|a| a.role.as_ref())
                .map(|r| r.stats.clone());
            if let Some(caster_stats) = caster_stats_opt {
                let caster_hash = crate::team::fnv1a(&job.caster_acct);
                for (target_acct, tacc) in accounts.iter_mut() {
                    if target_acct == &job.caster_acct {
                        continue;
                    }
                    let Some(trole) = tacc.role.as_mut() else {
                        continue;
                    };
                    if trole.world != job.world
                        || trole.stats.is_dead()
                        || trole.stats.fight_state == 0
                    {
                        continue;
                    }
                    let t_safe = safe_zones
                        .get(&trole.world)
                        .is_some_and(|s| s.contains(&(trole.x.div_euclid(32), trole.y.div_euclid(32))));
                    if t_safe || scene_dist(job.x, job.y, trole.x, trole.y) > job.spec.radius {
                        continue;
                    }
                    if crate::player::can_pk_attack(&caster_stats, &trole.stats).is_err() {
                        continue;
                    }
                    let (_, _, _, _, base_rpois) = trole.stats.resistances(tables);
                    let eff_rpois = (base_rpois
                        + trole.status.curse_res_delta(now, Some(SkillElement::Poison)))
                    .clamp(-100, 90);
                    let imm_dmg = (job.spec.poison_dmg * (100 - eff_rpois) / 100).max(1);
                    trole.stats.life = (trole.stats.life - imm_dmg).max(0);
                    trole.last_combat_tick = now;
                    trole.stat_dirty = true;
                    trole.pending_events.push(format!("phit {caster_hash} {imm_dmg}"));
                    if trole.stats.life > 0 {
                        let poison_reduce = trole.stats.compute_equip_bonuses().poison_reduce;
                        trole.status.apply_poison_mix(
                            now,
                            &job.caster_acct,
                            job.spec.poison_dmg,
                            job.spec.poison_ticks as u16,
                            job.spec.poison_interval,
                            poison_reduce,
                        );
                    } else {
                        trole.status.clear();
                        trole.stats.clear_potion_states();
                        trole.stats.skill_states.clear();
                        trole.active_aura = None;
                    }
                }
            }
        }

        if job.spec.target_self || job.spec.target_ally {
            for (target_acct, tw, tx, ty) in &ally_positions {
                if *tw != job.world {
                    continue;
                }
                let is_self = target_acct == &job.caster_acct;
                if is_self && !job.spec.target_self {
                    continue;
                }
                if !is_self && !job.spec.target_ally {
                    continue;
                }
                if scene_dist(job.x, job.y, *tx, *ty) > job.spec.radius {
                    continue;
                }
                if let Some(trole) = accounts.get_mut(target_acct).and_then(|a| a.role.as_mut()) {
                    let _ = job.camp;
                    let mut changed = false;
                    if job.spec.heal_life > 0 && trole.stats.life < trole.stats.life_max {
                        trole.stats.life = (trole.stats.life + job.spec.heal_life).min(trole.stats.life_max);
                        changed = true;
                    }
                    if job.spec.heal_mana > 0 && trole.stats.mana < trole.stats.mana_max {
                        trole.stats.mana = (trole.stats.mana + job.spec.heal_mana).min(trole.stats.mana_max);
                        changed = true;
                    }
                    if changed {
                        trole.stat_dirty = true;
                    }
                }
            }
        }
    }
    deaths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::NpcGoldTemplateTable;
    use crate::listen::Role;
    use crate::player::CharacterStats;
    use std::path::Path;
    use std::time::Instant;

    fn make_test_npc(id: u32, world: i32, x: i32, y: i32, hp: i32) -> NpcInstance {
        NpcInstance {
            id,
            world,
            template: 1,
            name: "Quái Test".into(),
            base_name: "Quái Test".into(),
            script: String::new(),
            kind: 0,
            level: 30,
            elite: 0,
            can_be_gold: false,
            gold_type: None,
            cur_frame: 0,
            spawn_x: x,
            spawn_y: y,
            x,
            y,
            hp,
            hp_max: hp,
            exp: 100,
            ar: 50,
            def: 10,
            min_dmg: 5,
            max_dmg: 10,
            walk_speed: 4,
            attack_frame: 20,
            ai_mode: 4,
            vision_radius: 400,
            active_radius: 700,
            phys_res: 0,
            fire_res: 0,
            cold_res: 0,
            light_res: 0,
            poison_res: 0,
            base_hp_max: hp,
            base_exp: 100,
            base_ar: 50,
            base_def: 10,
            base_min_dmg: 5,
            base_max_dmg: 10,
            base_walk_speed: 4,
            base_has_drops: false,
            revive_ticks: 360,
            has_drops: false,
            drop_rate_file: String::new(),
            state: NpcState::Stand,
            aggro: None,
            next_attack_tick: 0,
            patrol_target: None,
            next_patrol_tick: 100,
            slow_until: 0,
            stun_until: 0,
            poison_ticks: 0,
            poison_dmg: 0,
            next_poison_tick: 0,
            poison_interval: 0,
            poison_caster: None,
            curses: Vec::new(),
        }
    }

    fn make_test_role(name: &str, tables: &PlayerTables, world: i32, x: i32, y: i32) -> Role {
        let mut stats = CharacterStats::new_wood(tables);
        stats.fight_state = 1;
        stats.life = stats.life_max;
        stats.mana = stats.mana_max;
        Role {
            name: name.into(),
            world,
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
            dir: 0,
            team_id: 0,
        }
    }

    #[test]
    fn aura_pauses_in_safe_zone_resumes_outside_and_clears_on_death() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = jx_data::DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        if tables.skill_def(69).is_none() {
            return;
        }

        let mut role = make_test_role("wudu_test", &tables, 193, 37338, 93758);
        role.active_aura = Some((69, 10));

        let mut accounts = HashMap::new();
        accounts.insert(
            "wudu_test".into(),
            Account {
                password: String::new(),
                role: Some(role),
                active_session: Some(1),
            },
        );

        let near_npc = make_test_npc(10, 193, 37450, 93758, 500);
        let far_npc = make_test_npc(11, 193, 39000, 93758, 500);
        let mut npcs = vec![near_npc.clone(), far_npc.clone()];
        let safe_zones: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();

        tick_auras(
            AURA_PULSE_INTERVAL_TICKS,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
        );

        assert!(npcs[0].hp < 500, "near NPC should take immediate aura poison hit");
        assert!(npcs[0].poison_ticks > 0 && npcs[0].poison_dmg > 0, "near NPC should get poisoned");
        assert_eq!(npcs[0].aggro.as_deref(), Some("wudu_test"));
        assert_eq!(npcs[1].poison_ticks, 0, "far NPC outside aura radius must not get poisoned");

        // Moving into a safe zone pauses poison damage but preserves active_aura
        let cell = accounts
            .get("wudu_test")
            .and_then(|a| a.role.as_ref())
            .map(|r| (r.x.div_euclid(32), r.y.div_euclid(32)))
            .expect("role present");
        let _ = Instant::now();
        let _ = NpcGoldTemplateTable::default();
        npcs[0] = make_test_npc(10, 193, 37450, 93758, 500);
        let mut sz = HashMap::new();
        sz.insert(193, HashSet::from([cell]));
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS * 2,
            &root,
            &tables,
            &sz,
            &mut accounts,
            &mut npcs,
        );
        let aura_in_safe = accounts
            .get("wudu_test")
            .and_then(|a| a.role.as_ref())
            .and_then(|r| r.active_aura);
        assert_eq!(aura_in_safe, Some((69, 10)), "aura must stay armed while inside safe zone");
        assert_eq!(npcs[0].poison_ticks, 0, "aura must not poison NPCs while caster is in safe zone");

        // Stepping back out of safe zone resumes poison automatically without re-casting
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS * 3,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
        );
        assert!(npcs[0].hp < 500 && npcs[0].poison_ticks > 0, "aura must automatically resume after leaving safe zone");

        // Dying clears the active aura
        accounts.get_mut("wudu_test").unwrap().role.as_mut().unwrap().stats.life = 0;
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS * 4,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
        );
        let aura_after_death = accounts
            .get("wudu_test")
            .and_then(|a| a.role.as_ref())
            .and_then(|r| r.active_aura);
        assert_eq!(aura_after_death, None, "aura must clear on death");
    }

    #[test]
    fn poison_mix_uses_stored_interval_not_remaining_ticks() {
        let mut npc = make_test_npc(1, 193, 1000, 1000, 5000);
        // Apply initial poison: dmg=15, ticks=20, interval=25 at tick 100
        apply_aura_poison(&mut npc, 100, "wudu", 15, 20, 25);
        assert_eq!(npc.poison_dmg, 15);
        assert_eq!(npc.poison_interval, 25);
        assert_eq!(npc.next_poison_tick, 125);

        // Re-apply right before the next tick fires (remaining = 1 tick: now=124, next_poison_tick=125).
        // With stored c1=25 (matching KNpc::ReceivePoisonDamage), same-interval mix must be d1+d2 = 30,
        // NOT spiked by 13x as if c1 were 1.
        apply_aura_poison(&mut npc, 124, "wudu", 15, 20, 25);
        assert_eq!(npc.poison_dmg, 30);
        assert_eq!(npc.poison_interval, 25);
        assert_eq!(npc.next_poison_tick, 125);
    }

    #[test]
    fn van_doc_thuc_tam_stacks_poison_duration_after_mix_like_knpc_2435() {
        let mut npc = make_test_npc(2, 195, 1000, 1000, 5000);
        // Apply Vạn Độc Thực Tâm Lv.1 (-100% -> 2x nTime on every hit per KNpc.cpp:2435)
        npc.apply_curse(
            100,
            &crate::player::EvaluatedCurse {
                skill_id: 73,
                state_special_id: 7,
                duration_frames: 18 * 45,
                poison_time_reduce_p: -100,
                ..Default::default()
            },
        );
        // Hit 1: 20 dmg, 6 ticks × 10f = 60f -> 60 * 2 = 120f (12 ticks)
        apply_aura_poison(&mut npc, 100, "wudu", 20, 6, 10);
        assert_eq!(npc.poison_dmg, 20);
        assert_eq!(npc.poison_ticks, 12);

        // Hit 2: d=40, mix(120, 60)=90 -> 90 * 2 = 180f (18 ticks)
        apply_aura_poison(&mut npc, 101, "wudu", 20, 6, 10);
        assert_eq!(npc.poison_dmg, 40);
        assert_eq!(npc.poison_ticks, 18);

        // Hit 3: d=60, mix(180, 60)=140 -> 140 * 2 = 280f (28 ticks)
        apply_aura_poison(&mut npc, 102, "wudu", 20, 6, 10);
        assert_eq!(npc.poison_dmg, 60);
        assert_eq!(npc.poison_ticks, 28);
    }
}
