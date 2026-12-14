//! Authentic Minh Phụng / Võ Lâm Truyền Kỳ gameplay & UI systems:
//! 1. `UiWorldMap` — World map modal (`G` or minimap world-map icon) with click-to-warp across loaded maps.
//! 2. `UiShop` — NPC Shop modal (`Sale()` in Lua or `B`) to buy potions & equipment with silver.
//! 3. `UiMsgCentrePad` — Classic bottom-left chat box with channel tabs (`Tất cả`, `Mật`, `Tổ đội`, `Bang`, `Phái`, `Khác`) and `Enter` chat input.
//! 4. Horse Riding visual aura & `H` / toolbar toggle (`horse` command).
//! 5. `KMissle` flying skill projectiles & impact burst visual effects.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{HudActions, HudBtnAction, PlayerStats, UiBlocker};
use crate::{Form, Net, Player};

const BG_MODAL: Color = Color::srgba(0.09, 0.07, 0.05, 0.94);
const BG_HEADER: Color = Color::srgba(0.18, 0.13, 0.08, 0.96);
const BG_CARD: Color = Color::srgba(0.14, 0.11, 0.08, 0.92);
const BG_BTN: Color = Color::srgba(0.22, 0.16, 0.10, 0.96);
const BG_BTN_HI: Color = Color::srgba(0.36, 0.26, 0.14, 0.98);
const BORDER_GOLD: Color = Color::srgb(0.76, 0.60, 0.30);
const BORDER_DIM: Color = Color::srgb(0.42, 0.34, 0.22);
const TEXT_GOLD: Color = Color::srgb(0.98, 0.85, 0.48);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.92, 0.84);
const TEXT_MUTED: Color = Color::srgb(0.70, 0.66, 0.58);
const TEXT_JADE: Color = Color::srgb(0.45, 0.92, 0.65);

fn nowrap() -> TextLayout {
    TextLayout {
        linebreak: LineBreak::NoWrap,
        ..default()
    }
}

// ============================================================================
// 1. UiWorldMap — World Map (`G` or Minimap World-Map button)
// ============================================================================

/// Loaded maps plotted at approximate relative `(x%, y%)` coordinates across the Võ Lâm 1 world.
pub const WORLD_MAP_NODES: &[(i32, &str, f32, f32)] = &[
    // Tây Bắc
    (131, "Côn Lôn Phái", 10.0, 12.0),
    (121, "Long Môn Trấn", 24.0, 12.0),
    (1, "Phượng Tường", 28.0, 24.0),
    (99, "Vĩnh Lạc Trấn", 16.0, 26.0),
    (2, "Hoa Sơn", 40.0, 18.0),
    (7, "Tần Lăng", 36.0, 30.0),
    // Trung Nguyên
    (49, "Thiên Nhẫn Giáo", 70.0, 14.0),
    (37, "Biện Kinh", 60.0, 16.0),
    (100, "Chu Tiên Trấn", 66.0, 23.0),
    (103, "Thiếu Lâm Phái", 52.0, 24.0),
    (90, "Phục Ngưu Sơn", 44.0, 36.0),
    (78, "Tương Dương", 54.0, 42.0),
    (81, "Võ Đang Phái", 42.0, 46.0),
    (115, "Cái Bang", 68.0, 32.0),
    (80, "Dương Châu", 76.0, 40.0),
    (92, "Thục Cương Sơn", 82.0, 26.0),
    (101, "Đạo Hương Thôn", 84.0, 48.0),
    // Tây Nam
    (25, "Đường Môn", 8.0, 40.0),
    (11, "Thành Đô", 20.0, 44.0),
    (13, "Nga Mi Phái", 12.0, 54.0),
    (20, "Giang Tân Thôn", 26.0, 56.0),
    (154, "Thúy Yên Môn", 12.0, 72.0),
    (162, "Đại Lý Phủ", 22.0, 76.0),
    (153, "Thạch Cổ Trấn", 16.0, 86.0),
    // Lưỡng Hồ & Giang Nam
    (74, "Thần Nông Giá", 36.0, 58.0),
    (70, "Vũ Lăng Sơn", 42.0, 66.0),
    (53, "Ba Lăng Huyện", 56.0, 62.0),
    (59, "Thiên Vương Bang", 64.0, 52.0),
    (68, "Thanh Loa Đảo", 68.0, 66.0),
    (183, "Ngũ Độc Giáo", 30.0, 72.0),
    (54, "Nam Nhạc Trấn", 56.0, 76.0),
    (56, "Hành Sơn Phái", 48.0, 84.0),
    (55, "Đào Hoa Nguyên", 34.0, 80.0),
    (176, "Lâm An Phủ", 80.0, 58.0),
];

