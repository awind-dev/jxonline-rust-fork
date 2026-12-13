use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::region::LoadedMap;

const TICK: Duration = Duration::from_millis(1000 / 18);

struct Role {
    name: String,
    world: i32,
    x: i32,
    y: i32,
}

struct Account {
    password: String,
    role: Option<Role>,
}

struct World {
    accounts: Mutex<HashMap<String, Account>>,
    spawn_world: i32,
    spawn_x: i32,
    spawn_y: i32,
    frames: Mutex<u64>,
    /// (world, npc) for every NPC read from the Region_S files
    npcs: Vec<(i32, crate::region::NpcSpawn)>,
    /// (world, region x, region y) -> obstacle kinds
    obstacles: HashMap<(i32, i32, i32), jx_data::Obstacles>,
}

pub fn serve(port: u16, maps: &[LoadedMap]) -> std::io::Result<()> {
    let (spawn_world, spawn_x, spawn_y) = spawn_of(maps);
    let world = Arc::new(World {
        accounts: Mutex::new(HashMap::new()),
        spawn_world,
        spawn_x,
        spawn_y,
        frames: Mutex::new(0),
        obstacles: maps
            .iter()
            .flat_map(|m| m.obstacles.iter().map(move |(k, g)| ((m.id, k.0, k.1), g.clone())))
            .collect(),
        npcs: maps.iter().flat_map(|m| m.npcs.iter().map(move |n| (m.id, n.clone()))).collect(),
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
            let mut frames = world.frames.lock().expect("frames");
            *frames += 1;
            if *frames % (18 * 30) == 0 {
                println!("tick {}  up {}s", *frames, started.elapsed().as_secs());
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
                record.role = Some(Role {
                    name: role_name.to_string(),
                    world: world.spawn_world,
                    x: world.spawn_x,
                    y: world.spawn_y,
                });
            }
            let role = record.role.as_ref().unwrap();
            format!("ok {} {} {} {}\n", role.name, role.world, role.x, role.y)
        }
        // move <x> <y>: the client reports where it walked. No obstacle check yet.
        "move" => {
            let (Some(name), Some(x), Some(y)) = (
                account.clone(),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
                parts.next().and_then(|v| v.parse::<i32>().ok()),
            ) else {
                return "fail move <x> <y>\n".to_string();
            };
            let mut accounts = world.accounts.lock().expect("accounts");
            match accounts.get_mut(&name).and_then(|a| a.role.as_mut()) {
                Some(role) => {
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
                    role.x = x;
                    role.y = y;
                    format!("ok move {x} {y}\n")
                }
                None => "fail enter first\n".to_string(),
            }
        }
        // npcs <x> <y> <radius>: NPCs near a point in the player's world.
        "npcs" => {
            let Some(name) = account.clone() else {
                return "fail login first\n".to_string();
            };
            let v: Vec<i32> = parts.filter_map(|p| p.parse().ok()).collect();
            let [cx, cy, r] = v[..] else {
                return "fail npcs <x> <y> <radius>\n".to_string();
            };
            let accounts = world.accounts.lock().expect("accounts");
            let Some(role) = accounts.get(&name).and_then(|a| a.role.as_ref()) else {
                return "fail enter first\n".to_string();
            };
            let mut out = String::new();
            let mut n = 0;
            for (w, npc) in &world.npcs {
                if *w == role.world && (npc.x - cx).abs() <= r && (npc.y - cy).abs() <= r * 2 {
                    out.push_str(&format!(
                        "npc {} {} {} {} {}\n",
                        npc.x,
                        npc.y,
                        npc.template,
                        npc.cur_frame,
                        npc.name.replace(' ', "_")
                    ));
                    n += 1;
                }
            }
            out.push_str(&format!("ok npcs {n}\n"));
            out
        }
        "quit" => "bye\n".to_string(),
        _ => "fail unknown\n".to_string(),
    }
}
