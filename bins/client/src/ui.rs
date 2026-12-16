//! Generic loader for the original UI `.ini` files (`Ui/ui3/*.ini`).
//! Each section is an element: Left/Top/Width/Height, Image=*.spr, and for
//! buttons Up/Down/Over frame numbers (CheckBox=1 toggles).

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::files::{full_frame_image, Files};

pub const W: f32 = 800.0;
pub const H: f32 = 600.0;

#[derive(Clone, Copy, Default, Debug)]
pub struct Rect4 {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect4 {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
    /// Top-left of this rect in Bevy world space (window centred on origin).
    pub fn top_left(&self) -> Vec3 {
        Vec3::new(self.x - W / 2.0, H / 2.0 - self.y, 0.0)
    }
}

pub struct Section {
    pub name: String,
    pub keys: HashMap<String, String>,
}

impl Section {
    pub fn num(&self, k: &str) -> Option<f32> {
        self.keys.get(&k.to_ascii_lowercase())?.split(',').next()?.trim().parse().ok()
    }
    pub fn str(&self, k: &str) -> Option<&str> {
        self.keys.get(&k.to_ascii_lowercase()).map(|s| s.as_str())
    }
    pub fn rect(&self) -> Rect4 {
        Rect4 {
            x: self.num("left").unwrap_or(0.0),
            y: self.num("top").unwrap_or(0.0),
            w: self.num("width").unwrap_or(0.0),
            h: self.num("height").unwrap_or(0.0),
        }
    }
    pub fn color(&self, k: &str) -> Option<Color> {
        let v: Vec<u8> = self.str(k)?.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        (v.len() >= 3).then(|| Color::srgb_u8(v[0], v[1], v[2]))
    }
}

pub fn parse_ini(text: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(n) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Section { name: n.to_string(), keys: HashMap::new() });
        } else if let (Some((k, v)), Some(s)) = (line.split_once('='), out.last_mut()) {
            s.keys.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    out
}

/// Marks everything created for the login screen so it can be torn down.
#[derive(Component)]
pub struct LoginUi;

#[derive(Component)]
pub struct Widget {
    pub name: String,
    pub rect: Rect4,
    pub frames: Vec<Handle<Image>>,
    pub up: usize,
    pub down: usize,
    pub over: usize,
    pub checkbox: bool,
    pub checked: bool,
    pub was_hot: bool,
}

/// Load a single frame of a `.spr` file as a Bevy `Handle<Image>` for `ImageNode`.
pub fn load_spr_frame(
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
    frame: usize,
) -> Option<Handle<Image>> {
    let spr = files.spr(vpath)?;
    let img = full_frame_image(&spr, frame)?;
    Some(images.add(img))
}

/// Load all frames of a `.spr` file as Bevy `Handle<Image>`s.
#[allow(dead_code)]
pub fn load_spr_frames(
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
) -> Vec<Handle<Image>> {
    let Some(spr) = files.spr(vpath) else {
        return Vec::new();
    };
    (0..spr.frames.len())
        .filter_map(|f| full_frame_image(&spr, f))
        .map(|im| images.add(im))
        .collect()
}

/// Load a cropped sub-rectangle `(x, y, w, h)` of a `.spr` frame as a Bevy `Handle<Image>`.
pub fn load_spr_crop(
    files: &Files,
    images: &mut Assets<Image>,
    vpath: &str,
    frame: usize,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
) -> Option<Handle<Image>> {
    let spr = files.spr(vpath)?;
    let full = full_frame_image(&spr, frame)?;
    let full_w = full.width();
    let full_h = full.height();
    let src = full.data.as_ref()?;
    if x + w > full_w || y + h > full_h || w == 0 || h == 0 {
        return None;
    }
    let mut dst = Vec::with_capacity((w * h * 4) as usize);
    for row in y..(y + h) {
        let start = ((row * full_w + x) * 4) as usize;
        let end = start + (w * 4) as usize;
        dst.extend_from_slice(&src[start..end]);
    }
    let cropped = Image::new(
        bevy::render::render_resource::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        dst,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    );
    Some(images.add(cropped))
}