#[derive(Resource, Default)]
pub struct WorldMapState {
    pub open: bool,
    pub current_world: i32,
}

#[derive(Component)]
pub struct WorldMapOverlay;

#[derive(Component)]
pub struct WorldMapBtn(pub i32);

#[derive(Component)]
pub struct WorldMapCloseBtn;

pub fn spawn_world_map_ui(commands: &mut Commands, font: Handle<Font>) {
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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.52)),
            GlobalZIndex(28),
            WorldMapOverlay,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(640.0),
                    height: Val::Px(460.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.0)),
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(BG_MODAL),
                BorderColor::all(BORDER_GOLD),
                UiBlocker,
            ))
            .with_children(|panel| {
                // Header
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(BG_HEADER),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("Bản Đồ Thế Giới Võ Lâm [G] — Click địa danh để dịch chuyển"),
                            nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(14.0), ..default() },
                            TextColor(TEXT_GOLD),
                        ));
                        hdr.spawn((
                            Node {
                                width: Val::Px(28.0),
                                height: Val::Px(24.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.45, 0.14, 0.12)),
                            BorderColor::all(BORDER_GOLD),
                            WorldMapCloseBtn,
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new("×"),
                                nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0), ..default() },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });

                // Parchment map canvas
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            position_type: PositionType::Relative,
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.18, 0.15, 0.10)),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|canvas| {
                        // Subtle region labels
                        for (lx, ly, region_name) in [
                            (14.0, 12.0, "Tây Bắc"),
                            (50.0, 10.0, "Trung Nguyên Bắc"),
                            (12.0, 44.0, "Tây Nam"),
                            (50.0, 50.0, "Lưỡng Hồ · Động Đình"),
                            (74.0, 26.0, "Giang Nam"),
                        ] {
                            canvas.spawn((
                                Text::new(region_name),
                                nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                                TextColor(Color::srgba(0.85, 0.75, 0.52, 0.35)),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(lx),
                                    top: Val::Percent(ly),
                                    ..default()
                                },
                            ));
                        }

                        // Clickable map nodes
                        for &(wid, name, px, py) in WORLD_MAP_NODES {
                            canvas
                                .spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Percent((px - 7.0).clamp(1.0, 82.0)),
                                        top: Val::Percent((py - 3.0).clamp(2.0, 90.0)),
                                        padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(5.0)),
                                        ..default()
                                    },
                                    BackgroundColor(BG_BTN),
                                    BorderColor::all(BORDER_GOLD),
                                    WorldMapBtn(wid),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(name),
                                        nowrap(),
                                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.5), ..default() },
                                        TextColor(TEXT_MAIN),
                                    ));
                                });
                        }
                    });
            });
        });
}

pub fn update_world_map(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut wm: ResMut<WorldMapState>,
    mut overlay_q: Query<&mut Node, With<WorldMapOverlay>>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), With<WorldMapCloseBtn>>,
    mut btns_q: Query<(&WorldMapBtn, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor, &mut BorderColor)>,
) {
    if !f.in_game {
        return;
    }
    if let Some((wid, _, _)) = f.spawn {
        wm.current_world = wid;
    }
    if !chat.typing && !minimap.blocks_keyboard() && !dialog.open {
        if keys.just_pressed(KeyCode::KeyG) {
            wm.open = !wm.open;
            audio.play_ui(UiSound::WndOpenClose);
        } else if keys.just_pressed(KeyCode::Escape) && wm.open {
            wm.open = false;
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    for mut n in &mut overlay_q {
        n.display = if wm.open { Display::Flex } else { Display::None };
    }
    if !wm.open {
        return;
    }

    let cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let released = mouse.just_released(MouseButton::Left);

    if released {
        if let Some(pt) = cursor {
            if close_q.iter().any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt)) {
                wm.open = false;
                audio.play_ui(UiSound::WndOpenClose);
                return;
            }
        }
    }

    for (btn, cn, tf, mut bg, mut border) in &mut btns_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        let is_cur = btn.0 == wm.current_world;
        bg.0 = if hot {
            BG_BTN_HI
        } else if is_cur {
            Color::srgba(0.14, 0.36, 0.20, 0.95)
        } else {
            BG_BTN
        };
        *border = BorderColor::all(if is_cur || hot { TEXT_JADE } else { BORDER_GOLD });
        if hot && released {
            let _ = net.tx.send(format!("warp {}", btn.0));
            wm.open = false;
            audio.play_ui(UiSound::WndOpenClose);
        }
    }
}

