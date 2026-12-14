//! Authentic Minh Phụng / Võ Lâm Truyền Kỳ gameplay & UI systems:
//! 1. `UiWorldMap` — World map modal (`G` or minimap world-map icon) with click-to-warp across loaded maps.
//! 2. `UiShop` — NPC Shop modal (`Sale()` in Lua or `B`) to buy potions & equipment with silver.
//! 3. `UiMsgCentrePad` — Classic bottom-left chat box with channel tabs (`Tất cả`, `Mật`, `Tổ đội`, `Bang`, `Phái`, `Khác`) and `Enter` chat input.
//! 4. Horse Riding visual aura & `H` / toolbar toggle (`horse` command).
//! 5. `KMissle` flying skill projectiles & impact burst visual effects.

use std::collections::HashMap;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    clean_asset_path, HudActions, HudBtnAction, InGameUiState, PlayerStats, PotionCatalog,
    SkillCatalog, UiBlocker, GAME_FPS,
};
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
// 1. UiWorldMap — Authentic VLTK 1 World Map (`G` or Minimap World-Map button)
// ============================================================================

const WORLD_MAP_W: f32 = 752.0;
const WORLD_MAP_H: f32 = 576.0;
const WORLD_MAP_CLOSE_W: f32 = 205.0;
const WORLD_MAP_CLOSE_H: f32 = 19.0;
const WORLD_MAP_SPR: &str = r"\Spr\Ui3\小地图\剑侠大地图2.spr";
const WORLD_MAP_ARROW_SPR: &str = r"\Spr\Ui3\小地图\arrow.spr";
const WORLD_MAP_CLOSE_SPR: &str = r"\Spr\Ui3\任务记事\任务记事－关闭.spr";

/// Loaded maps plotted at exact `(x, y)` landmark centers on `剑侠大地图2.spr` (`752x576`),
/// matching `data/server/settings/MapList.ini` (`*_MapPos`).
pub const WORLD_MAP_NODES: &[(i32, &str, f32, f32)] = &[
    // Tây Bắc
    (131, "Côn Lôn Phái", 72.0, 185.0),
    (121, "Long Môn Trấn", 174.0, 254.0),
    (1, "Phượng Tường", 198.0, 309.0),
    (99, "Vĩnh Lạc Trấn", 222.0, 343.0),
    (2, "Hoa Sơn", 263.0, 310.0),
    (7, "Tần Lăng", 253.0, 268.0),
    // Trung Nguyên
    (49, "Thiên Nhẫn Giáo", 523.0, 236.0),
    (37, "Biện Kinh", 454.0, 274.0),
    (100, "Chu Tiên Trấn", 465.0, 306.0),
    (103, "Thiếu Lâm Phái", 393.0, 280.0),
    (90, "Phục Ngưu Sơn", 323.0, 307.0),
    (78, "Tương Dương", 450.0, 362.0),
    (81, "Võ Đang Phái", 396.0, 357.0),
    (115, "Cái Bang", 550.0, 284.0),
    (80, "Dương Châu", 585.0, 313.0),
    (92, "Thục Cương Sơn", 516.0, 302.0),
    (101, "Đạo Hương Thôn", 531.0, 349.0),
    // Tây Nam
    (25, "Đường Môn", 178.0, 471.0),
    (11, "Thành Đô", 175.0, 407.0),
    (13, "Nga Mi Phái", 58.0, 431.0),
    (20, "Giang Tân Thôn", 220.0, 435.0),
    (154, "Thúy Yên Môn", 282.0, 528.0),
    (162, "Đại Lý Phủ", 219.0, 497.0),
    (153, "Thạch Cổ Trấn", 227.0, 534.0),
    // Lưỡng Hồ & Giang Nam
    (74, "Thần Nông Giá", 364.0, 519.0),
    (70, "Vũ Lăng Sơn", 343.0, 449.0),
    (53, "Ba Lăng Huyện", 381.0, 411.0),
    (59, "Thiên Vương Bang", 446.0, 418.0),
    (68, "Thanh Loa Đảo", 422.0, 425.0),
    (54, "Nam Nhạc Trấn", 428.0, 506.0),
    (56, "Hành Sơn Phái", 448.0, 466.0),
    (55, "Đào Hoa Nguyên", 290.0, 466.0),
    (176, "Lâm An Phủ", 574.0, 363.0),
    (174, "Long Tuyền Thôn", 518.0, 452.0),
    (183, "Ngũ Độc Giáo", 575.0, 484.0),
];

#[derive(Resource, Default)]
pub struct WorldMapState {
    pub open: bool,
    pub current_world: i32,
    pub arrow_frames: Vec<Handle<Image>>,
    pub close_frames: Vec<Handle<Image>>,
}

#[derive(Component)]
pub struct WorldMapOverlay;

#[derive(Component)]
pub struct WorldMapCanvas;

#[derive(Component)]
pub struct WorldMapBtn {
    pub world_id: i32,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
}

#[derive(Component)]
pub struct WorldMapArrow;

#[derive(Component)]
pub struct WorldMapHoverDot;

#[derive(Component)]
pub struct WorldMapHoverTip;

#[derive(Component)]
pub struct WorldMapHoverText;

#[derive(Component)]
pub struct WorldMapCloseBtn;

