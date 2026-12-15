//! Monster template loading (`NpcS.txt`), Lua-driven level stat scaling, combat math, and 18 FPS AI.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};

use jx_data::{is_blocked, locate, DataRoot, Obstacles, TabFile};

use crate::item::{GroundItem, GroundKind};
use crate::listen::Account;
use crate::lua_vm::{NpcComputedStats, NpcFormulaParams, NpcLevelScriptEvaluator};
use crate::region::LoadedMap;

#[derive(Clone, Debug)]
pub struct NpcTemplate {
    pub kind: i16,
    pub level_script: String,
    pub params: NpcFormulaParams,
    pub walk_speed: i32,
    pub revive_ticks: u64,
    pub has_drops: bool,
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

impl NpcTemplateTable {
    pub fn load(root: &DataRoot) -> Self {
        let Ok(txt) = root.read_text(r"\settings\NpcS.txt") else {
            return Self::default();
        };
        let tab = TabFile::parse(&txt);
        let mut rows = Vec::with_capacity(tab.data_rows());
        for row in 2..=tab.height() {
            let kind = tab.get_int(row, "Kind", 0) as i16;
            let level_script = tab.get(row, "LevelScript").unwrap_or("").trim().to_string();
            let walk_speed = tab.get_int(row, "WalkSpeed", 4);
            let revive_frame = tab.get_int(row, "ReviveFrame", 0);
            let has_drops = !tab.get(row, "DropRateFile").unwrap_or("").trim().is_empty();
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
            rows.push(NpcTemplate {
                kind,
                level_script,
                params,
                walk_speed,
                revive_ticks,
                has_drops,
            });
        }
        Self { rows }
    }