/// Spawn every `Image=` element of a UI ini. Returns the parsed sections so the
/// caller can pick up text fields (`Account`, `Password`) by name.
pub fn spawn_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    ini_path: &str,
) -> Vec<Section> {
    let Some(text) = files.text(ini_path) else {
        warn!("missing UI ini {ini_path}");
        return Vec::new();
    };
    let sections = parse_ini(&text);
    for (i, s) in sections.iter().enumerate() {
        let Some(img) = s.str("image") else { continue };
        let Some(spr) = files.spr(img) else { continue };
        let rect = s.rect();
        let (w, h) = (spr.width as f32, spr.height as f32);
        // Elements whose Width/Height is absent use the sprite size.
        let rect = Rect4 { w: if rect.w > 0.0 { rect.w } else { w }, h: if rect.h > 0.0 { rect.h } else { h }, ..rect };
        let frames: Vec<Handle<Image>> =
            (0..spr.frames.len()).filter_map(|f| full_frame_image(&spr, f)).map(|im| images.add(im)).collect();
        let Some(first) = frames.first().cloned() else { continue };
        let is_main = s.name.eq_ignore_ascii_case("main");
        let mut pos = rect.top_left();
        pos.z = i as f32 * 0.01;
        let sprite = Sprite::from_image(first);
        let mut e = commands.spawn((sprite, Anchor::TOP_LEFT, Transform::from_translation(pos), LoginUi));
        if !is_main && frames.len() > 1 {
            e.insert(Widget {
                name: s.name.clone(),
                rect,
                frames,
                up: s.num("up").unwrap_or(0.0) as usize,
                down: s.num("down").unwrap_or(1.0) as usize,
                over: s.num("over").unwrap_or(2.0) as usize,
                checkbox: s.num("checkbox").unwrap_or(0.0) > 0.0,
                checked: false,
                was_hot: false,
            });
        }
    }
    sections
}

/// Map cursor position into the centred 800x600 UI coordinate space.
pub fn ui_cursor(win: &Window) -> Option<Vec2> {
    let p = win.cursor_position()?;
    // Camera uses FixedVertical(600) so the 800x600 logical UI space is centered and
    // scaled uniformly by window_height / 600 regardless of FullHD/retina window size.
    let scale = (win.height() / H).max(0.01);
    Some(Vec2::new(
        (p.x - win.width() / 2.0) / scale + W / 2.0,
        (p.y - win.height() / 2.0) / scale + H / 2.0,
    ))
}

#[derive(Resource, Default)]
pub struct Clicked(pub Option<String>);

pub fn buttons(
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    mut q: Query<(&mut Widget, &mut Sprite)>,
    mut clicked: ResMut<Clicked>,
    audio: Res<crate::audio::Audio>,
) {
    let cursor = win.iter().next().and_then(ui_cursor);
    let pressed = mouse.pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left);
    for (mut w, mut sprite) in &mut q {
        let hot = cursor.is_some_and(|p| w.rect.contains(p));
        if hot && !w.was_hot {
            audio.play_ui(crate::audio::UiSound::OverOutgameBtn);
        }
        w.was_hot = hot;
        if hot && released {
            if w.checkbox {
                w.checked = !w.checked;
            }
            audio.play_ui(crate::audio::UiSound::WndOpenClose);
            clicked.0 = Some(w.name.clone());
        }
        let f = if w.checkbox {
            if w.checked { w.down } else { w.up }
        } else if hot && pressed {
            w.down
        } else if hot {
            w.over
        } else {
            w.up
        };
        if let Some(h) = w.frames.get(f) {
            if sprite.image != *h {
                sprite.image = h.clone();
            }
        }
    }
}
