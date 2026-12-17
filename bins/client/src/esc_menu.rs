//! In-game Esc system menu (original `KUiESCDlg`, `ESC打开的界面.ini`).
//!
//! Esc opens the menu when no other window is left to close (see
//! `ui_manager::handle_escape_key`). Only the two working buttons of the original
//! are kept: "Thoát game" returns to the login screen, "Trở lại game" closes the menu.
//!
//! The look follows the original: the `系统2.spr` frame cropped to two slots, and the
//! original stone button sprites with their baked Chinese text painted out at load time,
//! with the Vietnamese label drawn on top.

use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::files::{full_frame_image, Files};
use crate::ui_manager::{UiLayer, UiPointerState, UiSurface, UiSurfaceKind};
use crate::Form;

/// Original pixels (800x600 UI) scaled like the top HUD bar.
const SCALE: f32 = 1.24;
const FRAME_SPR: &str = r"\Spr\Ui3\系统\系统2.spr";
/// `[Main]` is 214x144 with four 28px slots; two slots end at row 68.
const FRAME_W: u32 = 214;
const FRAME_H: u32 = 68;
const BTN_W: f32 = 212.0;
const BTN_H: f32 = 28.0;
/// Rect inside the button sprite that holds the four teal tiles with Chinese text.
/// The medallions at both ends stay.
const LABEL_X: (usize, usize) = (36, 177);
const LABEL_Y: (usize, usize) = (1, 27);
/// Button frames from the ini: Up=0, Down=1, Over=2.
const FRAME_UP: usize = 0;
const FRAME_DOWN: usize = 1;
const FRAME_OVER: usize = 2;
const TEXT_INK: Color = Color::srgb_u8(24, 18, 10);

#[derive(Resource, Default)]
pub struct EscMenuState {
    pub open: bool,
    /// Set by the "Thoát game" button; consumed by `return_to_login` in `main.rs`.
    pub exit_requested: bool,
    hovered: Option<EscMenuBtn>,
}

#[derive(Component)]
pub struct EscMenuOverlay;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EscMenuBtn {
    ExitGame,
    BackToGame,
}

impl EscMenuBtn {
    fn label(self) -> &'static str {
        match self {
            EscMenuBtn::ExitGame => "Thoát game",
            EscMenuBtn::BackToGame => "Trở lại game",
        }
    }
    /// Section in `ESC打开的界面.ini`: `[ExitGame]` and `[ContiumeGame]`.
    fn sprite(self) -> &'static str {
        match self {
            EscMenuBtn::ExitGame => r"\Spr\Ui3\系统\系统－退出.spr",
            EscMenuBtn::BackToGame => r"\Spr\Ui3\系统\系统－返回.spr",
        }
    }
    /// `Top=` of the slot the button uses (first and second slot).
    fn top(self) -> f32 {
        match self {
            EscMenuBtn::ExitGame => 1.0,
            EscMenuBtn::BackToGame => 39.0,
        }
    }
}

/// Button frames (Up/Down/Over) for one button.
#[derive(Component)]
pub struct EscBtnFrames(Vec<Handle<Image>>);

/// Load every frame of an original button sprite and paint out its baked text:
/// inside the label rect, pixels of the teal tiles and the ink (and a 2px border round
/// them) are replaced, per row, by a blend of the nearest stone pixels left and right.
fn load_blank_button(files: &Files, images: &mut Assets<Image>, vpath: &str) -> Vec<Handle<Image>> {
    let Some(spr) = files.spr(vpath) else {
        warn!("missing Esc menu sprite {vpath}");
        return Vec::new();
    };
    (0..spr.frames.len())
        .filter_map(|f| full_frame_image(&spr, f))
        .map(|mut img| {
            let w = img.width() as usize;
            let h = img.height() as usize;
            if let Some(px) = img.data.as_mut() {
                paint_out_label(px, w, h);
            }
            images.add(img)
        })
        .collect()
}

fn paint_out_label(px: &mut [u8], w: usize, h: usize) {
    let (x0, x1) = (LABEL_X.0.min(w), LABEL_X.1.min(w));
    let (y0, y1) = (LABEL_Y.0.min(h), LABEL_Y.1.min(h));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let rgb = |px: &[u8], i: usize| (px[i * 4] as i32, px[i * 4 + 1] as i32, px[i * 4 + 2] as i32);

    let mut ink = vec![false; w * h];
    for y in y0..y1 {
        for x in x0..x1 {
            let (r, g, b) = rgb(px, y * w + x);
            let lum = (r + g + b) / 3;
            let teal = g - r > 12 && b - r > 8;
            ink[y * w + x] = lum < 95 || lum > 165 || teal;
        }
    }
    let mut mask = vec![false; w * h];
    for y in y0..y1 {
        for x in x0..x1 {
            if !ink[y * w + x] {
                continue;
            }
            for yy in y.saturating_sub(2).max(y0)..(y + 3).min(y1) {
                for xx in x.saturating_sub(2).max(x0)..(x + 3).min(x1) {
                    mask[yy * w + xx] = true;
                }
            }
        }
    }
    for y in y0..y1 {
        let mut x = x0;
        while x < x1 {
            if !mask[y * w + x] {
                x += 1;
                continue;
            }
            let start = x;
            while x < x1 && mask[y * w + x] {
                x += 1;
            }
            let left = (start > x0).then(|| start - 1);
            let right = (x < x1).then_some(x);
            for k in start..x {
                for ch in 0..3 {
                    let v = match (left, right) {
                        (Some(l), Some(r)) => {
                            let t = (k - l) as f32 / (r - l) as f32;
                            px[(y * w + l) * 4 + ch] as f32 * (1.0 - t) + px[(y * w + r) * 4 + ch] as f32 * t
                        }
                        (Some(l), None) => px[(y * w + l) * 4 + ch] as f32,
                        (None, Some(r)) => px[(y * w + r) * 4 + ch] as f32,
                        (None, None) => 128.0,
                    };
                    px[(y * w + k) * 4 + ch] = v as u8;
                }
            }
        }
    }
}

