//! Data-driven aura/light-ring support modeled after Minh Phụng `KNpc::SetAuraSkill`
//! & `m_ActiveAuraID -> GetChildSkillId() -> Cast()`, reading skill/script parameters
//! from `Skills.txt` + Lua level scripts rather than hardcoding per-skill IDs.

use std::collections::{HashMap, HashSet};

use crate::combat::{in_skill_cells, NpcDeathEvent, NpcInstance, NpcState, SKILL_CELL_SIZE};
use crate::listen::Account;
use crate::player::{PlayerTables, SkillDef, SkillElement};

/// Interval (in 18-FPS server ticks) between aura pulses, matching Minh Phụng `GAME_UPDATE_TIME` (`KNpc.cpp:63,618`).
pub const AURA_PULSE_INTERVAL_TICKS: u64 = 10;

#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub(crate) struct AuraEffectSpec {
    skill_id: u16,
    skill_level: i32,
    cells: i32,
    target_enemy: bool,
    target_ally: bool,
    target_self: bool,
    poison_dmg: i32,
    poison_ticks: u8,
    poison_interval: u64,
    heal_life: i32,
    heal_mana: i32,
    replenish_frames: i32,
    speed_pct: i32,
    speed_frames: i32,
    life_max_pct: i32,
    life_max_frames: i32,
    allres_p: i32,
    allres_frames: i32,
    hit_recover: i32,
    freeze_reduce: i32,
    poison_reduce: i32,
    stun_reduce: i32,
    def_buff_frames: i32,
    timed_bonus: crate::player::AuraStateBonus,
    timed_frames: i32,
}

/// Resolves an NPC's `AuraSkillId` / `AuraSkillLevel` without player equipment bonuses.
pub(crate) fn resolve_npc_aura_spec(
    tables: &PlayerTables,
    root: &jx_data::DataRoot,
    aura_id: u16,
    level: i32,
) -> Option<AuraEffectSpec> {
    if aura_id == 0 || level <= 0 {
        return None;
    }
    let dummy_stats = crate::player::CharacterStats::new_wood(tables);
    resolve_aura_spec(tables, root, &dummy_stats, aura_id, level)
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

    let cells = child_def
        .filter(|skill| skill.missle_dmg_range > 0)
        .map_or_else(
            || (aura_def.attack_radius.max(1) - 1) / SKILL_CELL_SIZE + 1,
            |skill| skill.missle_dmg_range,
        );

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
    let replenish_frames = attrs
        .get("lifereplenish_v")
        .or_else(|| attrs.get("manareplenish_v"))
        .map(|&(_, f, _)| f.max(18))
        .unwrap_or(18);
    let (speed_pct, speed_frames) = attrs
        .get("fastwalkrun_p")
        .map(|&(v, f, _)| (v.max(0), f.max(18)))
        .unwrap_or((0, 0));
    let (life_max_pct, life_max_frames) = attrs
        .get("lifemax_p")
        .map(|&(v, f, _)| (v.max(0), f.max(18)))
        .unwrap_or((0, 0));
    let (allres_p, allres_frames) = attrs
        .get("allres_p")
        .map(|&(v, f, _)| (v.max(0), f.max(18)))
        .unwrap_or((0, 0));
    let hit_recover = attrs.get("fasthitrecover_v").map(|&(v, _, _)| v.max(0)).unwrap_or(0);
    let freeze_reduce = attrs.get("freezetimereduce_p").map(|&(v, _, _)| v.max(0)).unwrap_or(0);
    let poison_reduce = attrs.get("poisontimereduce_p").map(|&(v, _, _)| v.max(0)).unwrap_or(0);
    let stun_reduce = attrs.get("stuntimereduce_p").map(|&(v, _, _)| v.max(0)).unwrap_or(0);
    let def_buff_frames = attrs
        .get("fasthitrecover_v")
        .or_else(|| attrs.get("poisontimereduce_p"))
        .or_else(|| attrs.get("freezetimereduce_p"))
        .or_else(|| attrs.get("stuntimereduce_p"))
        .map(|&(_, f, _)| f.max(18))
        .unwrap_or(0);

    let (timed_bonus, timed_frames) = extract_timed_bonus_from_attrs(&attrs);

    Some(AuraEffectSpec {
        skill_id: aura_id,
        skill_level: level,
        cells,
        target_enemy,
        target_ally,
        target_self,
        poison_dmg,
        poison_ticks,
        poison_interval,
        heal_life,
        heal_mana,
        replenish_frames,
        speed_pct,
        speed_frames,
        life_max_pct,
        life_max_frames,
        allres_p,
        allres_frames,
        hit_recover,
        freeze_reduce,
        poison_reduce,
        stun_reduce,
        def_buff_frames,
        timed_bonus,
        timed_frames,
    })
}

