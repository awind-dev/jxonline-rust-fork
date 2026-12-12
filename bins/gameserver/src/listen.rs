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
}

pub fn serve(port: u16, maps: &[LoadedMap]) -> std::io::Result<()> {
    let (spawn_world, spawn_x, spawn_y) = spawn_of(maps);
    let world = Arc::new(World {
        accounts: Mutex::new(HashMap::new()),
        spawn_world,
        spawn_x,
        spawn_y,
        frames: Mutex::new(0),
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
        "quit" => "bye\n".to_string(),
        _ => "fail unknown\n".to_string(),
    }
}