pub fn spawn_world_map_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    font: Handle<Font>,
    wm: &mut WorldMapState,
) {
    let map_bg = crate::ui::load_spr_frame(files, images, WORLD_MAP_SPR, 0);
    let arrow_frames: Vec<Handle<Image>> = (0..6)
        .filter_map(|f| crate::ui::load_spr_frame(files, images, WORLD_MAP_ARROW_SPR, f))
        .collect();
    let close_frames: Vec<Handle<Image>> = (0..3)
        .filter_map(|f| crate::ui::load_spr_frame(files, images, WORLD_MAP_CLOSE_SPR, f))
        .collect();
    let first_arrow = arrow_frames.first().cloned();
    let first_close = close_frames.first().cloned();

    wm.arrow_frames = arrow_frames;
    wm.close_frames = close_frames;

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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.62)),
            GlobalZIndex(28),
            WorldMapOverlay,
        ))
        .with_children(|root| {
            // Outer antique gold frame so the inner 752x576 map stays pixel-exact
            root.spawn((
                Node {
                    padding: UiRect::all(Val::Px(2.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.10, 0.08, 0.05)),
                BorderColor::all(BORDER_GOLD),
                UiBlocker,
            ))
            .with_children(|frame| {
                frame
                    .spawn((
                        Node {
                            width: Val::Px(WORLD_MAP_W),
                            height: Val::Px(WORLD_MAP_H),
                            position_type: PositionType::Relative,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(if map_bg.is_some() {
                            Color::NONE
                        } else {
                            BG_MODAL
                        }),
                        WorldMapCanvas,
                    ))
                    .with_children(|canvas| {
                        // Authentic 752x576 Vietnamese VLTK world map artwork
                        if let Some(bg) = map_bg {
                            canvas.spawn((
                                ImageNode::new(bg),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(0.0),
                                    top: Val::Px(0.0),
                                    width: Val::Px(WORLD_MAP_W),
                                    height: Val::Px(WORLD_MAP_H),
                                    ..default()
                                },
                            ));
                        }

                        // Invisible clickable hotspots centered on each map dot (no boxes over text)
                        for &(wid, name, px, py) in WORLD_MAP_NODES {
                            canvas.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px((px - 16.0).clamp(2.0, WORLD_MAP_W - 34.0)),
                                    top: Val::Px((py - 16.0).clamp(2.0, WORLD_MAP_H - 34.0)),
                                    width: Val::Px(32.0),
                                    height: Val::Px(32.0),
                                    ..default()
                                },
                                WorldMapBtn {
                                    world_id: wid,
                                    name,
                                    x: px,
                                    y: py,
                                },
                            ));
                        }

                        // Subtle circular highlight dot on hovered node (never covers map labels)
                        canvas.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                width: Val::Px(10.0),
                                height: Val::Px(10.0),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(5.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 0.88, 0.34, 0.95)),
                            BorderColor::all(Color::srgb(0.18, 0.10, 0.04)),
                            Visibility::Hidden,
                            WorldMapHoverDot,
                        ));

                        // Current-location animated arrow (`arrow.spr`, 13x26)
                        if let Some(ah) = first_arrow {
                            canvas.spawn((
                                ImageNode::new(ah),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(0.0),
                                    top: Val::Px(0.0),
                                    width: Val::Px(13.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                                Visibility::Hidden,
                                WorldMapArrow,
                            ));
                        }

                        // Compact floating tooltip showing destination name + action hint
                        canvas
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(0.0),
                                    top: Val::Px(0.0),
                                    padding: UiRect::axes(Val::Px(9.0), Val::Px(3.5)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    display: Display::None,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.07, 0.05, 0.03, 0.93)),
                                BorderColor::all(BORDER_GOLD),
                                WorldMapHoverTip,
                            ))
                            .with_children(|tip| {
                                tip.spawn((
                                    Text::new(""),
                                    nowrap(),
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(12.5),
                                        ..default()
                                    },
                                    TextColor(TEXT_GOLD),
                                    WorldMapHoverText,
                                ));
                            });

                        // Authentic Vietnamese UI3 bottom close button (`205x19`, centered at bottom)
                        let close_left = (WORLD_MAP_W - WORLD_MAP_CLOSE_W) * 0.5;
                        if let Some(ch) = first_close {
                            canvas.spawn((
                                ImageNode::new(ch),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(close_left),
                                    top: Val::Px(553.0),
                                    width: Val::Px(WORLD_MAP_CLOSE_W),
                                    height: Val::Px(WORLD_MAP_CLOSE_H),
                                    ..default()
                                },
                                WorldMapCloseBtn,
                            ));
                        } else {
                            canvas
                                .spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(close_left),
                                        top: Val::Px(553.0),
                                        width: Val::Px(WORLD_MAP_CLOSE_W),
                                        height: Val::Px(WORLD_MAP_CLOSE_H),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.38, 0.14, 0.10)),
                                    BorderColor::all(BORDER_GOLD),
                                    WorldMapCloseBtn,
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Đóng [G / Esc]"),
                                        nowrap(),
                                        TextFont {
                                            font: font.clone().into(),
                                            font_size: FontSize::Px(12.0),
                                            ..default()
                                        },
                                        TextColor(TEXT_GOLD),
                                    ));
                                });
                        }
                    });
            });
        });
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct WorldMapQueries<'w, 's> {
    overlay_q: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<WorldMapOverlay>,
            Without<WorldMapArrow>,
            Without<WorldMapHoverDot>,
            Without<WorldMapHoverTip>,
        ),
    >,
    canvas_q: Query<
        'w,
        's,
        (&'static ComputedNode, &'static UiGlobalTransform),
        (With<WorldMapCanvas>, Without<WorldMapCloseBtn>),
    >,
    close_q: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static mut ImageNode>,
        ),
        (With<WorldMapCloseBtn>, Without<WorldMapArrow>),
    >,
    btns_q: Query<
        'w,
        's,
        (
            &'static WorldMapBtn,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    hover_dot_q: Query<
        'w,
        's,
        (&'static mut Node, &'static mut Visibility),
        (
            With<WorldMapHoverDot>,
            Without<WorldMapOverlay>,
            Without<WorldMapArrow>,
            Without<WorldMapHoverTip>,
            Without<WorldMapCloseBtn>,
        ),
    >,
    arrow_q: Query<
        'w,
        's,
        (
            &'static mut Node,
            &'static mut Visibility,
            &'static mut ImageNode,
        ),
        (
            With<WorldMapArrow>,
            Without<WorldMapOverlay>,
            Without<WorldMapHoverDot>,
            Without<WorldMapHoverTip>,
            Without<WorldMapCloseBtn>,
        ),
    >,
    tip_q: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<WorldMapHoverTip>,
            Without<WorldMapOverlay>,
            Without<WorldMapHoverDot>,
            Without<WorldMapArrow>,
        ),
    >,
    tip_txt_q: Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<WorldMapHoverText>>,
}

