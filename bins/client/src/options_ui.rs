//! The options window (original `KUiOptions`, `Ui/Ui3/UiOptions.ini`).
//!
//! It opens from the start menu and from the in-game Esc menu, and closes back to them.
//! The music and sound sliders are the original ones. The two rows of check boxes, which hold
//! weather and light switches in the original, choose full screen or a window, and the window
//! size. The shortcut set cycles between `Mặc định` and `Kết hợp`; brightness stays dimmed.

use bevy::prelude::*;
use bevy::window::{Monitor, WindowMode};

use crate::audio::{Audio, UiSound};
use crate::bitmap_font::{Align, BitmapText};
use crate::files::Files;
use crate::options::{self, Options, PendingSize, WindowQuery};
use crate::ui::{load_spr_frames, parse_ini, Rect4, Section};
use crate::ui_manager::UiLayer;

/// Volume change of the "-" and "+" beside a slider (`PageSize`).
const VOLUME_STEP: i32 = 10;
/// A chosen size is applied after a pause, so the arrows stay under the mouse while the
/// player steps through the list.
const SIZE_DELAY: f32 = 0.7;

/// Inside of a row in the panel picture, and its colour.
const ROW_X: f32 = 5.0;
const ROW_W: f32 = 195.0;
const ROW_H: f32 = 21.0;
const BRIGHTNESS_ROW: f32 = 43.0;
const SIZE_ROW: f32 = 189.0;
const ROW_COLOR: Color = Color::srgb_u8(38, 37, 32);
const DIM: Color = Color::srgba(0.12, 0.12, 0.1, 0.7);