pub fn spawn_esc_menu(commands: &mut Commands, files: &Files, images: &mut Assets<Image>, font: Handle<Font>) {
    let frame = crate::ui::load_spr_crop(files, images, FRAME_SPR, 0, 0, 0, FRAME_W, FRAME_H);
    let buttons: Vec<(EscMenuBtn, Vec<Handle<Image>>)> = [EscMenuBtn::ExitGame, EscMenuBtn::BackToGame]
        .into_iter()
        .map(|b| (b, load_blank_button(files, images, b.sprite())))
        .collect();

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            GlobalZIndex(UiLayer::MODAL_ESC),
            UiSurface::new(UiSurfaceKind::EscMenu, UiLayer::MODAL_ESC),
            EscMenuOverlay,
        ))
        .with_children(|root| {
            let mut panel = root.spawn(Node {
                width: Val::Px(FRAME_W as f32 * SCALE),
                height: Val::Px(FRAME_H as f32 * SCALE),
                ..default()
            });
            if let Some(img) = frame {
                panel.insert(ImageNode::new(img));
            } else {
                panel.insert(BackgroundColor(Color::BLACK));
            }
            panel.with_children(|panel| {
                for (btn, frames) in buttons {
                    let mut b = panel.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(1.0 * SCALE),
                            top: Val::Px(btn.top() * SCALE),
                            width: Val::Px(BTN_W * SCALE),
                            height: Val::Px(BTN_H * SCALE),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        btn,
                    ));
                    match frames.get(FRAME_UP).cloned() {
                        Some(up) => {
                            b.insert(ImageNode::new(up));
                        }
                        None => {
                            b.insert(BackgroundColor(Color::srgb_u8(120, 120, 104)));
                        }
                    }
                    b.insert(EscBtnFrames(frames));
                    b.with_children(|b| {
                        b.spawn((
                            Text::new(btn.label()),
                            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0 * SCALE), ..default() },
                            TextColor(TEXT_INK),
                        ));
                    });
                }
            });
        });
}

/// While the menu is open it takes all keyboard input, like the original
/// (`Wnd_SetExclusive`): every key except Esc is dropped before `Update` runs.
/// Runs in `PreUpdate` after `InputSystems`.
pub fn block_keys_under_esc_menu(
    esc: Res<EscMenuState>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut key_msgs: ResMut<Messages<KeyboardInput>>,
) {
    if !esc.open {
        return;
    }
    let esc_pressed = keys.just_pressed(KeyCode::Escape);
    keys.reset_all();
    key_msgs.clear();
    if esc_pressed {
        keys.press(KeyCode::Escape);
    }
}

/// Mouse input for the open menu. Esc itself is handled in `ui_manager::handle_escape_key`.
pub fn update_esc_menu(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    audio: Res<Audio>,
    mut esc: ResMut<EscMenuState>,
    mut ui_pointer: ResMut<UiPointerState>,
    btn_q: Query<(&EscMenuBtn, &ComputedNode, &UiGlobalTransform)>,
) {
    if !f.in_game || !esc.open {
        esc.hovered = None;
        return;
    }
    let allow = ui_pointer.allows(UiSurfaceKind::EscMenu);
    let hovered = if allow {
        ui_pointer.cursor_phys.and_then(|pt| {
            btn_q
                .iter()
                .find_map(|(btn, cn, tf)| (cn.size.x > 0.0 && cn.contains_point(*tf, pt)).then_some(*btn))
        })
    } else {
        None
    };
    if hovered.is_some() && hovered != esc.hovered {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    esc.hovered = hovered;

    if !(mouse.just_released(MouseButton::Left) && ui_pointer.allows_left(UiSurfaceKind::EscMenu)) {
        return;
    }
    let Some(btn) = hovered else { return };
    ui_pointer.consume_left();
    audio.play_ui(UiSound::WndOpenClose);
    esc.open = false;
    esc.hovered = None;
    if btn == EscMenuBtn::ExitGame {
        esc.exit_requested = true;
    }
}

pub fn sync_esc_menu(
    esc: Res<EscMenuState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut overlay_q: Query<&mut Node, With<EscMenuOverlay>>,
    mut btn_q: Query<(&EscMenuBtn, &EscBtnFrames, &mut ImageNode)>,
) {
    for mut n in &mut overlay_q {
        let want = if esc.open { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    if !esc.open {
        return;
    }
    let pressed = mouse.pressed(MouseButton::Left);
    for (btn, frames, mut img) in &mut btn_q {
        let idx = match (esc.hovered == Some(*btn), pressed) {
            (true, true) => FRAME_DOWN,
            (true, false) => FRAME_OVER,
            _ => FRAME_UP,
        };
        if let Some(h) = frames.0.get(idx) {
            if img.image != *h {
                img.image = h.clone();
            }
        }
    }
}