#[allow(clippy::too_many_arguments)]
pub fn update_world_map(
    f: Res<Form>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut wm: ResMut<WorldMapState>,
    mut q: WorldMapQueries,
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

    for mut n in &mut q.overlay_q {
        n.display = if wm.open { Display::Flex } else { Display::None };
    }
    if !wm.open {
        return;
    }

    let cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let pressed = mouse.pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left);

    // Close if user clicks outside the 752x576 world map canvas
    if released {
        if let Some(pt) = cursor {
            let in_canvas = q
                .canvas_q
                .iter()
                .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
            if !in_canvas {
                wm.open = false;
                audio.play_ui(UiSound::WndOpenClose);
                return;
            }
        }
    }

    // Authentic UI3 close button states (Up=0, Down=1, Over=2)
    for (cn, tf, img_opt) in &mut q.close_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        if let Some(mut img) = img_opt {
            let fidx = if hot && pressed {
                1
            } else if hot {
                2
            } else {
                0
            };
            if let Some(h) = wm.close_frames.get(fidx).or_else(|| wm.close_frames.first()) {
                if img.image != *h {
                    img.image = h.clone();
                }
            }
        }
        if hot && released {
            wm.open = false;
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
    }

    // Update animated current-location arrow (`arrow.spr`) with a subtle vertical bob
    let cur_node = WORLD_MAP_NODES.iter().find(|&&(wid, _, _, _)| wid == wm.current_world);
    let bob = (time.elapsed_secs() * 5.0).sin() * 2.0;
    for (mut node, mut vis, mut img) in &mut q.arrow_q {
        if let Some(&(_, _, px, py)) = cur_node {
            node.left = Val::Px((px - 6.5).clamp(2.0, WORLD_MAP_W - 15.0));
            node.top = Val::Px((py - 27.0 + bob).clamp(2.0, WORLD_MAP_H - 28.0));
            if !wm.arrow_frames.is_empty() {
                let fi = ((time.elapsed_secs() * 8.0) as usize) % wm.arrow_frames.len();
                let h = &wm.arrow_frames[fi];
                if img.image != *h {
                    img.image = h.clone();
                }
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Invisible hotspot hover + click-to-warp (pick closest node if hotspots overlap)
    let mut hovered_node: Option<(&'static str, f32, f32, bool, f32)> = None;
    for (btn, cn, tf) in &q.btns_q {
        let Some(pt) = cursor else { continue };
        if cn.size.x <= 0.0 || !cn.contains_point(*tf, pt) {
            continue;
        }
        let d2 = (pt - tf.translation).length_squared();
        if hovered_node.is_none_or(|(_, _, _, _, best_d2)| d2 < best_d2) {
            hovered_node = Some((btn.name, btn.x, btn.y, btn.world_id == wm.current_world, d2));
        }
        if released {
            let _ = net.tx.send(format!("warp {}", btn.world_id));
            wm.open = false;
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
    }

    for (mut dot_node, mut dot_vis) in &mut q.hover_dot_q {
        if let Some((_, px, py, _, _)) = hovered_node {
            dot_node.left = Val::Px((px - 5.0).clamp(1.0, WORLD_MAP_W - 11.0));
            dot_node.top = Val::Px((py - 5.0).clamp(1.0, WORLD_MAP_H - 11.0));
            *dot_vis = Visibility::Inherited;
        } else {
            *dot_vis = Visibility::Hidden;
        }
    }

    for mut tip_node in &mut q.tip_q {
        if let Some((name, px, py, is_cur, _)) = hovered_node {
            let (label, col) = if is_cur {
                (format!("{name} · Vị trí hiện tại"), TEXT_JADE)
            } else {
                (format!("{name} · Nhấp để dịch chuyển"), TEXT_GOLD)
            };
            let est_w = (label.chars().count() as f32 * 6.4 + 20.0).min(250.0);
            tip_node.display = Display::Flex;
            tip_node.left = Val::Px((px - est_w * 0.5).clamp(8.0, WORLD_MAP_W - est_w - 8.0));
            tip_node.top = Val::Px(if py > 56.0 { py - 44.0 } else { py + 16.0 });
            for (mut t, mut tc) in &mut q.tip_txt_q {
                if t.0 != label {
                    t.0 = label.clone();
                }
                tc.0 = col;
            }
        } else {
            tip_node.display = Display::None;
        }
    }
}

// ============================================================================
// 2. UiShop — NPC Shop (`Sale()` in Lua or `B`)
// ============================================================================

pub const SHOP_GEAR_CATALOG: &[(&str, &str, &str, i32)] = &[
    ("horse", "Chiến Mã (Xích Thố)", "Trang bị ô Ngựa · Nhấn [H] để lên/xuống ngựa", 500),
    ("gold_set", "Rương Trang Bị Hoàng Kim", "Nhận ngẫu nhiên 1 món An Bang / Định Quốc · Kích hoạt Vòng sáng Hoàng Kim", 10_000),
    ("weapon", "Vũ khí ngẫu nhiên", "Rèn vũ khí theo cấp hiện tại vào hành trang", 100),
    ("armor", "Y phục ngẫu nhiên", "May y phục theo cấp hiện tại vào hành trang", 120),
    ("boot", "Giày ngẫu nhiên", "Chế tác giày tăng tốc chạy vào hành trang", 80),
    ("belt", "Đai lưng ngẫu nhiên", "Chế tác đai lưng vào hành trang", 80),
    ("ring", "Nhẫn ngẫu nhiên", "Chế tác nhẫn ngũ hành vào hành trang", 150),
];

const SHOP_TABS: &[&str] = &["Thuốc Đỏ", "Thuốc Xanh", "Bình Vàng & Thể lực", "Trang bị"];

#[derive(Resource, Default)]
pub struct ShopState {
    pub open: bool,
    pub shop_id: i32,
    pub tab: usize,
}

#[derive(Component)]
pub struct ShopOverlay;

#[derive(Component)]
pub struct ShopCashText;

#[derive(Component)]
pub struct ShopTabBtn(pub usize);

#[derive(Component)]
pub struct ShopTabPage(pub usize);

#[derive(Component)]
pub struct ShopBuyBtn {
    pub key: String,
    pub qty: u16,
}

#[derive(Component)]
pub struct ShopCloseBtn;

#[derive(bevy::ecs::system::SystemParam)]
pub struct ShopInputParams<'w> {
    dialog: Res<'w, DialogState>,
    chat: Res<'w, ChatState>,
    minimap: Res<'w, crate::minimap::MinimapState>,
    actions: ResMut<'w, HudActions>,
    shop: ResMut<'w, ShopState>,
}

fn spawn_potion_shop_row(
    page: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    font: &Handle<Font>,
    detail: u8,
    level: i32,
    pot: &crate::hud_ui::ClientPotionDef,
) {
    let pot_icon = crate::ui::load_spr_frame(files, images, &pot.icon, 0);
    let summary = pot.effect_summary();
    let buy_key = format!("pot_{detail}_{level}");
    page.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(5.0)),
            ..default()
        },
        BackgroundColor(BG_CARD),
        BorderColor::all(BORDER_DIM),
    ))
    .with_children(|row| {
        row.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|left| {
            if let Some(h) = pot_icon {
                left.spawn((
                    ImageNode::new(h),
                    Node {
                        width: Val::Px(26.0),
                        height: Val::Px(26.0),
                        ..default()
                    },
                ));
            }
            left.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(1.0),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    Text::new(format!("{} ({}l)", pot.name, pot.price)),
                    nowrap(),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(12.5),
                        ..default()
                    },
                    TextColor(TEXT_MAIN),
                ));
                col.spawn((
                    Text::new(summary),
                    nowrap(),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(10.0),
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
            });
        });
        row.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|btns| {
            for qty in [1u16, 5u16] {
                let total = pot.price * qty as i32;
                btns.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(BG_BTN),
                    BorderColor::all(BORDER_GOLD),
                    ShopBuyBtn {
                        key: buy_key.clone(),
                        qty,
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(format!("x{qty} ({total}l)")),
                        nowrap(),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(10.5),
                            ..default()
                        },
                        TextColor(TEXT_GOLD),
                    ));
                });
            }
        });
    });
}

