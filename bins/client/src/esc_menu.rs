//! In-game Esc system menu (original `KUiESCDlg`, `ESC打开的界面.ini`).
//!
//! Esc opens the menu when no other window is left to close (see
//! `ui_manager::handle_escape_key`). Only the two working buttons of the original
//! are kept: "Thoát game" returns to the login screen, "Trở lại game" closes the menu.

use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::ui_manager::{UiLayer, UiPointerState, UiSurface, UiSurfaceKind};
use crate::Form;

const BG_PANEL: Color = Color::srgba(0.075, 0.068, 0.060, 0.95);
const BG_HEADER: Color = Color::srgb_u8(34, 28, 22);
const BG_BTN: Color = Color::srgb_u8(46, 39, 31);
const BG_BTN_HOVER: Color = Color::srgb_u8(76, 63, 45);
const BG_BTN_PRESS: Color = Color::srgb_u8(32, 26, 20);
const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
const BORDER_GOLD_HI: Color = Color::srgb_u8(244, 210, 126);
const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);
const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);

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
}

pub fn spawn_esc_menu(commands: &mut Commands, font: Handle<Font>) {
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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            GlobalZIndex(UiLayer::MODAL_ESC),
            UiSurface::new(UiSurfaceKind::EscMenu, UiLayer::MODAL_ESC),
            EscMenuOverlay,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(260.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor::all(BORDER_GOLD),
            ))
            .with_children(|panel| {
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect::bottom(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BG_HEADER),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("Hệ thống"),
                            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(17.0), ..default() },
                            TextColor(TEXT_GOLD),
                        ));
                    });

                for btn in [EscMenuBtn::ExitGame, EscMenuBtn::BackToGame] {
                    panel
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(40.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(BG_BTN),
                            BorderColor::all(BORDER_DIM),
                            btn,
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(btn.label()),
                                TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(15.5), ..default() },
                                TextColor(TEXT_GOLD),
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
    mut btn_q: Query<(&EscMenuBtn, &mut BackgroundColor, &mut BorderColor)>,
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
    for (btn, mut bg, mut border) in &mut btn_q {
        let hot = esc.hovered == Some(*btn);
        bg.0 = match (hot, pressed) {
            (true, true) => BG_BTN_PRESS,
            (true, false) => BG_BTN_HOVER,
            _ => BG_BTN,
        };
        *border = BorderColor::all(if hot { BORDER_GOLD_HI } else { BORDER_DIM });
    }
}