/// Extracts generic timed stat bonuses and max duration (frames) from any skill Lua script.
pub(crate) fn extract_timed_bonus_from_attrs(
    attrs: &HashMap<String, (i32, i32, i32)>,
) -> (crate::player::AuraStateBonus, i32) {
    let mut max_f = 0i32;
    let get = |k: &str, mf: &mut i32| -> i32 {
        if let Some(&(v, f, _)) = attrs.get(k) {
            if v != 0 && f > 0 {
                *mf = (*mf).max(f);
            }
            v
        } else {
            0
        }
    };
    let bonus = crate::player::AuraStateBonus {
        speed_pct: get("fastwalkrun_p", &mut max_f),
        life_max_pct: get("lifemax_p", &mut max_f),
        all_res_p: get("allres_p", &mut max_f),
        rphy: get("physicsres_p", &mut max_f),
        rcold: get("coldres_p", &mut max_f),
        rfire: get("fireres_p", &mut max_f),
        rlight: get("lightingres_p", &mut max_f),
        rpois: get("poisonres_p", &mut max_f),
        hit_recover: get("fasthitrecover_v", &mut max_f),
        freeze_reduce: get("freezetimereduce_p", &mut max_f),
        poison_reduce: get("poisontimereduce_p", &mut max_f),
        stun_reduce: get("stuntimereduce_p", &mut max_f),
        add_def: get("adddefense_v", &mut max_f),
        ar_pct: get("attackratingenhance_p", &mut max_f),
        attack_speed: get("attackspeed_v", &mut max_f),
        cast_speed: get("castspeed_v", &mut max_f),
        add_fire_dmg: get("addfiredamage_v", &mut max_f),
        add_fire_magic: get("addfiremagic_v", &mut max_f),
        fire_enhance_p: get("fireenhance_p", &mut max_f),
        melee_ret_pct: get("meleedamagereturn_p", &mut max_f),
        range_ret_pct: get("rangedamagereturn_p", &mut max_f),
        mana_shield_pct: get("manashield_p", &mut max_f),
        dynamic_magic_shield: get("dynamicmagicshield_v", &mut max_f) + get("magicshield", &mut max_f),
        mana_max_pct: get("manamax_p", &mut max_f),
        // An aura gives mana on its own beat (`heal_mana`).
        mana_regen: 0,
        return_res_p: get("returnres_p", &mut max_f),
        fatally_strike_res: get("fatallystrikeres_p", &mut max_f),
    };
    (bonus, max_f)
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
    npc.status
        .apply_poison_mix(now, caster_acct, dmg, ticks as u16, interval, 0);
    if npc.aggro.is_none() {
        npc.aggro = Some(caster_acct.to_string());
    }
}