pub fn spawn_shop_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    potions: &PotionCatalog,
    font: Handle<Font>,
) {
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
                    width: Val::Px(540.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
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
                            Text::new("Hiệu Thuốc & Tiệm Tạp Hóa [B]"),
                            nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(14.5), ..default() },
                            TextColor(TEXT_GOLD),
                        ));
                        hdr.spawn((
                            Text::new("Ngân lượng: 500 lượng"),
                            nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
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

                // Category tabs
                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|trow| {
                        for (idx, &label) in SHOP_TABS.iter().enumerate() {
                            trow.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(5.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(if idx == 0 { BG_BTN_HI } else { BG_BTN }),
                                BorderColor::all(if idx == 0 { BORDER_GOLD } else { BORDER_DIM }),
                                ShopTabBtn(idx),
                            ))
                            .with_children(|tb| {
                                tb.spawn((
                                    Text::new(label),
                                    nowrap(),
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(TEXT_GOLD),
                                ));
                            });
                        }
                    });

                // Pages 0, 1, 2 (Potions) + Page 3 (Gear & Horse)
                let potion_pages: &[&[(u8, i32)]] = &[
                    &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5)],
                    &[(1, 1), (1, 2), (1, 3), (1, 4), (1, 5)],
                    &[(2, 1), (2, 2), (2, 3), (2, 4), (2, 5), (3, 1), (3, 4)],
                ];
                for (page_idx, entries) in potion_pages.iter().enumerate() {
                    panel
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                display: if page_idx == 0 { Display::Flex } else { Display::None },
                                ..default()
                            },
                            ShopTabPage(page_idx),
                        ))
                        .with_children(|page| {
                            for &(d, lv) in *entries {
                                if let Some(pot) = potions.0.get(&(d, lv)) {
                                    spawn_potion_shop_row(page, files, images, &font, d, lv, pot);
                                }
                            }
                        });
                }

                // Page 3: Gear & Horse
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            display: Display::None,
                            ..default()
                        },
                        ShopTabPage(3),
                    ))
                    .with_children(|page| {
                        for &(key, name, desc, price) in SHOP_GEAR_CATALOG {
                            page.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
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
                                        TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                                        TextColor(TEXT_MAIN),
                                    ));
                                    col.spawn((
                                        Text::new(desc),
                                        nowrap(),
                                        TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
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
                                    ShopBuyBtn {
                                        key: key.to_string(),
                                        qty: 1,
                                    },
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(format!("Mua ({price}l)")),
                                        nowrap(),
                                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                                        TextColor(TEXT_GOLD),
                                    ));
                                });
                            });
                        }
                    });
            });
        });
}