const SIZE_PREV: Rect4 = Rect4 { x: 80.0, y: 191.0, w: 18.0, h: 17.0 };
const SIZE_NEXT: Rect4 = Rect4 { x: 178.0, y: 191.0, w: 18.0, h: 17.0 };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Volume {
    Music,
    Sound,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Control {
    Slider(Volume),
    Less(Volume),
    More(Volume),
    ShortcutSet,
    FullScreen,
    Windowed,
    SizePrev,
    SizeNext,
    Close,
}

/// A horizontal scroll bar. `from` and `to` are the knob centres at 0 and 100.
#[derive(Clone, Copy, Default)]
struct Slider {
    bar: Rect4,
    from: f32,
    to: f32,
}

impl Slider {
    fn value_at(&self, x: f32) -> u8 {
        let v = (x - self.bar.x - self.from) / (self.to - self.from).max(1.0);
        (v.clamp(0.0, 1.0) * 100.0).round() as u8
    }

    fn knob_center(&self, value: u8) -> f32 {
        self.bar.x + self.from + (self.to - self.from) * value as f32 / 100.0
    }
}

/// Positions inside the panel.
#[derive(Clone, Copy, Default)]
struct Places {
    panel: Vec2,
    music: Slider,
    sound: Slider,
    shortcut: Rect4,
    shortcut_color: (Color, Color),
    shortcut_over: (Color, Color),
    /// Check box pictures and their labels, left and right.
    boxes: [Rect4; 2],
    labels: [Rect4; 2],
    close: Rect4,
}

impl Places {
    fn read(sections: &[Section]) -> Self {
        let sec = |name: &str| sections.iter().find(|s| s.name.eq_ignore_ascii_case(name));
        let rect = |name: &str| sec(name).map(Section::rect).unwrap_or_default();
        let slider = |name: &str| {
            let num = |k: &str| sec(name).and_then(|s| s.num(k)).unwrap_or(0.0);
            Slider { bar: rect(name), from: num("SlideBegin"), to: num("SlideEnd") }
        };
        let sc = sec("ShortcutSet");
        let shortcut = sc
            .map(Section::rect)
            .filter(|r| r.w > 0.0 && r.h > 0.0)
            .unwrap_or(Rect4 { x: 77.0, y: 134.0, w: 105.0, h: 13.0 });
        let color_or = |k: &str, fb: Color| sc.and_then(|s| s.color(k)).unwrap_or(fb);
        let shortcut_color = (
            color_or("Color", Color::srgb_u8(218, 255, 165)),
            color_or("BorderColor", Color::srgb_u8(23, 68, 0)),
        );
        let shortcut_over = (
            color_or("OverColor", Color::srgb_u8(255, 253, 122)),
            color_or("OverBorderColor", Color::srgb_u8(255, 0, 0)),
        );
        let gap = sec("ToggleBtn").and_then(|s| s.num("Interval")).unwrap_or(0.0);
        let pair = |r: Rect4| [r, Rect4 { x: r.x + gap, ..r }];
        let main = rect("Main");
        Self {
            panel: Vec2::new(main.w, main.h),
            music: slider("Music"),
            sound: slider("Sound"),
            shortcut,
            shortcut_color,
            shortcut_over,
            boxes: pair(rect("ToggleStatus")),
            labels: pair(rect("ToggleBtn")),
            close: rect("CloseBtn"),
        }
    }

    fn slider(&self, v: Volume) -> Slider {
        match v {
            Volume::Music => self.music,
            Volume::Sound => self.sound,
        }
    }

    fn control_at(&self, p: Vec2, fullscreen: bool) -> Option<Control> {
        for v in [Volume::Music, Volume::Sound] {
            let bar = self.slider(v).bar;
            // The "-" and "+" are part of the panel picture, beside the bar.
            let side = |x: f32| Rect4 { x, w: 14.0, ..bar };
            if bar.contains(p) {
                return Some(Control::Slider(v));
            } else if side(bar.x - 15.0).contains(p) {
                return Some(Control::Less(v));
            } else if side(bar.x + bar.w + 1.0).contains(p) {
                return Some(Control::More(v));
            }
        }
        if self.shortcut.contains(p) {
            return Some(Control::ShortcutSet);
        }
        for (i, c) in [Control::FullScreen, Control::Windowed].into_iter().enumerate() {
            if self.boxes[i].contains(p) || self.labels[i].contains(p) {
                return Some(c);
            }
        }
        [(SIZE_PREV, Control::SizePrev), (SIZE_NEXT, Control::SizeNext)]
            .into_iter()
            .filter(|_| !fullscreen)
            .chain([(self.close, Control::Close)])
            .find_map(|(r, c)| r.contains(p).then_some(c))
    }
}

#[derive(Resource, Default)]
pub struct OptionsUi {
    pub open: bool,
    places: Places,
    hovered: Option<Control>,
    pressed: Option<Control>,
    /// Chosen size that is not applied yet, and the time left.
    chosen: Option<((u32, u32), f32)>,
}

#[derive(Component)]
pub struct OptionsRoot;

#[derive(Component)]
pub struct OptionsPanel;

#[derive(Component)]
pub enum Part {
    Knob(Volume),
    ShortcutSet,
    /// 0 is full screen, 1 is a window.
    Box(usize, Vec<Handle<Image>>),
    Size,
    SizeDim,
    Close(Vec<Handle<Image>>),
}

/// Mouse and Esc while the window is open. It runs before the screens below it and takes the
/// clicks and the Esc key away from them.
pub fn update_options(
    time: Res<Time>,
    audio: Res<Audio>,
    mut ui: ResMut<OptionsUi>,
    mut opts: ResMut<Options>,
    mut pending: ResMut<PendingSize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut windows: WindowQuery,
    monitors: Query<&Monitor>,
    panel: Query<(&ComputedNode, &UiGlobalTransform), With<OptionsPanel>>,
) {
    if !ui.open {
        return;
    }
    let Ok((mut window, on_monitor)) = windows.single_mut() else { return };
    let before = opts.clone();
    let fullscreen = window.mode != WindowMode::Windowed;

    let cursor = window.physical_cursor_position().zip(panel.iter().next()).map(|(pt, (node, tf))| {
        let size = node.size.max(Vec2::ONE);
        (pt - tf.translation + size / 2.0) / size * ui.places.panel
    });
    ui.hovered = cursor.and_then(|p| ui.places.control_at(p, fullscreen));

    let mut clicked = None;
    if mouse.just_pressed(MouseButton::Left) {
        ui.pressed = ui.hovered;
    }
    if mouse.just_released(MouseButton::Left) {
        clicked = ui.pressed.take().filter(|c| ui.hovered == Some(*c));
    }
    if let (Some(Control::Slider(v)), Some(p)) = (ui.pressed, cursor) {
        let value = ui.places.slider(v).value_at(p.x);
        *volume_mut(&mut opts, v) = value;
    }

    let mut close = keys.just_pressed(KeyCode::Escape);
    match clicked {
        Some(Control::Less(v)) => step_volume(&mut opts, v, -VOLUME_STEP),
        Some(Control::More(v)) => step_volume(&mut opts, v, VOLUME_STEP),
        Some(Control::ShortcutSet) => {
            opts.shortcut_set = opts.shortcut_set.step(true);
        }
        Some(Control::FullScreen) if !fullscreen => {
            ui.chosen = None;
            pending.cancel();
            opts.fullscreen = true;
            window.mode = options::window_mode(true);
        }
        Some(Control::Windowed) if fullscreen => {
            opts.fullscreen = false;
            window.mode = options::window_mode(false);
            pending.ask(opts.size);
        }
        Some(c @ (Control::SizePrev | Control::SizeNext)) => {
            let now = ui.chosen.map_or(options::window_size(&window), |c| c.0);
            let max = options::monitor_size(on_monitor, &monitors);
            let next = options::step_size(now, c == Control::SizeNext, max);
            // At the end of the list a click still restarts the pause.
            if let Some(size) = next.or(ui.chosen.map(|c| c.0)) {
                ui.chosen = Some((size, SIZE_DELAY));
            }
        }
        Some(Control::Close) => close = true,
        _ => {}
    }
    if clicked.is_some() {
        audio.play_ui(UiSound::WndOpenClose);
    }

    if let Some((size, left)) = ui.chosen.as_mut() {
        *left -= time.delta_secs();
        if *left <= 0.0 || close {
            (opts.fullscreen, opts.size) = (false, *size);
            pending.ask(*size);
            ui.chosen = None;
        }
    }

    if (opts.music, opts.sound) != (before.music, before.sound) {
        audio.set_levels(opts.music, opts.sound);
    }
    if close {
        if clicked.is_none() {
            audio.play_ui(UiSound::WndOpenClose);
        }
        ui.open = false;
        (ui.hovered, ui.pressed) = (None, None);
    }
    // The file is written when the window closes, a display choice is made, or the shortcut set changes.
    let setting_changed = (opts.fullscreen, opts.size, opts.shortcut_set)
        != (before.fullscreen, before.size, before.shortcut_set);
    if close || setting_changed {
        opts.save();
    }

    keys.clear_just_pressed(KeyCode::Escape);
    mouse.clear_just_pressed(MouseButton::Left);
    mouse.clear_just_released(MouseButton::Left);
}

fn volume_mut(opts: &mut Options, v: Volume) -> &mut u8 {
    match v {
        Volume::Music => &mut opts.music,
        Volume::Sound => &mut opts.sound,
    }
}

fn step_volume(opts: &mut Options, v: Volume, step: i32) {
    let value = volume_mut(opts, v);
    *value = (*value as i32 + step).clamp(0, 100) as u8;
}

fn node_at(r: Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.x),
        top: Val::Px(r.y),
        width: Val::Px(r.w),
        height: Val::Px(r.h),
        ..default()
    }
}

