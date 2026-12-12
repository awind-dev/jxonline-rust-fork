//! JX client (Bevy). Login screen is built from data/client/Ui/ui3/登陆.ini.
//! Usage: client [data/client] [host:port]
//! Env: JX_AUTOLOGIN=acct:pass, JX_SHOT=file.png (screenshot then exit).

mod files;
mod npcres;
mod ui;
mod world;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use files::Files;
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
}

#[derive(Component)]
struct NpcMark;

#[derive(Resource, Default)]
struct Sync {
    since_report: f32,
    incoming: Vec<(f32, f32, usize, String)>,
    fresh: Option<Vec<(f32, f32, usize, String)>>,
    /// server rejected our position; go back here
    snap: Option<Vec2>,
}

const WALK_SPEED: f32 = 260.0; // screen px per second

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
            filter: "info,wgpu=error,naga=warn,icu_segmenter=off,icu_provider=off".into(),
            ..default()
        }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "JX Online".into(),
                resolution: (W as u32, H as u32).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(files)
        .insert_resource(form)
        .insert_resource(Clicked::default())
        .insert_resource(Sync::default())
        .insert_resource(npcres::NpcTables::default())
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
                report,
                show_npcs,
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
        if let Some(p) = win.iter().next().and_then(|w| w.cursor_position()) {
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
        if parts.first() == Some(&"npc") && parts.len() >= 5 {
            let n = |i: usize| parts[i].parse::<f32>().unwrap_or(0.0);
            sync.incoming.push((n(1), n(2), n(3) as usize, parts[4..].join(" ").replace('_', " ")));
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
    login: Query<Entity, With<LoginUi>>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    files: Res<Files>,
    mut view: ResMut<world::MapView>,
    font: Res<CjkFont>,
    tables: Res<npcres::NpcTables>,
    mut images: ResMut<Assets<Image>>,
) {
    if !f.in_game || f.started {
        return;
    }
    f.started = true;
    let Some((wid, x, y)) = f.spawn else { return };
    for e in &login {
        commands.entity(e).despawn();
    }
    if let Ok(mut t) = cam.single_mut() {
        t.translation = Vec3::new(x as f32, -(y as f32) / 2.0, 0.0);
    }
    view.dir = world::map_dir(&files, wid);
    if view.dir.is_none() {
        warn!("no map directory for world {wid}");
    }
    // player marker at the spawn point
    // The player body is built from parts we do not decode yet; borrow an NPC look.
    let look = tables.stand("passerby004_1");
    let pe = figure(&mut commands, &mut images, &files, look, x as f32, y as f32);
    commands.entity(pe).insert(Player { pos: Vec2::new(x as f32, y as f32), target: None });
    commands.spawn((
        Text2d::new(""),
        TextLayout { linebreak: LineBreak::NoWrap, ..default() },
        TextFont { font: font.0.clone().into(), font_size: FontSize::Px(16.0), ..default() },
        TextColor(Color::WHITE),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(-W / 2.0 + 8.0, H / 2.0 - 8.0, 50.0),
        Hud,
    ));
}

/// Left click sets a walking target, WASD/arrows walk directly. The camera follows.
fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    time: Res<Time>,
    f: Res<Form>,
    mut sync: ResMut<Sync>,
    mut player: Query<(&mut Player, &mut Transform), Without<Camera2d>>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    view: Res<world::MapView>,
) {
    if !f.in_game {
        return;
    }
    let (Ok((mut p, mut pt)), Ok(mut ct)) = (player.single_mut(), cam.single_mut()) else { return };
    if let Some(s) = sync.snap.take() {
        p.pos = s;
        p.target = None;
    }
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(c) = win.iter().next().and_then(|w| w.cursor_position()) {
            let sx = ct.translation.x + c.x - W / 2.0;
            let sy = -(ct.translation.y) + c.y - H / 2.0; // screen-space y, down positive
            p.target = Some(Vec2::new(sx, sy * 2.0));
        }
    }
    let mut d = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { d.y -= 1.0 }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { d.y += 1.0 }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { d.x -= 1.0 }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { d.x += 1.0 }
    let step = WALK_SPEED * time.delta_secs();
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
    }
    pt.translation = Vec3::new(p.pos.x, -p.pos.y / 2.0, world::depth(p.pos.y / 2.0) + 0.00001);
    ct.translation.x = p.pos.x;
    ct.translation.y = -p.pos.y / 2.0;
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

/// A figure standing at scene point (x, y), feet on the point.
fn figure(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    files: &Files,
    path: Option<String>,
    x: f32,
    y: f32,
) -> Entity {
    let pos = Transform::from_xyz(x, -y / 2.0, world::depth(y / 2.0));
    if let Some(spr) = path.and_then(|p| files.spr(&p)) {
        // frames are grouped by direction; take the first frame of direction 0
        let frame = 0;
        let (fx, fy) = spr.foot(frame);
        if let Some(img) = files::frame_image(&spr, frame) {
            let anchor = Vec2::new(fx / spr.width as f32 - 0.5, 0.5 - fy / spr.height as f32);
            return commands
                .spawn((Sprite::from_image(images.add(img)), bevy::sprite::Anchor(anchor), pos))
                .id();
        }
    }
    commands
        .spawn((
            Sprite::from_color(Color::srgb(0.95, 0.8, 0.2), Vec2::new(10.0, 20.0)),
            bevy::sprite::Anchor::BOTTOM_CENTER,
            pos,
        ))
        .id()
}

fn show_npcs(
    mut commands: Commands,
    mut sync: ResMut<Sync>,
    old: Query<Entity, With<NpcMark>>,
    font: Res<CjkFont>,
    files: Res<Files>,
    tables: Res<npcres::NpcTables>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(list) = sync.fresh.take() else { return };
    for e in &old {
        commands.entity(e).despawn();
    }
    for (x, y, template, name) in list {
        let path = tables.res_type(template).and_then(|r| tables.stand(r));
        let e = figure(&mut commands, &mut images, &files, path, x, y);
        commands.entity(e).insert(NpcMark).with_child((
            Text2d::new(name),
            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
            TextFont { font: font.0.clone().into(), font_size: FontSize::Px(13.0), ..default() },
            TextColor(Color::srgb(1.0, 1.0, 0.6)),
            Transform::from_xyz(0.0, 90.0, 0.001),
        ));
    }
}

fn hud(
    f: Res<Form>,
    cam: Query<&Transform, With<Camera2d>>,
    view: Res<world::MapView>,
    mut q: Query<(&mut Text2d, &mut Transform), (With<Hud>, Without<Camera2d>)>,
) {
    let (Ok((mut t, mut ht)), Ok(c), Some((wid, _, _))) = (q.single_mut(), cam.single(), f.spawn) else { return };
    ht.translation = Vec3::new(c.translation.x - W / 2.0 + 8.0, c.translation.y + H / 2.0 - 8.0, 50.0);
    let name = view
        .dir
        .as_ref()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    t.0 = format!(
        "{} - {} ({})  x={} y={}  regions={}\nClick / WASD: walk",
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

fn shot(mut commands: Commands, mut f: ResMut<Form>, view: Res<world::MapView>, mut exit: MessageWriter<AppExit>) {
    let Ok(path) = std::env::var("JX_SHOT") else { return };
    let ready = if std::env::var("JX_AUTOLOGIN").is_ok() {
        f.in_game && view.loaded.len() >= 9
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
