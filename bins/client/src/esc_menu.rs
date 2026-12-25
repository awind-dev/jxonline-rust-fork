//! In-game Esc system menu (original `KUiESCDlg`).
//!
//! Esc opens the menu when no other window is left to close (see
//! `ui_manager::handle_escape_key`). The UI is the Vietnamese client's
//! `Ui/Ui3/UiESCDlg.ini`: five stone buttons with baked Vietnamese text, no frame
//! image behind them. The sprites come unchanged from its `update01.pak`
//! (`\spr\Ui3\系统\系统－*.spr`) and live in `Spr/Ui3/vltk_vi/esc_*.spr`, because
//! `data/client` has the Chinese sprites under the original paths.
//!
//! "THOÁT" returns to the login screen and "TRỞ LẠI" closes the menu. The options window opens over the
//! menu, which is hidden until that window closes. The client has
//! no Help or auto-play (ủy thác) feature yet, so those buttons do nothing.

use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::files::Files;
use crate::options_ui::OptionsUi;
use crate::ui_manager::{UiLayer, UiPointerState, UiSurface, UiSurfaceKind};
use crate::Form;

/// Original pixels (800x600 UI) scaled like the top HUD bar.
const SCALE: f32 = 1.24;
/// `[Main]` is 214 wide; the last button ends at 152 + 28.
const MAIN_W: f32 = 214.0;
const MAIN_H: f32 = 180.0;
const BTN_LEFT: f32 = 1.0;
const BTN_W: f32 = 212.0;
const BTN_H: f32 = 28.0;
/// Button frames from the ini: Up=0, Down=1, Over=2.
const FRAME_UP: usize = 0;
const FRAME_DOWN: usize = 1;
const FRAME_OVER: usize = 2;

#[derive(Resource, Default)]
pub struct EscMenuState {
    pub open: bool,
    /// Set by the "THOÁT" button; consumed by `return_to_login` in `main.rs`.
    pub exit_requested: bool,
    hovered: Option<EscMenuBtn>,
}

#[derive(Component)]
pub struct EscMenuOverlay;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EscMenuBtn {
    ExitGame,
    Help,
    Options,
    OffLine,
    BackToGame,
}

impl EscMenuBtn {
    const ALL: [EscMenuBtn; 5] = [
        EscMenuBtn::ExitGame,
        EscMenuBtn::Help,
        EscMenuBtn::Options,
        EscMenuBtn::OffLine,
        EscMenuBtn::BackToGame,
    ];

    /// Sections of `UiESCDlg.ini`: `[ExitGame]`, `[GameHelp]`, `[Options]`, `[OffLine]`,
    /// `[ContiumeGame]`.
    fn sprite(self) -> &'static str {
        match self {
            EscMenuBtn::ExitGame => r"\Spr\Ui3\vltk_vi\esc_exit.spr",
            EscMenuBtn::Help => r"\Spr\Ui3\vltk_vi\esc_help.spr",
            EscMenuBtn::Options => r"\Spr\Ui3\vltk_vi\esc_options.spr",
            EscMenuBtn::OffLine => r"\Spr\Ui3\vltk_vi\esc_offline.spr",
            EscMenuBtn::BackToGame => r"\Spr\Ui3\vltk_vi\esc_back.spr",
        }
    }

    /// `Top=` of the button in the ini.
    fn top(self) -> f32 {
        match self {
            EscMenuBtn::ExitGame => 1.0,
            EscMenuBtn::Help => 38.0,
            EscMenuBtn::Options => 76.0,
            EscMenuBtn::OffLine => 114.0,
            EscMenuBtn::BackToGame => 152.0,
        }
    }
}

/// Button frames (Up/Down/Over) for one button.
#[derive(Component)]
pub struct EscBtnFrames(Vec<Handle<Image>>);

pub fn spawn_esc_menu(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let buttons: Vec<(EscMenuBtn, Vec<Handle<Image>>)> = EscMenuBtn::ALL
        .into_iter()
        .map(|b| (b, crate::ui::load_spr_frames(files, images, b.sprite())))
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
            root.spawn(Node {
                width: Val::Px(MAIN_W * SCALE),
                height: Val::Px(MAIN_H * SCALE),
                ..default()
            })
            .with_children(|panel| {
                for (btn, frames) in buttons {
                    let Some(up) = frames.get(FRAME_UP).cloned() else { continue };
                    panel.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(BTN_LEFT * SCALE),
                            top: Val::Px(btn.top() * SCALE),
                            width: Val::Px(BTN_W * SCALE),
                            height: Val::Px(BTN_H * SCALE),
                            ..default()
                        },
                        ImageNode::new(up),
                        EscBtnFrames(frames),
                        btn,
                    ));
                }
            });
        });
}

/// While the menu is open it takes all keyboard input, like the original
/// (`Wnd_SetExclusive`): every key except Esc is dropped before `Update` runs.
/// Runs in `PreUpdate` after `InputSystems`.
pub fn block_keys_under_esc_menu(
    esc: Res<EscMenuState>,
    options: Res<OptionsUi>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut key_msgs: ResMut<Messages<KeyboardInput>>,
) {
    if !esc.open && !options.open {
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
    mut actions: ResMut<crate::hud_ui::HudActions>,
    mut options: ResMut<OptionsUi>,
    btn_q: Query<(&EscMenuBtn, &ComputedNode, &UiGlobalTransform)>,
) {
    if std::mem::take(&mut actions.open_system_menu) && f.in_game {
        esc.open = true;
        return;
    }
    if !f.in_game || !esc.open || options.open {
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
    match btn {
        EscMenuBtn::ExitGame | EscMenuBtn::BackToGame => {
            audio.play_ui(UiSound::WndOpenClose);
            esc.open = false;
            esc.hovered = None;
            esc.exit_requested = btn == EscMenuBtn::ExitGame;
        }
        EscMenuBtn::Options => {
            audio.play_ui(UiSound::WndOpenClose);
            options.open = true;
            esc.hovered = None;
        }
        // No Help or auto-play feature in the client yet.
        EscMenuBtn::Help | EscMenuBtn::OffLine => {}
    }
}

pub fn sync_esc_menu(
    esc: Res<EscMenuState>,
    options: Res<OptionsUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut overlay_q: Query<&mut Node, With<EscMenuOverlay>>,
    mut btn_q: Query<(&EscMenuBtn, &EscBtnFrames, &mut ImageNode)>,
) {
    for mut n in &mut overlay_q {
        let want = if esc.open && !options.open { Display::Flex } else { Display::None };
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
