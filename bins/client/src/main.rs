//! JX client (Bevy). Login screen is built from data/client/Ui/ui3/登陆.ini.
//! Usage: client [data/client] [host:port]
//! Env: JX_AUTOLOGIN=acct:pass, JX_SHOT=file.png (screenshot then exit).

mod files;
mod npcres;
mod ui;
mod world;

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use files::Files;
use npcres::{dir8_from_screen, PlayerAction, PlayerRes, PLAYER_PARTS};
use ui::{Clicked, LoginUi, Rect4, H, W};

#[derive(Resource)]
struct Layout {
    account: Rect4,
    password: Rect4,
}

#[derive(Resource)]
struct Net {
    tx: Sender<String>,
    rx: Mutex<Receiver<String>>,
}

#[derive(Resource, Default)]
struct Form {
    account: String,
    password: String,
    focus_pass: bool,
    status: String,
    in_game: bool,
    started: bool,
    mouse_armed: bool,
    spawn: Option<(i32, i32, i32)>,
    role: String,
    auto: Option<(String, String)>,
    shot_at: Option<u32>,
    frame: u32,
}

#[derive(Resource)]
struct CjkFont(Handle<Font>);

#[derive(Component)]
enum Label {
    Account,
    Password,
    Status,
}

#[derive(Component)]
struct Hud;

/// The local player, in scene coordinates (x, y); screen y = y / 2.
#[derive(Component)]
struct Player {
    pos: Vec2,
    target: Option<Vec2>,
    dir: usize,
    moving: bool,
    running: bool,
    anim_t: f32,
}

#[derive(Component)]
struct PlayerShadow;

#[derive(Component)]
struct PlayerPart(u8);

#[derive(Component)]
struct NpcMark;

#[derive(Component)]
struct NpcAnim {
    path: String,
    cur_frame: i16,
    dirs: usize,
    frame_secs: f32,
    phase: f32,
}

#[derive(Resource, Default)]
struct NpcRegistry {
    active: HashMap<(i32, i32, usize), Entity>,
}

#[derive(Resource, Default)]
struct AnimCache {
    /// Cached GPU image handles keyed by `(lowercase vpath, frame_idx)` to avoid per-frame allocations.
    images: HashMap<(String, usize), Handle<Image>>,
}

impl AnimCache {
    fn get_or_insert(
        &mut self,
        images: &mut Assets<Image>,
        path: &str,
        spr: &jx_spr::Spr,
        frame: usize,
    ) -> Option<Handle<Image>> {
        let key = (files::key(path), frame);
        if let Some(h) = self.images.get(&key) {
            return Some(h.clone());
        }
        let img = files::frame_image(spr, frame)?;
        let h = images.add(img);
        self.images.insert(key, h.clone());
        Some(h)
    }
}

#[derive(Resource, Default)]
struct Sync {
    since_report: f32,
    incoming: Vec<(i32, i32, usize, i16, String)>,
    fresh: Option<Vec<(i32, i32, usize, i16, String)>>,
    /// server rejected our position; go back here
    snap: Option<Vec2>,
}