/// Build the window when it opens and remove it when it closes.
pub fn sync_options_window(
    mut commands: Commands,
    mut ui: ResMut<OptionsUi>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<OptionsRoot>>,
) {
    if ui.open != roots.is_empty() {
        return;
    }
    if !ui.open {
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    }
    let sections = parse_ini(&files.text(r"\Ui\ui3\UiOptions.ini").unwrap_or_default());
    let mut art = |name: &str| {
        let path = sections.iter().find(|s| s.name == name).and_then(|s| s.str("Image")).unwrap_or_default();
        load_spr_frames(&files, &mut images, path)
    };
    ui.places = Places::read(&sections);
    let at = ui.places;
    let Some(back) = art("Main").into_iter().next() else {
        warn!("no picture for the options window");
        ui.open = false;
        return;
    };
    let (knob, checks, close) = (art("Music_Btn"), art("ToggleStatus"), art("CloseBtn"));

    let label = |text: &str, align: Align| BitmapText {
        text: text.into(),
        color: Color::srgb_u8(254, 255, 195),
        align,
        ..default()
    };
    let row = |y: f32| Rect4 { x: ROW_X, y, w: ROW_W, h: ROW_H };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(UiLayer::MODAL_OPTIONS),
            OptionsRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node { width: Val::Px(at.panel.x), height: Val::Px(at.panel.y), flex_shrink: 0.0, ..default() },
                ImageNode::new(back),
                OptionsPanel,
            ))
            .with_children(|p| {
                for v in [Volume::Music, Volume::Sound] {
                    if let Some(h) = knob.first() {
                        let bar = at.slider(v).bar;
                        // `sync_options_parts` sets the horizontal place; 27 is the knob width.
                        p.spawn((node_at(Rect4 { w: 27.0, ..bar }), ImageNode::new(h.clone()), Part::Knob(v)));
                    }
                }
                for (i, text) in ["Toàn màn hình", "Cửa sổ"].into_iter().enumerate() {
                    p.spawn((node_at(at.labels[i]), label(text, Align::Left)));
                    if let Some(h) = checks.first() {
                        let r = Rect4 { w: 12.0, h: 12.0, ..at.boxes[i] };
                        p.spawn((node_at(r), ImageNode::new(h.clone()), Part::Box(i, checks.clone())));
                    }
                }
                // Cover the two check boxes that are part of the panel picture.
                p.spawn((node_at(row(SIZE_ROW)), BackgroundColor(ROW_COLOR)));
                let text_y = SIZE_PREV.y + 2.0;
                let name = Rect4 { x: at.labels[0].x, y: text_y, w: 72.0, h: 13.0 };
                p.spawn((node_at(name), label("Độ phân giải", Align::Left)));
                for (r, text) in [(SIZE_PREV, "<"), (SIZE_NEXT, ">")] {
                    p.spawn((node_at(Rect4 { y: text_y, h: 13.0, ..r }), label(text, Align::Center)));
                }
                let value = Rect4 { x: SIZE_PREV.x + SIZE_PREV.w, y: text_y, w: 80.0, h: 13.0 };
                p.spawn((node_at(value), label("", Align::Center), Part::Size));

                p.spawn((node_at(row(SIZE_ROW)), BackgroundColor(DIM), Part::SizeDim));
                p.spawn((node_at(row(BRIGHTNESS_ROW)), BackgroundColor(DIM)));
                p.spawn((
                    node_at(at.shortcut),
                    BitmapText {
                        size: 13,
                        color: at.shortcut_color.0,
                        border: at.shortcut_color.1,
                        align: Align::Center,
                        ..default()
                    },
                    Part::ShortcutSet,
                ));
                if let Some(h) = close.first() {
                    p.spawn((node_at(at.close), ImageNode::new(h.clone()), Part::Close(close.clone())));
                }
            });
        });
}