pub fn update_shop_ui(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    stats: Res<PlayerStats>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut inp: ShopInputParams,
    mut overlay_q: Query<&mut Node, (With<ShopOverlay>, Without<ShopTabPage>)>,
    mut page_q: Query<(&ShopTabPage, &mut Node), Without<ShopOverlay>>,
    mut cash_q: Query<&mut Text, With<ShopCashText>>,
    close_q: Query<
        (&ComputedNode, &UiGlobalTransform),
        (With<ShopCloseBtn>, Without<ShopTabBtn>, Without<ShopBuyBtn>),
    >,
    mut tabs_q: Query<
        (&ShopTabBtn, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor, &mut BorderColor),
        (Without<ShopCloseBtn>, Without<ShopBuyBtn>),
    >,
    mut btns_q: Query<
        (&ShopBuyBtn, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor),
        (Without<ShopCloseBtn>, Without<ShopTabBtn>),
    >,
) {
    if !f.in_game {
        return;
    }
    if std::mem::take(&mut inp.actions.open_shop) {
        inp.shop.open = !inp.shop.open;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if !inp.chat.typing && !inp.minimap.blocks_keyboard() && !inp.dialog.open {
        if keys.just_pressed(KeyCode::KeyB) {
            inp.shop.open = !inp.shop.open;
            audio.play_ui(UiSound::WndOpenClose);
        } else if keys.just_pressed(KeyCode::Escape) && inp.shop.open {
            inp.shop.open = false;
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    for mut n in &mut overlay_q {
        n.display = if inp.shop.open { Display::Flex } else { Display::None };
    }
    if !inp.shop.open {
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
                inp.shop.open = false;
                audio.play_ui(UiSound::WndOpenClose);
                return;
            }
        }
    }

    for (tab_btn, cn, tf, mut bg, mut border) in &mut tabs_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        if hot && released && inp.shop.tab != tab_btn.0 {
            inp.shop.tab = tab_btn.0;
            audio.play_ui(UiSound::WndOpenClose);
        }
        let active = inp.shop.tab == tab_btn.0;
        bg.0 = if active || hot { BG_BTN_HI } else { BG_BTN };
        *border = BorderColor::all(if active { BORDER_GOLD } else { BORDER_DIM });
    }

    for (page, mut node) in &mut page_q {
        let want = if page.0 == inp.shop.tab {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }

    for (btn, cn, tf, mut bg) in &mut btns_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        bg.0 = if hot { BG_BTN_HI } else { BG_BTN };
        if hot && released {
            if btn.qty > 1 {
                let _ = net.tx.send(format!("buy {} {}", btn.key, btn.qty));
            } else {
                let _ = net.tx.send(format!("buy {}", btn.key));
            }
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
                    text: "[Phím tắt] Enter: Chat · H: Lên ngựa · G: Bản đồ TG · B: Cửa hàng · 1/2/3: Uống thuốc".into(),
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

    pub fn push_sys(&mut self, msg: impl AsRef<str>) {
        let cleaned = crate::dialog_ui::strip_jx_tags(msg.as_ref())
            .trim()
            .to_string();
        if cleaned.is_empty() {
            return;
        }
        self.push("other", format!("[Hệ thống] {cleaned}"), TEXT_GOLD);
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
// 4. Horse Riding (`H` / toolbar button) & Quick-Slot Potions (`1/2/3`)
// ============================================================================

#[derive(Component)]
pub struct HorseAura;

pub fn handle_horse_and_potions(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    ui_state: Res<InGameUiState>,
    inv: Res<crate::inv_ui::InventoryState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut actions: ResMut<HudActions>,
    stats: Res<PlayerStats>,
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
    if dialog.dead || stats.hp <= 0 {
        actions.use_potion = None;
    } else if !chat.typing && !minimap.blocks_keyboard() && !dialog.open {
        if keys.just_pressed(KeyCode::KeyH) || std::mem::take(&mut actions.toggle_horse) {
            let _ = net.tx.send("horse".into());
            audio.play_ui(UiSound::WndOpenClose);
        }
        let allow_pot_hotkeys = !(ui_state.inventory_open && inv.hovered_is_medicine());
        let pot_slot = if allow_pot_hotkeys && keys.just_pressed(KeyCode::Digit1) {
            Some(1u8)
        } else if allow_pot_hotkeys && keys.just_pressed(KeyCode::Digit2) {
            Some(2u8)
        } else if allow_pot_hotkeys && keys.just_pressed(KeyCode::Digit3) {
            Some(3u8)
        } else {
            actions.use_potion.take()
        };
        if let Some(slot) = pot_slot {
            let _ = net.tx.send(format!("usepotion {slot}"));
        }
    }

    // Legacy flat HorseAura hidden now that PlayerHorse renders the real 8-dir steed sprite
    if let (Ok(_p), Ok((_tf, mut vis))) = (player_q.single(), aura_q.single_mut()) {
        *vis = Visibility::Hidden;
    }
}

// ============================================================================
// 5. KMissle — Data-Driven Skill Projectiles & Impact Burst Visuals
// ============================================================================

/// Map screen-space vector `(vx, vy_screen)` (down positive) to `dirs` evenly spaced directions
/// clockwise starting from South (matching `KMissleRes` and `npcres::dir8_from_screen`).
pub fn dir_from_screen(vx: f32, vy_screen: f32, dirs: usize) -> usize {
    if dirs <= 1 {
        return 0;
    }
    let angle = (-vx).atan2(vy_screen).rem_euclid(std::f32::consts::TAU);
    ((angle / std::f32::consts::TAU) * dirs as f32).round() as usize % dirs
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimInfo {
    pub total_frames: usize,
    pub dirs: usize,
    pub interval: u32,
}

impl AnimInfo {
    pub fn parse(cell: &str) -> Self {
        let mut parts = cell.split(',').filter_map(|s| s.trim().parse::<u32>().ok());
        let total_frames = parts.next().unwrap_or(0) as usize;
        let dirs = parts.next().unwrap_or(1).max(1) as usize;
        let interval = parts.next().unwrap_or(1).max(1);
        Self {
            total_frames,
            dirs,
            interval,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MissleDef {
    #[allow(dead_code)]
    pub id: u16,
    pub move_kind: i32,
    pub height: i32,
    pub speed: i32,
    pub life_time: i32,
    pub loop_play: bool,
    pub fly_spr: String,
    pub fly_info: AnimInfo,
    pub fly_snd: String,
    pub vanish_spr: String,
    pub vanish_info: AnimInfo,
    pub vanish_snd: String,
    pub collide_spr: String,
    pub collide_info: AnimInfo,
    pub collide_snd: String,
}

#[derive(Resource, Default)]
pub struct MissleCatalog(pub HashMap<u16, MissleDef>);

impl MissleCatalog {
    pub fn load(files: &Files) -> Self {
        let mut map = HashMap::new();
        let Some(txt) = files.text("settings/Missles.txt") else {
            warn!("missing settings/Missles.txt");
            return Self(map);
        };
        let mut lines = txt.lines();
        let Some(hdr_line) = lines.next() else {
            return Self(map);
        };
        let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
        let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
        let Some(c_id) = col("MissleId") else {
            return Self(map);
        };
        let c_mk = col("MoveKind");
        let c_h = col("MissleHeight");
        let c_spd = col("Speed");
        let c_lt = col("LifeTime");
        let c_loop = col("LoopPlay");
        let c_a2 = col("AnimFile2");
        let c_i2 = col("AnimFileInfo2");
        let c_s2 = col("SndFile2");
        let c_a3 = col("AnimFile3");
        let c_i3 = col("AnimFileInfo3");
        let c_s3 = col("SndFile3");
        let c_a4 = col("AnimFile4");
        let c_i4 = col("AnimFileInfo4");
        let c_s4 = col("SndFile4");

        let cell_str = |cells: &[&str], idx: Option<usize>| -> String {
            idx.and_then(|i| cells.get(i))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        let cell_i32 = |cells: &[&str], idx: Option<usize>| -> i32 {
            idx.and_then(|i| cells.get(i))
                .and_then(|s| s.trim().parse::<i32>().ok())
                .unwrap_or(0)
        };

        for line in lines {
            let cells: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            let Ok(id) = cells.get(c_id).map(|s| s.trim()).unwrap_or("").parse::<u16>() else {
                continue;
            };
            map.insert(
                id,
                MissleDef {
                    id,
                    move_kind: cell_i32(&cells, c_mk),
                    height: cell_i32(&cells, c_h),
                    speed: cell_i32(&cells, c_spd),
                    life_time: cell_i32(&cells, c_lt),
                    loop_play: cell_i32(&cells, c_loop) != 0,
                    fly_spr: clean_asset_path(&cell_str(&cells, c_a2)),
                    fly_info: AnimInfo::parse(&cell_str(&cells, c_i2)),
                    fly_snd: clean_asset_path(&cell_str(&cells, c_s2)),
                    vanish_spr: clean_asset_path(&cell_str(&cells, c_a3)),
                    vanish_info: AnimInfo::parse(&cell_str(&cells, c_i3)),
                    vanish_snd: clean_asset_path(&cell_str(&cells, c_s3)),
                    collide_spr: clean_asset_path(&cell_str(&cells, c_a4)),
                    collide_info: AnimInfo::parse(&cell_str(&cells, c_i4)),
                    collide_snd: clean_asset_path(&cell_str(&cells, c_s4)),
                },
            );
        }
        info!("loaded {} client missle definitions", map.len());
        Self(map)
    }

    pub fn for_skill<'a>(&'a self, skills: &SkillCatalog, skill_id: u16) -> Option<&'a MissleDef> {
        let meta = skills.0.get(&skill_id)?;
        if meta.child_skill_id == 0 {
            return None;
        }
        self.0.get(&meta.child_skill_id)
    }
}

#[derive(Component)]
pub struct SkillMissile {
    pub start_scene: Vec2,
    pub target_scene: Vec2,
    pub dir_vec: Vec2,
    pub height: i32,
    pub t: f32,
    pub duration: f32,
    pub stationary: bool,
    pub loop_play: bool,
    pub interval: u32,
    pub spr_path: String,
    pub end_spr: String,
    pub end_info: AnimInfo,
    pub end_snd: String,
}

#[derive(Component)]
pub struct ImpactBurst {
    pub scene_pos: Vec2,
    pub height: i32,
    pub t: f32,
    pub duration: f32,
    pub spr_path: String,
}

fn position_spr_effect(
    files: &Files,
    cache: &mut crate::AnimCache,
    images: &mut Assets<Image>,
    spr_path: &str,
    frame_idx: usize,
    scene_pos: Vec2,
    height: i32,
    z_bias: f32,
    tf: &mut Transform,
    sp: &mut Sprite,
    vis: &mut Visibility,
) -> Option<(usize, usize)> {
    let spr = files.spr(spr_path)?;
    let dirs = (spr.directions as usize).max(1);
    let fpd = (spr.frames.len() / dirs).max(1);
    let clamped_frame = frame_idx.min(spr.frames.len().saturating_sub(1));
    if let (Some(f), Some(img)) = (
        spr.frame(clamped_frame),
        cache.get_or_insert(images, spr_path, &spr, clamped_frame),
    ) {
        if sp.image != img {
            sp.image = img;
        }
        let (cx, cy) = spr.ref_spot();
        let base_x = scene_pos.x;
        let base_y = -scene_pos.y * 0.5 + (height as f32) * 0.866;
        let z = crate::world::depth(scene_pos.y * 0.5) + z_bias;
        tf.translation = Vec3::new(
            base_x + (f.offset_x as i32 - cx) as f32,
            base_y - (f.offset_y as i32 - cy) as f32,
            z,
        );
        *vis = Visibility::Visible;
        Some((dirs, fpd))
    } else {
        None
    }
}

fn burst_duration(files: &Files, spr_path: &str, info: AnimInfo) -> f32 {
    let fpd = if info.total_frames > 0 {
        (info.total_frames / info.dirs.max(1)).max(1)
    } else if let Some(spr) = files.spr(spr_path) {
        let dirs = (spr.directions as usize).max(1);
        (spr.frames.len() / dirs).max(1)
    } else {
        6
    };
    let interval = info.interval.clamp(1, 3);
    let ticks = (fpd as u32 * interval).max(3);
    (ticks as f32 / GAME_FPS).clamp(0.18, 1.2)
}

fn spawn_impact_burst(
    commands: &mut Commands,
    files: &Files,
    spr_path: &str,
    info: AnimInfo,
    scene_pos: Vec2,
    height: i32,
) {
    if spr_path.is_empty() {
        return;
    }
    let duration = burst_duration(files, spr_path, info);
    commands.spawn((
        Sprite::default(),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(
            scene_pos.x,
            -scene_pos.y * 0.5 + (height as f32) * 0.866,
            crate::world::depth(scene_pos.y * 0.5) + 0.06,
        ),
        Visibility::Hidden,
        ImpactBurst {
            scene_pos,
            height,
            t: 0.0,
            duration,
            spr_path: spr_path.to_string(),
        },
    ));
}

pub fn tick_skill_missiles(
    mut commands: Commands,
    time: Res<Time>,
    files: Res<Files>,
    skills: Res<SkillCatalog>,
    missles: Res<MissleCatalog>,
    stats: Res<PlayerStats>,
    audio: Res<Audio>,
    mut cache: ResMut<crate::AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut actions: ResMut<HudActions>,
    mut missiles: Query<(Entity, &mut Transform, &mut Sprite, &mut Visibility, &mut SkillMissile)>,
    mut bursts: Query<
        (Entity, &mut Transform, &mut Sprite, &mut Visibility, &mut ImpactBurst),
        Without<SkillMissile>,
    >,
) {
    for (skill_id, from_scene, to_scene) in actions.pending_missiles.drain(..) {
        if let Some(meta) = skills.0.get(&skill_id) {
            audio.play_skill_sfx(meta.cast_snd(stats.sex));
        }
        let Some(def) = missles.for_skill(&skills, skill_id) else {
            continue;
        };
        if def.fly_spr.is_empty() {
            audio.play_skill_sfx(&def.fly_snd);
            continue;
        }
        audio.play_skill_sfx(&def.fly_snd);
        let dir_vec = to_scene - from_scene;
        if def.move_kind == 0 {
            let fpd = if def.fly_info.total_frames > 0 {
                (def.fly_info.total_frames / def.fly_info.dirs.max(1)).max(1)
            } else {
                8
            };
            let interval = def.fly_info.interval.max(1);
            let ticks = (fpd as u32 * interval).max(def.life_time.max(0) as u32).max(4);
            let duration = (ticks as f32 / GAME_FPS).clamp(0.25, 1.8);
            let (end_spr, end_info, end_snd) = if !def.vanish_spr.is_empty() {
                (def.vanish_spr.clone(), def.vanish_info, def.vanish_snd.clone())
            } else {
                (def.collide_spr.clone(), def.collide_info, def.collide_snd.clone())
            };
            commands.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::from_xyz(
                    to_scene.x,
                    -to_scene.y * 0.5 + (def.height as f32) * 0.866,
                    crate::world::depth(to_scene.y * 0.5) + 0.05,
                ),
                Visibility::Hidden,
                SkillMissile {
                    start_scene: to_scene,
                    target_scene: to_scene,
                    dir_vec,
                    height: def.height,
                    t: 0.0,
                    duration,
                    stationary: true,
                    loop_play: def.loop_play,
                    interval,
                    spr_path: def.fly_spr.clone(),
                    end_spr,
                    end_info,
                    end_snd,
                },
            ));
        } else {
            let speed_per_sec = (def.speed.max(8) as f32) * GAME_FPS;
            let dist = from_scene.distance(to_scene).max(1.0);
            let duration = (dist / speed_per_sec).clamp(0.10, 0.75);
            let (end_spr, end_info, end_snd) = if !def.collide_spr.is_empty() {
                (def.collide_spr.clone(), def.collide_info, def.collide_snd.clone())
            } else {
                (def.vanish_spr.clone(), def.vanish_info, def.vanish_snd.clone())
            };
            commands.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::from_xyz(
                    from_scene.x,
                    -from_scene.y * 0.5 + (def.height as f32) * 0.866,
                    crate::world::depth(from_scene.y * 0.5) + 0.05,
                ),
                Visibility::Hidden,
                SkillMissile {
                    start_scene: from_scene,
                    target_scene: to_scene,
                    dir_vec,
                    height: def.height,
                    t: 0.0,
                    duration,
                    stationary: false,
                    loop_play: def.loop_play,
                    interval: def.fly_info.interval.max(1),
                    spr_path: def.fly_spr.clone(),
                    end_spr,
                    end_info,
                    end_snd,
                },
            ));
        }
    }

    for (skill_id, target_scene) in actions.pending_hit_impacts.drain(..) {
        let Some(def) = missles.for_skill(&skills, skill_id) else {
            continue;
        };
        if def.fly_spr.is_empty() && !def.collide_spr.is_empty() {
            spawn_impact_burst(
                &mut commands,
                &files,
                &def.collide_spr,
                def.collide_info,
                target_scene,
                def.height,
            );
            audio.play_skill_sfx(&def.collide_snd);
        }
    }

    let dt = time.delta_secs();
    for (e, mut tf, mut sp, mut vis, mut m) in &mut missiles {
        m.t += dt;
        let u = (m.t / m.duration).clamp(0.0, 1.0);
        let scene_pos = if m.stationary {
            m.target_scene
        } else {
            m.start_scene.lerp(m.target_scene, u)
        };
        if let Some(spr) = files.spr(&m.spr_path) {
            let dirs = (spr.directions as usize).max(1);
            let fpd = (spr.frames.len() / dirs).max(1);
            let dir = dir_from_screen(m.dir_vec.x, m.dir_vec.y * 0.5, dirs);
            let frame_in_dir = if m.loop_play {
                ((m.t * GAME_FPS / m.interval.max(1) as f32) as usize) % fpd
            } else {
                ((u * fpd as f32) as usize).min(fpd - 1)
            };
            let frame_idx = dir * fpd + frame_in_dir;
            position_spr_effect(
                &files,
                &mut cache,
                &mut images,
                &m.spr_path,
                frame_idx,
                scene_pos,
                m.height,
                0.05,
                &mut tf,
                &mut sp,
                &mut vis,
            );
            sp.color = Color::WHITE;
        }

        if u >= 1.0 {
            let end_spr = m.end_spr.clone();
            let end_info = m.end_info;
            let end_snd = m.end_snd.clone();
            let tp = m.target_scene;
            let h = m.height;
            commands.entity(e).despawn();
            if !end_spr.is_empty() {
                spawn_impact_burst(&mut commands, &files, &end_spr, end_info, tp, h);
                audio.play_skill_sfx(&end_snd);
            }
        }
    }

    for (e, mut tf, mut sp, mut vis, mut b) in &mut bursts {
        b.t += dt;
        let u = (b.t / b.duration).clamp(0.0, 1.0);
        if let Some(spr) = files.spr(&b.spr_path) {
            let dirs = (spr.directions as usize).max(1);
            let fpd = (spr.frames.len() / dirs).max(1);
            let frame_idx = ((u * fpd as f32) as usize).min(fpd - 1);
            position_spr_effect(
                &files,
                &mut cache,
                &mut images,
                &b.spr_path,
                frame_idx,
                b.scene_pos,
                b.height,
                0.06,
                &mut tf,
                &mut sp,
                &mut vis,
            );
            sp.color = Color::srgba(1.0, 1.0, 1.0, (1.0 - u * 0.2).clamp(0.0, 1.0));
        }
        if u >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

#[allow(dead_code)]
pub fn _keep_hud_action_import(_: HudBtnAction) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn dir_from_screen_maps_1_8_16_directions() {
        assert_eq!(dir_from_screen(1.0, -1.0, 1), 0);
        assert_eq!(dir_from_screen(0.0, 1.0, 8), 0);   // S
        assert_eq!(dir_from_screen(-1.0, 1.0, 8), 1);  // SW
        assert_eq!(dir_from_screen(-1.0, 0.0, 8), 2);  // W
        assert_eq!(dir_from_screen(-1.0, -1.0, 8), 3); // NW
        assert_eq!(dir_from_screen(0.0, -1.0, 8), 4);  // N
        assert_eq!(dir_from_screen(1.0, -1.0, 8), 5);  // NE
        assert_eq!(dir_from_screen(1.0, 0.0, 8), 6);   // E
        assert_eq!(dir_from_screen(1.0, 1.0, 8), 7);   // SE

        assert_eq!(dir_from_screen(0.0, 1.0, 16), 0);   // S
        assert_eq!(dir_from_screen(-1.0, 0.0, 16), 4);  // W
        assert_eq!(dir_from_screen(0.0, -1.0, 16), 8);  // N
        assert_eq!(dir_from_screen(1.0, 0.0, 16), 12);  // E
    }

    #[test]
    fn loads_skills_and_missles_from_client_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let skills = SkillCatalog::load(&files);
        let missles = MissleCatalog::load(&files);

        // 53 (Đoản binh vật lý / đánh thường cận chiến) -> M63, không có fly_spr, hit ra 刀剑爆炸.spr
        let m53 = missles.for_skill(&skills, 53).expect("skill 53 missle");
        assert_eq!(m53.id, 63);
        assert!(m53.fly_spr.is_empty());
        assert!(m53.collide_spr.ends_with("刀剑爆炸.spr"), "got {}", m53.collide_spr);
        assert!(files.spr(&m53.collide_spr).is_some(), "missing {}", m53.collide_spr);
        assert!(skills.0[&53].cast_snd(0).is_empty(), "0 in ManCastSnd should clean to empty");

        // 2 (Đánh xa cơ bản) -> M65, 远程攻击.spr (16 hướng)
        let m2 = missles.for_skill(&skills, 2).expect("skill 2 missle");
        assert_eq!(m2.id, 65);
        assert!(m2.fly_spr.ends_with("远程攻击.spr"));
        assert_eq!(m2.fly_info.dirs, 16);
        assert!(files.spr(&m2.fly_spr).is_some());

        // 63 (Độc Sa Chưởng) -> M30, không fly_spr, trúng đòn nổ bz_du1_爆炸.spr
        let m63 = missles.for_skill(&skills, 63).expect("skill 63 missle");
        assert_eq!(m63.id, 30);
        assert!(m63.fly_spr.is_empty());
        assert!(m63.collide_spr.ends_with("bz_du1_爆炸.spr"));
        assert!(files.spr(&m63.collide_spr).is_some());

        // 65 (Huyết Đao Độc Sát) -> M31, wdu_02_大手印.spr + bz_du1_爆炸.spr
        let m65 = missles.for_skill(&skills, 65).expect("skill 65 missle");
        assert_eq!(m65.id, 31);
        assert!(m65.fly_spr.ends_with("wdu_02_大手印.spr"));
        assert!(m65.collide_spr.ends_with("bz_du1_爆炸.spr"));
        assert!(files.spr(&m65.fly_spr).is_some());
        assert!(files.spr(&m65.collide_spr).is_some());

        // 68 (U Minh Khô Lâu) -> M32, wdu_03_骷髅炸弹.spr (16 hướng) + bz_du2_爆炸.spr
        let m68 = missles.for_skill(&skills, 68).expect("skill 68 missle");
        assert_eq!(m68.id, 32);
        assert!(m68.fly_spr.ends_with("wdu_03_骷髅炸弹.spr"));
        assert_eq!(m68.fly_info.dirs, 16);
        assert!(m68.collide_spr.ends_with("bz_du2_爆炸.spr"));
        assert!(files.spr(&m68.fly_spr).is_some());
        assert!(files.spr(&m68.collide_spr).is_some());

        // 71 (Thiên Cương Địa Sát) -> M33, MoveKind=0 (tại chỗ), wdu_04_九阴白骨抓.spr + vanish wdu_04_九阴白骨抓消亡.spr
        let m71 = missles.for_skill(&skills, 71).expect("skill 71 missle");
        assert_eq!(m71.id, 33);
        assert_eq!(m71.move_kind, 0);
        assert!(m71.fly_spr.ends_with("wdu_04_九阴白骨抓.spr"));
        assert!(m71.vanish_spr.ends_with("wdu_04_九阴白骨抓消亡.spr"));
        assert!(files.spr(&m71.fly_spr).is_some());
        assert!(files.spr(&m71.vanish_spr).is_some());

        // 45, 80, 128, 135, 153
        let expected = [
            (45u16, "tm_03_霹雳弹.spr"),
            (80u16, "mag_em_01_飘雪穿云.spr"),
            (128u16, "mag_gb_05_亢龙有悔.spr"),
            (135u16, "mag_tr_01_残阳如雪.spr"),
            (153u16, "wd_01_怒雷指.spr"),
        ];
        for (sid, spr_tail) in expected {
            let m = missles.for_skill(&skills, sid).unwrap_or_else(|| panic!("missing missle for {sid}"));
            assert!(
                m.fly_spr.ends_with(spr_tail),
                "skill {sid}: expected *{spr_tail}, got {}",
                m.fly_spr
            );
            assert!(files.spr(&m.fly_spr).is_some(), "missing SPR {}", m.fly_spr);
        }
    }

    #[test]
    fn authentic_world_map_assets_and_long_tuyen_thon_node_load() {
        assert!(
            WORLD_MAP_NODES
                .iter()
                .any(|&(wid, name, x, y)| wid == 174 && name == "Long Tuyền Thôn" && x > 0.0 && y > 0.0),
            "Long Tuyền Thôn (174) missing from WORLD_MAP_NODES"
        );
        for &(wid, _, x, y) in WORLD_MAP_NODES {
            assert!(
                (0.0..=WORLD_MAP_W).contains(&x) && (0.0..=WORLD_MAP_H).contains(&y),
                "world {wid} MapPos ({x}, {y}) outside {WORLD_MAP_W}x{WORLD_MAP_H}"
            );
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let mut images = Assets::<Image>::default();
        let bg = crate::ui::load_spr_frame(&files, &mut images, WORLD_MAP_SPR, 0)
            .expect("authentic Vietnamese VLTK world map SPR missing");
        let img = images.get(&bg).expect("world map image");
        assert_eq!((img.width(), img.height()), (WORLD_MAP_W as u32, WORLD_MAP_H as u32));
        assert!(files.spr(WORLD_MAP_ARROW_SPR).is_some(), "arrow.spr missing");
        let close_spr = files.spr(WORLD_MAP_CLOSE_SPR).expect("close spr missing");
        assert_eq!((close_spr.width as f32, close_spr.height as f32), (WORLD_MAP_CLOSE_W, WORLD_MAP_CLOSE_H));
    }
}