const WALK_SPEED: f32 = 120.0; // screen px per second
const RUN_SPEED: f32 = 240.0;  // screen px per second

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("data/client"));
    let addr = args.get(2).cloned().unwrap_or("127.0.0.1:6666".into());

    let files = Files::scan(&root);
    let (cmd_tx, cmd_rx) = channel::<String>();
    let (rep_tx, rep_rx) = channel::<String>();
    std::thread::spawn(move || net_thread(addr, cmd_rx, rep_tx));

    let mut form = Form::default();
    if let Ok(v) = std::env::var("JX_AUTOLOGIN") {
        if let Some((a, p)) = v.split_once(':') {
            form.auto = Some((a.into(), p.into()));
        }
    }

    App::new()
        .add_plugins(DefaultPlugins.set(bevy::log::LogPlugin {
            // the text shaper warns once per Chinese string; it is harmless
            filter: "info,wgpu=error,naga=warn,icu_provider=off".into(),
            ..default()
        }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "JX Online".into(),
                resolution: (W as u32, H as u32).into(),
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(files)
        .insert_resource(form)
        .insert_resource(Clicked::default())
        .insert_resource(Sync::default())
        .insert_resource(AnimCache::default())
        .insert_resource(NpcRegistry::default())
        .insert_resource(npcres::NpcTables::default())
        .insert_resource(PlayerRes::default())
        .insert_resource(world::MapView::default())
        .insert_resource(Net { tx: cmd_tx, rx: Mutex::new(rep_rx) })
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                typing,
                ui::buttons,
                handle_clicks,
                network,
                refresh,
                enter_game,
                walk,
                animate_player,
                report,
                show_npcs,
                animate_npcs,
                world::stream,
                hud,
                autologin,
                shot,
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
    files: Res<Files>,
) {
    commands.spawn(Camera2d);
    commands.insert_resource(npcres::NpcTables::load(&files));
    commands.insert_resource(PlayerRes::load(&files));
    match files.read("fonts/NotoSansSC-Regular.otf").map(Font::from_bytes) {
        Some(f) => commands.insert_resource(CjkFont(fonts.add(f))),
        None => {
            warn!("no CJK font in data/client/fonts; Chinese text will not render");
            commands.insert_resource(CjkFont(Handle::default()));
        }
    }

    let sections = ui::spawn_ui(&mut commands, &files, &mut images, "Ui/ui3/登陆.ini");
    let rect_of = |n: &str| {
        sections
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(n))
            .map(|s| s.rect())
            .unwrap_or(Rect4 { x: 350.0, y: if n == "Account" { 238.0 } else { 278.0 }, w: 156.0, h: 14.0 })
    };
    let layout = Layout { account: rect_of("Account"), password: rect_of("Password") };

    let text = |s: &str, c: Color, r: Rect4, label: Label, z: f32| {
        let mut pos = r.top_left();
        pos.y -= r.h / 2.0;
        pos.x += 3.0;
        pos.z = z;
        (
            Text2d::new(s),
            TextFont { font_size: FontSize::Px(14.0), ..default() },
            TextColor(c),
            bevy::sprite::Anchor::CENTER_LEFT,
            Transform::from_translation(pos),
            label,
            LoginUi,
        )
    };
    let dark = Color::srgb_u8(22, 15, 9);
    commands.spawn(text("", dark, layout.account, Label::Account, 5.0));
    commands.spawn(text("", dark, layout.password, Label::Password, 5.0));
    let st = Rect4 { x: 261.0, y: 365.0, w: 280.0, h: 20.0 };
    commands.spawn(text("", Color::srgb(1.0, 0.4, 0.4), st, Label::Status, 5.0));
    commands.insert_resource(layout);
}

fn typing(mut ev: MessageReader<KeyboardInput>, mut f: ResMut<Form>, net: Res<Net>) {
    for e in ev.read() {
        if !e.state.is_pressed() || f.in_game {
            continue;
        }
        match &e.logical_key {
            Key::Tab => f.focus_pass = !f.focus_pass,
            Key::Backspace => {
                if f.focus_pass { f.password.pop(); } else { f.account.pop(); }
            }
            Key::Enter => submit(&mut f, &net),
            _ => {
                if let Some(t) = &e.text {
                    for ch in t.chars().filter(|c| !c.is_control()) {
                        let s = if f.focus_pass { &mut f.password } else { &mut f.account };
                        if s.len() < 80 {
                            s.push(ch);
                        }
                    }
                }
            }
        }
    }
}

fn submit(f: &mut Form, net: &Net) {
    if f.account.is_empty() || f.password.is_empty() {
        f.status = "enter account and password".into();
        return;
    }
    f.status = "connecting...".into();
    let _ = net.tx.send(format!("login {} {}", f.account, f.password));
}