// ============================================================================
// 2. UiShop — NPC Shop (`Sale()` in Lua or `B`)
// ============================================================================

pub const SHOP_CATALOG: &[(&str, &str, &str, i32)] = &[
    ("hp_pot", "Kim Sáng Dược (x5)", "Hồi +120 Sinh lực · Phím tắt [Q] / ô 1", 50),
    ("mp_pot", "Ngưng Thần Đan (x5)", "Hồi +120 Nội lực · Phím tắt [E] / ô 2", 50),
    ("full_pot", "Ngũ Hoa Ngọc Lộ Hoàn (x3)", "Hồi +150 Sinh & Nội lực · Phím tắt [C] / ô 3", 120),
    ("horse", "Chiến Mã (Xích Thố)", "Trang bị ô Ngựa · Nhấn [H] để lên/xuống ngựa", 500),
    ("gold_set", "Rương Trang Bị Hoàng Kim", "Nhận ngẫu nhiên 1 món An Bang / Định Quốc · Kích hoạt Vòng sáng Hoàng Kim", 10000),
    ("weapon", "Vũ khí ngẫu nhiên", "Rèn vũ khí theo cấp hiện tại vào hành trang", 100),
    ("armor", "Y phục ngẫu nhiên", "May y phục theo cấp hiện tại vào hành trang", 120),
    ("boot", "Giày ngẫu nhiên", "Chế tác giày tăng tốc chạy vào hành trang", 80),
    ("belt", "Đai lưng ngẫu nhiên", "Chế tác đai lưng vào hành trang", 80),
    ("ring", "Nhẫn ngẫu nhiên", "Chế tác nhẫn ngũ hành vào hành trang", 150),
];

#[derive(Resource, Default)]
pub struct ShopState {
    pub open: bool,
    pub shop_id: i32,
}

#[derive(Component)]
pub struct ShopOverlay;

#[derive(Component)]
pub struct ShopCashText;

#[derive(Component)]
pub struct ShopBuyBtn(pub &'static str);

#[derive(Component)]
pub struct ShopCloseBtn;

pub fn spawn_shop_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>, font: Handle<Font>) {
    let shop_bg = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\vltk_vi\shop_panel.spr", 0)
        .or_else(|| crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\买卖\买卖面板.spr", 0));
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
            GlobalZIndex(29),
            ShopOverlay,
        ))
        .with_children(|root| {
            let mut panel_ent = root.spawn((
                Node {
                    width: Val::Px(440.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(BG_MODAL),
                BorderColor::all(BORDER_GOLD),
                UiBlocker,
            ));
            if let Some(h) = shop_bg {
                panel_ent.insert(ImageNode::new(h).with_color(Color::srgba(0.65, 0.58, 0.48, 0.96)));
            }
            panel_ent.with_children(|panel| {
                // Header
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(BG_HEADER),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("Cửa Hàng Giao Dịch [B]"),
                            nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0), ..default() },
                            TextColor(TEXT_GOLD),
                        ));
                        hdr.spawn((
                            Text::new("Ngân lượng: 500 lượng"),
                            nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                            TextColor(TEXT_JADE),
                            ShopCashText,
                        ));
                        hdr.spawn((
                            Node {
                                width: Val::Px(26.0),
                                height: Val::Px(24.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.45, 0.14, 0.12)),
                            BorderColor::all(BORDER_GOLD),
                            ShopCloseBtn,
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new("×"),
                                nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0), ..default() },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });

                // Item rows
                for &(key, name, desc, price) in SHOP_CATALOG {
                    panel
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(5.0)),
                                ..default()
                            },
                            BackgroundColor(BG_CARD),
                            BorderColor::all(BORDER_DIM),
                        ))
                        .with_children(|row| {
                            row.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn((
                                    Text::new(name),
                                    nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                                    TextColor(TEXT_MAIN),
                                ));
                                col.spawn((
                                    Text::new(desc),
                                    nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                                    TextColor(TEXT_MUTED),
                                ));
                            });
                            row.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(BG_BTN),
                                BorderColor::all(BORDER_GOLD),
                                ShopBuyBtn(key),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(format!("Mua ({price}l)")),
                                    nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(11.5), ..default() },
                                    TextColor(TEXT_GOLD),
                                ));
                            });
                        });
                }
            });
        });
}

