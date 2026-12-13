use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use jx_data::DataRoot;

use crate::combat::{
    build_npcs, check_hit_target, scene_dist, tick_npcs, NpcInstance, NpcState, NpcTemplateTable,
};
use crate::lua_vm::{run_script, LuaDialog, ScriptOutcome, ScriptPlayerView};
use crate::player::{CharacterStats, MoveState, PlayerTables, StatKind};
use crate::region::LoadedMap;

const TICK: Duration = Duration::from_millis(1000 / 18);

pub(crate) enum ActiveDialog {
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
    pub last_combat_tick: u64,
    pub last_trap_id: u32,
    pub dialog: Option<ActiveDialog>,
    pub pending_events: Vec<String>,
    pub pending_msgs: Vec<String>,
    pub pending_warp: Option<(i32, i32, i32)>,
}

pub(crate) struct Account {
    pub password: String,
    pub role: Option<Role>,
}

struct World {
    accounts: Mutex<HashMap<String, Account>>,
    spawn_world: i32,
    spawn_x: i32,
    spawn_y: i32,
    frames: AtomicU64,
    root: Mutex<DataRoot>,
    player_tables: PlayerTables,
    loaded_worlds: HashMap<i32, (i32, i32)>,
    /// Strictly lock `accounts` BEFORE `npcs` whenever both are needed.
    npcs: Mutex<Vec<NpcInstance>>,
    /// (world, region x, region y) -> obstacle kinds
    obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles>,
    /// (world, cell gx, cell gy) -> trap script ID
    traps: HashMap<(i32, i32, i32), u32>,
    /// Pak-style filename hash -> virtual Lua script path
    trap_scripts: HashMap<u32, String>,
    /// Towns/sects with gate-bounded non-combat safe zones: world_id -> walkable safe cells (gx, gy)
    safe_zones: HashMap<i32, HashSet<(i32, i32)>>,
    /// Trap IDs whose scripts toggle SetFightState(0 <-> 1)
    toggle_gate_tids: HashSet<u32>,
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
            continue;
        }

        let walk_s = |gx: i32, gy: i32| -> bool {
            let rx = gx.div_euclid(16);
            let ry = gy.div_euclid(32);
            let cx = gx.rem_euclid(16) as usize;
            let cy = gy.rem_euclid(32) as usize;
            map.obstacles
                .get(&(rx, ry))
                .is_some_and(|g| !jx_data::is_blocked(g, cx * 32 + cy))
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
                if safe.contains(&v) || barrier.contains(&v) || !walk_s(v.0, v.1) {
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
                walk_s(x, y)
                    && [(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .iter()
                        .any(|&(dx, dy)| safe.contains(&(x + dx, y + dy)))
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
    role.stats.fight_state = want;
    role.stat_dirty = true;
    Some(if want != 0 {
        "Bạn đã rời khu an toàn trong thành (Chiến đấu — chạy sẽ tiêu hao thể lực)."
    } else {
        "Bạn đã vào khu an toàn trong thành (Phi chiến đấu — không thể chiến đấu, chạy không tốn thể lực)."
    })
}

pub fn serve(port: u16, root: DataRoot, maps: &[LoadedMap], player_tables: PlayerTables) -> std::io::Result<()> {
    let (spawn_world, spawn_x, spawn_y) = spawn_of(maps);
    let templates = NpcTemplateTable::load(&root);
    let npc_instances = build_npcs(&root, maps, &templates);
    let loaded_worlds: HashMap<i32, (i32, i32)> = maps.iter().map(|m| (m.id, (m.spawn_x, m.spawn_y))).collect();
    let trap_scripts = index_trap_scripts(&root);
    let (safe_zones, toggle_gate_tids) = build_safe_zones(&root, maps, &trap_scripts);
    let traps: HashMap<(i32, i32, i32), u32> = maps
        .iter()
        .flat_map(|m| m.traps.iter().map(move |(&(gx, gy), &tid)| ((m.id, gx, gy), tid)))
        .collect();
    println!(
        "initialized {} npcs with Lua level stats, {} traps ({} scripts indexed), computed safe zones for {} town maps",
        npc_instances.len(),
        traps.len(),
        trap_scripts.len(),
        safe_zones.len()
    );
    let world = Arc::new(World {
        accounts: Mutex::new(HashMap::new()),
        spawn_world,
        spawn_x,
        spawn_y,
        frames: AtomicU64::new(0),
        root: Mutex::new(root),
        player_tables,
        loaded_worlds,
        obstacles: maps
            .iter()
            .flat_map(|m| m.obstacles.iter().map(move |(k, g)| ((m.id, k.0, k.1), g.clone())))
            .collect(),
        traps,
        trap_scripts,
        safe_zones,
        toggle_gate_tids,
        npcs: Mutex::new(npc_instances),
    });
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    println!("listening 0.0.0.0:{port}");
    println!("login:  login <account> <password>");
    println!("enter:  enter <role name>");
    println!("spawn world {spawn_world} at {spawn_x},{spawn_y}");

    let started = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let world = Arc::clone(&world);
                thread::spawn(move || {
                    if let Err(err) = client(stream, world) {
                        eprintln!("client: {err}");
                    }
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(err) => return Err(err),
        }
        {
            let now = world.frames.fetch_add(1, Ordering::Relaxed) + 1;
            let mut accounts = world.accounts.lock().expect("accounts");
            if now % 10 == 0 {
                for acc in accounts.values_mut() {
                    if let Some(role) = acc.role.as_mut() {
                        role.stats.tick_update();
                        role.stat_dirty = true;
                    }
                }
            }
            if now % 20 == 0 {
                for acc in accounts.values_mut() {
                    if let Some(role) = acc.role.as_mut() {
                        let in_combat = now < role.last_combat_tick.saturating_add(54);
                        if role.stats.tick_regen(in_combat) {
                            role.stat_dirty = true;
                        }
                    }
                }
            }
            {
                let mut npcs = world.npcs.lock().expect("npcs");
                tick_npcs(
                    now,
                    &mut accounts,
                    &mut npcs,
                    &world.obstacles,
                    &world.loaded_worlds,
                    &world.safe_zones,
                );
            }
            drop(accounts);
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

fn client(stream: TcpStream, world: Arc<World>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut account: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let reply = command(line.trim(), &mut account, &world);
        if reply.is_empty() {
            continue;
        }
        writer.write_all(reply.as_bytes())?;
        writer.flush()?;
        if reply == "bye\n" {
            break;
        }
    }
    Ok(())
}

fn clean_line(s: &str) -> String {
    s.replace('\r', "").replace('\n', " ")
}

fn escape_dlg_text(s: &str) -> String {
    s.replace('\r', "").replace('\n', "\\n")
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
    if role.stat_dirty {
        role.stat_dirty = false;
        out.push_str(&role.stats.stat_line(tables));
    }
}

fn emit_script_outcome(
    script: String,
    outcome: ScriptOutcome,
    role: &mut Role,
    tables: &PlayerTables,
    out: &mut String,
) {
    for m in &outcome.messages {
        out.push_str(&format!("msg {}\n", clean_line(m)));
    }
    out.push_str(&role.stats.stat_line(tables));
    role.stat_dirty = false;
    if outcome.skills_changed {
        out.push_str(&role.stats.skill_lines(tables));
        out.push_str("skills_end\n");
    }
    if let Some((w, x, y)) = outcome.warped {
        out.push_str(&format!("warp {w} {x} {y}\n"));
    }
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
            role.dialog = Some(ActiveDialog::Select {
                script,
                options: options.clone(),
            });
            out.push_str(&format!("dlg_text {}\n", escape_dlg_text(&text)));
            for (i, (label, _)) in options.iter().enumerate() {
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
    let mut pv = {
        let accounts = world.accounts.lock().expect("accounts");
        let role = accounts
            .get(acct_name)
            .and_then(|a| a.role.as_ref())
            .ok_or_else(|| "enter first".to_string())?;
        ScriptPlayerView {
            world: role.world,
            x: role.x,
            y: role.y,
            stats: role.stats.clone(),
        }
    };
    let outcome = {
        let root = world.root.lock().expect("root");
        run_script(&root, &world.player_tables, &world.loaded_worlds, script, func, &mut pv)?
    };
    Ok((outcome, RoleSnapshot { world: pv.world, x: pv.x, y: pv.y, stats: pv.stats }))
}

struct RoleSnapshot {
    world: i32,
    x: i32,
    y: i32,
    stats: CharacterStats,
}

fn command(line: &str, account: &mut Option<String>, world: &World) -> String {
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
            let mut accounts = world.accounts.lock().expect("accounts");
            match accounts.get(name) {
                Some(existing) if existing.password != password => "fail password\n".to_string(),
                Some(_) => {
                    *account = Some(name.to_string());
                    "ok\n".to_string()
                }
                None => {
                    accounts.insert(
                        name.to_string(),
                        Account {
                            password: password.to_string(),
                            role: None,
                        },
                    );
                    *account = Some(name.to_string());
                    "ok new\n".to_string()
                }
            }
        }
        "enter" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(role_name) = parts.next() else {
                return "fail enter <role name>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(record) = accounts.get_mut(&name) else {
                return "fail login first\n".to_string();
            };
            if record.role.is_none() {
                let mut r = Role {
                    name: role_name.to_string(),
                    world: world.spawn_world,
                    x: world.spawn_x,
                    y: world.spawn_y,
                    stats: CharacterStats::new_wood(&world.player_tables),
                    stat_dirty: false,
                    last_combat_tick: 0,
                    last_trap_id: 0,
                    dialog: None,
                    pending_events: Vec::new(),
                    pending_msgs: Vec::new(),
                    pending_warp: None,
                };
                let _ = sync_zone_fight_state(&world.safe_zones, &mut r);
                r.stat_dirty = false;
                record.role = Some(r);
            }
            let role = record.role.as_ref().unwrap();
            format!("ok {} {} {} {}\n", role.name, role.world, role.x, role.y)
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
            let (prev_fight, trap_vpath): (i32, Option<String>) = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                let prev_fight = role.stats.fight_state;
                role.stats.move_state =
                    if req_state == MoveState::Run && role.stats.fight_state != 0 && role.stats.stamina <= 0 {
                        MoveState::Walk
                    } else {
                        req_state
                    };
                // A region with no file is empty: treat it as blocked. Inside
                // a loaded region only the cell's obstacle kind matters.
                let ((rx, ry), cell) = jx_data::locate(x, y);
                let free = world
                    .obstacles
                    .get(&(role.world, rx, ry))
                    .is_some_and(|g| !jx_data::is_blocked(g, cell));
                if !free || (x - role.x).abs() > 1200 || (y - role.y).abs() > 2400 {
                    return format!("fail blocked {} {}\n", role.x, role.y);
                }
                let old_x = role.x;
                let old_y = role.y;
                role.x = x;
                role.y = y;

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
            if let Some((outcome, snap)) = trap_result {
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
                if let Some((w, wx, wy)) = outcome.warped {
                    out.push_str(&format!("warp {w} {wx} {wy}\n"));
                }
            }
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            if role.stats.fight_state != prev_fight {
                if role.stats.fight_state != 0 {
                    out.push_str("msg Bạn đã rời khu an toàn trong thành (Chiến đấu — chạy sẽ tiêu hao thể lực).\n");
                } else {
                    out.push_str("msg Bạn đã vào khu an toàn trong thành (Phi chiến đấu — không thể chiến đấu, chạy không tốn thể lực).\n");
                }
            }
            let fx = role.x;
            let fy = role.y;
            out.push_str(&role.stats.stat_line(&world.player_tables));
            role.stat_dirty = false;
            flush_pending(role, &world.player_tables, &mut out);
            out.push_str(&format!("ok move {fx} {fy}\n"));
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
            format!("{}ok stats\n", role.stats.stat_line(&world.player_tables))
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
        "addstat" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(kind) = parts.next().and_then(StatKind::parse) else {
                return "fail addstat <str|dex|vit|eng> [amount]\n".to_string();
            };
            let amount = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(1);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            match role.stats.add_stat(kind, amount, &world.player_tables) {
                Ok(()) => format!("{}ok addstat\n", role.stats.stat_line(&world.player_tables)),
                Err(reason) => format!("fail {reason}\n"),
            }
        }
        "addskill" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(skill_id) = parts.next().and_then(|v| v.parse::<u16>().ok()) else {
                return "fail addskill <id>\n".to_string();
            };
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
                Err(reason) => format!("fail {reason}\n"),
            }
        }
        "addexp" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let amount = parts.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(100);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let levels = role.stats.add_exp(amount, &world.player_tables);
            format!("{}ok addexp {levels}\n", role.stats.stat_line(&world.player_tables))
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
                let npcs = world.npcs.lock().expect("npcs");
                let Some(npc) = npcs.iter().find(|n| n.id == npc_id && n.world == role.world) else {
                    return "fail no_npc\n".to_string();
                };
                if npc.kind != 3 {
                    return "fail not_talker\n".to_string();
                }
                if npc.script.is_empty() {
                    return "fail no_script\n".to_string();
                }
                if scene_dist(npc.x, npc.y, role.x, role.y) > 400.0 {
                    return "fail too_far\n".to_string();
                }
                npc.script.clone()
            };
            let (outcome, snap) = match run_role_script(world, &name, &script, "main") {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            role.world = snap.world;
            role.x = snap.x;
            role.y = snap.y;
            role.stats = snap.stats;
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            let mut out = String::new();
            emit_script_outcome(script, outcome, role, &world.player_tables, &mut out);
            out.push_str("ok talk\n");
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
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                match role.dialog.take() {
                    None => return "dlg_close\nok choose\n".to_string(),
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
            let (outcome, snap) = match run_role_script(world, &name, &script, &cb) {
                Ok(r) => r,
                Err(e) => return format!("fail lua {}\n", clean_line(&e)),
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            role.world = snap.world;
            role.x = snap.x;
            role.y = snap.y;
            role.stats = snap.stats;
            let _ = sync_zone_fight_state(&world.safe_zones, role);
            let mut out = String::new();
            emit_script_outcome(script, outcome, role, &world.player_tables, &mut out);
            out.push_str("ok choose\n");
            out
        }
        // attack <npc_id> [skill_id]
        "attack" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let Some(npc_id) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
                return "fail attack <npc_id> [skill_id]\n".to_string();
            };
            let skill_id = parts.next().and_then(|v| v.parse::<u16>().ok()).unwrap_or(53);
            let now = world.frames.load(Ordering::Relaxed);

            enum CombatStep {
                Hit { dmg: i32, hp: i32, hp_max: i32 },
                Kill {
                    dmg: i32,
                    hp_max: i32,
                    exp: i32,
                    npc_level: i16,
                    npc_name: String,
                    script: String,
                },
                Miss,
            }

            let step = {
                let mut accounts = world.accounts.lock().expect("accounts");
                let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                    return "fail enter first\n".to_string();
                };
                if role.stats.fight_state == 0 {
                    return "fail safe_zone\n".to_string();
                }
                let skill_lv = if CharacterStats::is_basic_attack(skill_id) {
                    1
                } else {
                    let lv = role.stats.have_magic(skill_id);
                    if lv < 1 {
                        return "fail skill_not_learned\n".to_string();
                    }
                    lv
                };
                let mana_cost = if CharacterStats::is_basic_attack(skill_id) { 0 } else { 4 };
                if role.stats.mana < mana_cost {
                    return "fail no_mana\n".to_string();
                }
                let max_range = world.player_tables.skill_range(skill_id) as f64 + 64.0;
                let player_ar = role.stats.attack_rating();
                let base_dmg = role.stats.damage();

                let mut npcs = world.npcs.lock().expect("npcs");
                let Some(npc) = npcs.iter_mut().find(|n| n.id == npc_id && n.world == role.world) else {
                    return "fail no_npc\n".to_string();
                };
                if npc.kind != 0 {
                    return "fail not_hostile\n".to_string();
                }
                if npc.state.is_dead() {
                    return "fail dead\n".to_string();
                }
                if scene_dist(npc.x, npc.y, role.x, role.y) > max_range {
                    return "fail too_far\n".to_string();
                }

                role.stats.mana -= mana_cost;
                if role.stats.move_state == MoveState::Sit {
                    role.stats.move_state = MoveState::Stand;
                }
                role.last_combat_tick = now;
                let was_unaggroed = npc.aggro.is_none();
                let seed = now ^ ((npc_id as u64) << 12) ^ (role.x as u64);
                if check_hit_target(player_ar, npc.def, seed) {
                    let dmg = if CharacterStats::is_basic_attack(skill_id) {
                        base_dmg
                    } else {
                        base_dmg + skill_lv * 8
                    }
                    .max(1);
                    npc.hp = (npc.hp - dmg).max(0);
                    if npc.hp <= 0 {
                        npc.state = NpcState::Dead {
                            death_tick: now,
                            revive_at: now + npc.revive_ticks,
                        };
                        npc.aggro = None;
                        CombatStep::Kill {
                            dmg,
                            hp_max: npc.hp_max,
                            exp: npc.exp,
                            npc_level: npc.level,
                            npc_name: npc.name.clone(),
                            script: npc.script.clone(),
                        }
                    } else {
                        if !matches!(npc.state, NpcState::Attack { .. }) {
                            npc.state = NpcState::Hurt { until: now + 4 };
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

            let mut death_msgs = Vec::new();
            let mut death_skills_changed = false;
            if let CombatStep::Kill { ref script, .. } = step {
                if !script.is_empty() {
                    if let Ok((outcome, snap)) = run_role_script(world, &name, script, "OnDeath") {
                        let mut accounts = world.accounts.lock().expect("accounts");
                        if let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                            role.stats = snap.stats;
                        }
                        death_msgs = outcome.messages;
                        death_skills_changed = outcome.skills_changed;
                    }
                }
            }

            let mut accounts = world.accounts.lock().expect("accounts");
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
                CombatStep::Kill {
                    dmg,
                    hp_max,
                    exp,
                    npc_level,
                    npc_name,
                    ..
                } => {
                    out.push_str(&format!("hit {npc_id} {dmg} 0 {hp_max}\n"));
                    let (gained, levels) =
                        role.stats
                            .add_combat_exp(exp, npc_level as i32, &world.player_tables);
                    role.stats.cash = role.stats.cash.saturating_add((npc_level as i32).max(1) * 5);
                    out.push_str(&format!("kill {npc_id} {gained} {levels}\n"));
                    if gained > 0 {
                        out.push_str(&format!("msg Đánh bại {npc_name}, nhận được {gained} điểm kinh nghiệm!\n"));
                    }
                    if levels > 0 {
                        out.push_str(&format!("msg Chúc mừng bạn đã lên cấp {}!\n", role.stats.level));
                    }
                }
            }
            for m in death_msgs {
                out.push_str(&format!("msg {}\n", clean_line(&m)));
            }
            role.stat_dirty = true;
            flush_pending(role, &world.player_tables, &mut out);
            if death_skills_changed {
                out.push_str(&role.stats.skill_lines(&world.player_tables));
                out.push_str("skills_end\n");
            }
            out.push_str(&format!("ok attack {npc_id}\n"));
            out
        }
        // npcs <x> <y> <rx> [ry]: NPCs in the player's world near (x, y).
        "npcs" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let v: Vec<i32> = parts.filter_map(|p| p.parse().ok()).collect();
            let (cx, cy, rx, ry) = match v[..] {
                [cx, cy, r] => (cx, cy, r.clamp(600, 4000), (r * 2).clamp(1200, 8000)),
                [cx, cy, rx, ry] => (cx, cy, rx.clamp(600, 4000), ry.clamp(1200, 8000)),
                _ => return "fail npcs <x> <y> <rx> [ry]\n".to_string(),
            };
            let now = world.frames.load(Ordering::Relaxed);
            let mut accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get_mut(&name).and_then(|a| a.role.as_mut()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            flush_pending(role, &world.player_tables, &mut out);
            let role_world = role.world;
            let mut n = 0;
            {
                let npcs = world.npcs.lock().expect("npcs");
                for npc in npcs.iter() {
                    if npc.world == role_world
                        && npc.visible_at(now)
                        && (npc.x - cx).abs() <= rx
                        && (npc.y - cy).abs() <= ry
                    {
                        out.push_str(&format!(
                            "npc {} {} {} {} {} {} {} {} {} {} {}\n",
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
                            npc.name.replace(' ', "_")
                        ));
                        n += 1;
                    }
                }
            }
            out.push_str(&format!("ok npcs {n}\n"));
            out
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
}