fn handle_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    l: Option<Res<Layout>>,
    mut clicked: ResMut<Clicked>,
    mut f: ResMut<Form>,
    net: Res<Net>,
) {
    if f.in_game {
        clicked.0 = None;
        return;
    }
    if let (Some(l), true) = (l, mouse.just_pressed(MouseButton::Left)) {
        if let Some(p) = win.iter().next().and_then(ui::ui_cursor) {
            if l.account.contains(p) { f.focus_pass = false }
            if l.password.contains(p) { f.focus_pass = true }
        }
    }
    match clicked.0.take().as_deref() {
        Some("Login") => submit(&mut f, &net),
        Some("Cancel") => {
            f.account.clear();
            f.password.clear();
            f.status.clear();
        }
        _ => {}
    }
}

fn net_thread(addr: String, cmds: Receiver<String>, replies: Sender<String>) {
    let mut conn: Option<(TcpStream, BufReader<TcpStream>)> = None;
    while let Ok(cmd) = cmds.recv() {
        if conn.is_none() {
            match TcpStream::connect(&addr).and_then(|s| {
                s.set_read_timeout(Some(std::time::Duration::from_secs(3)))?;
                let r = s.try_clone()?;
                Ok((s, BufReader::new(r)))
            }) {
                Ok(c) => conn = Some(c),
                Err(e) => {
                    let _ = replies.send(format!("fail connect {e}"));
                    continue;
                }
            }
        }
        let (s, r) = conn.as_mut().unwrap();
        if writeln!(s, "{cmd}").is_err() {
            conn = None;
            let _ = replies.send("fail connection lost".into());
            continue;
        }
        // skip the server banner until an ok/fail line
        loop {
            let mut line = String::new();
            match r.read_line(&mut line) {
                Ok(0) | Err(_) => {
                    conn = None;
                    let _ = replies.send("fail no reply".into());
                    break;
                }
                Ok(_) => {
                    let l = line.trim();
                    if l.starts_with("npc ") {
                        let _ = replies.send(l.to_string());
                    } else if l.starts_with("ok") || l.starts_with("fail") {
                        let _ = replies.send(l.to_string());
                        break;
                    }
                }
            }
        }
    }
}


fn network(net: Res<Net>, mut f: ResMut<Form>, mut sync: ResMut<Sync>) {
    let rx = net.rx.lock().unwrap();
    while let Ok(msg) = rx.try_recv() {
        info!("server: {msg}");
        let parts: Vec<&str> = msg.split_whitespace().collect();
        if parts.first() == Some(&"npc") && parts.len() >= 6 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.incoming.push((
                n(1),
                n(2),
                n(3) as usize,
                n(4) as i16,
                parts[5..].join(" ").replace('_', " "),
            ));
        } else if parts.first() == Some(&"npc") && parts.len() == 5 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.incoming.push((n(1), n(2), n(3) as usize, 0, parts[4].replace('_', " ")));
        } else if parts.len() == 3 && parts[..2] == ["ok", "npcs"] {
            sync.fresh = Some(std::mem::take(&mut sync.incoming));
        } else if parts.len() == 4 && parts[..2] == ["fail", "blocked"] {
            sync.snap = Some(Vec2::new(parts[2].parse().unwrap_or(0.0), parts[3].parse().unwrap_or(0.0)));
        } else if parts.len() == 4 && parts[..2] == ["ok", "move"] {
            // position acknowledged
        } else if parts.first() == Some(&"ok") && parts.len() <= 2 && !f.in_game {
            // login ok -> enter with role name = capitalised account
            let mut role = f.account.clone();
            if let Some(c) = role.get_mut(0..1) {
                c.make_ascii_uppercase();
            }
            f.status = format!("login {msg}, entering as {role}...");
            let _ = net.tx.send(format!("enter {role}"));
        } else if parts.first() == Some(&"ok") && parts.len() >= 5 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            f.role = parts[1].to_string();
            f.spawn = Some((n(2), n(3), n(4)));
            f.in_game = true;
        } else {
            f.status = msg;
        }
    }
}