    pub fn get(&self, template_id: i32) -> Option<&NpcTemplate> {
        usize::try_from(template_id).ok().and_then(|idx| self.rows.get(idx))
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

#[derive(Clone, Debug)]
pub struct NpcInstance {
    pub id: u32,
    pub world: i32,
    pub template: i32,
    pub name: String,
    pub script: String,
    pub kind: i16,
    pub level: i16,
    /// `0` = normal, `1` = Quái Tinh Anh (xanh), `2` = Boss Hoàng Kim / Thủ Lĩnh (vàng).
    pub elite: u8,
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
    pub revive_ticks: u64,
    pub has_drops: bool,
    pub state: NpcState,
    pub aggro: Option<String>,
    pub next_attack_tick: u64,
    pub patrol_target: Option<(i32, i32)>,
    pub next_patrol_tick: u64,
    pub slow_until: u64,
    pub stun_until: u64,
    pub poison_ticks: u8,
    pub poison_dmg: i32,
    pub next_poison_tick: u64,
}

impl NpcInstance {
    pub fn visible_at(&self, now: u64) -> bool {
        match self.state {
            NpcState::Dead { death_tick, revive_at } => {
                let linger = if revive_at.saturating_sub(death_tick) <= 36 { 10 } else { 45 };
                now.saturating_sub(death_tick) <= linger
            }
            _ => true,
        }
    }
}

fn load_npc_names_vi(root: &DataRoot) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(txt) = root.read_text(r"\settings\npc_names_vi.txt") else {
        return out;
    };
    for raw in txt.lines().skip(1) {
        let line = raw.trim_end_matches('\r');
        if let Some((zh, vi)) = line.split_once('\t') {
            let zh = zh.trim();
            let vi = vi.trim();
            if !zh.is_empty() && !vi.is_empty() {
                out.insert(zh.to_string(), vi.to_string());
            }
        }
    }
    out
}

pub fn build_npcs(root: &DataRoot, maps: &[LoadedMap], templates: &NpcTemplateTable) -> Vec<NpcInstance> {
    let mut eval = NpcLevelScriptEvaluator::new(root);
    let vi_names = load_npc_names_vi(root);
    let mut cache: HashMap<(i32, i16), NpcComputedStats> = HashMap::new();
    let mut out = Vec::new();
    let mut next_id: u32 = 1;

    for map in maps {
        let map_start = out.len();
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
                        eval.eval(&t.level_script, lv as i32, &t.params)
                    } else {
                        NpcComputedStats {
                            hp_max: 50,
                            exp: 100,
                            ar: 20,
                            def: 10,
                            min_dmg: 2,
                            max_dmg: 3,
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
                }
            };
            out.push(NpcInstance {
                id: next_id,
                world: map.id,
                template: s.template,
                name: vi_names.get(&s.name).cloned().unwrap_or_else(|| s.name.clone()),
                script: s.script.clone(),
                kind,
                level: lv,
                elite: 0,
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
                walk_speed: tpl.map(|t| t.walk_speed).unwrap_or(4),
                revive_ticks: tpl.map(|t| t.revive_ticks).unwrap_or(960),
                has_drops: tpl.is_some_and(|t| t.has_drops),
                state: NpcState::Stand,
                aggro: None,
                next_attack_tick: 0,
                patrol_target: None,
                next_patrol_tick: 18 + ((next_id as u64 * 17) % 108),
                slow_until: 0,
                stun_until: 0,
                poison_ticks: 0,
                poison_dmg: 0,
                next_poison_tick: 0,
            });
            next_id += 1;
        }
        // Deterministically promote ~8% of wild monsters (without quest scripts) to Quái Tinh Anh (blue, elite=1)
        // and 1-2 per combat map (lv >= 12) to Boss Hoàng Kim / Thủ Lĩnh (gold, elite=2).
        let eligible: Vec<usize> = (map_start..out.len())
            .filter(|&idx| {
                let n = &out[idx];
                n.kind == 0 && n.walk_speed > 0 && n.script.is_empty() && n.level >= 5
            })
            .collect();
        if eligible.len() >= 12 {
            let boss_candidates: Vec<usize> = eligible
                .iter()
                .copied()
                .filter(|&idx| out[idx].level >= 12)
                .collect();
            let mut boss_indices = HashSet::new();
            if boss_candidates.len() >= 40 {
                let b1 = boss_candidates[boss_candidates.len() / 3];
                boss_indices.insert(b1);
                if boss_candidates.len() >= 140 {
                    let b2 = boss_candidates[(boss_candidates.len() * 2) / 3];
                    boss_indices.insert(b2);
                }
            }
            for (ei, &idx) in eligible.iter().enumerate() {
                let n = &mut out[idx];
                if boss_indices.contains(&idx) {
                    n.elite = 2;
                    if !n.name.starts_with("[Boss]") {
                        n.name = format!("[Boss] {}", n.name);
                    }
                    n.hp_max = n.hp_max.saturating_mul(12).max(1200);
                    n.hp = n.hp_max;
                    n.exp = n.exp.saturating_mul(12).max(1500);
                    n.min_dmg = ((n.min_dmg as f32) * 1.65) as i32;
                    n.max_dmg = ((n.max_dmg as f32) * 1.65) as i32;
                    n.has_drops = true;
                    n.revive_ticks = 1800;
                } else if ei % 12 == 5 {
                    n.elite = 1;
                    if !n.name.starts_with("[Tinh Anh]") {
                        n.name = format!("[Tinh Anh] {}", n.name);
                    }
                    n.hp_max = n.hp_max.saturating_mul(4).max(300);
                    n.hp = n.hp_max;
                    n.exp = n.exp.saturating_mul(4).max(300);
                    n.min_dmg = ((n.min_dmg as f32) * 1.30) as i32;
                    n.max_dmg = ((n.max_dmg as f32) * 1.30) as i32;
                    n.has_drops = true;
                }
            }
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

pub fn check_hit_target(ar: i32, def: i32, seed: u64) -> bool {
    let pct = (ar * 100 / (ar + def).max(1)).clamp(30, 95);
    rng_percent(seed) < pct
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

pub fn scene_dist(ax: i32, ay: i32, bx: i32, by: i32) -> f64 {
    let dx = (ax - bx) as f64;
    let dy = (ay - by) as f64;
    (dx * dx + dy * dy).sqrt()
}

fn walkable(obstacles: &HashMap<(i32, i32, i32), Obstacles>, world: i32, x: i32, y: i32) -> bool {
    let ((rx, ry), cell) = locate(x, y);
    obstacles
        .get(&(world, rx, ry))
        .is_some_and(|g| !is_blocked(g, cell))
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

/// Advances all NPC state machines at 18 FPS. Lock order caller MUST keep: `accounts` -> `npcs` -> `ground_items`.
pub fn tick_npcs(
    now: u64,
    accounts: &mut HashMap<String, Account>,
    npcs: &mut [NpcInstance],
    ground_items: &mut Vec<GroundItem>,
    next_uid: &AtomicU32,
    obstacles: &HashMap<(i32, i32, i32), Obstacles>,
    safe_zones: &HashMap<i32, HashSet<(i32, i32)>>,
) {
    for npc in npcs.iter_mut() {
        match npc.state {
            NpcState::Dead { revive_at, .. } => {
                if now >= revive_at {
                    npc.hp = npc.hp_max;
                    npc.x = npc.spawn_x;
                    npc.y = npc.spawn_y;
                    npc.aggro = None;
                    npc.patrol_target = None;
                    npc.next_patrol_tick = now + 54;
                    npc.slow_until = 0;
                    npc.stun_until = 0;
                    npc.poison_ticks = 0;
                    npc.state = NpcState::Stand;
                }
                continue;
            }
            NpcState::Hurt { until } | NpcState::Attack { until } => {
                if now >= until {
                    npc.state = NpcState::Stand;
                } else {
                    continue;
                }
            }
            NpcState::Stand | NpcState::Walk => {}
        }

        if npc.kind != 0 {
            continue;
        }

        // Five-Elements Poison DoT (Độc sát)
        if npc.poison_ticks > 0 && now >= npc.next_poison_tick {
            npc.poison_ticks -= 1;
            npc.next_poison_tick = now + 18;
            npc.hp = (npc.hp - npc.poison_dmg).max(1);
        }
        // Five-Elements Lightning Stun (Lôi sát choáng)
        if now < npc.stun_until {
            npc.state = NpcState::Stand;
            continue;
        }

        if let Some(ref acct) = npc.aggro.clone() {
            npc.patrol_target = None;
            if npc.max_dmg <= 0 {
                npc.aggro = None;
                continue;
            }
            let target = accounts
                .get_mut(acct)
                .and_then(|a| a.role.as_mut())
                .filter(|r| {
                    r.world == npc.world
                        && r.stats.fight_state != 0
                        && !r.stats.is_dead()
                        && scene_dist(r.x, r.y, npc.spawn_x, npc.spawn_y) <= 550.0
                });
            let Some(role) = target else {
                npc.aggro = None;
                continue;
            };
            let dist = scene_dist(npc.x, npc.y, role.x, role.y);
            if dist <= 112.0 {
                if now >= npc.next_attack_tick {
                    npc.next_attack_tick = now + 22;
                    npc.state = NpcState::Attack { until: now + 10 };
                    role.last_combat_tick = now;
                    let seed = now ^ ((npc.id as u64) << 16);
                    if check_hit_target(npc.ar, role.stats.defense(), seed) {
                        let dmg = damage_roll(npc.min_dmg, npc.max_dmg, seed ^ 0x55AA);
                        role.stats.life = (role.stats.life - dmg).max(0);
                        if role.stats.move_state == crate::player::MoveState::Sit {
                            role.stats.move_state = crate::player::MoveState::Stand;
                        }
                        role.pending_events.push(format!("phit {} {dmg}", npc.id));
                        let (abraded, notices) =
                            role.stats.abrade_equipped(crate::player::AbradeKind::Defend, seed ^ 0x4445_4641);
                        if abraded {
                            role.inv_dirty = true;
                            role.pending_msgs.extend(notices);
                        }
                        role.stat_dirty = true;
                        if role.stats.life <= 0 {
                            role.stats.clear_potion_states();
                            let (lost_exp, lost_money, dropped_money) = role.stats.apply_npc_death_punish();
                            role.stats.move_state = crate::player::MoveState::Stand;
                            role.dialog = None;
                            if dropped_money > 0 {
                                ground_items.push(GroundItem {
                                    id: next_uid.fetch_add(1, Ordering::Relaxed),
                                    world: role.world,
                                    x: role.x,
                                    y: role.y,
                                    spawned_tick: now,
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
                            npc.aggro = None;
                        }
                    } else {
                        role.pending_events.push(format!("pmiss {}", npc.id));
                    }
                }
            } else if let Some((nx, ny)) = step_toward(
                npc.x,
                npc.y,
                role.x,
                role.y,
                if now < npc.slow_until {
                    (npc.walk_speed.max(5) / 2).max(2)
                } else {
                    npc.walk_speed.max(5)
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
        } else if npc.walk_speed > 0 && npc.max_dmg > 0 {
            if npc.patrol_target.is_none() && now >= npc.next_patrol_tick {
                let s = now ^ ((npc.id as u64).wrapping_mul(0x9E37_79B9));
                let ox = (rng_percent(s) * 256 / 100) - 128;
                let oy = (rng_percent(s ^ 0x5A5A_A5A5) * 256 / 100) - 128;
                let px = npc.spawn_x + ox;
                let py = npc.spawn_y + oy;
                let in_safe = safe_zones
                    .get(&npc.world)
                    .is_some_and(|sz| sz.contains(&(px.div_euclid(32), py.div_euclid(32))));
                if !in_safe && walkable(obstacles, npc.world, px, py) && ox.abs().max(oy.abs()) >= 32 {
                    npc.patrol_target = Some((px, py));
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn all_starter_village_npc_names_are_translated_to_vietnamese() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let slots = crate::world::load_worlds(&root);
        let mut maps = Vec::new();
        for wid in [53i32, 20, 99, 100, 101] {
            let slot = slots.iter().find(|s| s.id == wid).expect("starter slot");
            maps.push(crate::region::load_map(&root, slot).expect("starter map"));
        }
        let templates = NpcTemplateTable::load(&root);
        let npcs = build_npcs(&root, &maps, &templates);
        assert!(!npcs.is_empty());
        for npc in &npcs {
            assert!(
                !npc.name.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)),
                "untranslated CJK NPC name {:?} in world {}",
                npc.name,
                npc.world
            );
        }
        for want in ["Võ Sư", "Hươu Sao", "Đường Môn Thị Vệ", "Thiên Nhẫn Tử Sĩ"] {
            assert!(npcs.iter().any(|n| n.name == want), "missing translated NPC {want}");
        }
    }
}