/// Advances active auras for all online roles each tick:
/// - Deactivates auras when dead or pauses offensive auras inside a safe zone (`KNpc::CastAura` `0x0809f4a0`).
/// - Pulses strictly on `now % AURA_PULSE_INTERVAL_TICKS == 0` (`KNpc::ProcessState` `0x0809f6f0`
///   checks `m_LoopFrames % 10 == 0`), with no extra out-of-schedule pulse for newly entered NPCs.
/// - Applies enemy aura effects within `AttackRadius`.
/// - Applies self/ally support aura effects within `AttackRadius`.
/// `pk_kills` gets `(victim, caster)` for each player that an aura kills.
pub fn tick_auras(
    now: u64,
    root: &jx_data::DataRoot,
    tables: &PlayerTables,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    pk_kills: &mut Vec<(String, String)>,
    team_leaders: &HashMap<String, String>,
) -> Vec<NpcDeathEvent> {
    struct PulseJob {
        caster_acct: String,
        world: i32,
        x: i32,
        y: i32,
        camp: i32,
        pk_mode: u8,
        team_id: u32,
        spec: AuraEffectSpec,
    }

    let mut jobs: Vec<PulseJob> = Vec::new();
    let mut ally_positions: Vec<(String, i32, i32, i32)> = Vec::new();

    for (acct, acc) in accounts.iter_mut() {
        let Some(role) = acc.role.as_mut() else {
            continue;
        };
        if role.stats.is_dead() {
            role.active_aura = None;
            continue;
        }
        ally_positions.push((acct.clone(), role.world, role.x, role.y));
        let Some((aura_sid, aura_lv)) = role.active_aura else {
            continue;
        };
        let in_safe = safe_zones
            .get(&role.world)
            .is_some_and(|s| s.contains(&(role.x.div_euclid(32), role.y.div_euclid(32))));
        let Some(spec) = resolve_aura_spec(tables, root, &role.stats, aura_sid, aura_lv) else {
            continue;
        };
        // Offensive enemy auras (e.g. Vô Hình Độc) pause in safe zones; support/ally auras work everywhere.
        if spec.target_enemy && (role.stats.fight_state == 0 || in_safe) {
            continue;
        }
        // Strict 10-frame cadence matching `KNpc::ProcessState` (`0x0809f6f0`: `m_LoopFrames % 10 == 0`).
        if now % AURA_PULSE_INTERVAL_TICKS != 0 {
            continue;
        }

        jobs.push(PulseJob {
            caster_acct: acct.clone(),
            world: role.world,
            x: role.x,
            y: role.y,
            camp: role.stats.cur_camp,
            pk_mode: role.stats.pk_mode,
            team_id: role.team_id,
            spec,
        });
    }

    let mut deaths: Vec<NpcDeathEvent> = Vec::new();
    for job in &jobs {
        if job.spec.target_enemy && job.spec.poison_dmg > 0 {
            for npc in npcs.iter_mut() {
                if npc.world != job.world || npc.kind != 0 || npc.state.is_dead() {
                    continue;
                }
                if in_skill_cells((job.x, job.y), (npc.x, npc.y), job.spec.cells) {
                    // Immediate poison hit matching KNpc::ReceiveDamage (`KNpc.cpp:2412`)
                    let imm_dmg = npc.apply_resist(job.spec.poison_dmg, Some(SkillElement::Poison));
                    let key = crate::combat::party_key_from(team_leaders, &job.caster_acct);
                    npc.record_damage(key, imm_dmg);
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
                        npc.status.poison_ticks = 0;
                        npc.status.poison_dmg = 0;
                        npc.status.poison_interval = 0;
                        let damage_records = npc.death_calc_exp.take_entries();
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
            let targets: Vec<String> = match accounts.get(&job.caster_acct).and_then(|a| a.role.as_ref()) {
                Some(caster) => accounts
                    .iter()
                    .filter(|(acct, _)| **acct != job.caster_acct)
                    .filter_map(|(acct, a)| Some((acct, a.role.as_ref()?)))
                    .filter(|(acct, r)| {
                        let t_safe = safe_zones
                            .get(&r.world)
                            .is_some_and(|s| s.contains(&(r.x.div_euclid(32), r.y.div_euclid(32))));
                        r.world == job.world
                            && !r.stats.is_dead()
                            && r.stats.fight_state != 0
                            && !t_safe
                            && in_skill_cells((job.x, job.y), (r.x, r.y), job.spec.cells)
                            && crate::pk::can_attack(caster, r, acct).is_ok()
                    })
                    .map(|(acct, _)| acct.clone())
                    .collect(),
                None => Vec::new(),
            };
            let caster_hash = crate::team::fnv1a(&job.caster_acct);
            let mut caster_hits: Vec<String> = Vec::new();
            for target_acct in targets {
                let Some(trole) = accounts.get_mut(&target_acct).and_then(|a| a.role.as_mut()) else {
                    continue;
                };
                let (_, _, _, _, base_rpois) = trole.stats.resistances(tables);
                let eff_rpois = (base_rpois
                    + trole.status.curse_res_delta(now, Some(SkillElement::Poison)))
                .clamp(-100, 90);
                let imm_dmg = tables.pk.scale(job.spec.poison_dmg * (100 - eff_rpois) / 100);
                trole.stats.life = (trole.stats.life - imm_dmg).max(0);
                trole.last_combat_tick = now;
                trole.stat_dirty = true;
                caster_hits.push(format!(
                    "hit {} {imm_dmg} {} {}",
                    crate::team::fnv1a(&target_acct),
                    trole.stats.life,
                    trole.stats.life_max
                ));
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
                    pk_kills.push((target_acct, job.caster_acct.clone()));
                }
            }
            if !caster_hits.is_empty() {
                if let Some(crole) = accounts.get_mut(&job.caster_acct).and_then(|a| a.role.as_mut()) {
                    crole.pending_events.extend(caster_hits);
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
                if !in_skill_cells((job.x, job.y), (*tx, *ty), job.spec.cells) {
                    continue;
                }
                if let Some(trole) = accounts.get_mut(target_acct).and_then(|a| a.role.as_mut()) {
                    if !is_self && !is_aura_ally(job.camp, job.pk_mode, job.team_id, trole) {
                        continue;
                    }
                    apply_aura_self_spec(&job.spec, trole, tables, true);
                }
            }
        }
    }

    // Tick NPC auras (`AuraSkillId` / `AuraSkillLevel`) on the same 10-frame cadence.
    if now % AURA_PULSE_INTERVAL_TICKS == 0 {
        let mut npc_jobs: Vec<(usize, i32, i32, i32, AuraEffectSpec)> = Vec::new();
        for (idx, npc) in npcs.iter().enumerate() {
            if npc.kind != 0 || npc.state.is_dead() || npc.aura_skill.0 == 0 || npc.aura_skill.1 <= 0 {
                continue;
            }
            if let Some(spec) = resolve_npc_aura_spec(tables, root, npc.aura_skill.0, npc.aura_skill.1) {
                npc_jobs.push((idx, npc.world, npc.x, npc.y, spec));
            }
        }
        for (src_idx, world, sx, sy, spec) in npc_jobs {
            if spec.target_enemy && spec.poison_dmg > 0 {
                for (acct, acc) in accounts.iter_mut() {
                    let Some(role) = acc.role.as_mut() else { continue };
                    if role.world != world || role.stats.is_dead() || role.stats.fight_state == 0 {
                        continue;
                    }
                    let in_safe = safe_zones
                        .get(&role.world)
                        .is_some_and(|s| s.contains(&(role.x.div_euclid(32), role.y.div_euclid(32))));
                    if in_safe || !in_skill_cells((sx, sy), (role.x, role.y), spec.cells) {
                        continue;
                    }
                    let rpois = role.stats.resistances(tables).4;
                    let d = crate::combat::mitigate_channel(
                        spec.poison_dmg,
                        rpois,
                        role.status.curse_res_delta(now, Some(SkillElement::Poison)),
                        0,
                        crate::combat::MIN_RESIST_FLOOR,
                        crate::combat::MAX_RESIST_CAP,
                    );
                    let _ = acct;
                    role.status.apply_poison_mix(now, "npc_aura", d, spec.poison_ticks.max(1) as u16, spec.poison_interval.max(1), 0);
                }
            }
            if spec.target_self || spec.target_ally {
                let heal = spec.heal_life.max(0);
                if heal > 0 {
                    for (t_idx, other) in npcs.iter_mut().enumerate() {
                        if other.world != world || other.kind != 0 || other.state.is_dead() {
                            continue;
                        }
                        let is_self = t_idx == src_idx;
                        if (is_self && spec.target_self)
                            || (!is_self && spec.target_ally && in_skill_cells((sx, sy), (other.x, other.y), spec.cells))
                        {
                            other.hp = (other.hp + heal).min(other.hp_max);
                        }
                    }
                }
            }
        }
    }
    deaths
}

fn is_aura_ally(caster_camp: i32, caster_pk: u8, caster_team: u32, target: &crate::listen::Role) -> bool {
    let t_camp = target.stats.cur_camp;
    if caster_pk == 2 || target.stats.pk_mode == 2 {
        return false;
    }
    if caster_team != 0 && caster_team == target.team_id {
        return true;
    }
    if caster_camp == 0 || t_camp == 0 {
        return true;
    }
    caster_camp == t_camp
}

fn apply_aura_self_spec(
    spec: &AuraEffectSpec,
    role: &mut crate::listen::Role,
    tables: &PlayerTables,
    do_heal: bool,
) {
    let mut changed = false;
    let mut recalc = false;
    let bonus = spec.timed_bonus;
    let max_frames = [
        if spec.heal_life > 0 || spec.heal_mana > 0 { spec.replenish_frames } else { 0 },
        if spec.speed_pct > 0 { spec.speed_frames } else { 0 },
        if spec.life_max_pct > 0 { spec.life_max_frames } else { 0 },
        if spec.allres_p > 0 { spec.allres_frames } else { 0 },
        spec.def_buff_frames,
        spec.timed_frames,
    ]
    .into_iter()
    .max()
    .unwrap_or(0);
    if max_frames > 0 {
        if role.stats.apply_skill_state(spec.skill_id, spec.skill_level, max_frames.max(18)) {
            changed = true;
        }
        if bonus != crate::player::AuraStateBonus::default() {
            role.stats.set_aura_bonus(spec.skill_id, bonus);
            recalc = true;
            changed = true;
        }
    }
    if do_heal {
        if spec.heal_life > 0 && role.stats.life < role.stats.life_max {
            role.stats.life = (role.stats.life + spec.heal_life).min(role.stats.life_max);
            changed = true;
        }
        if spec.heal_mana > 0 && role.stats.mana < role.stats.mana_max {
            role.stats.mana = (role.stats.mana + spec.heal_mana).min(role.stats.mana_max);
            changed = true;
        }
    }
    if recalc {
        role.stats.recalc_equip_bonuses(tables);
    }
    if changed {
        role.stat_dirty = true;
    }
}

/// Immediately applies self + nearby ally buff state when switching to a support aura (so Auto Buff works seamlessly for both self and allies).
pub(crate) fn apply_aura_buff_now(
    root: &jx_data::DataRoot,
    tables: &PlayerTables,
    accounts: &mut HashMap<String, Account>,
    caster_acct: &str,
    aura_id: u16,
    level: i32,
) {
    let Some((world, cx, cy, camp, pk_mode, team_id, spec)) = accounts
        .get(caster_acct)
        .and_then(|a| a.role.as_ref())
        .and_then(|r| {
            let spec = resolve_aura_spec(tables, root, &r.stats, aura_id, level)?;
            Some((r.world, r.x, r.y, r.stats.cur_camp, r.stats.pk_mode, r.team_id, spec))
        })
    else {
        return;
    };
    if !spec.target_self && !spec.target_ally {
        return;
    }
    for (target_acct, acc) in accounts.iter_mut() {
        let Some(trole) = acc.role.as_mut() else {
            continue;
        };
        if trole.world != world || trole.stats.is_dead() {
            continue;
        }
        let is_self = target_acct == caster_acct;
        if is_self && !spec.target_self {
            continue;
        }
        if !is_self && !spec.target_ally {
            continue;
        }
        if !is_self && !in_skill_cells((cx, cy), (trole.x, trole.y), spec.cells) {
            continue;
        }
        if !is_self && !is_aura_ally(camp, pk_mode, team_id, trole) {
            continue;
        }
        apply_aura_self_spec(&spec, trole, tables, false);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::combat::NpcGoldTemplateTable;
    use crate::listen::Role;
    use crate::player::CharacterStats;
    use std::path::Path;
    use std::time::Instant;

    #[test]
    fn uk2n_aura_86_run_speed_comes_from_aura_state() {
        if std::env::var_os("JX_LUA_LIB").is_none() {
            return;
        }
        let root = jx_data::DataRoot::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/uk2n"),
        ).unwrap();
        let tables = PlayerTables::load(&root);
        let mut role = make_test_role("Nga My", &tables, 1, 0, 0);
        let base = role.stats.run_speed;
        role.stats.learn_magic(86, 20);
        role.stats.refresh_passives(&tables, || &root);
        assert_eq!(role.stats.run_speed, base);
        role.active_aura = Some((86, 20));
        let spec = resolve_aura_spec(&tables, &root, &role.stats, 86, 20).unwrap();
        assert_eq!(spec.speed_pct, 66);
        apply_aura_self_spec(&spec, &mut role, &tables, false);
        assert!(role.stats.run_speed > base);
        role.active_aura = None;
        for _ in 0..spec.speed_frames.max(spec.timed_frames).max(18) {
            role.stats.tick_skill_states();
        }
        role.stats.recalc_equip_bonuses(&tables);
        assert_eq!(role.stats.run_speed, base);
    }

    #[test]
    fn aura_and_other_sect_area_85l6_use_configured_cell_range() {
        let path = std::env::temp_dir().join(format!("jx-85l6-{}", std::process::id()));
        std::fs::create_dir_all(path.join("settings")).unwrap();
        let mut skills = String::from("SkillId\tIsAura\tChildSkillId\tAttackRadius\n");
        for (id, child) in [(86, 901), (89, 901), (92, 901), (282, 901), (332, 902)] {
            skills.push_str(&format!("{id}\t1\t{child}\t180\n"));
        }
        skills.push_str("901\t0\t101\t75\n902\t0\t102\t75\n302\t0\t103\t75\n");
        std::fs::write(path.join("settings/Skills.txt"), skills).unwrap();
        std::fs::write(path.join("settings/Missles.txt"), "MissleId\tDmgRange\n101\t10\n102\t14\n103\t4\n").unwrap();
        let root = jx_data::DataRoot::open(&path).unwrap();
        let tables = PlayerTables::load(&root);
        let stats = CharacterStats::new_wood(&tables);
        for (id, range) in [(86, 10), (89, 10), (92, 10), (282, 10), (332, 14)] {
            let spec = resolve_aura_spec(&tables, &root, &stats, id, 1).unwrap();
            assert_eq!(spec.cells, range, "aura {id}");
            let edge = (range - 1) * SKILL_CELL_SIZE;
            assert!(in_skill_cells((0, 0), (edge, edge), spec.cells));
            assert!(!in_skill_cells((0, 0), (edge + SKILL_CELL_SIZE, 0), spec.cells));
        }
        let range = tables.skill_def(302).unwrap().aoe_cells();
        assert_eq!(range, 4);
        assert!(in_skill_cells((0, 0), (96, 96), range));
        assert!(!in_skill_cells((0, 0), (128, 0), range));
        std::fs::remove_file(path.join("settings/Skills.txt")).unwrap();
        std::fs::remove_file(path.join("settings/Missles.txt")).unwrap();
        std::fs::remove_dir(path.join("settings")).unwrap();
        std::fs::remove_dir(path).unwrap();
    }

    pub(crate) fn make_test_npc(id: u32, world: i32, x: i32, y: i32, hp: i32) -> NpcInstance {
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
            base_hp_max: hp,
            base_exp: 100,
            base_ar: 50,
            base_def: 10,
            base_min_dmg: 5,
            base_max_dmg: 10,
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
            next_patrol_tick: 100,
            status: crate::combat::CombatStatus::default(),
            death_calc_exp: Default::default(),
            cur_camp: None,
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
            last_chat_tick: None,
            pk_switch_at: None,
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: 0,
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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

        // `69` Vô Hình Độc -> `M94` has `DmgRange = 4` (`|dx| < 4`, max 3 cells from cell 1166 -> 1169).
        let near_npc = make_test_npc(10, 193, 37410, 93758, 500);
        let far_npc = make_test_npc(11, 193, 39000, 93758, 500);
        let mut npcs = vec![near_npc.clone(), far_npc.clone()];
        let safe_zones: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();

        // Off-schedule frame (`now % 10 != 0`) must NOT pulse even when near NPC has no poison yet (`#301`).
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS - 1,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
            &mut Vec::new(),
            &HashMap::new(),
        );
        assert_eq!(npcs[0].hp, 500, "off-schedule frame must not hit NPC");
        assert_eq!(npcs[0].status.poison_ticks, 0, "off-schedule frame must not poison newly entered NPC");

        tick_auras(
            AURA_PULSE_INTERVAL_TICKS,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
            &mut Vec::new(),
            &HashMap::new(),
        );

        assert!(npcs[0].hp < 500, "near NPC should take immediate aura poison hit");
        assert!(npcs[0].status.poison_ticks > 0 && npcs[0].status.poison_dmg > 0, "near NPC should get poisoned");
        assert_eq!(npcs[0].aggro.as_deref(), Some("wudu_test"));
        assert_eq!(npcs[1].status.poison_ticks, 0, "far NPC outside aura radius must not get poisoned");

        // Moving into a safe zone pauses poison damage but preserves active_aura
        let cell = accounts
            .get("wudu_test")
            .and_then(|a| a.role.as_ref())
            .map(|r| (r.x.div_euclid(32), r.y.div_euclid(32)))
            .expect("role present");
        let _ = Instant::now();
        let _ = NpcGoldTemplateTable::default();
        npcs[0] = make_test_npc(10, 193, 37410, 93758, 500);
        let mut sz = HashMap::new();
        sz.insert(193, HashSet::from([cell]));
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS * 2,
            &root,
            &tables,
            &sz,
            &mut accounts,
            &mut npcs,
            &mut Vec::new(),
            &HashMap::new(),
        );
        let aura_in_safe = accounts
            .get("wudu_test")
            .and_then(|a| a.role.as_ref())
            .and_then(|r| r.active_aura);
        assert_eq!(aura_in_safe, Some((69, 10)), "aura must stay armed while inside safe zone");
        assert_eq!(npcs[0].status.poison_ticks, 0, "aura must not poison NPCs while caster is in safe zone");

        // Stepping back out of safe zone resumes poison automatically without re-casting
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS * 3,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
            &mut Vec::new(),
            &HashMap::new(),
        );
        assert!(npcs[0].hp < 500 && npcs[0].status.poison_ticks > 0, "aura must automatically resume after leaving safe zone");

        // Dying clears the active aura
        accounts.get_mut("wudu_test").unwrap().role.as_mut().unwrap().stats.life = 0;
        tick_auras(
            AURA_PULSE_INTERVAL_TICKS * 4,
            &root,
            &tables,
            &safe_zones,
            &mut accounts,
            &mut npcs,
            &mut Vec::new(),
            &HashMap::new(),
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
        assert_eq!(npc.status.poison_dmg, 15);
        assert_eq!(npc.status.poison_interval, 25);
        assert_eq!(npc.status.next_poison_tick, 125);

        // Re-apply right before the next tick fires (remaining = 1 tick: now=124, next_poison_tick=125).
        // With stored c1=25 (matching KNpc::ReceivePoisonDamage), same-interval mix must be d1+d2 = 30,
        // NOT spiked by 13x as if c1 were 1.
        apply_aura_poison(&mut npc, 124, "wudu", 15, 20, 25);
        assert_eq!(npc.status.poison_dmg, 30);
        assert_eq!(npc.status.poison_interval, 25);
        assert_eq!(npc.status.next_poison_tick, 125);
    }

    #[test]
    fn van_doc_thuc_tam_stacks_poison_duration_after_mix_like_knpc_2435() {
        let mut npc = make_test_npc(2, 195, 1000, 1000, 5000);
        // Apply Vạn Độc Thực Tâm Lv.1 (-100% -> 2x nTime on every hit per KNpc.cpp:2435)
        npc.apply_curse(
            100,
            &crate::player::EvaluatedCurse {
                skill_id: 73,
                level: 1,
                state_special_id: 7,
                duration_frames: 18 * 45,
                poison_time_reduce_p: -100,
                ..Default::default()
            },
        );
        // Hit 1: 20 dmg, 6 ticks × 10f = 60f -> 60 * 2 = 120f (12 ticks)
        apply_aura_poison(&mut npc, 100, "wudu", 20, 6, 10);
        assert_eq!(npc.status.poison_dmg, 20);
        assert_eq!(npc.status.poison_ticks, 12);

        // Hit 2: d=40, mix(120, 60)=90 -> 90 * 2 = 180f (18 ticks)
        apply_aura_poison(&mut npc, 101, "wudu", 20, 6, 10);
        assert_eq!(npc.status.poison_dmg, 40);
        assert_eq!(npc.status.poison_ticks, 18);

        // Hit 3: d=60, mix(180, 60)=140 -> 140 * 2 = 280f (28 ticks)
        apply_aura_poison(&mut npc, 102, "wudu", 20, 6, 10);
        assert_eq!(npc.status.poison_dmg, 60);
        assert_eq!(npc.status.poison_ticks, 28);
    }
}