fn refresh(f: Res<Form>, mut q: Query<(&Label, &mut Text2d)>) {
    for (l, mut t) in &mut q {
        t.0 = match l {
            Label::Account => f.account.clone(),
            Label::Password => "*".repeat(f.password.chars().count()),
            Label::Status => f.status.clone(),
        };
    }
}

/// Tear down the login screen and start streaming the spawn map.
fn enter_game(
    mut commands: Commands,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    login: Query<Entity, With<LoginUi>>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    win: Query<&Window>,
    files: Res<Files>,
    mut view: ResMut<world::MapView>,
    font: Res<CjkFont>,
    mut images: ResMut<Assets<Image>>,
) {
    if !f.in_game || f.started {
        return;
    }
    f.started = true;
    sync.since_report = 0.5;
    let Some((wid, x, y)) = f.spawn else { return };
    for e in &login {
        commands.entity(e).despawn();
    }
    let cam_x = x as f32;
    let cam_y = -(y as f32) / 2.0;
    if let Ok(mut t) = cam.single_mut() {
        t.translation = Vec3::new(cam_x, cam_y, 0.0);
    }
    view.dir = world::map_dir(&files, wid);
    if view.dir.is_none() {
        warn!("no map directory for world {wid}");
    }
    let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
    world::prime_viewport(&mut commands, &files, &mut images, &mut view, cam_x, cam_y, win_w, win_h);
    commands
        .spawn((
            Transform::from_xyz(x as f32, -(y as f32) / 2.0, world::depth(y as f32 / 2.0) + 0.0001),
            Visibility::Visible,
            Player {
                pos: Vec2::new(x as f32, y as f32),
                target: None,
                dir: 0,
                moving: false,
                running: true,
                anim_t: 0.0,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::default(),
                Visibility::Hidden,
                PlayerShadow,
            ));
            for part_id in PLAYER_PARTS {
                parent.spawn((
                    Sprite::default(),
                    bevy::sprite::Anchor::TOP_LEFT,
                    Transform::default(),
                    Visibility::Hidden,
                    PlayerPart(part_id),
                ));
            }
            parent.spawn((
                Text2d::new(f.role.clone()),
                TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                TextFont { font: font.0.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                TextColor(Color::srgb(0.85, 1.0, 0.85)),
                Transform::from_xyz(0.0, 82.0, 150.0),
            ));
        });
    commands.spawn((
        Text2d::new(""),
        TextLayout { linebreak: LineBreak::NoWrap, ..default() },
        TextFont { font: font.0.clone().into(), font_size: FontSize::Px(16.0), ..default() },
        TextColor(Color::WHITE),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(cam_x - win_w / 2.0 + 8.0, cam_y + win_h / 2.0 - 8.0, 200.0),
        Hud,
    ));
}

