//! JX client (Bevy). Login screen is built from data/client/Ui/ui3/登陆.ini.
//! Usage: client [data/client] [host:port]
//! Env: JX_AUTOLOGIN=acct:pass, JX_SHOT=file.png (screenshot then exit).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use bevy::asset::RenderAssetUsages;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

const W: f32 = 800.0;
const H: f32 = 600.0;

#[derive(Clone, Copy)]
struct Rect4 {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Resource)]
struct Layout {
    account: Rect4,
    password: Rect4,
    login: Rect4,
    cancel: Rect4,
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
    auto: Option<(String, String)>,
    shot_at: Option<u32>,
    frame: u32,
}

#[derive(Component)]
enum Label {
    Account,
    Password,
    Status,
    Caret,
}

fn ini_rect(ini: &str, section: &str) -> Rect4 {
    let mut cur = String::new();
    let mut r = Rect4 { x: 0.0, y: 0.0, w: 0.0, h: 0.0 };
    for line in ini.lines() {
        let line = line.trim();
        if let Some(s) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            cur = s.to_string();
        } else if cur == section {
            if let Some((k, v)) = line.split_once('=') {
                let v: f32 = v.trim().parse().unwrap_or(0.0);
                match k.trim() {
                    "Left" => r.x = v,
                    "Top" => r.y = v,
                    "Width" => r.w = v,
                    "Height" => r.h = v,
                    _ => {}
                }
            }
        }
    }
    r
}

fn read_bytes(root: &PathBuf, rel: &str) -> Option<Vec<u8>> {
    match std::fs::read(root.join(rel)) {
        Ok(b) => Some(b),
        Err(e) => {
            warn!("missing {rel}: {e}");
            None
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("data/client"));
    let addr = args.get(2).cloned().unwrap_or("127.0.0.1:6666".into());

    // Layout from the original ini (GBK); fall back to defaults if missing.
    let ini = read_bytes(&root, "Ui/ui3/登陆.ini")
        .map(|b| encoding_gbk(&b))
        .unwrap_or_default();
    let layout = Layout {
        account: ini_rect(&ini, "Account"),
        password: ini_rect(&ini, "Password"),
        login: ini_rect(&ini, "Login"),
        cancel: ini_rect(&ini, "Cancel"),
    };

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
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "JX Online".into(),
                resolution: (W as u32, H as u32).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::WHITE))
        .insert_resource(layout)
        .insert_resource(form)
        .insert_resource(Net { tx: cmd_tx, rx: Mutex::new(rep_rx) })
        .insert_resource(Root(root))
        .add_systems(Startup, setup)
        .add_systems(Update, (typing, clicks, network, refresh, autologin, shot))
        .run();
}

#[derive(Resource)]
struct Root(PathBuf);

fn encoding_gbk(b: &[u8]) -> String {
    jx_data::decode_gbk(b)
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
                    if l.starts_with("ok") || l.starts_with("fail") {
                        let _ = replies.send(l.to_string());
                        break;
                    }
                }
            }
        }
    }
}

fn world(x: f32, y: f32, w: f32, h: f32) -> Vec3 {
    Vec3::new(x + w / 2.0 - W / 2.0, H / 2.0 - (y + h / 2.0), 0.0)
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, root: Res<Root>, l: Res<Layout>) {
    commands.spawn(Camera2d);
    let path = "Spr/Ui3/登入界面/登入-登入-填账号2.spr";
    if let Some(spr) = read_bytes(&root.0, path).and_then(|b| jx_spr::decode(&b).map_err(|e| warn!("{path}: {e}")).ok()) {
        if let Some(rgba) = spr.frames.first() {
            let img = Image::new(
                Extent3d { width: spr.width as u32, height: spr.height as u32, depth_or_array_layers: 1 },
                TextureDimension::D2,
                rgba.clone(),
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            );
            commands.spawn((
                Sprite::from_image(images.add(img)),
                Transform::from_xyz(0.0, 0.0, -1.0),
            ));
        }
    }
    let text = |s: &str, size: f32, c: Color, r: Rect4, label: Label| {
        (
            Text2d::new(s),
            TextFont { font_size: FontSize::Px(size), ..default() },
            TextColor(c),
            bevy::sprite::Anchor::CENTER_LEFT,
            Transform::from_xyz(r.x - W / 2.0 + 3.0, H / 2.0 - (r.y + r.h / 2.0), 1.0),
            label,
        )
    };
    let dark = Color::srgb_u8(22, 15, 9);
    commands.spawn(text("", 14.0, dark, l.account, Label::Account));
    commands.spawn(text("", 14.0, dark, l.password, Label::Password));
    commands.spawn(text("", 14.0, dark, l.account, Label::Caret));
    let st = Rect4 { x: 261.0, y: 365.0, w: 280.0, h: 20.0 };
    commands.spawn(text("", 14.0, Color::srgb(0.6, 0.0, 0.0), st, Label::Status));
    let _ = world;
}