pub fn update_shop_ui(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    stats: Res<PlayerStats>,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut actions: ResMut<HudActions>,
    mut shop: ResMut<ShopState>,
    mut overlay_q: Query<&mut Node, With<ShopOverlay>>,
    mut cash_q: Query<&mut Text, With<ShopCashText>>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), With<ShopCloseBtn>>,
    mut btns_q: Query<(&ShopBuyBtn, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor)>,
) {
    if !f.in_game {
        return;
    }
    if std::mem::take(&mut actions.open_shop) {
        shop.open = !shop.open;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if !chat.typing && !minimap.blocks_keyboard() && !dialog.open {
        if keys.just_pressed(KeyCode::KeyB) {
            shop.open = !shop.open;
            audio.play_ui(UiSound::WndOpenClose);
        } else if keys.just_pressed(KeyCode::Escape) && shop.open {
            shop.open = false;
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    for mut n in &mut overlay_q {
        n.display = if shop.open { Display::Flex } else { Display::None };
    }
    if !shop.open {
        return;
    }

    for mut t in &mut cash_q {
        t.0 = format!("Ngân lượng: {} lượng", stats.cash);
    }

    let cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let released = mouse.just_released(MouseButton::Left);

    if released {
        if let Some(pt) = cursor {
            if close_q.iter().any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt)) {
                shop.open = false;
                audio.play_ui(UiSound::WndOpenClose);
                return;
            }
        }
    }

    for (btn, cn, tf, mut bg) in &mut btns_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        bg.0 = if hot { BG_BTN_HI } else { BG_BTN };
        if hot && released {
            let _ = net.tx.send(format!("buy {}", btn.0));
            audio.play_ui(UiSound::PickPutItem);
        }
    }
}

// ============================================================================
// 3. UiMsgCentrePad — Classic Bottom-Left Chat Box + Channel Tabs + Input
// ============================================================================

pub const CHAT_CHANNELS: &[(&str, &str)] = &[
    ("all", "Tất cả"),
    ("whisper", "Mật"),
    ("team", "Tổ đội"),
    ("tong", "Bang"),
    ("faction", "Phái"),
    ("other", "Khác"),
];

const CHAT_LINES_SHOWN: usize = 7;

#[derive(Clone, Debug)]
pub struct ChatEntry {
    pub channel: String,
    pub text: String,
    pub color: Color,
}

#[derive(Resource)]
pub struct ChatState {
    pub active_channel: usize,
    pub typing: bool,
    pub draft: String,
    pub lines: Vec<ChatEntry>,
}

impl Default for ChatState {
    fn default() -> Self {
        Self {
            active_channel: 0,
            typing: false,
            draft: String::new(),
            lines: vec![
                ChatEntry {
                    channel: "other".into(),
                    text: "[Hệ thống] Chào mừng đến với Võ Lâm Truyền Kỳ!".into(),
                    color: TEXT_GOLD,
                },
                ChatEntry {
                    channel: "other".into(),
                    text: "[Phím tắt] Enter: Chat · H: Lên ngựa · G: Bản đồ TG · B: Cửa hàng · Q/E/C: Uống thuốc".into(),
                    color: TEXT_JADE,
                },
            ],
        }
    }
}

impl ChatState {
    pub fn push(&mut self, channel: &str, text: String, color: Color) {
        self.lines.push(ChatEntry {
            channel: channel.to_string(),
            text,
            color,
        });
        if self.lines.len() > 60 {
            self.lines.remove(0);
        }
    }
}

#[derive(Component)]
pub struct ChatLineSlot(pub usize);

#[derive(Component)]
pub struct ChatTabBtn(pub usize);

#[derive(Component)]
pub struct ChatInputBox;

#[derive(Component)]
pub struct ChatInputText;