/// Hold or click left mouse to steer toward cursor, or use WASD/arrows; `R` toggles run/walk.
fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    time: Res<Time>,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    mut player: Query<(&mut Player, &mut Transform), Without<Camera2d>>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    view: Res<world::MapView>,
) {
    if !f.in_game {
        return;
    }
    if !f.mouse_armed && !mouse.pressed(MouseButton::Left) {
        f.mouse_armed = true;
    }
    let (Ok((mut p, mut pt)), Ok(mut ct)) = (player.single_mut(), cam.single_mut()) else { return };
    if keys.just_pressed(KeyCode::KeyR) {
        p.running = !p.running;
    }
    if let Some(s) = sync.snap.take() {
        p.pos = s;
        p.target = None;
    }
    if f.mouse_armed && mouse.pressed(MouseButton::Left) {
        if let Some((w, c)) = win.iter().next().and_then(|w| w.cursor_position().map(|c| (w, c))) {
            let sx = ct.translation.x + c.x - w.width() / 2.0;
            let sy = -(ct.translation.y) + c.y - w.height() / 2.0; // screen-space y, down positive
            let screen_delta = Vec2::new(sx - p.pos.x, sy - p.pos.y * 0.5);
            if screen_delta.length() >= 6.0 {
                p.target = Some(Vec2::new(sx, sy * 2.0));
            } else {
                p.target = None;
            }
        }
    }
    let mut d = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { d.y -= 1.0 }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { d.y += 1.0 }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { d.x -= 1.0 }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { d.x += 1.0 }
    let speed = if p.running { RUN_SPEED } else { WALK_SPEED };
    let step = speed * time.delta_secs();
    let mut delta = Vec2::ZERO; // scene units
    if d != Vec2::ZERO {
        p.target = None;
        let v = d.normalize() * step;
        delta = Vec2::new(v.x, v.y * 2.0);
    } else if let Some(t) = p.target {
        let to = Vec2::new(t.x - p.pos.x, (t.y - p.pos.y) / 2.0); // screen px
        if to.length() <= step {
            delta = t - p.pos;
            p.target = None;
        } else {
            let v = to.normalize() * step;
            delta = Vec2::new(v.x, v.y * 2.0);
        }
    }
    let prev_pos = p.pos;
    if delta != Vec2::ZERO {
        let pos = p.pos;
        // try the full step, then slide along one axis, otherwise stop
        if view.walkable(pos.x + delta.x, pos.y + delta.y) {
            p.pos += delta;
        } else if view.walkable(pos.x + delta.x, pos.y) {
            p.pos.x += delta.x;
        } else if view.walkable(pos.x, pos.y + delta.y) {
            p.pos.y += delta.y;
        } else {
            p.target = None;
        }
        p.dir = dir8_from_screen(delta.x, delta.y * 0.5);
    }
    let now_moving = (p.pos - prev_pos).length_squared() > 0.01;
    if now_moving != p.moving {
        p.moving = now_moving;
        p.anim_t = 0.0;
    }
    p.anim_t += time.delta_secs();
    pt.translation = Vec3::new(p.pos.x, -p.pos.y / 2.0, world::depth(p.pos.y / 2.0) + 0.0001);
    ct.translation.x = p.pos.x;
    ct.translation.y = -p.pos.y / 2.0;
}

fn apply_spr_frame(
    spr: &jx_spr::Spr,
    path: &str,
    frame_idx: usize,
    local_z: f32,
    cache: &mut AnimCache,
    images: &mut Assets<Image>,
    sprite: &mut Sprite,
    tf: &mut Transform,
    vis: &mut Visibility,
) {
    let (Some(f), Some(img)) = (spr.frame(frame_idx), cache.get_or_insert(images, path, spr, frame_idx)) else {
        *vis = Visibility::Hidden;
        return;
    };
    if sprite.image != img {
        sprite.image = img;
    }
    let (cx, cy) = spr.ref_spot();
    tf.translation = Vec3::new(
        (f.offset_x as i32 - cx) as f32,
        -((f.offset_y as i32 - cy) as f32),
        local_z,
    );
    *vis = Visibility::Inherited;
}