fn typing(mut ev: MessageReader<KeyboardInput>, mut f: ResMut<Form>, net: Res<Net>) {
    for e in ev.read() {
        if !e.state.is_pressed() || f.in_game {
            continue;
        }
        match &e.logical_key {
            Key::Tab => f.focus_pass = !f.focus_pass,
            Key::Backspace => {
                let focus = f.focus_pass;
                if focus { f.password.pop(); } else { f.account.pop(); }
            }
            Key::Enter => submit(&mut f, &net),
            _ => {
                if let Some(t) = &e.text {
                    for ch in t.chars().filter(|c| !c.is_control()) {
                        let focus = f.focus_pass;
                        let s = if focus { &mut f.password } else { &mut f.account };
                        if s.len() < 80 { s.push(ch); }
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

fn inside(r: Rect4, p: Vec2) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

fn clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    l: Res<Layout>,
    mut f: ResMut<Form>,
    net: Res<Net>,
) {
    if !mouse.just_pressed(MouseButton::Left) || f.in_game {
        return;
    }
    let Some(p) = win.iter().next().and_then(|w| w.cursor_position()) else { return };
    if inside(l.account, p) { f.focus_pass = false }
    else if inside(l.password, p) { f.focus_pass = true }
    else if inside(l.login, p) { submit(&mut f, &net) }
    else if inside(l.cancel, p) { f.account.clear(); f.password.clear(); f.status.clear(); }
}

fn network(net: Res<Net>, mut f: ResMut<Form>) {
    let rx = net.rx.lock().unwrap();
    while let Ok(msg) = rx.try_recv() {
        info!("server: {msg}");
        if msg.starts_with("ok") && !f.in_game && msg.split_whitespace().count() <= 2 {
            // login ok -> enter with role name = capitalised account
            let mut role = f.account.clone();
            if let Some(c) = role.get_mut(0..1) { c.make_ascii_uppercase(); }
            f.status = format!("login {msg}, entering as {role}...");
            let _ = net.tx.send(format!("enter {role}"));
        } else if msg.starts_with("ok") {
            f.in_game = true;
            f.status = format!("in game: {msg}");
        } else {
            f.status = msg;
        }
    }
}

fn refresh(f: Res<Form>, mut q: Query<(&Label, &mut Text2d, &mut Visibility)>, time: Res<Time>) {
    let blink = (time.elapsed_secs() * 2.0) as u32 % 2 == 0;
    for (l, mut t, mut v) in &mut q {
        *v = if f.in_game && !matches!(l, Label::Status) { Visibility::Hidden } else { Visibility::Inherited };
        t.0 = match l {
            Label::Account => f.account.clone(),
            Label::Password => "*".repeat(f.password.chars().count()),
            Label::Status => f.status.clone(),
            Label::Caret => String::new(),
        };
        let _ = blink;
    }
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

fn shot(mut commands: Commands, mut f: ResMut<Form>, mut exit: MessageWriter<AppExit>) {
    let Ok(path) = std::env::var("JX_SHOT") else { return };
    if f.shot_at.is_none() && (f.in_game || (f.auto.is_none() && f.frame > 60 && std::env::var("JX_AUTOLOGIN").is_err())) {
        f.shot_at = Some(f.frame + 20);
    }
    if f.shot_at == Some(f.frame) {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if f.shot_at.is_some_and(|s| f.frame > s + 30) {
        exit.write(AppExit::Success);
    }
}