pub fn spawn_chat_ui(commands: &mut Commands, font: Handle<Font>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.0),
                bottom: Val::Px(70.0),
                width: Val::Px(340.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.03, 0.02, 0.58)),
            BorderColor::all(Color::srgba(0.55, 0.45, 0.25, 0.45)),
            GlobalZIndex(14),
        ))
        .with_children(|panel| {
            // Message lines
            for i in 0..CHAT_LINES_SHOWN {
                panel.spawn((
                    Text::new(""),
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(11.5), ..default() },
                    TextColor(TEXT_MAIN),
                    ChatLineSlot(i),
                ));
            }

            // Channel tabs row (`Tất cả`, `Mật`, `Tổ đội`, `Bang`, `Phái`, `Khác`)
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0),
                        margin: UiRect::top(Val::Px(2.0)),
                        ..default()
                    },
                    UiBlocker,
                ))
                .with_children(|tabs| {
                    for (idx, &(_, label)) in CHAT_CHANNELS.iter().enumerate() {
                        tabs.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(if idx == 0 { BG_BTN_HI } else { Color::srgba(0.08, 0.07, 0.05, 0.75) }),
                            BorderColor::all(BORDER_DIM),
                            ChatTabBtn(idx),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(label),
                                nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                                TextColor(if idx == 0 { TEXT_JADE } else { TEXT_MAIN }),
                            ));
                        });
                    }
                });

            // Chat input row (visible when `chat.typing == true`)
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.09, 0.04, 0.90)),
                    BorderColor::all(BORDER_GOLD),
                    UiBlocker,
                    ChatInputBox,
                ))
                .with_children(|inp| {
                    inp.spawn((
                        Text::new("Chat: "),
                        nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.5), ..default() },
                        TextColor(Color::srgb_u8(254, 255, 160)),
                        ChatInputText,
                    ));
                });
        });
}