fn animate_player(
    f: Res<Form>,
    files: Res<Files>,
    player_res: Res<PlayerRes>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    player: Query<&Player>,
    mut shadow_q: Query<(&mut Sprite, &mut Transform, &mut Visibility), (With<PlayerShadow>, Without<PlayerPart>)>,
    mut part_q: Query<(&PlayerPart, &mut Sprite, &mut Transform, &mut Visibility), Without<PlayerShadow>>,
) {
    if !f.in_game {
        return;
    }
    let Ok(p) = player.single() else { return };
    let action = if !p.moving {
        PlayerAction::Stand
    } else if p.running {
        PlayerAction::Run
    } else {
        PlayerAction::Walk
    };
    let cycle = player_res.cycle_secs(action).max(0.1);
    let frac = (p.anim_t / cycle).rem_euclid(1.0);

    let set_part = |path: Option<&str>,
                    local_z: f32,
                    cache: &mut AnimCache,
                    images: &mut Assets<Image>,
                    sprite: &mut Sprite,
                    tf: &mut Transform,
                    vis: &mut Visibility| {
        let Some(path) = path else {
            *vis = Visibility::Hidden;
            return;
        };
        let Some(spr) = files.spr(path) else {
            *vis = Visibility::Hidden;
            return;
        };
        let dirs = (spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let frame_idx = (p.dir % dirs) * fpd + (((frac * fpd as f32) as usize) % fpd);
        apply_spr_frame(&spr, path, frame_idx, local_z, cache, images, sprite, tf, vis);
    };

    for (mut sp, mut tf, mut vis) in &mut shadow_q {
        set_part(
            player_res.shadow_path(action),
            -0.00004,
            &mut cache,
            &mut images,
            &mut sp,
            &mut tf,
            &mut vis,
        );
    }
    for (part, mut sp, mut tf, mut vis) in &mut part_q {
        let rank = player_res.layer_rank(p.dir, part.0);
        let z = -0.00003 + rank as f32 * 0.000005;
        set_part(
            player_res.part_path(action, part.0),
            z,
            &mut cache,
            &mut images,
            &mut sp,
            &mut tf,
            &mut vis,
        );
    }
}

/// Tell the server where we are and ask which NPCs are around.
fn report(time: Res<Time>, f: Res<Form>, net: Res<Net>, mut sync: ResMut<Sync>, player: Query<&Player>) {
    if !f.in_game {
        return;
    }
    sync.since_report += time.delta_secs();
    if sync.since_report < 0.5 {
        return;
    }
    sync.since_report = 0.0;
    if let Ok(p) = player.single() {
        let _ = net.tx.send(format!("move {} {}", p.pos.x as i32, p.pos.y as i32));
        let _ = net.tx.send(format!("npcs {} {} 600", p.pos.x as i32, p.pos.y as i32));
    }
}

fn show_npcs(
    mut commands: Commands,
    mut sync: ResMut<Sync>,
    mut registry: ResMut<NpcRegistry>,
    font: Res<CjkFont>,
    files: Res<Files>,
    tables: Res<npcres::NpcTables>,
) {
    let Some(list) = sync.fresh.take() else { return };
    let wanted: HashSet<(i32, i32, usize)> = list.iter().map(|(x, y, t, _, _)| (*x, *y, *t)).collect();
    registry.active.retain(|k, e| {
        if wanted.contains(k) {
            true
        } else {
            commands.entity(*e).despawn();
            false
        }
    });

    for (x, y, template, cur_frame, name) in list {
        let key = (x, y, template);
        if registry.active.contains_key(&key) {
            continue;
        }
        let anim = tables.stand_anim(template).filter(|a| files.spr(&a.path).is_some());
        let label_y = anim
            .as_ref()
            .and_then(|a| {
                let spr = files.spr(&a.path)?;
                let (_, cy) = spr.ref_spot();
                let f0 = spr.frame((cur_frame.max(0) as usize) % spr.frames.len().max(1))?;
                Some(((cy - f0.offset_y as i32) as f32 + 10.0).clamp(55.0, 95.0))
            })
            .unwrap_or(75.0);
        let phase = ((x.wrapping_mul(31) ^ y.wrapping_mul(17)) as u32 % 100) as f32 * 0.02;

        let e = commands
            .spawn((
                Transform::from_xyz(x as f32, -(y as f32) / 2.0, world::depth(y as f32 / 2.0)),
                Visibility::Visible,
                NpcMark,
            ))
            .with_children(|parent| {
                if let Some(a) = anim {
                    parent.spawn((
                        Sprite::default(),
                        bevy::sprite::Anchor::TOP_LEFT,
                        Transform::default(),
                        Visibility::Hidden,
                        NpcAnim {
                            path: a.path,
                            cur_frame,
                            dirs: a.dirs,
                            frame_secs: a.frame_secs,
                            phase,
                        },
                    ));
                } else {
                    parent.spawn((
                        Sprite::from_color(Color::srgb(0.95, 0.8, 0.2), Vec2::new(10.0, 20.0)),
                        bevy::sprite::Anchor::BOTTOM_CENTER,
                    ));
                }
                parent.spawn((
                    Text2d::new(name),
                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                    TextFont { font: font.0.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                    TextColor(Color::srgb(1.0, 1.0, 0.6)),
                    Transform::from_xyz(0.0, label_y, 150.0),
                ));
            })
            .id();
        registry.active.insert(key, e);
    }
}

fn animate_npcs(
    time: Res<Time>,
    files: Res<Files>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut q: Query<(&NpcAnim, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (anim, mut sp, mut tf, mut vis) in &mut q {
        let Some(spr) = files.spr(&anim.path) else { continue };
        let dirs = anim.dirs.max(spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let dir = if anim.cur_frame >= 0 {
            (anim.cur_frame as usize / fpd) % dirs
        } else {
            0
        };
        let local_frame = (((t + anim.phase) / anim.frame_secs) as usize) % fpd;
        let frame_idx = dir * fpd + local_frame;
        apply_spr_frame(&spr, &anim.path, frame_idx, 0.0, &mut cache, &mut images, &mut sp, &mut tf, &mut vis);
    }
}

fn hud(
    f: Res<Form>,
    cam: Query<&Transform, With<Camera2d>>,
    win: Query<&Window>,
    view: Res<world::MapView>,
    player: Query<&Player>,
    mut q: Query<(&mut Text2d, &mut Transform), (With<Hud>, Without<Camera2d>)>,
) {
    let (Ok((mut t, mut ht)), Ok(c), Some((wid, _, _))) = (q.single_mut(), cam.single(), f.spawn) else { return };
    let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
    ht.translation = Vec3::new(c.translation.x - win_w / 2.0 + 8.0, c.translation.y + win_h / 2.0 - 8.0, 200.0);
    let name = view
        .dir
        .as_ref()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mode = player.single().map(|p| if p.running { "run" } else { "walk" }).unwrap_or("run");
    t.0 = format!(
        "{} - {} ({})  x={} y={}  regions={}\nClick/Hold or WASD: move | R: run/walk ({mode})",
        f.role,
        name,
        wid,
        c.translation.x as i32,
        (-c.translation.y * 2.0) as i32,
        view.loaded.len()
    );
}

fn autologin(mut f: ResMut<Form>, net: Res<Net>) {
    f.frame += 1;
    if f.frame == 30 {
        if let Some((a, p)) = f.auto.take() {
            f.account = a;
            f.password = p;
            submit(&mut f, &net);
        }
    }
}

fn shot(
    mut commands: Commands,
    mut f: ResMut<Form>,
    view: Res<world::MapView>,
    registry: Res<NpcRegistry>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("JX_SHOT") else { return };
    let ready = if std::env::var("JX_AUTOLOGIN").is_ok() {
        f.in_game && view.loaded.len() >= 9 && !registry.active.is_empty()
    } else {
        f.frame > 60
    };
    if f.shot_at.is_none() && ready {
        f.shot_at = Some(f.frame + 20);
    }
    if f.shot_at == Some(f.frame) {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if f.shot_at.is_some_and(|s| f.frame > s + 30) {
        exit.write(AppExit::Success);
    }
    if f.frame > 1500 {
        exit.write(AppExit::Success);
    }
}