pub fn sync_options_parts(
    ui: Res<OptionsUi>,
    opts: Res<Options>,
    windows: WindowQuery,
    mut parts: Query<(&Part, &mut Node, Option<&mut ImageNode>, Option<&mut BitmapText>, Option<&mut BackgroundColor>)>,
) {
    if !ui.open {
        return;
    }
    let Ok((window, _)) = windows.single() else { return };
    let fullscreen = window.mode != WindowMode::Windowed;
    for (part, mut node, image, text, back) in &mut parts {
        let picture = match part {
            Part::Knob(v) => {
                let value = if *v == Volume::Music { opts.music } else { opts.sound };
                let left = Val::Px((ui.places.slider(*v).knob_center(value) - 13.5).round());
                if node.left != left {
                    node.left = left;
                }
                None
            }
            Part::ShortcutSet => {
                if let Some(mut t) = text {
                    let want = opts.shortcut_set.label();
                    let (color, border) = if ui.hovered == Some(Control::ShortcutSet) {
                        ui.places.shortcut_over
                    } else {
                        ui.places.shortcut_color
                    };
                    if t.text != want || t.color != color || t.border != border {
                        t.text = want.into();
                        t.color = color;
                        t.border = border;
                    }
                }
                None
            }
            Part::Box(i, frames) => frames.get(((*i == 0) == fullscreen) as usize),
            Part::Size => {
                // The real size when nothing is chosen: a window manager may refuse a size.
                let (w, h) = ui.chosen.map_or(options::window_size(window), |c| c.0);
                let shown = format!("{w} x {h}");
                if let Some(mut t) = text {
                    if t.text != shown {
                        t.text = shown;
                    }
                }
                None
            }
            Part::SizeDim => {
                let want = BackgroundColor(if fullscreen { DIM } else { Color::NONE });
                if let Some(mut b) = back {
                    if *b != want {
                        *b = want;
                    }
                }
                None
            }
            Part::Close(frames) => {
                let on = ui.hovered == Some(Control::Close);
                let held = ui.pressed == Some(Control::Close);
                frames.get(if on && held { 1 } else if on { 2 } else { 0 })
            }
        };
        if let (Some(h), Some(mut img)) = (picture, image) {
            if img.image != *h {
                img.image = h.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places() -> Option<Places> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/client/ui/ui3/uioptions.ini");
        let text = std::fs::read_to_string(path).ok()?;
        Some(Places::read(&parse_ini(&text)))
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_file_gives_every_control_a_place() {
        let Some(at) = places() else { return };
        let hit = |x: f32, y: f32, full: bool| at.control_at(Vec2::new(x, y), full);
        assert_eq!(hit(130.0, 82.0, false), Some(Control::Slider(Volume::Music)));
        assert_eq!(hit(83.0, 82.0, false), Some(Control::Less(Volume::Music)));
        assert_eq!(hit(189.0, 111.0, false), Some(Control::More(Volume::Sound)));
        assert_eq!(hit(94.0, 170.0, false), Some(Control::FullScreen));
        assert_eq!(hit(120.0, 170.0, true), Some(Control::Windowed));
        assert_eq!(hit(100.0, 232.0, true), Some(Control::Close));
        // Brightness stays locked; ShortcutSet is active and cycles presets.
        assert_eq!(hit(130.0, 53.0, false), None);
        assert_eq!(hit(130.0, 140.0, false), Some(Control::ShortcutSet));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_size_can_only_be_changed_in_a_window() {
        let Some(at) = places() else { return };
        let next = Vec2::new(187.0, 199.0);
        assert_eq!(at.control_at(next, false), Some(Control::SizeNext));
        assert_eq!(at.control_at(next, true), None);
    }

    #[test]
    fn a_slider_value_and_its_knob_agree() {
        let s = Slider { bar: Rect4 { x: 91.0, y: 0.0, w: 91.0, h: 13.0 }, from: 14.0, to: 77.0 };
        for v in [0, 1, 50, 99, 100] {
            assert_eq!(s.value_at(s.knob_center(v)), v);
        }
        assert_eq!((s.value_at(0.0), s.value_at(500.0)), (0, 100));
    }
}