pub fn update_chat_ui(
    f: Res<Form>,
    mut kb: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    dialog: Res<DialogState>,
    minimap: Res<crate::minimap::MinimapState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut chat: ResMut<ChatState>,
    mut tab_q: Query<(&ChatTabBtn, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor)>,
    mut line_q: Query<(&ChatLineSlot, &mut Text, &mut TextColor), Without<ChatInputText>>,
    mut input_box_q: Query<&mut Node, With<ChatInputBox>>,
    mut input_txt_q: Query<&mut Text, (With<ChatInputText>, Without<ChatLineSlot>)>,
) {
    if !f.in_game {
        return;
    }

    // Channel tab clicks
    let cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let released = mouse.just_released(MouseButton::Left);
    for (tab, cn, tf, mut bg) in &mut tab_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        if hot && released {
            chat.active_channel = tab.0;
            audio.play_ui(UiSound::OverOutgameBtn);
        }
        bg.0 = if chat.active_channel == tab.0 {
            BG_BTN_HI
        } else if hot {
            BG_BTN
        } else {
            Color::srgba(0.08, 0.07, 0.05, 0.75)
        };
    }

    // Enter to toggle chat typing & capture characters (skip while minimap coord input is active)
    if !dialog.open && !minimap.blocks_keyboard() {
        for ev in kb.read() {
            if !ev.state.is_pressed() {
                continue;
            }
            match &ev.logical_key {
                Key::Enter => {
                    if chat.typing {
                        let msg = chat.draft.trim().to_string();
                        if !msg.is_empty() {
                            let ch = CHAT_CHANNELS
                                .get(chat.active_channel)
                                .map(|c| c.0)
                                .unwrap_or("all");
                            let _ = net.tx.send(format!("say {ch} {msg}"));
                        }
                        chat.draft.clear();
                        chat.typing = false;
                    } else {
                        chat.typing = true;
                    }
                }
                Key::Escape if chat.typing => {
                    chat.draft.clear();
                    chat.typing = false;
                }
                Key::Backspace if chat.typing => {
                    chat.draft.pop();
                }
                _ if chat.typing => {
                    if let Some(t) = &ev.text {
                        for ch in t.chars().filter(|c| !c.is_control()) {
                            if chat.draft.len() < 120 {
                                chat.draft.push(ch);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    } else {
        kb.clear();
    }

    // Sync input box visibility & draft text
    for mut n in &mut input_box_q {
        n.display = if chat.typing { Display::Flex } else { Display::None };
    }
    let ch_lbl = CHAT_CHANNELS
        .get(chat.active_channel)
        .map(|c| c.1)
        .unwrap_or("Tất cả");
    for mut t in &mut input_txt_q {
        t.0 = format!("[{ch_lbl}] {}_", chat.draft);
    }

    // Sync visible filtered lines
    let active_key = CHAT_CHANNELS
        .get(chat.active_channel)
        .map(|c| c.0)
        .unwrap_or("all");
    let filtered: Vec<&ChatEntry> = chat
        .lines
        .iter()
        .filter(|e| active_key == "all" || e.channel == active_key)
        .collect();
    let start = filtered.len().saturating_sub(CHAT_LINES_SHOWN);
    let shown = &filtered[start..];

    for (slot, mut t, mut c) in &mut line_q {
        if let Some(entry) = shown.get(slot.0) {
            t.0 = entry.text.clone();
            c.0 = entry.color;
        } else {
            t.0.clear();
        }
    }
}

// ============================================================================
// 4. Horse Riding (`H` / toolbar button) & Quick-Slot Potions (`Q/E/C`)
// ============================================================================

#[derive(Component)]
pub struct HorseAura;

pub fn handle_horse_and_potions(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut actions: ResMut<HudActions>,
    _stats: Res<PlayerStats>,
    mut aura_q: Query<(&mut Transform, &mut Visibility), With<HorseAura>>,
    player_q: Query<&Player>,
    mut auto_mounted: Local<bool>,
) {
    if !f.in_game {
        return;
    }
    if !*auto_mounted && std::env::var_os("JX_MOUNT").is_some() {
        *auto_mounted = true;
        let _ = net.tx.send("horse".into());
    }
    if !chat.typing && !minimap.blocks_keyboard() && !dialog.open {
        if keys.just_pressed(KeyCode::KeyH) || std::mem::take(&mut actions.toggle_horse) {
            let _ = net.tx.send("horse".into());
            audio.play_ui(UiSound::WndOpenClose);
        }
        let pot_slot = if keys.just_pressed(KeyCode::KeyQ) {
            Some(1u8)
        } else if keys.just_pressed(KeyCode::KeyE) {
            Some(2u8)
        } else if keys.just_pressed(KeyCode::KeyC) {
            Some(3u8)
        } else {
            actions.use_potion.take()
        };
        if let Some(slot) = pot_slot {
            let _ = net.tx.send(format!("usepotion {slot}"));
            audio.play_ui(UiSound::PickPutItem);
        }
    }

    // Legacy flat HorseAura hidden now that PlayerHorse renders the real 8-dir steed sprite
    if let (Ok(_p), Ok((_tf, mut vis))) = (player_q.single(), aura_q.single_mut()) {
        *vis = Visibility::Hidden;
    }
}

// ============================================================================
// 5. KMissle — Flying Skill Projectiles & Impact Burst Visuals
// ============================================================================

#[derive(Component)]
pub struct SkillMissile {
    pub start: Vec2,
    pub target: Vec2,
    pub t: f32,
    pub duration: f32,
    pub dir: usize,
    pub spr_path: &'static str,
    pub impact_spr: &'static str,
    pub impact_color: Color,
}

#[derive(Component)]
pub struct ImpactBurst {
    pub t: f32,
    pub duration: f32,
    pub spr_path: &'static str,
}

fn skill_spr_pair(skill_id: u16) -> (&'static str, &'static str, Color) {
    match skill_id {
        // Phích Lịch Đạn (Đường Môn)
        45 => (
            r"\Spr\skill\唐门\tm_03_霹雳弹.spr",
            r"\Spr\skill\天忍\mag_bz_huo1_爆炸效果.spr",
            Color::srgb(1.0, 0.55, 0.2),
        ),
        // Phiêu Tuyết Xuyên Vân (Nga Mi / Băng)
        80 => (
            r"\Spr\skill\翠烟\mag_cy_03_雨打梨花.spr",
            r"\Spr\skill\峨嵋\mag_bz_bin1_爆炸效果.spr",
            Color::srgb(0.45, 0.85, 1.0),
        ),
        // Nộ Lôi Chỉ (Côn Lôn / Lôi)
        153 => (
            r"\Spr\skill\昆仑\kl_02_疾电法a.spr",
            r"\Spr\skill\武当\Bz_dian1_爆炸.spr",
            Color::srgb(0.95, 0.90, 0.35),
        ),
        // Tàn Dương Như Huyết (Thiên Nhẫn / Hỏa)
        135 => (
            r"\Spr\skill\天忍\mag_bz_huo3_爆炸效果.spr",
            r"\Spr\skill\天忍\mag_bz_huo4_爆炸效果.spr",
            Color::srgb(1.0, 0.30, 0.18),
        ),
        // Mặc định: Tiểu Lý Phi Đao / Độc bạo
        _ => (
            r"\Spr\skill\唐门\tm_07_小李飞刀.spr",
            r"\Spr\skill\补充\刀剑爆炸.spr",
            Color::srgb(0.65, 1.0, 0.72),
        ),
    }
}

pub fn spawn_skill_missile(
    commands: &mut Commands,
    skill_id: u16,
    from_scene: Vec2,
    to_scene: Vec2,
) {
    let from = Vec2::new(from_scene.x, -from_scene.y / 2.0 + 28.0);
    let to = Vec2::new(to_scene.x, -to_scene.y / 2.0 + 24.0);
    let dist = from.distance(to).max(1.0);
    let duration = (dist / 540.0).clamp(0.16, 0.48);
    let delta = to_scene - from_scene;
    let dir = crate::npcres::dir8_from_screen(delta.x, delta.y * 0.5);
    let (spr_path, impact_spr, core_color) = skill_spr_pair(skill_id);
    commands.spawn((
        Sprite::default(),
        Transform::from_xyz(from.x, from.y, 0.92),
        SkillMissile {
            start: from,
            target: to,
            t: 0.0,
            duration,
            dir,
            spr_path,
            impact_spr,
            impact_color: core_color,
        },
    ));
}

pub fn tick_skill_missiles(
    mut commands: Commands,
    time: Res<Time>,
    files: Res<Files>,
    mut cache: ResMut<crate::AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut actions: ResMut<HudActions>,
    mut missiles: Query<(Entity, &mut Transform, &mut Sprite, &mut SkillMissile)>,
    mut bursts: Query<(Entity, &mut Transform, &mut Sprite, &mut ImpactBurst), Without<SkillMissile>>,
) {
    for (skill_id, from_scene, to_scene) in actions.pending_missiles.drain(..) {
        spawn_skill_missile(&mut commands, skill_id, from_scene, to_scene);
    }
    let dt = time.delta_secs();
    for (e, mut tf, mut sp, mut m) in &mut missiles {
        m.t += dt;
        let u = (m.t / m.duration).clamp(0.0, 1.0);
        let pos = m.start.lerp(m.target, u);
        let arc = (u * std::f32::consts::PI).sin() * 12.0;
        tf.translation = Vec3::new(pos.x, pos.y + arc, 0.92);

        if let Some(spr) = files.spr(m.spr_path) {
            let dirs = (spr.directions as usize).max(1);
            let fpd = (spr.frames.len() / dirs).max(1);
            let frame_idx = (m.dir % dirs) * fpd + (((u * fpd as f32 * 1.5) as usize) % fpd);
            if let Some(img) = cache.get_or_insert(&mut images, m.spr_path, &spr, frame_idx) {
                if sp.image != img {
                    sp.image = img;
                }
                sp.color = Color::WHITE;
            }
        } else {
            sp.color = m.impact_color;
            sp.custom_size = Some(Vec2::new(16.0, 16.0));
        }

        if u >= 1.0 {
            let imp_spr = m.impact_spr;
            let tp = m.target;
            commands.entity(e).despawn();
            commands.spawn((
                Sprite::default(),
                Transform::from_xyz(tp.x, tp.y, 0.93),
                ImpactBurst {
                    t: 0.0,
                    duration: 0.36,
                    spr_path: imp_spr,
                },
            ));
        }
    }

    for (e, mut tf, mut sp, mut b) in &mut bursts {
        b.t += dt;
        let u = (b.t / b.duration).clamp(0.0, 1.0);
        if let Some(spr) = files.spr(b.spr_path) {
            let fpd = spr.frames.len().max(1);
            let frame_idx = ((u * fpd as f32) as usize).min(fpd - 1);
            if let Some(img) = cache.get_or_insert(&mut images, b.spr_path, &spr, frame_idx) {
                if sp.image != img {
                    sp.image = img;
                }
                sp.color = Color::srgba(1.0, 1.0, 1.0, (1.0 - u * 0.25).clamp(0.0, 1.0));
            }
        } else {
            tf.scale = Vec3::splat(1.0 + u * 1.4);
            sp.color = Color::srgba(1.0, 0.65, 0.25, 1.0 - u);
        }
        if u >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

#[allow(dead_code)]
pub fn _keep_hud_action_import(_: HudBtnAction) {}
