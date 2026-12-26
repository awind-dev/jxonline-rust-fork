//! Authentic Minh Phụng / Võ Lâm Truyền Kỳ gameplay & UI systems:
//! 1. `UiWorldMap` — World map modal (`G` or minimap world-map icon) with click-to-warp across loaded maps.
//! 2. `UiShop` — NPC Shop modal (`Sale()` in Lua or `B`) to buy potions & equipment with silver.
//! 3. Horse Riding visual aura & `H` / toolbar toggle (`horse` command).
//! 4. `KMissle` flying skill projectiles & impact burst visual effects.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::bitmap_font::BitmapText;
use crate::audio::{Audio, UiSound};
use crate::chat_ui::ChatState;
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    clean_asset_path, HudActions, HudBtnAction, InGameUiState, MagicItemCatalog, PlayerStats,
    PotionCatalog, SkillCatalog, UiBlocker, GAME_FPS,
};
use crate::item_face::{item_back, item_glow, spawn_item_back, spawn_item_ring, ItemFace, GRID_INSET};
use crate::ui_manager::{HeldClickGuard, UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};
use crate::window_drag::{MovableWindow, MovedWindows};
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

// ============================================================================
// 1. UiWorldMap — Physical-Coordinate Pure Rust World Map (`G` or Minimap btn)
// ============================================================================

const WORLD_MAP_CANVAS_W: f32 = 754.0;
const WORLD_MAP_CANVAS_H: f32 = 578.0;
const WORLD_MAP_W: f32 = WORLD_MAP_CANVAS_W;
const WORLD_MAP_H: f32 = WORLD_MAP_CANVAS_H;

const WORLD_MAP_BOX_H: f32 = 20.0;
const WORLD_MAP_BOX_GAP: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorldMapKind {
    City,
    Town,
    Sect,
    Field,
}

#[derive(Clone, Copy, Debug)]
pub struct WorldMapNode {
    pub world_id: i32,
    pub name: &'static str,
    /// Exact physical `(x, y)` from `settings/maplist.ini` (`<id>_MapPos=x,y`).
    pub x: f32,
    pub y: f32,
    pub kind: WorldMapKind,
}

/// Loaded maps placed at their exact physical `(x, y)` coordinates from `maplist.ini`
/// (`*_MapPos`), scaled onto a clean pure-Rust canvas with automatic overlap separation.
pub const WORLD_MAP_NODES: &[WorldMapNode] = &[
    // Tây Bắc
    WorldMapNode { world_id: 131, name: "Côn Lôn Phái", x: 50.0, y: 164.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 121, name: "Long Môn Trấn", x: 145.0, y: 233.0, kind: WorldMapKind::Town },
    WorldMapNode { world_id: 7, name: "Tần Lăng", x: 233.0, y: 244.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 1, name: "Phượng Tường", x: 169.0, y: 287.0, kind: WorldMapKind::City },
    WorldMapNode { world_id: 2, name: "Hoa Sơn", x: 242.0, y: 291.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 99, name: "Vĩnh Lạc Trấn", x: 194.0, y: 322.0, kind: WorldMapKind::Town },
    // Trung Nguyên
    WorldMapNode { world_id: 49, name: "Thiên Nhẫn Giáo", x: 503.0, y: 214.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 103, name: "Thiếu Lâm Phái", x: 370.0, y: 259.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 37, name: "Biện Kinh", x: 424.0, y: 252.0, kind: WorldMapKind::City },
    WorldMapNode { world_id: 115, name: "Cái Bang", x: 528.0, y: 263.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 90, name: "Phục Ngưu Sơn", x: 303.0, y: 286.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 100, name: "Chu Tiên Trấn", x: 437.0, y: 285.0, kind: WorldMapKind::Town },
    WorldMapNode { world_id: 92, name: "Thục Cương Sơn", x: 493.0, y: 282.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 80, name: "Dương Châu", x: 555.0, y: 293.0, kind: WorldMapKind::City },
    WorldMapNode { world_id: 81, name: "Võ Đang Phái", x: 377.0, y: 335.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 101, name: "Đạo Hương Thôn", x: 501.0, y: 328.0, kind: WorldMapKind::Town },
    WorldMapNode { world_id: 78, name: "Tương Dương", x: 421.0, y: 342.0, kind: WorldMapKind::City },
    // Tây Nam
    WorldMapNode { world_id: 21, name: "Thanh Thành Sơn", x: 85.0, y: 381.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 11, name: "Thành Đô", x: 145.0, y: 387.0, kind: WorldMapKind::City },
    WorldMapNode { world_id: 13, name: "Nga Mi Phái", x: 35.0, y: 410.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 20, name: "Giang Tân Thôn", x: 195.0, y: 416.0, kind: WorldMapKind::Town },
    WorldMapNode { world_id: 25, name: "Đường Môn", x: 159.0, y: 452.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 162, name: "Đại Lý Phủ", x: 190.0, y: 476.0, kind: WorldMapKind::City },
    WorldMapNode { world_id: 154, name: "Thúy Yên Môn", x: 260.0, y: 507.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 153, name: "Thạch Cổ Trấn", x: 198.0, y: 513.0, kind: WorldMapKind::Town },
    // Lưỡng Hồ
    WorldMapNode { world_id: 53, name: "Ba Lăng Huyện", x: 351.0, y: 391.0, kind: WorldMapKind::Town },
    WorldMapNode { world_id: 59, name: "Thiên Vương Bang", x: 427.0, y: 402.0, kind: WorldMapKind::Sect },
    WorldMapNode { world_id: 55, name: "Đào Hoa Nguyên", x: 260.0, y: 446.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 70, name: "Vũ Lăng Sơn", x: 324.0, y: 428.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 68, name: "Thanh Loa Đảo", x: 400.0, y: 405.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 56, name: "Hành Sơn Phái", x: 426.0, y: 446.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 74, name: "Thần Nông Giá", x: 342.0, y: 498.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 54, name: "Nam Nhạc Trấn", x: 399.0, y: 486.0, kind: WorldMapKind::Town },
    // Giang Nam
    WorldMapNode { world_id: 176, name: "Lâm An Phủ", x: 545.0, y: 342.0, kind: WorldMapKind::City },
    WorldMapNode { world_id: 179, name: "La Tiêu Sơn", x: 543.0, y: 376.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 195, name: "Nhạn Đãng Sơn", x: 596.0, y: 367.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 193, name: "Vũ Di Sơn", x: 560.0, y: 414.0, kind: WorldMapKind::Field },
    WorldMapNode { world_id: 174, name: "Long Tuyền Thôn", x: 489.0, y: 431.0, kind: WorldMapKind::Town },
    WorldMapNode { world_id: 183, name: "Ngũ Độc Giáo", x: 553.0, y: 463.0, kind: WorldMapKind::Sect },
];

#[derive(Clone, Copy, Debug)]
struct PlacedWorldMapBox {
    node: WorldMapNode,
    cx: f32,
    cy: f32,
    anchor_x: f32,
    anchor_y: f32,
    w: f32,
    h: f32,
}

fn project_world_map_pos(mx: f32, my: f32) -> (f32, f32) {
    (
        mx.clamp(36.0, WORLD_MAP_CANVAS_W - 36.0),
        my.clamp(18.0, WORLD_MAP_CANVAS_H - 38.0),
    )
}

/// Place each landmark box at its projected physical `(x, y)` coordinate and run a
/// lightweight deterministic AABB separation pass so nearby boxes never overlap while
/// preserving true geographic distances and relative directions.
fn resolve_world_map_layout(nodes: &[WorldMapNode]) -> Vec<PlacedWorldMapBox> {
    let mut boxes: Vec<PlacedWorldMapBox> = nodes
        .iter()
        .map(|&node| {
            let (ax, ay) = project_world_map_pos(node.x, node.y);
            let w = (node.name.chars().count() as f32 * 6.4 + 14.0).max(58.0);
            PlacedWorldMapBox {
                node,
                cx: ax,
                cy: ay,
                anchor_x: ax,
                anchor_y: ay,
                w,
                h: WORLD_MAP_BOX_H,
            }
        })
        .collect();

    for _ in 0..80 {
        let mut moved = false;
        for i in 0..boxes.len() {
            for j in (i + 1)..boxes.len() {
                let dx = boxes[j].cx - boxes[i].cx;
                let dy = boxes[j].cy - boxes[i].cy;
                let ox = (boxes[i].w + boxes[j].w) * 0.5 + WORLD_MAP_BOX_GAP - dx.abs();
                let oy = (boxes[i].h + boxes[j].h) * 0.5 + WORLD_MAP_BOX_GAP - dy.abs();
                if ox > 0.0 && oy > 0.0 {
                    moved = true;
                    if ox < oy {
                        let push = ox * 0.52 * if dx >= 0.0 { 1.0 } else { -1.0 };
                        boxes[i].cx -= push;
                        boxes[j].cx += push;
                    } else {
                        let push = oy * 0.52 * if dy >= 0.0 { 1.0 } else { -1.0 };
                        boxes[i].cy -= push;
                        boxes[j].cy += push;
                    }
                }
            }
        }
        for b in &mut boxes {
            b.cx += (b.anchor_x - b.cx) * 0.04;
            b.cy += (b.anchor_y - b.cy) * 0.04;
            let hw = b.w * 0.5;
            let hh = b.h * 0.5;
            b.cx = b.cx.clamp(hw + 4.0, WORLD_MAP_CANVAS_W - hw - 4.0);
            b.cy = b.cy.clamp(hh + 4.0, WORLD_MAP_CANVAS_H - hh - 4.0);
        }
        if !moved {
            break;
        }
    }
    boxes
}

fn world_map_tile_colors(kind: WorldMapKind, is_cur: bool, hot: bool) -> (Color, Color, Color) {
    if is_cur {
        return (
            if hot {
                Color::srgb(0.14, 0.36, 0.24)
            } else {
                Color::srgb(0.10, 0.28, 0.19)
            },
            TEXT_JADE,
            Color::srgb(0.76, 1.0, 0.84),
        );
    }
    let (bg, border, text) = match kind {
        WorldMapKind::City => (
            Color::srgb(0.24, 0.17, 0.09),
            Color::srgb(0.76, 0.58, 0.26),
            TEXT_GOLD,
        ),
        WorldMapKind::Sect => (
            Color::srgb(0.11, 0.19, 0.27),
            Color::srgb(0.36, 0.62, 0.78),
            Color::srgb(0.80, 0.93, 1.0),
        ),
        WorldMapKind::Town => (
            Color::srgb(0.14, 0.21, 0.15),
            Color::srgb(0.42, 0.62, 0.44),
            Color::srgb(0.86, 0.95, 0.84),
        ),
        WorldMapKind::Field => (
            Color::srgb(0.18, 0.15, 0.12),
            Color::srgb(0.46, 0.40, 0.32),
            TEXT_MAIN,
        ),
    };
    if hot {
        (Color::srgb(0.32, 0.24, 0.13), Color::srgb(1.0, 0.86, 0.42), Color::WHITE)
    } else {
        (bg, border, text)
    }
}

#[derive(Resource, Default)]
pub struct WorldMapState {
    pub open: bool,
    pub current_world: i32,
}

#[derive(Component)]
pub struct WorldMapOverlay;

#[derive(Component)]
pub struct WorldMapCanvas;

#[derive(Component)]
pub struct WorldMapBtn {
    pub world_id: i32,
    pub name: &'static str,
    pub kind: WorldMapKind,
}

#[derive(Component)]
pub struct WorldMapBtnLabel {
    pub world_id: i32,
}

#[derive(Component)]
pub struct WorldMapStatusText;

#[derive(Component)]
pub struct WorldMapCloseBtn;

#[derive(Component)]
pub struct WorldMapSign;

pub fn spawn_world_map_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    _wm: &mut WorldMapState,
) {
    let placed = resolve_world_map_layout(WORLD_MAP_NODES);
    let wm_ini = files
        .text(r"\Ui\ui3\小地图_世界地图版.ini")
        .or_else(|| files.text(r"\Ui\ui3\UiWorldMap.ini"))
        .unwrap_or_default();
    let wm_secs = crate::ui::parse_ini(&wm_ini);
    let wm_sec = |name: &str| wm_secs.iter().find(|s| s.name.eq_ignore_ascii_case(name));
    let bg_path = wm_sec("WorldMap")
        .and_then(|s| s.str("Image"))
        .unwrap_or(r"\Spr\Ui3\小地图\剑侠大地图2.spr");
    let sign_path = wm_sec("Sign")
        .and_then(|s| s.str("Image"))
        .unwrap_or(r"\Spr\Ui3\小地图\arrow.spr");
    let close_path = wm_sec("CloseBtn")
        .and_then(|s| s.str("Image"))
        .unwrap_or(r"\spr\Ui3\任务记事\任务记事－关闭.spr");
    let bg_img = crate::ui::load_spr_frame(files, images, bg_path, 0);
    let sign_img = crate::ui::load_spr_frame(files, images, sign_path, 0);
    let close_img = crate::ui::load_spr_frame(files, images, close_path, 0);
    let close_rect = wm_sec("CloseBtn").map(|s| s.rect()).unwrap_or(crate::ui::Rect4 {
        x: 289.0,
        y: 553.0,
        w: 191.0,
        h: 19.0,
    });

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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
            GlobalZIndex(UiLayer::MODAL_MAP),
            UiSurface::new(UiSurfaceKind::WorldMapModal, UiLayer::MODAL_MAP),
            WorldMapOverlay,
        ))
        .with_children(|root| {
            let mut canvas_ent = root.spawn((
                Node {
                    width: Val::Px(WORLD_MAP_W),
                    height: Val::Px(WORLD_MAP_H),
                    position_type: PositionType::Relative,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(if bg_img.is_some() {
                    Color::NONE
                } else {
                    Color::srgba(0.08, 0.07, 0.05, 0.96)
                }),
                UiBlocker,
                WorldMapCanvas,
            ));
            if let Some(bg) = bg_img {
                canvas_ent.insert(ImageNode::new(bg));
            }
            canvas_ent.with_children(|area| {
                // Compact status bar at top-left
                area.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(10.0),
                        top: Val::Px(6.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.05, 0.04, 0.78)),
                ))
                .with_children(|st| {
                    st.spawn((
                        BitmapText::label("Nhấp vào ô địa danh để dịch chuyển nhanh", 12.0, TEXT_MUTED),
                        WorldMapStatusText,
                    ));
                });

                // Landmark boxes at physical coordinates on 剑侠大地图2.spr
                for b in &placed {
                    let (bg, border, text_col) = world_map_tile_colors(b.node.kind, false, false);
                    area.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(b.cx - b.w * 0.5),
                            top: Val::Px(b.cy - b.h * 0.5),
                            width: Val::Px(b.w),
                            height: Val::Px(b.h),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor::all(border),
                        WorldMapBtn {
                            world_id: b.node.world_id,
                            name: b.node.name,
                            kind: b.node.kind,
                        },
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            BitmapText::label(b.node.name, 11.0, text_col),
                            WorldMapBtnLabel {
                                world_id: b.node.world_id,
                            },
                        ));
                    });
                }

                // Current-location arrow marker (`[Sign]` arrow.spr)
                let mut sign_ent = area.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(10.0),
                        height: Val::Px(10.0),
                        ..default()
                    },
                    Visibility::Hidden,
                    WorldMapSign,
                ));
                if let Some(s) = sign_img {
                    sign_ent.insert(ImageNode::new(s));
                } else {
                    sign_ent.insert(BackgroundColor(TEXT_JADE));
                }

                // Close button from `[CloseBtn]`
                let mut close_ent = area.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(close_rect.x),
                        top: Val::Px(close_rect.y),
                        width: Val::Px(close_rect.w),
                        height: Val::Px(close_rect.h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(if close_img.is_some() {
                        Color::NONE
                    } else {
                        Color::srgb(0.34, 0.13, 0.09)
                    }),
                    WorldMapCloseBtn,
                ));
                if let Some(c) = close_img {
                    close_ent.insert(ImageNode::new(c));
                } else {
                    close_ent.with_children(|b| {
                        b.spawn(BitmapText::label("Đóng [G / Esc]", 12.0, TEXT_GOLD));
                    });
                }
            });
        });
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct WorldMapQueries<'w, 's> {
    overlay_q: Query<'w, 's, &'static mut Node, (With<WorldMapOverlay>, Without<WorldMapSign>)>,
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
            &'static mut BackgroundColor,
        ),
        (With<WorldMapCloseBtn>, Without<WorldMapBtn>),
    >,
    btns_q: Query<
        'w,
        's,
        (
            &'static WorldMapBtn,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static mut BackgroundColor,
            &'static mut BorderColor,
        ),
        Without<WorldMapCloseBtn>,
    >,
    labels_q: Query<
        'w,
        's,
        (&'static WorldMapBtnLabel, &'static mut BitmapText),
        Without<WorldMapStatusText>,
    >,
    status_q: Query<
        'w,
        's,
        &'static mut BitmapText,
        (With<WorldMapStatusText>, Without<WorldMapBtnLabel>),
    >,
    sign_q: Query<
        'w,
        's,
        (&'static mut Node, &'static mut Visibility),
        (With<WorldMapSign>, Without<WorldMapOverlay>, Without<WorldMapCanvas>, Without<WorldMapCloseBtn>),
    >,
}

#[allow(clippy::too_many_arguments)]
pub fn update_world_map(
    f: Res<Form>,
    hotkeys: crate::hotkeys::Hotkeys,
    mouse: Res<ButtonInput<MouseButton>>,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut wm: ResMut<WorldMapState>,
    mut ui_pointer: ResMut<UiPointerState>,
    mut q: WorldMapQueries,
) {
    if !f.in_game {
        return;
    }
    if let Some((wid, _, _)) = f.spawn {
        wm.current_world = wid;
    }
    if !chat.typing && !minimap.blocks_keyboard() && !dialog.open && ui_pointer.active_modal.is_none() {
        if hotkeys.pressed(crate::hotkeys::HotkeyAction::ToggleWorldMap) {
            wm.open = !wm.open;
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    for mut n in &mut q.overlay_q {
        n.display = if wm.open { Display::Flex } else { Display::None };
    }
    if !wm.open {
        return;
    }

    let allow_ptr = ui_pointer.allows(UiSurfaceKind::WorldMapModal);
    let cursor = if allow_ptr { ui_pointer.cursor_phys } else { None };
    let released = mouse.just_released(MouseButton::Left) && ui_pointer.allows_left(UiSurfaceKind::WorldMapModal);

    // Close if user clicks outside the modal panel
    if released {
        if let Some(pt) = cursor {
            let in_canvas = q
                .canvas_q
                .iter()
                .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
            if !in_canvas {
                wm.open = false;
                ui_pointer.consume_left();
                audio.play_ui(UiSound::WndOpenClose);
                return;
            }
        }
    }

    // Update current-location arrow (`[Sign]` arrow.spr)
    let cur_node = WORLD_MAP_NODES.iter().find(|n| n.world_id == wm.current_world);
    for (mut sn, mut sv) in &mut q.sign_q {
        if let Some(n) = cur_node {
            let (sx, sy) = project_world_map_pos(n.x, n.y);
            sn.left = Val::Px(sx - 5.0);
            sn.top = Val::Px(sy - 14.0);
            *sv = Visibility::Inherited;
        } else {
            *sv = Visibility::Hidden;
        }
    }

    // Close button hover & click
    for (cn, tf, mut bg) in &mut q.close_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        bg.0 = if hot {
            Color::srgb(0.50, 0.19, 0.13)
        } else {
            Color::srgb(0.34, 0.13, 0.09)
        };
        if hot && released {
            wm.open = false;
            ui_pointer.consume_left();
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
    }

    // Landmark box hover, highlight current location, and exact click-to-warp
    let mut hovered: Option<(i32, &'static str, bool)> = None;
    for (btn, cn, tf, mut bg, mut border) in &mut q.btns_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        let is_cur = btn.world_id == wm.current_world;
        let (tile_bg, tile_border, _) = world_map_tile_colors(btn.kind, is_cur, hot);
        bg.0 = tile_bg;
        *border = BorderColor::all(tile_border);
        if hot {
            hovered = Some((btn.world_id, btn.name, is_cur));
            // Direct warp from world map (G) disabled (task `asdi`); use Thần Hành Phù instead.
            let _ = released;
            let _ = &net;
        }
    }

    let hovered_wid = hovered.map(|(wid, _, _)| wid);
    for (lbl, mut tc) in &mut q.labels_q {
        let is_cur = lbl.world_id == wm.current_world;
        let hot = hovered_wid == Some(lbl.world_id);
        let kind = WORLD_MAP_NODES
            .iter()
            .find(|n| n.world_id == lbl.world_id)
            .map(|n| n.kind)
            .unwrap_or(WorldMapKind::Field);
        let (_, _, text_col) = world_map_tile_colors(kind, is_cur, hot);
        tc.color = text_col;
    }

    for mut txt in &mut q.status_q {
        if let Some((wid, name, is_cur)) = hovered {
            let (label, col) = if is_cur {
                (format!("{name} (ID {wid}) · Vị trí hiện tại"), TEXT_JADE)
            } else {
                (format!("{name} (ID {wid}) · Dùng Thần Hành Phù để dịch chuyển"), TEXT_GOLD)
            };
            if txt.text != label {
                txt.text = label;
            }
            txt.color = col;
        } else {
            let cur_name = WORLD_MAP_NODES
                .iter()
                .find(|n| n.world_id == wm.current_world)
                .map(|n| n.name);
            let label = match cur_name {
                Some(n) => format!("Đang đứng tại: {n} · Nhấp vào ô địa danh để dịch chuyển"),
                None => "Nhấp vào ô địa danh để dịch chuyển nhanh".to_string(),
            };
            if txt.text != label {
                txt.text = label;
            }
            txt.color = TEXT_MUTED;
        }
    }
}

// ============================================================================
// 2. UiShop — NPC Shop (`Sale()` in Lua or `B`)
// ============================================================================

const SHOP_PAGE_SIZE: usize = 8;

#[derive(Clone, Debug)]
pub struct ShopEntryView {
    pub buy_key: String,
    pub name: String,
    pub subtitle: String,
    pub price: i32,
    pub icon_spr: Option<String>,
    pub stackable: bool,
    pub width: u8,
    pub height: u8,
    pub preview: crate::inv_ui::ClientItem,
}

#[derive(Clone, Default)]
struct EquipTemplateView {
    name: String,
    price: i32,
    icon: String,
    req_level: i32,
    req_str: i32,
    req_dex: i32,
    req_sex: Option<u8>,
    req_faction: Option<u8>,
    min_dmg: i32,
    max_dmg: i32,
    defense: i32,
    attack_rating_pct: i32,
    durability: i32,
    width: u8,
    height: u8,
}

#[derive(Resource, Default)]
pub struct ShopCatalog {
    /// `shop_id` (1-based line in `settings/buysell.txt`) -> entries resolved from `goods.txt` + `settings/item/*.txt`
    pub shops: std::collections::HashMap<i32, Vec<ShopEntryView>>,
}

fn series_label_vi(series: u8) -> &'static str {
    match series {
        0 => "Hệ Kim",
        1 => "Hệ Mộc",
        2 => "Hệ Thủy",
        3 => "Hệ Hỏa",
        4 => "Hệ Thổ",
        _ => "",
    }
}

impl ShopCatalog {
    pub fn load(files: &Files, potions: &PotionCatalog) -> Self {
        let mut shops = std::collections::HashMap::new();
        let Some(bs_txt) = files.text("settings/buysell.txt") else {
            return Self { shops };
        };
        let Some(g_txt) = files.text("settings/goods.txt") else {
            return Self { shops };
        };

        // Load equipment tables (`genre = 0`) keyed by `(detail, particular, level)`.
        let mut equips: HashMap<(u8, u8, i32), EquipTemplateView> = HashMap::new();
        const EQUIP_FILES: &[(&str, u8)] = &[
            ("settings/item/meleeweapon.txt", 0),
            ("settings/item/rangeweapon.txt", 1),
            ("settings/item/armor.txt", 2),
            ("settings/item/ring.txt", 3),
            ("settings/item/amulet.txt", 4),
            ("settings/item/boot.txt", 5),
            ("settings/item/belt.txt", 6),
            ("settings/item/helm.txt", 7),
            ("settings/item/cuff.txt", 8),
            ("settings/item/pendant.txt", 9),
            ("settings/item/horse.txt", 10),
        ];
        for &(path, default_detail) in EQUIP_FILES {
            let Some(txt) = files.text(path) else { continue };
            let mut it = txt.lines();
            let Some(hdr_line) = it.next() else { continue };
            let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
            let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
            let c_name = col("名称");
            let c_det = col("具体类别");
            let c_part = col("详细类别");
            let c_icon = col("动画文件名");
            let c_price = col("价格");
            let c_lv = col("等级");
            let c_w = col("宽度");
            let c_h = col("高度");
            let base_cols: Vec<(Option<usize>, Option<usize>, Option<usize>)> = (1..=7)
                .map(|i| {
                    (
                        col(&format!("基础属性{i}类型")),
                        col(&format!("基础属性{i}最小值")),
                        col(&format!("基础属性{i}最大值")),
                    )
                })
                .collect();
            let req_cols: Vec<(Option<usize>, Option<usize>)> = (1..=6)
                .map(|i| (col(&format!("需求属性{i}类型")), col(&format!("需求属性{i}数值"))))
                .collect();
            for raw in it {
                let line = raw.trim_end_matches('\r');
                if line.trim().is_empty() {
                    continue;
                }
                let cells: Vec<&str> = line.split('\t').collect();
                let name = c_name
                    .and_then(|i| cells.get(i))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                if name.is_empty() {
                    continue;
                }
                let detail = c_det
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .unwrap_or(default_detail);
                let particular = c_part
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .unwrap_or(0);
                let level = c_lv
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(1);
                let price = c_price
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(100)
                    .max(1);
                let icon = c_icon
                    .and_then(|i| cells.get(i))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let mut min_dmg = 0i32;
                let mut max_dmg = 0i32;
                let mut defense = 0i32;
                let mut attack_rating_pct = 0i32;
                let mut durability = 0i32;
                for &(ct, cmin, cmax) in &base_cols {
                    let ty = ct
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(0);
                    let vmin = cmin
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(0);
                    let vmax = cmax
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(vmin);
                    let val = if vmax != 0 { vmax } else { vmin };
                    match ty {
                        28 => min_dmg = val,
                        29 => max_dmg = val,
                        30 => defense = val,
                        31 => durability = val.max(0),
                        167 => attack_rating_pct = val,
                        _ => {}
                    }
                }
                let mut req_level = if level <= 1 { 1 } else { (level - 1) * 7 };
                let mut req_str = 0i32;
                let mut req_dex = 0i32;
                let mut req_sex = None;
                let mut req_faction = None;
                for &(ct, cv) in &req_cols {
                    let ty = ct
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(0);
                    let val = cv
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok());
                    if let Some(v) = val {
                        match ty {
                            32 => req_str = v.max(0),
                            33 => req_dex = v.max(0),
                            36 => req_level = v.max(1),
                            38 => req_sex = u8::try_from(v).ok().filter(|&s| s <= 1),
                            39 => req_faction = u8::try_from(v).ok(),
                            _ => {}
                        }
                    }
                }
                let width = c_w
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .filter(|&v| v > 0)
                    .unwrap_or(1)
                    .clamp(1, 6);
                let height = c_h
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .filter(|&v| v > 0)
                    .unwrap_or(1)
                    .clamp(1, 10);
                equips.entry((detail, particular, level)).or_insert(EquipTemplateView {
                    name,
                    price,
                    icon,
                    req_level,
                    req_str,
                    req_dex,
                    req_sex,
                    req_faction,
                    min_dmg,
                    max_dmg,
                    defense,
                    attack_rating_pct,
                    durability,
                    width,
                    height,
                });
            }
        }

        // Load simple items (`TownPortal.txt` genre=5, `questkey.txt` genre=4) keyed by `(genre, detail)`.
        let mut simples: HashMap<(u8, u16), (String, i32, String, String)> = HashMap::new();
        for &(path, def_genre, def_price) in &[
            ("settings/item/TownPortal.txt", 5u8, 500i32),
            ("settings/item/questkey.txt", 4u8, 100i32),
        ] {
            let Some(txt) = files.text(path) else { continue };
            let mut it = txt.lines();
            let Some(hdr_line) = it.next() else { continue };
            let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
            let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
            let c_name = col("名称");
            let c_genre = col("道具种类");
            let c_det = col("具体类别");
            let c_icon = col("动画文件名");
            let c_price = col("价格");
            let c_desc = col("说明文字");
            for raw in it {
                let line = raw.trim_end_matches('\r');
                if line.trim().is_empty() {
                    continue;
                }
                let cells: Vec<&str> = line.split('\t').collect();
                let name = c_name
                    .and_then(|i| cells.get(i))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                if name.is_empty() {
                    continue;
                }
                let genre = c_genre
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .unwrap_or(def_genre);
                let detail = c_det
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<u16>().ok())
                    .unwrap_or(0);
                let price = c_price
                    .and_then(|i| cells.get(i))
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(def_price)
                    .max(1);
                let icon = c_icon
                    .and_then(|i| cells.get(i))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let desc = c_desc
                    .and_then(|i| cells.get(i))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                simples
                    .entry((genre, detail))
                    .or_insert((name, price, icon, desc));
            }
        }

        // Load `magicscript.txt` (genre=6) keyed by `(detail, particular)`.
        let mut magics: HashMap<(u16, u16), (String, i32, String, String, bool)> = HashMap::new();
        if let Some(txt) = files.text("settings/item/magicscript.txt") {
            let mut it = txt.lines();
            if let Some(hdr_line) = it.next() {
                let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
                let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
                let c_name = col("名称");
                let c_det = col("DetailType");
                let c_part = col("ParticularType");
                let c_icon = col("动画文件名");
                let c_price = col("价格");
                let c_desc = col("说明文字");
                let c_stack = col("是否叠放");
                for raw in it {
                    let line = raw.trim_end_matches('\r');
                    if line.trim().is_empty() {
                        continue;
                    }
                    let cells: Vec<&str> = line.split('\t').collect();
                    let name = c_name
                        .and_then(|i| cells.get(i))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();
                    if name.is_empty() {
                        continue;
                    }
                    let detail = c_det
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<u16>().ok())
                        .unwrap_or(0);
                    let particular = c_part
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<u16>().ok())
                        .unwrap_or(0);
                    let price = c_price
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(100)
                        .max(1);
                    let icon = c_icon
                        .and_then(|i| cells.get(i))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();
                    let desc = c_desc
                        .and_then(|i| cells.get(i))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();
                    let stackable = c_stack
                        .and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(0)
                        > 0;
                    magics
                        .entry((detail, particular))
                        .or_insert((name, price, icon, desc, stackable));
                }
            }
        }

        // `goods.txt`: 1-based item index -> (genre, detail, particular, series, level, silver_price, coin_price)
        const KTC_COIN_TO_SILVER: i32 = 1;
        const KTC_SOURCE_SHOPS: &[i32] = &[93, 142, 94];
        let resolve_price = |silver: i32, coin: i32, base: i32| -> i32 {
            if coin > 0 {
                coin.saturating_mul(KTC_COIN_TO_SILVER).max(1)
            } else if silver > 0 {
                silver
            } else {
                base.max(1)
            }
        };
        let mut goods_rows: Vec<(u8, u16, u16, u8, i32, i32, i32)> = vec![(0, 0, 0, 0, 0, 0, 0)];
        for raw in g_txt.lines().skip(1) {
            let line = raw.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
            let g = cols.first().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
            let d = cols.get(1).and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
            let p = cols.get(2).and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
            let s = cols.get(3).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
            let lv = cols.get(4).and_then(|s| s.parse::<i32>().ok()).unwrap_or(1);
            let silver = cols.get(5).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0).max(0);
            let coin = cols.get(7).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0).max(0);
            goods_rows.push((g, d, p, s, lv, silver, coin));
        }

        // `buysell.txt`: row 0 is header; each subsequent row defines a shop (`shop_id` = 1-based data row index)
        let mut shop_idx: i32 = 0;
        for raw in bs_txt.lines().skip(1) {
            let line = raw.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            shop_idx += 1;
            let mut entries = Vec::new();
            for cell in line.split('\t') {
                let Ok(g_id) = cell.trim().parse::<usize>() else {
                    continue;
                };
                let Some(&(genre, detail, part, series, level, silver, coin)) = goods_rows.get(g_id) else {
                    continue;
                };
                let buy_key = format!("good_{g_id}");
                match genre {
                    1 => {
                        if let Some(pot) = potions.0.get(&(detail as u8, level)) {
                            let name = crate::vi::item_name(&pot.name);
                            let price = resolve_price(silver, coin, pot.price);
                            let preview = crate::inv_ui::ClientItem {
                                uid: 0,
                                genre: 1,
                                count: 1,
                                price,
                                detail,
                                particular: part,
                                series,
                                level,
                                req_level: 0,
                                req_sex: None,
                                req_str: 0,
                                req_dex: 0,
                                req_faction: None,
                                quality: 0,
                                active_count: 0,
                                min_dmg: 0,
                                max_dmg: 0,
                                defense: 0,
                                attack_rating_pct: 0,
                                durability: 0,
                                max_durability: 0,
                                width: 1,
                                height: 1,
                                grid_x: 0,
                                grid_y: 0,
                                grid_tab: 0,
                                enchase_slots: 0,
                                gold_set_id: 0,
                                gold_set_total: 0,
                                gold_id: 0,
                                magic_level_sum: 0,
                                base_price: price,
                                magic: pot.effects.iter().map(|&(a, v, _)| (a, v)).collect(),
                                magic_times: pot.effects.iter().map(|&(_, _, t)| t).collect(),
                                icon: pot.icon.clone(),
                                name: name.clone(),
                            };
                            entries.push(ShopEntryView {
                                buy_key,
                                name,
                                subtitle: pot.effect_summary(),
                                price,
                                icon_spr: Some(pot.icon.clone()),
                                stackable: true,
                                width: 1,
                                height: 1,
                                preview,
                            });
                        }
                    }
                    0 => {
                        if let (Ok(d8), Ok(p8)) = (u8::try_from(detail), u8::try_from(part)) {
                            if let Some(tpl) = equips.get(&(d8, p8, level)) {
                                let name = crate::vi::item_name(&tpl.name);
                                let price = resolve_price(silver, coin, tpl.price);
                                let s_lbl = series_label_vi(series);
                                let subtitle = if s_lbl.is_empty() {
                                    format!("Cấp {level} · Yêu cầu cấp {}", tpl.req_level)
                                } else {
                                    format!("Cấp {level} · {s_lbl} · Yêu cầu cấp {}", tpl.req_level)
                                };
                                let preview = crate::inv_ui::ClientItem {
                                    uid: 0,
                                    genre: 0,
                                    count: 1,
                                    price,
                                    detail,
                                    particular: part,
                                    series,
                                    level,
                                    req_level: tpl.req_level,
                                    req_sex: tpl.req_sex,
                                    req_str: tpl.req_str,
                                    req_dex: tpl.req_dex,
                                    req_faction: tpl.req_faction,
                                    quality: 0,
                                    active_count: 0,
                                    min_dmg: tpl.min_dmg,
                                    max_dmg: tpl.max_dmg,
                                    defense: tpl.defense,
                                    attack_rating_pct: tpl.attack_rating_pct,
                                    durability: tpl.durability,
                                    max_durability: tpl.durability,
                                    width: tpl.width,
                                    height: tpl.height,
                                    grid_x: 0,
                                    grid_y: 0,
                                    grid_tab: 0,
                                    enchase_slots: 0,
                                    gold_set_id: 0,
                                    gold_set_total: 0,
                                    gold_id: 0,
                                    magic_level_sum: 0,
                                    base_price: price,
                                    magic: Vec::new(),
                                    magic_times: Vec::new(),
                                    icon: tpl.icon.clone(),
                                    name: name.clone(),
                                };
                                entries.push(ShopEntryView {
                                    buy_key,
                                    name,
                                    subtitle,
                                    price,
                                    icon_spr: (!tpl.icon.is_empty()).then(|| tpl.icon.clone()),
                                    stackable: false,
                                    width: tpl.width,
                                    height: tpl.height,
                                    preview,
                                });
                            }
                        }
                    }
                    4 | 5 => {
                        if let Some((raw_name, tpl_price, icon, desc)) =
                            simples.get(&(genre, detail)).or_else(|| simples.get(&(genre, 0)))
                        {
                            let name = crate::vi::item_name(raw_name);
                            let price = resolve_price(silver, coin, *tpl_price);
                            let subtitle = if genre == 5 {
                                "Dùng để hồi thành tức thì".to_string()
                            } else if !desc.is_empty() {
                                desc.chars().take(54).collect()
                            } else {
                                "Vật phẩm tạp hóa".to_string()
                            };
                            let preview = crate::inv_ui::ClientItem {
                                uid: 0,
                                genre,
                                count: 1,
                                price,
                                detail,
                                particular: part,
                                series,
                                level,
                                req_level: 0,
                                req_sex: None,
                                req_str: 0,
                                req_dex: 0,
                                req_faction: None,
                                quality: 0,
                                active_count: 0,
                                min_dmg: 0,
                                max_dmg: 0,
                                defense: 0,
                                attack_rating_pct: 0,
                                durability: 0,
                                max_durability: 0,
                                width: 1,
                                height: 1,
                                grid_x: 0,
                                grid_y: 0,
                                grid_tab: 0,
                                enchase_slots: 0,
                                gold_set_id: 0,
                                gold_set_total: 0,
                                gold_id: 0,
                                magic_level_sum: 0,
                                base_price: price,
                                magic: Vec::new(),
                                magic_times: Vec::new(),
                                icon: icon.clone(),
                                name: name.clone(),
                            };
                            entries.push(ShopEntryView {
                                buy_key,
                                name,
                                subtitle,
                                price,
                                icon_spr: (!icon.is_empty()).then(|| icon.clone()),
                                stackable: genre == 5,
                                width: 1,
                                height: 1,
                                preview,
                            });
                        }
                    }
                    6 => {
                        if let Some((raw_name, tpl_price, icon, desc, stackable)) =
                            magics.get(&(detail, part))
                        {
                            let name = crate::vi::item_name(raw_name);
                            let price = resolve_price(silver, coin, *tpl_price);
                            let subtitle = if !desc.is_empty() {
                                desc.chars().take(54).collect()
                            } else {
                                "Kỳ Trân dị bảo".to_string()
                            };
                            let preview = crate::inv_ui::ClientItem {
                                uid: 0,
                                genre: 6,
                                count: 1,
                                price,
                                detail,
                                particular: part,
                                series,
                                level,
                                req_level: 0,
                                req_sex: None,
                                req_str: 0,
                                req_dex: 0,
                                req_faction: None,
                                quality: 0,
                                active_count: 0,
                                min_dmg: 0,
                                max_dmg: 0,
                                defense: 0,
                                attack_rating_pct: 0,
                                durability: 0,
                                max_durability: 0,
                                width: 1,
                                height: 1,
                                grid_x: 0,
                                grid_y: 0,
                                grid_tab: 0,
                                enchase_slots: 0,
                                gold_set_id: 0,
                                gold_set_total: 0,
                                gold_id: 0,
                                magic_level_sum: 0,
                                base_price: price,
                                magic: Vec::new(),
                                magic_times: Vec::new(),
                                icon: icon.clone(),
                                name: name.clone(),
                            };
                            entries.push(ShopEntryView {
                                buy_key,
                                name,
                                subtitle,
                                price,
                                icon_spr: (!icon.is_empty()).then(|| icon.clone()),
                                stackable: *stackable,
                                width: 1,
                                height: 1,
                                preview,
                            });
                        }
                    }
                    _ => {}
                }
            }
            if !entries.is_empty() {
                shops.insert(shop_idx, entries);
            }
        }

        // Kỳ Trân Các (`shop_id = 0`): merge classic KTC shops (93, 142, 94) deduplicated, payable in silver.
        let mut ktc_entries = Vec::new();
        let mut ktc_seen = std::collections::HashSet::new();
        for &src_shop in KTC_SOURCE_SHOPS {
            if let Some(list) = shops.get(&src_shop) {
                for entry in list {
                    if ktc_seen.insert(entry.buy_key.clone()) {
                        ktc_entries.push(entry.clone());
                    }
                }
            }
        }
        if !ktc_entries.is_empty() {
            shops.insert(0, ktc_entries);
        }

        Self { shops }
    }
}

#[derive(Clone, Debug)]
pub enum ShopConfirmAction {
    Buy(String),
    Sell(u32),
    Repair(u32),
}

#[derive(Clone, Debug)]
pub struct ShopConfirmState {
    pub action: ShopConfirmAction,
    pub name: String,
    pub unit_price: i32,
    pub stackable: bool,
    pub qty: u16,
    pub input: String,
    pub max_qty: u16,
    pub sale_quote: Option<crate::inv_ui::ClientItem>,
}

impl ShopConfirmState {
    pub fn for_item(item: &crate::inv_ui::ClientItem, repair: bool) -> Self {
        let qty = if repair { 1 } else { item.count.max(1) };
        Self {
            action: if repair { ShopConfirmAction::Repair(item.uid) } else { ShopConfirmAction::Sell(item.uid) },
            name: item.name.clone(),
            unit_price: if repair { item.repair_price() } else { item.sell_price() },
            stackable: !repair && qty > 1, qty, input: qty.to_string(), max_qty: qty,
            sale_quote: (!repair).then(|| item.clone()),
        }
    }

    pub(crate) fn selected_qty(&self) -> Option<u16> {
        if self.input.is_empty() || !self.input.bytes().all(|c| c.is_ascii_digit()) { return None; }
        let qty = self.input.parse::<u16>().ok()?;
        (qty > 0 && qty <= self.max_qty && qty == self.qty && (self.stackable || qty == 1)).then_some(qty)
    }

    pub(crate) fn total(&self) -> i64 {
        let Some(qty) = self.selected_qty() else { return 0; };
        match self.action {
            ShopConfirmAction::Buy(_) => i64::from(self.unit_price.max(1)) * i64::from(qty),
            ShopConfirmAction::Sell(_) => self.sale_quote.as_ref().map_or(0, |original| {
                let mut selected = original.clone();
                selected.count = qty;
                i64::from(selected.sell_price())
            }),
            ShopConfirmAction::Repair(_) => i64::from(self.unit_price.max(0)),
        }
    }

    pub(crate) fn command(&self, inv: &crate::inv_ui::InventoryState, sell_quantity_supported: bool) -> Option<String> {
        let qty = self.selected_qty()?;
        match &self.action {
            ShopConfirmAction::Buy(key) => {
                if qty > 99 { return None; }
                Some(if self.stackable && qty > 1 { format!("buy {key} {qty}") } else { format!("buy {key}") })
            }
            ShopConfirmAction::Sell(uid) => {
                let quote = self.sale_quote.as_ref()?;
                let current = inv.bag.iter().find(|i| i.uid == *uid)?;
                if !current.is_sellable() || current.quality >= 2 || current.count.max(1) != self.max_qty
                    || current.name != self.name || current.sell_price() != quote.sell_price()
                    || qty > current.count || (qty != self.max_qty && !sell_quantity_supported) { return None; }
                Some(if qty == self.max_qty { format!("sell {uid}") } else { format!("sell {uid} {qty}") })
            }
            ShopConfirmAction::Repair(uid) => inv.bag.iter().chain(inv.equipped.iter().flatten())
                .find(|i| i.uid == *uid).filter(|i| i.can_be_repaired() && i.repair_price() == self.unit_price)
                .map(|_| format!("repair {uid}")),
        }
    }
}

#[derive(Resource, Default)]
pub struct ShopState {
    pub open: bool,
    pub shop_id: i32,
    pub loaded_shop_id: i32,
    pub loaded_qty: u16,
    pub loaded_page: usize,
    pub loaded_sell_mode: bool,
    pub loaded_bag_sig: u64,
    pub qty: u16,
    pub page: usize,
    pub sell_mode: bool,
    pub repair_mode: bool,
    pub hovered_entry: Option<(i32, usize)>,
    pub confirm: Option<ShopConfirmState>,
    pub held_click: HeldClickGuard,
    pub sell_quantity_supported: bool,
}

impl ShopState {
    pub fn apply_open(&mut self, rest: &str) {
        let mut words = rest.split_whitespace();
        self.shop_id = words.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        self.sell_quantity_supported = words.any(|v| v == "sell_qty=1");
        self.confirm = None;
        self.loaded_shop_id = -1;
        self.open = true;
        self.qty = self.qty.max(1);
    }
    /// Kỳ Trân Các (shop 0) has its own window (`ktc_ui`).
    pub fn ktc_open(&self) -> bool {
        self.open && self.shop_id == 0
    }
}

#[derive(Component)]
pub struct ShopConfirmOverlay;

#[derive(Component)]
pub struct ShopConfirmNameText;

#[derive(Component)]
pub struct ShopConfirmQtyText;

#[derive(Component)]
pub struct ShopConfirmPriceText;

#[derive(Component)]
pub struct ShopConfirmHeading {
    buy: Handle<Image>,
    sell: Option<Handle<Image>>,
    repair: Option<Handle<Image>>,
}

#[derive(Component)]
pub struct ShopConfirmHint;

#[derive(Component)]
pub struct ShopConfirmBtnArt {
    pub btn: crate::shop_layout::ConfirmBtn,
    pub frames: Vec<Handle<Image>>,
}

#[derive(Component)]
pub struct ShopOverlay;

#[derive(Component)]
pub struct ShopItemsContainer;

#[derive(Component)]
pub struct ShopBtnArt {
    pub btn: crate::shop_layout::ShopBtn,
    pub frames: Vec<Handle<Image>>,
}

#[derive(Component)]
pub struct ShopModeBtn(pub bool);

#[derive(Component)]
pub struct ShopQtyStepBtn(pub i32);

#[derive(Component)]
pub struct ShopQtyPresetBtn(pub u16);

#[derive(Component)]
pub struct ShopPageBtn(pub i32);

#[derive(Component)]
pub struct ShopQtyLabel;

#[derive(Component)]
pub struct ShopBuyBtn {
    pub entry_index: usize,
    pub key: String,
    pub stackable: bool,
    pub label: String,
}

#[derive(Component)]
pub struct ShopSellBtn {
    pub uid: u32,
    pub label: String,
}

#[derive(Component)]
pub struct ShopSellWhiteBtn;

#[derive(Component)]
pub struct ShopRepairAllBtn;

#[derive(Component)]
pub struct ShopCloseBtn;

#[derive(bevy::ecs::system::SystemParam)]
pub struct ShopInputParams<'w> {
    chat: ResMut<'w, ChatState>,
    actions: ResMut<'w, HudActions>,
    shop: ResMut<'w, ShopState>,
    ui_state: ResMut<'w, InGameUiState>,
    catalog: Res<'w, ShopCatalog>,
    files: Res<'w, Files>,
    images: ResMut<'w, Assets<Image>>,
}

fn bag_signature(bag: &[crate::inv_ui::ClientItem]) -> u64 {
    let mut h: u64 = bag.len() as u64;
    for it in bag {
        h = h.wrapping_mul(31).wrapping_add(it.uid as u64);
        h = h.wrapping_mul(31).wrapping_add(it.count as u64);
    }
    h
}

fn spawn_shop_spr_btn<M: Component>(
    parent: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    btn: crate::shop_layout::ShopBtn,
    marker: M,
) {
    let sc = crate::bag_layout::SCALE;
    let spec = btn.spec();
    let frames = crate::ui::load_spr_frames(files, images, spec.path);
    let art = files.spr(spec.path).map_or((spec.w, spec.h), |s| (s.width as f32, s.height as f32));
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(spec.left * sc),
                top: Val::Px(spec.top * sc),
                width: Val::Px(spec.w * sc),
                height: Val::Px(spec.h * sc),
                ..default()
            },
            marker,
        ))
        .with_children(|area| {
            area.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(art.0 * sc),
                    height: Val::Px(art.1 * sc),
                    ..default()
                },
                frames.first().cloned().map(ImageNode::new).unwrap_or_default(),
                ShopBtnArt { btn, frames },
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn rebuild_shop_contents(
    commands: &mut Commands,
    container_entity: Entity,
    shop_id: i32,
    page_idx: usize,
    catalog: &ShopCatalog,
    files: &Files,
    images: &mut Assets<Image>,
) -> (usize, usize) {
    use crate::shop_layout::{pack_shop_pages, CELL};
    let sc = crate::bag_layout::SCALE;
    commands.entity(container_entity).despawn_related::<Children>();

    let entries: &[ShopEntryView] = catalog
        .shops
        .get(&shop_id)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let sizes: Vec<(u8, u8)> = entries
        .iter()
        .map(|it| (it.width.max(1), it.height.max(1)))
        .collect();
    let pages = pack_shop_pages(&sizes);
    let total = pages.len().max(1);
    let clamped = page_idx.min(total - 1);

    commands.entity(container_entity).with_children(|grid| {
        for pl in &pages[clamped] {
            let entry = &entries[pl.index];
            let label = format!("{} — {} lượng", entry.name, entry.price);
            grid.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(pl.gx as f32 * CELL * sc),
                    top: Val::Px(pl.gy as f32 * CELL * sc),
                    width: Val::Px(pl.w as f32 * CELL * sc),
                    height: Val::Px(pl.h as f32 * CELL * sc),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                ItemFace::default(),
                ShopBuyBtn {
                    entry_index: pl.index,
                    key: entry.buy_key.clone(),
                    stackable: entry.stackable,
                    label,
                },
            ))
            .with_children(|cell| {
                spawn_item_back(cell, GRID_INSET);
                if let Some(h) = entry.icon_spr.as_deref().and_then(|s| crate::ui::load_spr_frame(files, images, s, 0)) {
                    cell.spawn((
                        ImageNode::new(h),
                        Node {
                            width: Val::Px((pl.w as f32 * CELL - 2.0) * sc),
                            height: Val::Px((pl.h as f32 * CELL - 2.0) * sc),
                            ..default()
                        },
                    ));
                } else {
                    cell.spawn(BitmapText::label("?", 11.0, TEXT_GOLD));
                }
                spawn_item_ring(cell, GRID_INSET);
            });
        }
    });
    (total, clamped)
}

pub fn spawn_shop_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
) {
    use crate::shop_layout::{
        ShopBtn, ITEM_BOX_H, ITEM_BOX_LEFT, ITEM_BOX_TOP, ITEM_BOX_W, SHOP_H, SHOP_IMG, SHOP_LEFT, SHOP_TOP, SHOP_W,
    };
    let sc = crate::bag_layout::SCALE;
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(SHOP_LEFT * sc),
                top: Val::Px(SHOP_TOP * sc),
                width: Val::Px(SHOP_W * sc),
                height: Val::Px(SHOP_H * sc),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(UiLayer::DOCK_LEFT),
            UiSurface::new(UiSurfaceKind::ShopModal, UiLayer::DOCK_LEFT),
            UiBlocker,
            ShopOverlay,
        ))
        .with_children(|panel| {
            crate::inv_ui::spawn_spr_at(panel, files, images, SHOP_IMG, 0.0, 0.0);
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(ITEM_BOX_LEFT * sc),
                    top: Val::Px(ITEM_BOX_TOP * sc),
                    width: Val::Px(ITEM_BOX_W * sc),
                    height: Val::Px(ITEM_BOX_H * sc),
                    ..default()
                },
                ShopItemsContainer,
            ));

            spawn_shop_spr_btn(panel, files, images, ShopBtn::Buy, ShopModeBtn(false));
            spawn_shop_spr_btn(panel, files, images, ShopBtn::Sell, ShopModeBtn(true));
            spawn_shop_spr_btn(panel, files, images, ShopBtn::Repair, ShopRepairAllBtn);
            spawn_shop_spr_btn(panel, files, images, ShopBtn::PrevPage, ShopPageBtn(-1));
            spawn_shop_spr_btn(panel, files, images, ShopBtn::NextPage, ShopPageBtn(1));
            spawn_shop_spr_btn(panel, files, images, ShopBtn::Close, ShopCloseBtn);
        });
    spawn_shop_confirm_ui(commands, files, images);
}

fn rgb_u8((r, g, b): (u8, u8, u8)) -> Color {
    Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

fn spawn_shop_confirm_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
) {
    use crate::shop_layout::{
        ConfirmBtn, CONFIRM_BUY_IMG, CONFIRM_BUY_POS, CONFIRM_CURRENCY_RECT,
        CONFIRM_CURRENCY_RGB, CONFIRM_H, CONFIRM_IMG, CONFIRM_NAME_RECT, CONFIRM_NAME_RGB,
        CONFIRM_PRICE_RECT, CONFIRM_PRICE_RGB, CONFIRM_QTY_RECT, CONFIRM_QTY_RGB, CONFIRM_W,
        CONFIRM_FONT, CONFIRM_NAME_BORDER_RGB,
    };
    let sc = crate::bag_layout::SCALE;
    let bg = crate::ui::load_spr_frame(files, images, CONFIRM_IMG, 0);
    let hdr = crate::ui::load_spr_frame(files, images, CONFIRM_BUY_IMG, 0);
    let original = crate::ui::Ini::load(files, "买卖确认");
    let mut heading = |section: &str| original.find(section).and_then(|s| s.str("Image"))
        .and_then(|p| crate::ui::load_spr_frame(files, images, p, 0));
    let sell = heading("SaleImg");
    let repair = heading("RepairImg");
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(CONFIRM_W * sc),
                height: Val::Px(CONFIRM_H * sc),
                display: Display::None,
                ..default()
            },
            bg.map(ImageNode::new)
                .unwrap_or_else(|| ImageNode::solid_color(Color::srgba(0.11, 0.11, 0.10, 0.96))),
            GlobalZIndex(UiLayer::SHOP_CONFIRM),
            UiSurface::new(UiSurfaceKind::ShopConfirm, UiLayer::SHOP_CONFIRM),
            UiBlocker,
            ShopConfirmOverlay,
        ))
        .with_children(|p| {
            if let Some(h) = hdr {
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(CONFIRM_BUY_POS.0 * sc),
                        top: Val::Px(CONFIRM_BUY_POS.1 * sc),
                        ..default()
                    },
                    ImageNode::new(h.clone()),
                    ShopConfirmHeading { buy: h, sell, repair },
                ));
            }
            p.spawn((
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(116.0 * sc),
                    width: Val::Px(CONFIRM_W * sc), height: Val::Px(15.0 * sc), ..default() },
                BitmapText::label("", 10.0 * sc, Color::srgb_u8(255, 210, 100)), ShopConfirmHint,
            ));
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(CONFIRM_NAME_RECT.0 * sc),
                    top: Val::Px(CONFIRM_NAME_RECT.1 * sc),
                    width: Val::Px(CONFIRM_NAME_RECT.2 * sc),
                    height: Val::Px(CONFIRM_NAME_RECT.3 * sc),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    BitmapText { border: rgb_u8(CONFIRM_NAME_BORDER_RGB), ..BitmapText::label("", CONFIRM_FONT * sc, rgb_u8(CONFIRM_NAME_RGB)) },
                    ShopConfirmNameText,
                ));
            });
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(CONFIRM_QTY_RECT.0 * sc),
                    top: Val::Px(CONFIRM_QTY_RECT.1 * sc),
                    width: Val::Px(CONFIRM_QTY_RECT.2 * sc),
                    height: Val::Px(CONFIRM_QTY_RECT.3 * sc),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    BitmapText::label("1", CONFIRM_FONT * sc, rgb_u8(CONFIRM_QTY_RGB)),
                    ShopConfirmQtyText,
                ));
            });
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(CONFIRM_PRICE_RECT.0 * sc),
                    top: Val::Px(CONFIRM_PRICE_RECT.1 * sc),
                    width: Val::Px(CONFIRM_PRICE_RECT.2 * sc),
                    height: Val::Px(CONFIRM_PRICE_RECT.3 * sc),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    BitmapText::label("0", CONFIRM_FONT * sc, rgb_u8(CONFIRM_PRICE_RGB)),
                    ShopConfirmPriceText,
                ));
            });
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(CONFIRM_CURRENCY_RECT.0 * sc),
                    top: Val::Px(CONFIRM_CURRENCY_RECT.1 * sc),
                    width: Val::Px(CONFIRM_CURRENCY_RECT.2 * sc),
                    height: Val::Px(CONFIRM_CURRENCY_RECT.3 * sc),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn(BitmapText::label("lượng", CONFIRM_FONT * sc, rgb_u8(CONFIRM_CURRENCY_RGB)));
            });

            for btn in ConfirmBtn::ALL {
                let spec = btn.spec();
                let mut frames = Vec::new();
                for f_idx in 0..3 {
                    if let Some(h) = crate::ui::load_spr_frame(files, images, spec.path, f_idx) {
                        frames.push(h);
                    }
                }
                let first = frames.first().cloned();
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(spec.left * sc),
                        top: Val::Px(spec.top * sc),
                        width: Val::Px(spec.w * sc),
                        height: Val::Px(spec.h * sc),
                        ..default()
                    },
                    first
                        .map(ImageNode::new)
                        .unwrap_or_else(|| ImageNode::solid_color(Color::srgba(0.25, 0.20, 0.12, 0.9))),
                    ShopConfirmBtnArt { btn, frames },
                ));
            }
        });
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ShopUiQueries<'w, 's> {
    overlay_q: Query<'w, 's, &'static mut Node, (With<ShopOverlay>, Without<ShopItemsContainer>, Without<ShopModeBtn>, Without<ShopRepairAllBtn>)>,
    container_q: Query<'w, 's, Entity, With<ShopItemsContainer>>,
    btn_art_q: Query<'w, 's, (&'static ShopBtnArt, &'static mut ImageNode)>,
    close_q: Query<
        'w,
        's,
        (&'static ComputedNode, &'static UiGlobalTransform),
        (
            With<ShopCloseBtn>,
            Without<ShopModeBtn>,
            Without<ShopPageBtn>,
            Without<ShopBuyBtn>,
            Without<ShopRepairAllBtn>,
        ),
    >,
    mode_q: Query<
        'w,
        's,
        (&'static ShopModeBtn, &'static ComputedNode, &'static UiGlobalTransform),
        (
            Without<ShopOverlay>,
            Without<ShopItemsContainer>,
            Without<ShopCloseBtn>,
            Without<ShopPageBtn>,
            Without<ShopBuyBtn>,
            Without<ShopRepairAllBtn>,
        ),
    >,
    page_q: Query<
        'w,
        's,
        (&'static ShopPageBtn, &'static ComputedNode, &'static UiGlobalTransform),
        (
            Without<ShopCloseBtn>,
            Without<ShopModeBtn>,
            Without<ShopBuyBtn>,
            Without<ShopRepairAllBtn>,
        ),
    >,
    btns_q: Query<
        'w,
        's,
        (&'static ShopBuyBtn, &'static ComputedNode, &'static UiGlobalTransform, &'static mut ItemFace),
        (
            Without<ShopCloseBtn>,
            Without<ShopModeBtn>,
            Without<ShopPageBtn>,
            Without<ShopRepairAllBtn>,
        ),
    >,
    repair_mode_q: Query<
        'w,
        's,
        (&'static ComputedNode, &'static UiGlobalTransform),
        (
            With<ShopRepairAllBtn>,
            Without<ShopOverlay>,
            Without<ShopItemsContainer>,
            Without<ShopCloseBtn>,
            Without<ShopModeBtn>,
            Without<ShopPageBtn>,
            Without<ShopBuyBtn>,
        ),
    >,
}

pub fn update_shop_ui(
    mut commands: Commands,
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    stats: Res<PlayerStats>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut ui_pointer: ResMut<UiPointerState>,
    mut inp: ShopInputParams,
    mut q: ShopUiQueries,
    mut was_open: Local<bool>,
    mut cached_total_pages: Local<usize>,
) {
    use crate::shop_layout::ShopBtn;
    if !f.in_game {
        return;
    }
    if std::mem::take(&mut inp.actions.open_shop) {
        if inp.shop.open {
            inp.shop.open = false;
            inp.shop.sell_mode = false;
            inp.shop.repair_mode = false;
            inp.shop.hovered_entry = None;
            inp.shop.confirm = None;
            let _ = net.tx.send("shop_close".into());
            audio.play_ui(UiSound::WndOpenClose);
        } else if stats.fight_state != 0 {
            inp.chat.push_sys("Chỉ có thể mở Kỳ Trân Các trong thành hoặc thôn trấn (khu vực an toàn)!");
        } else {
            let _ = net.tx.send("ktc_open".into());
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    for mut n in &mut q.overlay_q {
        n.display = if inp.shop.open && !inp.shop.ktc_open() { Display::Flex } else { Display::None };
    }
    if !inp.shop.open || inp.shop.ktc_open() {
        inp.shop.sell_mode = false;
        inp.shop.repair_mode = false;
        inp.shop.hovered_entry = None;
        inp.shop.confirm = None;
        inp.shop.held_click.on_close();
        *was_open = false;
        return;
    }
    if !*was_open {
        inp.shop.held_click.on_open(mouse.pressed(MouseButton::Left));
        *was_open = true;
    }

    if inp.shop.qty == 0 {
        inp.shop.qty = 1;
    }
    if inp.shop.loaded_shop_id != inp.shop.shop_id {
        inp.shop.page = 0;
        inp.shop.sell_mode = false;
        inp.shop.repair_mode = false;
    }

    let confirm_open = inp.shop.confirm.is_some();
    let allow_ptr = !confirm_open && ui_pointer.allows(UiSurfaceKind::ShopModal);
    let cursor = if allow_ptr { ui_pointer.cursor_phys } else { None };
    let left_held = mouse.pressed(MouseButton::Left);
    let left_just_released = mouse.just_released(MouseButton::Left);
    let click_ready = inp.shop.held_click.allow_click(left_held, left_just_released);
    if !click_ready && left_just_released && !confirm_open {
        ui_pointer.consume_left();
    }
    let released = !confirm_open
        && click_ready
        && left_just_released
        && ui_pointer.allows_left(UiSurfaceKind::ShopModal);
    let right_released = allow_ptr
        && mouse.just_released(MouseButton::Right)
        && ui_pointer.allows_right(UiSurfaceKind::ShopModal);

    let close_hot = cursor.is_some_and(|pt| {
        q.close_q.iter().any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt))
    });
    if released && close_hot {
        inp.shop.open = false;
        inp.shop.sell_mode = false;
        inp.shop.repair_mode = false;
        inp.shop.hovered_entry = None;
        inp.shop.confirm = None;
        ui_pointer.consume_left();
        let _ = net.tx.send("shop_close".into());
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }

    let mut dirty = false;
    let mut buy_hot = false;
    let mut sell_hot = false;
    for (mbtn, cn, tf) in &q.mode_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        if mbtn.0 {
            sell_hot = hot;
        } else {
            buy_hot = hot;
        }
        if hot && released {
            if mbtn.0 {
                // Authentic `UiShop`: toggle Sell cursor mode (do NOT replace shop grid!)
                inp.shop.sell_mode = !inp.shop.sell_mode;
                inp.shop.repair_mode = false;
                if inp.shop.sell_mode {
                    inp.ui_state.inventory_open = true;
                }
            } else {
                // Back to Buy mode
                inp.shop.sell_mode = false;
                inp.shop.repair_mode = false;
            }
            ui_pointer.consume_left();
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    let mut repair_hot = false;
    for (cn, tf) in &q.repair_mode_q {
        if cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt)) {
            repair_hot = true;
        }
    }
    if released && repair_hot {
        // Authentic `UiShop`: toggle Repair mode and open character Equipment window + Bag
        inp.shop.repair_mode = !inp.shop.repair_mode;
        inp.shop.sell_mode = false;
        if inp.shop.repair_mode {
            inp.ui_state.status_open = true;
            inp.ui_state.inventory_open = true;
        }
        ui_pointer.consume_left();
        audio.play_ui(UiSound::WndOpenClose);
    }

    let total_pages = (*cached_total_pages).max(1);
    let mut prev_hot = false;
    let mut next_hot = false;
    for (pbtn, cn, tf) in &mut q.page_q {
        let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        if pbtn.0 < 0 {
            prev_hot = hot;
        } else {
            next_hot = hot;
        }
        if hot && released {
            let next_page = (inp.shop.page as i32 + pbtn.0).clamp(0, total_pages as i32 - 1) as usize;
            if next_page != inp.shop.page {
                inp.shop.page = next_page;
                dirty = true;
            }
            ui_pointer.consume_left();
            audio.play_ui(UiSound::WndOpenClose);
        }
    }

    let buy_active = !inp.shop.sell_mode && !inp.shop.repair_mode;
    for (art, mut img) in &mut q.btn_art_q {
        let idx = match art.btn {
            ShopBtn::Buy => if buy_active || (buy_hot && left_held) { 1 } else { 0 },
            ShopBtn::Sell => if inp.shop.sell_mode || (sell_hot && left_held) { 1 } else { 0 },
            ShopBtn::Repair => if inp.shop.repair_mode || (repair_hot && left_held) { 1 } else { 0 },
            ShopBtn::PrevPage => if prev_hot && left_held { 1 } else if prev_hot && art.frames.len() > 2 { 2 } else { 0 },
            ShopBtn::NextPage => if next_hot && left_held { 1 } else if next_hot && art.frames.len() > 2 { 2 } else { 0 },
            ShopBtn::Close => if close_hot && left_held { 1 } else if close_hot && art.frames.len() > 2 { 2 } else { 0 },
        };
        if let Some(h) = art.frames.get(idx).or_else(|| art.frames.first()) {
            img.image = h.clone();
        }
    }

    let mut rebuilt = false;
    if inp.shop.loaded_shop_id != inp.shop.shop_id
        || inp.shop.loaded_page != inp.shop.page
        || dirty
    {
        if let Ok(container_ent) = q.container_q.single() {
            let (tp, cp) = rebuild_shop_contents(
                &mut commands,
                container_ent,
                inp.shop.shop_id,
                inp.shop.page,
                &inp.catalog,
                &inp.files,
                &mut inp.images,
            );
            *cached_total_pages = tp;
            inp.shop.page = cp;
            inp.shop.loaded_shop_id = inp.shop.shop_id;
            inp.shop.loaded_qty = inp.shop.qty;
            inp.shop.loaded_page = cp;
            rebuilt = true;
        }
    }

    let mut hovered_entry: Option<(i32, usize)> = None;
    if !rebuilt {
        let shop_id = inp.shop.shop_id;
        for (btn, cn, tf, mut face) in &mut q.btns_q {
            let hot = cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
            if let Some(entry) = inp.catalog.shops.get(&shop_id).and_then(|v| v.get(btn.entry_index)) {
                let back = item_back(&entry.preview, &stats, hot);
                face.set_if_neq(ItemFace { back, glow: item_glow(&entry.preview) });
            }
            if hot {
                hovered_entry = Some((shop_id, btn.entry_index));
                if buy_active && (released || right_released) {
                    if released {
                        ui_pointer.consume_left();
                    } else {
                        ui_pointer.consume_right();
                    }
                    if let Some(entry) = inp
                        .catalog
                        .shops
                        .get(&inp.shop.shop_id)
                        .and_then(|v| v.get(btn.entry_index))
                    {
                        let init_qty = 1u16;
                        inp.shop.confirm = Some(ShopConfirmState {
                            action: ShopConfirmAction::Buy(entry.buy_key.clone()),
                            name: entry.name.clone(),
                            unit_price: entry.price,
                            stackable: entry.stackable,
                            qty: init_qty,
                            input: init_qty.to_string(),
                            max_qty: 99,
                            sale_quote: None,
                        });
                        audio.play_ui(UiSound::WndOpenClose);
                    }
                }
            }
        }
    }
    inp.shop.hovered_entry = hovered_entry;
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ShopConfirmQueries<'w, 's> {
    hint_q: Query<'w, 's, &'static mut BitmapText, (With<ShopConfirmHint>, Without<ShopConfirmNameText>, Without<ShopConfirmQtyText>, Without<ShopConfirmPriceText>)>,
    heading_q: Query<'w, 's, (&'static ShopConfirmHeading, &'static mut ImageNode), Without<ShopConfirmBtnArt>>,
    overlay_q: Query<'w, 's, &'static mut Node, (With<ShopConfirmOverlay>, Without<ShopConfirmBtnArt>)>,
    name_q: Query<
        'w,
        's,
        &'static mut BitmapText,
        (
            With<ShopConfirmNameText>,
            Without<ShopConfirmQtyText>,
            Without<ShopConfirmPriceText>,
            Without<ShopConfirmHint>,
        ),
    >,
    qty_q: Query<
        'w,
        's,
        &'static mut BitmapText,
        (
            With<ShopConfirmQtyText>,
            Without<ShopConfirmNameText>,
            Without<ShopConfirmPriceText>,
            Without<ShopConfirmHint>,
        ),
    >,
    price_q: Query<
        'w,
        's,
        &'static mut BitmapText,
        (
            With<ShopConfirmPriceText>,
            Without<ShopConfirmNameText>,
            Without<ShopConfirmQtyText>,
            Without<ShopConfirmHint>,
        ),
    >,
    btn_q: Query<
        'w,
        's,
        (
            &'static ShopConfirmBtnArt,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static mut ImageNode,
            &'static mut Node,
        ),
        Without<ShopConfirmOverlay>,
    >,
}

/// Authentic SHXT 2006 `买卖确认.ini` quantity & confirmation popup when buying an item.
pub fn update_shop_confirm_ui(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    stats: Res<PlayerStats>,
    inv: Res<crate::inv_ui::InventoryState>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut ui_pointer: ResMut<UiPointerState>,
    mut shop: ResMut<ShopState>,
    windows: Res<MovedWindows>,
    layout: Res<UiLayoutMetrics>,
    mut q: ShopConfirmQueries,
) {
    use crate::shop_layout::{ConfirmBtn, CONFIRM_CANT_BUY_RGB, CONFIRM_H, CONFIRM_PRICE_RGB, CONFIRM_W, SHOP_H, SHOP_W};
    if !f.in_game {
        return;
    }
    let is_open = shop.open && shop.confirm.is_some();
    let shop_at = windows.place(MovableWindow::Shop, &layout);
    for mut node in &mut q.overlay_q {
        node.display = if is_open { Display::Flex } else { Display::None };
        // In the middle of the shop.
        let inset = Vec2::new(SHOP_W - CONFIRM_W, SHOP_H - CONFIRM_H) / 2.0 * crate::bag_layout::SCALE;
        node.left = Val::Px(shop_at.x + inset.x);
        node.top = Val::Px(shop_at.y + inset.y);
    }
    if !is_open || ui_pointer.active_modal != Some(UiSurfaceKind::ShopConfirm) {
        return;
    }

    let left_held = mouse.pressed(MouseButton::Left);
    let left_released = mouse.just_released(MouseButton::Left);
    let cursor = ui_pointer.cursor_phys;

    let mut action_ok = false;
    let mut action_cancel = false;
    if keys.just_pressed(KeyCode::Escape) {
        return; // Central Escape handler closes only this popup.
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        action_ok = true;
    }

    let confirmable = shop.confirm.as_ref().is_some_and(|c| c.command(&inv, shop.sell_quantity_supported).is_some());
    let stackable = shop.confirm.as_ref().is_some_and(|c| c.stackable);
    let mut qty_delta: i32 = 0;

    for (art, cn, tf, mut img, mut node) in &mut q.btn_q {
        let hidden = !stackable && matches!(art.btn, ConfirmBtn::Inc | ConfirmBtn::Dec);
        node.display = if hidden { Display::None } else { Display::Flex };
        if hidden {
            continue;
        }
        let enabled = art.btn != ConfirmBtn::Ok || confirmable;
        img.color = if enabled { Color::WHITE } else { Color::srgb(0.45, 0.45, 0.45) };
        let hot = enabled && cursor.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        let frame_idx = if hot && left_held {
            1
        } else if hot && art.frames.len() > 2 {
            2
        } else {
            0
        };
        if let Some(h) = art.frames.get(frame_idx).or_else(|| art.frames.first()) {
            img.image = h.clone();
        }
        if hot && left_released && ui_pointer.allows_left(UiSurfaceKind::ShopConfirm) {
            ui_pointer.consume_left();
            match art.btn {
                ConfirmBtn::Inc => qty_delta += 1,
                ConfirmBtn::Dec => qty_delta -= 1,
                ConfirmBtn::Ok => action_ok = true,
                ConfirmBtn::Cancel => action_cancel = true,
            }
        }
    }

    if action_cancel {
        shop.confirm = None;
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }

    if let Some(cfg) = shop.confirm.as_mut() {
        if cfg.stackable {
            // Giữ bản nháp khi nhập; chỉ xác nhận số lượng hợp lệ, khớp phần hiển thị.
            let digits = [
                (KeyCode::Digit0, '0'), (KeyCode::Numpad0, '0'),
                (KeyCode::Digit1, '1'), (KeyCode::Numpad1, '1'),
                (KeyCode::Digit2, '2'), (KeyCode::Numpad2, '2'),
                (KeyCode::Digit3, '3'), (KeyCode::Numpad3, '3'),
                (KeyCode::Digit4, '4'), (KeyCode::Numpad4, '4'),
                (KeyCode::Digit5, '5'), (KeyCode::Numpad5, '5'),
                (KeyCode::Digit6, '6'), (KeyCode::Numpad6, '6'),
                (KeyCode::Digit7, '7'), (KeyCode::Numpad7, '7'),
                (KeyCode::Digit8, '8'), (KeyCode::Numpad8, '8'),
                (KeyCode::Digit9, '9'), (KeyCode::Numpad9, '9'),
            ];
            for (kc, ch) in digits {
                if keys.just_pressed(kc) && cfg.input.len() < cfg.max_qty.max(1).to_string().len() {
                    if cfg.input == "0" {
                        cfg.input.clear();
                    }
                    cfg.input.push(ch);
                    if let Ok(v) = cfg.input.parse::<u16>() {
                        cfg.qty = v.clamp(1, cfg.max_qty.max(1));
                    }
                }
            }
            if keys.just_pressed(KeyCode::Backspace) {
                cfg.input.pop();
                cfg.qty = cfg.input.parse::<u16>().unwrap_or(1).clamp(1, cfg.max_qty.max(1));
            }
            if qty_delta != 0 {
                cfg.qty = (cfg.qty as i32 + qty_delta).clamp(1, i32::from(cfg.max_qty.max(1))) as u16;
                cfg.input = cfg.qty.to_string();
                audio.play_ui(UiSound::PickPutItem);
            }
        } else if !matches!(cfg.action, ShopConfirmAction::Sell(_)) {
            cfg.qty = 1;
            cfg.input = "1".to_string();
        }
    }

    if action_ok {
        if let Some(command) = shop.confirm.as_ref().and_then(|c| c.command(&inv, shop.sell_quantity_supported)) {
            let _ = net.tx.send(command);
            shop.confirm = None;
            audio.play_ui(UiSound::PickPutItem);
            return;
        }
    }

    if let Some(cfg) = shop.confirm.as_ref() {
        let quantity_valid = cfg.selected_qty().is_some();
        let range_hint = format!("Số lượng: 1–{}", cfg.max_qty);
        let hint = if !quantity_valid { range_hint.as_str() }
            else if cfg.command(&inv, shop.sell_quantity_supported).is_some() { "" }
            else if matches!(cfg.action, ShopConfirmAction::Sell(_)) && cfg.qty != cfg.max_qty && !shop.sell_quantity_supported {
                "Chưa hỗ trợ bán lẻ"
            } else { "Vật phẩm đã thay đổi" };
        for mut text in &mut q.hint_q { if text.text != hint { text.text = hint.into(); } }
        let total = cfg.total();
        let can_afford = matches!(cfg.action, ShopConfirmAction::Sell(_)) || (stats.cash as i64) >= total;
        for (heading, mut image) in &mut q.heading_q {
            let next = match cfg.action {
                ShopConfirmAction::Buy(_) => &heading.buy,
                ShopConfirmAction::Sell(_) => heading.sell.as_ref().unwrap_or(&heading.buy),
                ShopConfirmAction::Repair(_) => heading.repair.as_ref().unwrap_or(&heading.buy),
            };
            if image.image != *next { image.image = next.clone(); }
        }
        let qty_str = if cfg.input.is_empty() { "1".to_string() } else { cfg.input.clone() };
        let price_color = rgb_u8(if can_afford {
            CONFIRM_PRICE_RGB
        } else {
            CONFIRM_CANT_BUY_RGB
        });
        for mut t in &mut q.name_q {
            if t.text != cfg.name {
                t.text = cfg.name.clone();
            }
        }
        for mut t in &mut q.qty_q {
            if t.text != qty_str {
                t.text = qty_str.clone();
            }
        }
        for mut t in &mut q.price_q {
            let s = if quantity_valid { total.to_string() } else { "—".into() };
            if t.text != s {
                t.text = s;
            }
            if t.color != price_color {
                t.color = price_color;
            }
        }
    }
}

// ============================================================================
// 3. Horse Riding (`H` / toolbar button) & Quick-Slot Potions (`1` to `9`)
// ============================================================================

#[derive(Component)]
pub struct HorseAura;

pub fn handle_horse_and_potions(
    f: Res<Form>,
    hotkeys: crate::hotkeys::Hotkeys,
    dialog: Res<DialogState>,
    chat: Res<ChatState>,
    minimap: Res<crate::minimap::MinimapState>,
    p0: Res<crate::p0_ui::P0State>,
    ui_state: Res<InGameUiState>,
    inv: Res<crate::inv_ui::InventoryState>,
    magics: Res<MagicItemCatalog>,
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
    } else if !chat.typing && !minimap.blocks_keyboard() && !p0.blocks_keyboard() && !dialog.open {
        if hotkeys.pressed(crate::hotkeys::HotkeyAction::ToggleHorse)
            || std::mem::take(&mut actions.toggle_horse)
        {
            let _ = net.tx.send("horse".into());
            audio.play_ui(UiSound::WndOpenClose);
        }
        let allow_pot_hotkeys = !(ui_state.inventory_open && inv.hovered_is_quick_bindable(&magics));
        let pot_slot = allow_pot_hotkeys
            .then(|| crate::hud_ui::pressed_quick_slot(&hotkeys.keys))
            .flatten()
            .or_else(|| actions.use_potion.take());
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
// 4. KMissle — Data-Driven Skill Projectiles & Impact Burst Visuals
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
        let clean = cell.trim().trim_matches('"');
        let mut parts = clean.split(',').filter_map(|s| s.trim().parse::<u32>().ok());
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
    pub param1: i32,
    pub param2: i32,
    pub height: i32,
    pub speed: i32,
    pub z_speed: i32,
    pub z_acc: i32,
    pub life_time: i32,
    pub loop_play: bool,
    #[allow(dead_code)]
    pub multi_show: bool,
    #[allow(dead_code)]
    pub col_follow_target: bool,
    #[allow(dead_code)]
    pub red_lum: u8,
    #[allow(dead_code)]
    pub green_lum: u8,
    #[allow(dead_code)]
    pub blue_lum: u8,
    #[allow(dead_code)]
    pub light_radius: i32,
    pub start_spr: String,
    pub start_info: AnimInfo,
    pub start_snd: String,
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
        let c_p1 = col("Param1");
        let c_p2 = col("Param2");
        let c_h = col("MissleHeight");
        let c_spd = col("Speed");
        let c_zspd = col("Zspeed");
        let c_zacc = col("Zacc");
        let c_lt = col("LifeTime");
        let c_loop = col("LoopPlay");
        let c_a1 = col("AnimFile1");
        let c_i1 = col("AnimFileInfo1");
        let c_s1 = col("SndFile1");
        let c_a2 = col("AnimFile2");
        let c_i2 = col("AnimFileInfo2");
        let c_s2 = col("SndFile2");
        let c_a3 = col("AnimFile3");
        let c_i3 = col("AnimFileInfo3");
        let c_s3 = col("SndFile3");
        let c_a4 = col("AnimFile4");
        let c_i4 = col("AnimFileInfo4");
        let c_s4 = col("SndFile4");
        let c_multi_show = col("MultiShow");
        let c_col_follow = col("ColFollowTarget");
        let c_red_lum = col("RedLum");
        let c_green_lum = col("GreenLum");
        let c_blue_lum = col("BlueLum");
        let c_light_radius = col("LightRadius");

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
                    param1: cell_i32(&cells, c_p1),
                    param2: cell_i32(&cells, c_p2),
                    height: cell_i32(&cells, c_h),
                    speed: cell_i32(&cells, c_spd),
                    z_speed: cell_i32(&cells, c_zspd),
                    z_acc: cell_i32(&cells, c_zacc),
                    life_time: cell_i32(&cells, c_lt),
                    loop_play: cell_i32(&cells, c_loop) != 0,
                    multi_show: cell_i32(&cells, c_multi_show) != 0,
                    col_follow_target: cell_i32(&cells, c_col_follow) != 0,
                    red_lum: cell_i32(&cells, c_red_lum).clamp(0, 255) as u8,
                    green_lum: cell_i32(&cells, c_green_lum).clamp(0, 255) as u8,
                    blue_lum: cell_i32(&cells, c_blue_lum).clamp(0, 255) as u8,
                    light_radius: cell_i32(&cells, c_light_radius).max(0),
                    start_spr: clean_asset_path(&cell_str(&cells, c_a1)),
                    start_info: AnimInfo::parse(&cell_str(&cells, c_i1)),
                    start_snd: clean_asset_path(&cell_str(&cells, c_s1)),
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
        // In Kingsoft VLTK 1, melee skills (SkillStyle == 1) and buffs (SkillStyle == 2)
        // reference a sub-SkillId in ChildSkillId rather than a direct MissleId.
        if matches!(meta.skill_style, 1 | 2) && meta.child_skill_id != skill_id {
            if let Some(sub) = skills.0.get(&meta.child_skill_id) {
                if sub.child_skill_id > 0 {
                    return self.0.get(&sub.child_skill_id);
                }
            }
        }
        self.0.get(&meta.child_skill_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateLayer {
    Head,
    Body,
    Foot,
}

#[derive(Clone, Debug)]
pub struct StateGraphicDef {
    #[allow(dead_code)]
    pub id: u16,
    pub spr_path: String,
    pub layer: StateLayer,
    pub fps: f32,
}

#[derive(Resource, Default)]
pub struct StateGraphicCatalog(pub HashMap<u16, StateGraphicDef>);

impl StateGraphicCatalog {
    pub fn load(files: &Files) -> Self {
        let mut map = HashMap::new();
        let Some(txt) = files.text("settings/npcres/状态图形对照表.txt") else {
            warn!("missing settings/npcres/状态图形对照表.txt");
            return Self(map);
        };
        for (row_idx, line) in txt.lines().skip(1).enumerate() {
            let trimmed = line.trim_end_matches('\r');
            if trimmed.trim().is_empty() {
                continue;
            }
            let cells: Vec<&str> = trimmed.split('\t').collect();
            let id_from_col0: Option<u16> = cells
                .first()
                .and_then(|s| {
                    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
                    digits.parse::<u16>().ok()
                });
            let id = id_from_col0.unwrap_or((row_idx + 1) as u16);
            let raw_spr = cells.get(1).copied().unwrap_or("").trim();
            if raw_spr.is_empty() || raw_spr.eq_ignore_ascii_case("special") || raw_spr == "特殊" || raw_spr == "0" {
                continue;
            }
            let spr_path = clean_asset_path(raw_spr);
            let pos_str = cells.get(2).copied().unwrap_or("").trim();
            let layer = if pos_str.eq_ignore_ascii_case("head") || pos_str == "头顶" {
                StateLayer::Head
            } else if pos_str.eq_ignore_ascii_case("foot") || pos_str == "脚底" {
                StateLayer::Foot
            } else {
                StateLayer::Body
            };
            let raw_fps = cells
                .get(8)
                .and_then(|s| s.trim().parse::<f32>().ok())
                .unwrap_or(14.0);
            let fps = raw_fps.clamp(8.0, 22.0);
            map.insert(
                id,
                StateGraphicDef {
                    id,
                    spr_path,
                    layer,
                    fps,
                },
            );
        }
        info!("loaded {} client state graphic definitions", map.len());
        Self(map)
    }
}

#[derive(Component)]
pub struct PlayerBuffEffect {
    pub skill_id: u16,
    pub is_aura: bool,
    pub is_skill_state: bool,
    pub layer: StateLayer,
    pub spr_path: String,
    pub t: f32,
    pub duration: f32,
    pub fps: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum MissileMotion {
    /// Stationary at `target_scene` (ground traps, target-zone bursts, falling sky-drops).
    Stationary,
    /// Straight line from `start_scene` to `target_scene` (`MoveKind == 1`).
    Straight,
    /// Cubic Bézier curve `P0 -> C1 -> C2 -> P3` with dynamic tangent orientation `B'(u)`.
    /// Used for authentic VLTK 1 converging trajectories:
    /// - `MoveKind == 100`: Cửu Cung Phi Tinh (`342`) & Tán Hoa Tiêu (`341`) 5-star converging fan
    /// - `MoveKind == 5` on `form == 3`: frost petals converging on the target
    /// - `MoveKind == 5` on `form == 0/1`: Phi Long Tại Thiên (`357`), Thiên Hạ Vô Cẩu (`359`), Thiên La Địa Võng (`58`)
    CubicBezier { c1: Vec2, c2: Vec2 },
    /// Circular arc / orbit (`MoveKind == 3`, `MISSLE_MMK_Circle`, e.g. Bách Độc Xuyên Tâm `384`).
    /// Mirrors `KMissle.cpp:642-688`: sweeps `sweep` radians from `start_angle` around `center`.
    Orbit { center: Vec2, radius: f32, start_angle: f32, sweep: f32 },
}

#[derive(Component)]
pub struct SkillMissile {
    pub start_scene: Vec2,
    pub target_scene: Vec2,
    pub dir_vec: Vec2,
    pub height: i32,
    pub z_speed: i32,
    pub z_acc: i32,
    pub move_kind: i32,
    pub motion: MissileMotion,
    pub delay: f32,
    pub t: f32,
    pub duration: f32,
    pub loop_play: bool,
    pub interval: u32,
    pub spr_path: String,
    pub end_spr: String,
    pub end_info: AnimInfo,
    pub end_snd: String,
    pub fly_skill_id: u16,
    pub fly_interval: f32,
    pub fly_timer: f32,
    pub fly_emitted: u8,
    pub end_skill_id: u16,
    pub skill_level: i32,
    pub depth: u8,
}

#[derive(Component)]
pub struct ImpactBurst {
    pub scene_pos: Vec2,
    pub height: i32,
    pub delay: f32,
    pub t: f32,
    pub duration: f32,
    pub spr_path: String,
    pub snd_path: String,
}

/// Rotate a scene-space vector by `angle_rad` in isometric 2:1 screen space so
/// circles, fans, and parallel walls look geometrically balanced on screen.
fn rotate_iso(v: Vec2, angle_rad: f32) -> Vec2 {
    let sx = v.x;
    let sy = v.y * 0.5;
    let (s, c) = angle_rad.sin_cos();
    Vec2::new(sx * c - sy * s, (sx * s + sy * c) * 2.0)
}

/// Evaluate cubic Bézier position `B(u)` and instantaneous velocity tangent `B'(u)`.
fn eval_cubic_bezier(p0: Vec2, c1: Vec2, c2: Vec2, p3: Vec2, u: f32) -> (Vec2, Vec2) {
    let v = 1.0 - u;
    let pos = p0 * (v * v * v)
        + c1 * (3.0 * v * v * u)
        + c2 * (3.0 * v * u * u)
        + p3 * (u * u * u);
    let tan = (c1 - p0) * (3.0 * v * v)
        + (c2 - c1) * (6.0 * v * u)
        + (p3 - c2) * (3.0 * u * u);
    (pos, tan)
}

pub(crate) fn position_spr_effect(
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

fn spawn_impact_burst_delayed(
    commands: &mut Commands,
    files: &Files,
    spr_path: &str,
    info: AnimInfo,
    snd_path: &str,
    scene_pos: Vec2,
    height: i32,
    delay: f32,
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
            delay,
            t: 0.0,
            duration,
            spr_path: spr_path.to_string(),
            snd_path: snd_path.to_string(),
        },
    ));
}

pub(crate) fn spawn_impact_burst(
    commands: &mut Commands,
    files: &Files,
    spr_path: &str,
    info: AnimInfo,
    scene_pos: Vec2,
    height: i32,
) {
    spawn_impact_burst_delayed(commands, files, spr_path, info, "", scene_pos, height, 0.0);
}

fn start_skill_points(parent_form: i32, child: u16, caster: Vec2, target: Vec2) -> (Vec2, Vec2) {
    match child {
        329 => (caster, caster),
        331 => (caster, target),
        _ if parent_form == 6 => (target, target),
        _ => (caster, target),
    }
}

fn frost_petal_start(caster: Vec2, angle: f32) -> Vec2 {
    caster + rotate_iso(Vec2::new(34.0, 0.0), angle)
}

/// Cast sound and cast effect at the caster, without missiles.
#[allow(clippy::too_many_arguments)]
fn spawn_cast_effect(
    commands: &mut Commands,
    files: &Files,
    audio: &Audio,
    sex: i32,
    skill_id: u16,
    meta: &crate::hud_ui::SkillMeta,
    from_scene: Vec2,
    to_scene: Vec2,
) {
    audio.play_skill_sfx(meta.cast_snd(sex));
    if !meta.pre_cast_spr.is_empty() && files.spr(&meta.pre_cast_spr).is_some() {
        spawn_impact_burst(
            commands,
            files,
            &meta.pre_cast_spr,
            AnimInfo::default(),
            from_scene,
            10,
        );
        // Blink skills (e.g. 710 Mê Ảnh Tung) leave an afterimage at departure AND arrival!
        if skill_id == 710 && from_scene.distance_squared(to_scene) > 64.0 {
            spawn_impact_burst(
                commands,
                files,
                &meta.pre_cast_spr,
                AnimInfo::default(),
                to_scene,
                10,
            );
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn spawn_skill_visuals(
    commands: &mut Commands,
    files: &Files,
    skills: &SkillCatalog,
    missles: &MissleCatalog,
    states: &StateGraphicCatalog,
    audio: &Audio,
    sex: i32,
    skill_id: u16,
    skill_level: i32,
    from_scene: Vec2,
    to_scene: Vec2,
    base_delay: f32,
    depth: u8,
) {
    if depth > 2 {
        return;
    }
    let Some(meta) = skills.0.get(&skill_id) else {
        return;
    };
    if depth == 0 && base_delay <= 0.0 {
        spawn_cast_effect(commands, files, audio, sex, skill_id, meta, from_scene, to_scene);
    }
    let (start_skill_id, start_level) = meta.effective_start_skill(skill_level);
    if start_skill_id > 0 && start_skill_id != skill_id && (1..64).contains(&start_level) && depth < 2 {
        let (start_from, start_to) =
            start_skill_points(meta.missles_form, start_skill_id, from_scene, to_scene);
        spawn_skill_visuals(
            commands,
            files,
            skills,
            missles,
            states,
            audio,
            sex,
            start_skill_id,
            start_level,
            start_from,
            start_to,
            base_delay,
            depth + 1,
        );
    }

    // Melee (SkillStyle == 1) and buff/debuff (SkillStyle == 2) skills delegate to their
    // sub-skill's MisslesForm & ChildSkillNum (e.g. 318->317, 322->326, 323->327, 324->407, 325->408).
    // For `Melee_ManyAttack` (`MisslesForm == 12, ChildSkillNum > 1`, e.g. Truy Tinh 5 hits, Truy Phong 3 hits,
    // Đạt Ma 2 hits, Dương Quan 3 hits, Huyết Chiến 4 hits), emit staggered multi-hit waves!
    if matches!(meta.skill_style, 1 | 2)
        && meta.child_skill_id > 0
        && meta.child_skill_id != skill_id
        && skills.0.contains_key(&meta.child_skill_id)
    {
        let waves = if meta.is_melee_many_attack() {
            meta.child_skill_num.clamp(1, 6) as usize
        } else {
            1
        };
        let step_s = meta.melee_combo_interval_secs();
        for w in 0..waves {
            spawn_skill_visuals(
                commands,
                files,
                skills,
                missles,
                states,
                audio,
                sex,
                meta.child_skill_id,
                skill_level,
                from_scene,
                to_scene,
                base_delay + w as f32 * step_s,
                depth + 1,
            );
        }
        return;
    }

    let Some(def) = missles.for_skill(skills, skill_id) else {
        return;
    };
    if !def.start_spr.is_empty() {
        spawn_impact_burst_delayed(
            commands,
            files,
            &def.start_spr,
            def.start_info,
            &def.start_snd,
            from_scene,
            def.height,
            base_delay,
        );
        if base_delay <= 0.0 {
            audio.play_skill_sfx(&def.start_snd);
        }
    }

    let vanish_sid = meta.effective_vanish_skill(skill_level);
    let collide_sid = meta.effective_collide_skill(skill_level);
    let end_skill_id = if vanish_sid > 0 && vanish_sid != skill_id {
        vanish_sid
    } else if collide_sid > 0 && collide_sid != skill_id {
        collide_sid
    } else {
        0
    };

    if def.fly_spr.is_empty() || files.spr(&def.fly_spr).is_none() {
        if base_delay <= 0.0 {
            audio.play_skill_sfx(&def.fly_snd);
        }
        // Target curse/debuff skills (`MisslesForm == 6`, e.g. Vạn Độc Thực Tâm, Xuyên Tâm Độc Thích,
        // Xích Diệm Thực Thiên) are rendered persistently on cursed NPCs by `tick_npc_curse_effects`
        // driven by server `StateSpecialId` sync; skip spawning a short-lived stationary missile here.
        if meta.state_special_id > 0 && meta.skill_style == 0 && meta.missles_form == 6 && !meta.is_aura {
            return;
        }
        if meta.state_special_id > 0 && meta.skill_style != 2 && !meta.is_aura && from_scene.distance_squared(to_scene) > 4.0 {
            if let Some(st) = states.0.get(&meta.state_special_id) {
                if files.spr(&st.spr_path).is_some() {
                    let h = match st.layer {
                        StateLayer::Foot => 0,
                        StateLayer::Body => 22,
                        StateLayer::Head => 56,
                    };
                    commands.spawn((
                        Sprite::default(),
                        bevy::sprite::Anchor::TOP_LEFT,
                        Transform::from_xyz(
                            to_scene.x,
                            -to_scene.y * 0.5 + (h as f32) * 0.866,
                            crate::world::depth(to_scene.y * 0.5) + 0.06,
                        ),
                        Visibility::Hidden,
                        SkillMissile {
                            start_scene: to_scene,
                            target_scene: to_scene,
                            dir_vec: Vec2::new(0.0, 1.0),
                            height: h,
                            z_speed: 0,
                            z_acc: 0,
                            move_kind: 0,
                            motion: MissileMotion::Stationary,
                            delay: base_delay,
                            t: 0.0,
                            duration: 2.6,
                            loop_play: true,
                            interval: 1,
                            spr_path: st.spr_path.clone(),
                            end_spr: String::new(),
                            end_info: AnimInfo::default(),
                            end_snd: String::new(),
                            fly_skill_id: 0,
                            fly_interval: 1.0,
                            fly_timer: 1.0,
                            fly_emitted: 0,
                            end_skill_id: 0,
                            skill_level,
                            depth: depth + 1,
                        },
                    ));
                }
            }
        }
        // Skills with no flight sprite (e.g. 322->326 Phá Thiên Trảm 3-slash wall, 323->327 Truy Tinh 5-hit,
        // 249 Tiểu Lý Phi Đao) still show their full formation hit/vanish bursts cleanly!
        if !matches!(skill_id, 1 | 2 | 53) {
            let (burst_spr, burst_info, burst_snd) = if !def.collide_spr.is_empty() {
                (&def.collide_spr, def.collide_info, &def.collide_snd)
            } else {
                (&def.vanish_spr, def.vanish_info, &def.vanish_snd)
            };
            if !burst_spr.is_empty() {
                let burst_count = meta.effective_missile_count(skill_level).min(5);
                if burst_count > 1 && meta.missles_form == 0 {
                    let aim = {
                        let d = to_scene - from_scene;
                        if d.length_squared() > 1.0 { d.normalize() } else { Vec2::new(0.0, 1.0) }
                    };
                    let perp = rotate_iso(aim, std::f32::consts::FRAC_PI_2);
                    let perp_norm = if perp.length_squared() > 0.001 {
                        perp / (perp.x * perp.x + (perp.y * 0.5) * (perp.y * 0.5)).sqrt().max(0.001)
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    for i in 0..burst_count {
                        let offset_idx = i as f32 - (burst_count as f32 - 1.0) * 0.5;
                        let pos = to_scene + perp_norm * (offset_idx * 26.0);
                        let snd = if i == 0 { burst_snd.as_str() } else { "" };
                        spawn_impact_burst_delayed(
                            commands,
                            files,
                            burst_spr,
                            burst_info,
                            snd,
                            pos,
                            def.height,
                            base_delay + i as f32 * 0.04,
                        );
                    }
                } else {
                    spawn_impact_burst_delayed(
                        commands,
                        files,
                        burst_spr,
                        burst_info,
                        burst_snd,
                        to_scene,
                        def.height,
                        base_delay,
                    );
                }
                if base_delay <= 0.0 {
                    audio.play_skill_sfx(burst_snd);
                }
            }
        }
        if end_skill_id > 0 && depth < 2 {
            spawn_skill_visuals(
                commands,
                files,
                skills,
                missles,
                states,
                audio,
                sex,
                end_skill_id,
                skill_level,
                to_scene,
                to_scene,
                base_delay,
                depth + 1,
            );
        }
        return;
    }

    if base_delay <= 0.0 {
        audio.play_skill_sfx(&def.fly_snd);
    }
    let count = meta.effective_missile_count(skill_level);
    let aim = {
        let d = to_scene - from_scene;
        if d.length_squared() > 1.0 {
            d
        } else {
            Vec2::new(0.0, 140.0)
        }
    };
    let aim_dist = aim.length().clamp(96.0, 440.0);
    let aim_unit = aim.normalize();
    let stationary = def.move_kind == 0 || (def.speed == 0 && def.move_kind != 3);
    let is_homing = def.move_kind == 5;

    // Build authentic VLTK 1 missile trajectories: (start, target, delay, motion, duration_override).
    let mut trajectories: Vec<(Vec2, Vec2, f32, MissileMotion, Option<f32>)> = Vec::with_capacity(count);
    if def.move_kind == 3 {
        // `MISSLE_MMK_Circle` (`KMissle.cpp:642-688`, e.g. 384 Bách Độc Xuyên Tâm / M190):
        // - `Param1 != 0`: clockwise (`m_nAngle++`), `0`: counter-clockwise (`m_nAngle--`).
        // - `Param2 == 0`: sweeps out from the caster (`from_scene`) in a wide circular arc
        //   through the target (`to_scene`); `Param2 != 0`: orbits in place around `to_scene`.
        // - Angular sweep follows `LifeTime / 64` full turns (`MaxMissleDir = 64`) over `LifeTime / 18` seconds.
        let orbit_n = count.max(1);
        let dir_sign = if def.param1 != 0 { 1.0f32 } else { -1.0f32 };
        let sweep_mag = (def.life_time.max(16) as f32 / 64.0) * std::f32::consts::TAU;
        let sweep = dir_sign * sweep_mag;
        let dur = (def.life_time.max(12) as f32 / GAME_FPS).clamp(0.45, 4.0);
        let aim_angle = (aim.y * 0.5).atan2(aim.x);
        for i in 0..orbit_n {
            let phase = std::f32::consts::TAU * (i as f32 / orbit_n as f32);
            if def.param2 == 0 {
                let radius = ((def.speed.max(20) + 50) as f32 * 1.15)
                    .max(aim_dist * 0.58)
                    .clamp(72.0, 155.0);
                // Align the chord at u≈0.60 with `aim_angle` so the blade spawns at `from_scene`
                // and carves a wide sweeping crescent through `to_scene`.
                let start_angle = aim_angle - dir_sign * (std::f32::consts::FRAC_PI_2 + 0.30 * sweep_mag) + phase;
                let center = from_scene - rotate_iso(Vec2::new(radius, 0.0), start_angle);
                trajectories.push((
                    from_scene,
                    to_scene,
                    0.0,
                    MissileMotion::Orbit { center, radius, start_angle, sweep },
                    Some(dur),
                ));
            } else {
                let radius = ((def.speed.max(20) + 50) as f32).clamp(64.0, 140.0);
                let start_angle = aim_angle + phase;
                let start_pt = to_scene + rotate_iso(Vec2::new(radius, 0.0), start_angle);
                trajectories.push((
                    start_pt,
                    to_scene,
                    0.0,
                    MissileMotion::Orbit { center: to_scene, radius, start_angle, sweep },
                    Some(dur),
                ));
            }
        }
    } else {
        match meta.missles_form {
            // 0: Parallel Wall — straight (328 Tam Nga Tề Tuyết 3 kiếm) OR homing converging wall
            //    (357 Phi Long Tại Thiên 4 rồng, 359 Thiên Hạ Vô Cẩu 3 bổng: fan wide then converge on target!)
            0 if count > 1 => {
                let perp = rotate_iso(aim_unit, std::f32::consts::FRAC_PI_2);
                let perp_norm = if perp.length_squared() > 0.001 {
                    perp / (perp.x * perp.x + (perp.y * 0.5) * (perp.y * 0.5)).sqrt().max(0.001)
                } else {
                    Vec2::new(1.0, 0.0)
                };
                if is_homing {
                    let mid1 = from_scene.lerp(to_scene, 0.36);
                    let mid2 = from_scene.lerp(to_scene, 0.74);
                    let dur = (aim_dist / ((def.speed.max(18) as f32) * GAME_FPS)).clamp(0.40, 0.78);
                    for i in 0..count {
                        let offset_idx = i as f32 - (count as f32 - 1.0) * 0.5;
                        let c1 = mid1 + perp_norm * (offset_idx * 68.0);
                        let c2 = mid2 + perp_norm * (offset_idx * 24.0);
                        trajectories.push((
                            from_scene,
                            to_scene,
                            0.0,
                            MissileMotion::CubicBezier { c1, c2 },
                            Some(dur),
                        ));
                    }
                } else {
                    for i in 0..count {
                        let offset_idx = i as f32 - (count as f32 - 1.0) * 0.5;
                        let off = perp_norm * (offset_idx * 30.0);
                        trajectories.push((
                            from_scene + off,
                            to_scene + off,
                            0.0,
                            MissileMotion::Straight,
                            None,
                        ));
                    }
                }
            }
            // 1: Line Burst — staggered straight (50 Truy Tâm Tiễn, 368 Nhân Kiếm) OR homing converging fan (58 Thiên La Địa Võng!)
            1 if is_homing => {
                let n = count.max(3);
                let cone = 76.0_f32.to_radians();
                let dur = (aim_dist / ((def.speed.max(16) as f32) * GAME_FPS)).clamp(0.42, 0.78);
                for i in 0..n {
                    let frac = i as f32 / (n - 1).max(1) as f32;
                    let angle = -cone * 0.5 + cone * frac;
                    let c1 = from_scene + rotate_iso(aim_unit * (aim_dist * 0.52).max(110.0), angle);
                    let c2 = to_scene + rotate_iso(-aim_unit * (aim_dist * 0.25).max(48.0), -angle * 0.35);
                    trajectories.push((
                        from_scene,
                        to_scene,
                        0.0,
                        MissileMotion::CubicBezier { c1, c2 },
                        Some(dur),
                    ));
                }
            }
            1 if count > 1 => {
                let capped = count.min(6);
                for i in 0..capped {
                    trajectories.push((
                        from_scene,
                        to_scene,
                        i as f32 * 0.08,
                        MissileMotion::Straight,
                        None,
                    ));
                }
            }
            // 2: Fan Spread
            //    - MoveKind == 5: fan out WIDE then CURVE INWARD & CONVERGE on target
            //    - others (336 Băng Tung Vô Ảnh, 341 Tán Hoa Tiêu, 342 Cửu Cung Phi Tinh, 128 Kháng Long Hữu Hối): crisp straight fan
            2 if count > 1 => {
                if is_homing {
                    let cone = 92.0_f32.to_radians();
                    let dur = (aim_dist / ((def.speed.max(22) as f32) * GAME_FPS)).clamp(0.38, 0.72);
                    for i in 0..count {
                        let frac = i as f32 / (count - 1) as f32;
                        let angle = -cone * 0.5 + cone * frac;
                        let c1 = from_scene + rotate_iso(aim_unit * (aim_dist * 0.54).max(115.0), angle);
                        let c2 = to_scene + rotate_iso(-aim_unit * (aim_dist * 0.26).max(52.0), -angle * 0.4);
                        trajectories.push((
                            from_scene,
                            to_scene,
                            0.0,
                            MissileMotion::CubicBezier { c1, c2 },
                            Some(dur),
                        ));
                    }
                } else {
                    // `KSkill::CastSpread` (`0x08105f00`): integer `count / 2` center, `Param1` steps of 1/64 turn.
                    let step_rad = meta.param1 as f32 * std::f32::consts::TAU / 64.0;
                    let fly_len = aim_dist.max(220.0);
                    for i in 0..count {
                        let angle = (i as i32 - (count as i32 / 2)) as f32 * step_rad;
                        let ray = rotate_iso(aim_unit * fly_len, angle);
                        trajectories.push((
                            from_scene,
                            from_scene + ray,
                            0.0,
                            MissileMotion::Straight,
                            None,
                        ));
                    }
                }
            }
            // 3: 360° Circle
            //    - 331 starts on a ring around the caster and converges on the target.
            //    - Skill 243 (82->243 Tứ Tượng Đồng Quy): 4 ice pillars rush INWARD from diamond ring into target!
            //    - Standard (301 Bạo Vũ Lê Hoa 8-way, 112 Bích Hải Triều Sinh 16-way): radiate outward in 360°
            3 => {
                let n = count.max(1);
                if def.move_kind == 5 {
                    let petal_r = 165.0;
                    for i in 0..n {
                        let angle = std::f32::consts::TAU * (i as f32 / n as f32)
                            + std::f32::consts::FRAC_PI_4;
                        let start = if skill_id == 331 {
                            frost_petal_start(from_scene, angle)
                        } else {
                            to_scene
                        };
                        let c1 = start + rotate_iso(Vec2::new(petal_r, 0.0), angle - 0.55);
                        let c2 = to_scene + rotate_iso(Vec2::new(petal_r, 0.0), angle + 0.55);
                        trajectories.push((
                            start,
                            to_scene,
                            0.0,
                            MissileMotion::CubicBezier { c1, c2 },
                            Some(0.68),
                        ));
                    }
                } else if skill_id == 243 {
                    // Authentic Tứ Tượng Đồng Quy (82 -> 243): 4 ice crystals converge inward onto target
                    for i in 0..n {
                        let angle = std::f32::consts::TAU * (i as f32 / n as f32);
                        let start = to_scene + rotate_iso(Vec2::new(90.0, 0.0), angle);
                        trajectories.push((start, to_scene, 0.0, MissileMotion::Straight, Some(0.42)));
                    }
                } else {
                    let origin = from_scene;
                    let radius = if stationary {
                        48.0
                    } else {
                        (def.speed as f32 * def.life_time as f32).max(48.0)
                    };
                    for i in 0..n {
                        let angle = std::f32::consts::TAU * (i as f32 / n as f32);
                        let (sin_a, cos_a) = angle.sin_cos();
                        // Pure scene-space circle matching server `spawn_ring_missiles` and
                        // original `KSkill::CastCircle` (`g_DirCos` / `g_DirSin`).
                        let ray = Vec2::new(radius * cos_a, radius * sin_a);
                        let start = if stationary { origin + ray } else { origin };
                        let motion = if stationary {
                            MissileMotion::Stationary
                        } else {
                            MissileMotion::Straight
                        };
                        trajectories.push((start, origin + ray, 0.0, motion, None));
                    }
                }
            }
            // 6: Target Zone / Rain Multi-Drop (302 Bạo Vũ core, 362 Meteor, 105 Vũ Đả Lê Hoa, 108 Mục Dã Lưu Tinh, 375 Lôi Động 4 bolts)
            6 if count > 1 => {
                for i in 0..count {
                    let pos = if i == 0 {
                        to_scene
                    } else {
                        let angle = std::f32::consts::TAU * ((i - 1) as f32 / (count - 1) as f32)
                            + 0.4;
                        to_scene + rotate_iso(Vec2::new(50.0, 0.0), angle)
                    };
                    let start = if stationary { pos } else { from_scene };
                    let motion = if stationary {
                        MissileMotion::Stationary
                    } else {
                        MissileMotion::Straight
                    };
                    trajectories.push((start, pos, i as f32 * 0.08, motion, None));
                }
            }
            // 7: Ground Trap / Self or Target Ring (303..351 traps, 363 fire field, 329 lotus)
            7 if count > 1 => {
                for i in 0..count {
                    let angle = std::f32::consts::TAU * (i as f32 / count as f32);
                    let pos = to_scene + rotate_iso(Vec2::new(42.0, 0.0), angle);
                    let start = if stationary { pos } else { from_scene };
                    let motion = if stationary {
                        MissileMotion::Stationary
                    } else {
                        MissileMotion::Straight
                    };
                    trajectories.push((start, pos, 0.0, motion, None));
                }
            }
            // 12 or other multi-missile special forms
            _ if count > 1 => {
                let cone = 26.0_f32.to_radians();
                for i in 0..count {
                    let frac = i as f32 / (count - 1) as f32;
                    let angle = -cone * 0.5 + cone * frac;
                    let ray = rotate_iso(aim_unit * aim_dist.max(140.0), angle);
                    trajectories.push((
                        from_scene,
                        from_scene + ray,
                        i as f32 * 0.06,
                        MissileMotion::Straight,
                        None,
                    ));
                }
            }
            // Single projectile or stationary zone
            _ => {
                let start = if stationary { to_scene } else { from_scene };
                let motion = if stationary {
                    MissileMotion::Stationary
                } else {
                    MissileMotion::Straight
                };
                trajectories.push((start, to_scene, 0.0, motion, None));
            }
        }
    }

    let fly_sid = meta.effective_fly_skill(skill_level);
    let fly_skill_id = if fly_sid > 0 && fly_sid != skill_id && depth < 2 {
        fly_sid
    } else {
        0
    };
    let fly_interval = if meta.fly_event_time > 0 {
        (meta.fly_event_time as f32 / GAME_FPS).clamp(0.18, 0.52)
    } else {
        0.45
    };

    let (end_spr, end_info, end_snd) = if stationary || meta.missles_form == 3 {
        // For `missles_form == 3`, collision explosions (`AnimFile4`) are driven by server `mhit`
        // events; reaching end-of-range only plays `vanish_spr` (`AnimFile3`), matching
        // `KMissle.cpp` when `AutoExplode == 0`.
        if !def.vanish_spr.is_empty() {
            (def.vanish_spr.clone(), def.vanish_info, def.vanish_snd.clone())
        } else if stationary {
            (def.collide_spr.clone(), def.collide_info, def.collide_snd.clone())
        } else {
            (String::new(), AnimInfo::default(), String::new())
        }
    } else if !def.collide_spr.is_empty() {
        (def.collide_spr.clone(), def.collide_info, def.collide_snd.clone())
    } else {
        (def.vanish_spr.clone(), def.vanish_info, def.vanish_snd.clone())
    };

    let fpd = if def.fly_info.total_frames > 0 {
        (def.fly_info.total_frames / def.fly_info.dirs.max(1)).max(1)
    } else {
        8
    };
    let interval = def.fly_info.interval.max(1);

    for (idx, (s_pos, t_pos, delay, motion, dur_override)) in trajectories.into_iter().enumerate() {
        let dir_vec = {
            let d = t_pos - s_pos;
            if d.length_squared() > 1.0 {
                d
            } else {
                aim
            }
        };
        let is_stat = matches!(motion, MissileMotion::Stationary);
        let is_sky_drop = def.height >= 200 && (def.z_speed < 0 || is_stat);
        let duration = if let Some(d_ov) = dur_override {
            d_ov
        } else if is_stat {
            if fly_skill_id > 0 {
                (def.life_time.clamp(24, 48) as f32 / GAME_FPS).clamp(1.1, 2.2)
            } else if is_sky_drop {
                (def.life_time.max(8) as f32 / GAME_FPS).clamp(0.45, 0.95)
            } else if meta.missles_form == 7 && def.life_time >= 54 {
                (def.life_time as f32 / GAME_FPS).clamp(1.4, 3.2)
            } else {
                let ticks = (fpd as u32 * interval).max(def.life_time.max(0) as u32).max(4);
                (ticks as f32 / GAME_FPS).clamp(0.28, 1.6)
            }
        } else {
            let speed_per_sec = (def.speed.max(12) as f32) * GAME_FPS;
            let seg_dist = s_pos.distance(t_pos).max(1.0);
            let min_dur = if def.move_kind == 7 { 0.34 } else { 0.14 };
            (seg_dist / speed_per_sec).clamp(min_dur, 0.85)
        };
        // Only the primary missile emits chained fly/end sub-skills so multi-missile skills don't explode quadratically.
        let emit_fly = if idx == 0 { fly_skill_id } else { 0 };
        let emit_end = if idx == 0 { end_skill_id } else { 0 };
        let wait_delay = if meta.wait_time > 0 {
            meta.wait_time as f32 / GAME_FPS
        } else {
            0.0
        };
        let init_h = def.height;
        commands.spawn((
            Sprite::default(),
            bevy::sprite::Anchor::TOP_LEFT,
            Transform::from_xyz(
                s_pos.x,
                -s_pos.y * 0.5 + (init_h as f32) * 0.866,
                crate::world::depth(s_pos.y * 0.5) + 0.05,
            ),
            Visibility::Hidden,
            SkillMissile {
                start_scene: s_pos,
                target_scene: t_pos,
                dir_vec,
                height: def.height,
                z_speed: def.z_speed,
                z_acc: def.z_acc,
                move_kind: def.move_kind,
                motion,
                delay: base_delay + wait_delay + delay,
                t: 0.0,
                duration,
                loop_play: def.loop_play
                    || (is_stat
                        && (fly_skill_id > 0 || (meta.missles_form == 7 && def.life_time >= 54))),
                interval,
                spr_path: def.fly_spr.clone(),
                end_spr: end_spr.clone(),
                end_info,
                end_snd: end_snd.clone(),
                fly_skill_id: emit_fly,
                fly_interval,
                fly_timer: 0.06,
                fly_emitted: 0,
                end_skill_id: emit_end,
                skill_level,
                depth,
            },
        ));
    }
}

pub fn tick_skill_missiles(
    mut commands: Commands,
    time: Res<Time>,
    files: Res<Files>,
    skills: Res<SkillCatalog>,
    missles: Res<MissleCatalog>,
    states: Res<StateGraphicCatalog>,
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
        let lv = stats.skill_level(skill_id);
        spawn_skill_visuals(
            &mut commands,
            &files,
            &skills,
            &missles,
            &states,
            &audio,
            stats.sex,
            skill_id,
            lv,
            from_scene,
            to_scene,
            0.0,
            0,
        );
    }

    for (skill_id, from_scene, to_scene) in actions.pending_cast_effects.drain(..) {
        if let Some(meta) = skills.0.get(&skill_id) {
            spawn_cast_effect(
                &mut commands, &files, &audio, stats.sex, skill_id, meta, from_scene, to_scene,
            );
        }
    }

    for (skill_id, target_scene) in actions.pending_hit_impacts.drain(..) {
        let Some(def) = missles.for_skill(&skills, skill_id) else {
            continue;
        };
        let (spr, info, snd) = if !def.collide_spr.is_empty() {
            (&def.collide_spr, def.collide_info, &def.collide_snd)
        } else {
            (&def.vanish_spr, def.vanish_info, &def.vanish_snd)
        };
        if !spr.is_empty() {
            spawn_impact_burst(&mut commands, &files, spr, info, target_scene, def.height);
            audio.play_skill_sfx(snd);
        }
    }

    let dt = time.delta_secs();
    let mut deferred_spawns: Vec<(u16, i32, Vec2, Vec2, u8)> = Vec::new();

    for (e, mut tf, mut sp, mut vis, mut m) in &mut missiles {
        if m.delay > 0.0 {
            m.delay -= dt;
            *vis = Visibility::Hidden;
            continue;
        }
        m.t += dt;
        let u = (m.t / m.duration).clamp(0.0, 1.0);
        let (scene_pos, face_dir) = match m.motion {
            MissileMotion::Stationary => (m.target_scene, m.dir_vec),
            MissileMotion::Straight => (m.start_scene.lerp(m.target_scene, u), m.dir_vec),
            MissileMotion::CubicBezier { c1, c2 } => {
                let (pos, tan) = eval_cubic_bezier(m.start_scene, c1, c2, m.target_scene, u);
                let dir = if tan.length_squared() > 0.01 { tan } else { m.dir_vec };
                (pos, dir)
            }
            MissileMotion::Orbit { center, radius, start_angle, sweep } => {
                let ang = start_angle + u * sweep;
                let pos = center + rotate_iso(Vec2::new(radius, 0.0), ang);
                let tan_sign = if sweep >= 0.0 { 1.0 } else { -1.0 };
                let tan = rotate_iso(Vec2::new(0.0, tan_sign), ang);
                (pos, tan)
            }
        };

        let is_sky_drop =
            m.height >= 200 && (m.z_speed < 0 || matches!(m.motion, MissileMotion::Stationary));
        let cur_height = if m.move_kind == 7 {
            // Parabolic lob (e.g. 45 Phích Lịch Đơn, M9 Zacc=40960 in VLOFFLINE)
            let boost = if m.z_acc > 10_000 { 1.15 } else { 1.0 };
            let arc = ((m.z_speed.abs() as f32 / 140.0) * boost).clamp(52.0, 108.0);
            m.height + (arc * 4.0 * u * (1.0 - u)).round() as i32
        } else if is_sky_drop {
            // Sky-drop falling meteor / ice rain (105 Vũ Đả Lê Hoa, 108 Mục Dã Lưu Tinh, 362 Thiên Ngoại Lưu Tinh)
            ((m.height as f32) * (1.0 - u) + 10.0 * u).round() as i32
        } else {
            m.height
        };

        if m.fly_skill_id > 0 && m.depth < 2 && m.fly_emitted < 3 {
            m.fly_timer -= dt;
            if m.fly_timer <= 0.0 {
                m.fly_emitted += 1;
                m.fly_timer = m.fly_interval;
                deferred_spawns.push((m.fly_skill_id, m.skill_level, scene_pos, m.target_scene, m.depth + 1));
            }
        }

        if let Some(spr) = files.spr(&m.spr_path) {
            let dirs = (spr.directions as usize).max(1);
            let fpd = (spr.frames.len() / dirs).max(1);
            let dir = dir_from_screen(face_dir.x, face_dir.y * 0.5, dirs);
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
                cur_height,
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
            let end_h = if is_sky_drop { 10 } else { m.height };
            let end_sid = m.end_skill_id;
            let end_lv = m.skill_level;
            let next_depth = m.depth + 1;
            commands.entity(e).despawn();
            if !end_spr.is_empty() {
                spawn_impact_burst(&mut commands, &files, &end_spr, end_info, tp, end_h);
                audio.play_skill_sfx(&end_snd);
            }
            if end_sid > 0 && next_depth <= 2 {
                deferred_spawns.push((end_sid, end_lv, tp, tp, next_depth));
            }
        }
    }

    for (sid, slv, from_s, to_s, d) in deferred_spawns {
        spawn_skill_visuals(
            &mut commands,
            &files,
            &skills,
            &missles,
            &states,
            &audio,
            stats.sex,
            sid,
            slv,
            from_s,
            to_s,
            0.0,
            d,
        );
    }

    for (e, mut tf, mut sp, mut vis, mut b) in &mut bursts {
        if b.delay > 0.0 {
            b.delay -= dt;
            if b.delay <= 0.0 && !b.snd_path.is_empty() {
                audio.play_skill_sfx(&b.snd_path);
            }
            *vis = Visibility::Hidden;
            continue;
        }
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

/// Render persistent VLTK 1 buff & aura overlays (`StateSpecialId` from `状态图形对照表.txt`)
/// following the player (Foot auras like Lưu Thủy / Mộng Điệp / La Hán Trận / Thất Tinh Trận / Vô Hình Cổ,
/// Body shields like Kim Chung Tráo / Hộ Thể Hàn Băng / Túy Điệp Cuồng Vũ,
/// Head buffs like Tọa Vọng Vô Ngã / Tĩnh Tâm Quyết / Thiên Ma Giải Thể).
#[allow(clippy::too_many_arguments)]
pub fn tick_player_buff_effects(
    mut commands: Commands,
    time: Res<Time>,
    files: Res<Files>,
    skills: Res<SkillCatalog>,
    states: Res<StateGraphicCatalog>,
    stats: Res<PlayerStats>,
    mut cache: ResMut<crate::AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut actions: ResMut<HudActions>,
    player_q: Query<Ref<crate::Player>>,
    mut last_right_aura: Local<Option<u16>>,
    mut effects: Query<(Entity, &mut Transform, &mut Sprite, &mut Visibility, &mut PlayerBuffEffect)>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    // New player entity (game entered again after "Thoát game"): re-apply the aura.
    if player.is_added() {
        *last_right_aura = None;
    }

    // Authentic VLTK 1 behavior: selecting an Aura skill (`IsAura == 1`) onto the Right-Click slot
    // immediately activates its foot aura under the character, and switching away turns it off!
    let active_right_aura = stats.right_skill.filter(|sid| {
        skills
            .0
            .get(sid)
            .is_some_and(|m| m.is_aura && m.state_special_id > 0)
            && stats.skills.iter().any(|s| s.id == *sid && s.level >= 1)
    });
    let mut despawned: Vec<Entity> = Vec::new();
    if active_right_aura != *last_right_aura {
        *last_right_aura = active_right_aura;
        for (e, _, _, _, existing) in &effects {
            if existing.is_aura && !despawned.contains(&e) {
                despawned.push(e);
                commands.entity(e).despawn();
            }
        }
        if let Some(aid) = active_right_aura {
            actions.pending_buffs.push(aid);
        }
    }

    for sid in actions.pending_buffs.drain(..) {
        let Some(meta) = skills.0.get(&sid) else {
            continue;
        };
        if meta.state_special_id == 0 {
            continue;
        }
        let Some(st) = states.0.get(&meta.state_special_id) else {
            continue;
        };
        if files.spr(&st.spr_path).is_none() {
            continue;
        }
        for (e, _, _, _, existing) in &effects {
            if ((meta.is_aura && existing.is_aura) || existing.skill_id == sid)
                && !despawned.contains(&e)
            {
                despawned.push(e);
                commands.entity(e).despawn();
            }
        }
        let duration = if meta.is_aura { 180.0 } else { 35.0 };
        commands.spawn((
            Sprite::default(),
            bevy::sprite::Anchor::TOP_LEFT,
            Transform::from_xyz(player.pos.x, -player.pos.y * 0.5, crate::world::depth(player.pos.y * 0.5)),
            Visibility::Hidden,
            PlayerBuffEffect {
                skill_id: sid,
                is_aura: meta.is_aura,
                is_skill_state: false,
                layer: st.layer,
                spr_path: st.spr_path.clone(),
                t: 0.0,
                duration,
                fps: st.fps,
            },
        ));
    }

    // Sync persistent server-driven `AddSkillState` visuals (e.g. skill 441 Thiên Sơn Bảo Lộ -> StateSpecialId 67 `lucky.spr`).
    for active in &stats.skill_states {
        if active.remaining_secs <= 0.0 {
            continue;
        }
        let already = effects
            .iter()
            .any(|(_, _, _, _, b)| b.is_skill_state && b.skill_id == active.skill_id);
        if already {
            continue;
        }
        let Some(meta) = skills.0.get(&active.skill_id) else {
            continue;
        };
        if meta.state_special_id == 0 {
            continue;
        }
        let Some(st) = states.0.get(&meta.state_special_id) else {
            continue;
        };
        if files.spr(&st.spr_path).is_none() {
            continue;
        }
        commands.spawn((
            Sprite::default(),
            bevy::sprite::Anchor::TOP_LEFT,
            Transform::from_xyz(player.pos.x, -player.pos.y * 0.5, crate::world::depth(player.pos.y * 0.5)),
            Visibility::Hidden,
            PlayerBuffEffect {
                skill_id: active.skill_id,
                is_aura: false,
                is_skill_state: true,
                layer: st.layer,
                spr_path: st.spr_path.clone(),
                t: 0.0,
                duration: active.remaining_secs.max(1.0),
                fps: st.fps,
            },
        ));
    }

    let dt = time.delta_secs();
    let riding = stats.horse;
    let dead = stats.hp <= 0;
    for (e, mut tf, mut sp, mut vis, mut b) in &mut effects {
        if despawned.contains(&e) {
            continue;
        }
        b.t += dt;
        if b.is_skill_state {
            if let Some(st) = stats.skill_states.iter().find(|s| s.skill_id == b.skill_id && s.remaining_secs > 0.0) {
                b.duration = b.t + st.remaining_secs;
            } else {
                commands.entity(e).despawn();
                continue;
            }
        } else if b.is_aura {
            if active_right_aura != Some(b.skill_id) {
                commands.entity(e).despawn();
                continue;
            }
            b.duration = b.t + 10.0;
        }
        if dead || b.t >= b.duration {
            commands.entity(e).despawn();
            continue;
        }
        if let Some(spr) = files.spr(&b.spr_path) {
            let dirs = (spr.directions as usize).max(1);
            let fpd = (spr.frames.len() / dirs).max(1);
            let frame_idx = ((b.t * b.fps) as usize) % fpd;
            let (h, z_bias) = match b.layer {
                StateLayer::Foot => (0, -0.015),
                StateLayer::Body => (if riding { 34 } else { 22 }, 0.04),
                StateLayer::Head => (if riding { 74 } else { 58 }, 0.06),
            };
            position_spr_effect(
                &files,
                &mut cache,
                &mut images,
                &b.spr_path,
                frame_idx,
                player.pos,
                h,
                z_bias,
                &mut tf,
                &mut sp,
                &mut vis,
            );
            sp.color = Color::WHITE;
        }
    }
}

#[derive(Component)]
pub struct NpcCurseEffect {
    pub npc_id: u32,
    pub state_id: u16,
    pub layer: StateLayer,
    pub spr_path: String,
    pub t: f32,
    pub fps: f32,
}

/// Render persistent server-driven curse/debuff overlays (`StateSpecialId` from `状态图形对照表.txt`)
/// following each cursed NPC for the full curse duration (e.g. Vạn Độc Thực Tâm 45s-120s, Xuyên Tâm Độc Thích).
#[allow(clippy::too_many_arguments)]
pub fn tick_npc_curse_effects(
    mut commands: Commands,
    time: Res<Time>,
    files: Res<Files>,
    states: Res<StateGraphicCatalog>,
    mut cache: ResMut<crate::AnimCache>,
    mut images: ResMut<Assets<Image>>,
    npcs_q: Query<&crate::NpcMark>,
    remote: Res<crate::RemotePlayers>,
    mut effects: Query<(Entity, &mut Transform, &mut Sprite, &mut Visibility, &mut NpcCurseEffect)>,
) {
    let mut alive_npcs: HashMap<u32, (Vec2, &[u16])> = HashMap::new();
    for npc in &npcs_q {
        if npc.action != crate::npcres::NpcAction::Dead && !npc.curse_state_ids.is_empty() {
            alive_npcs.insert(npc.id, (npc.render_pos, npc.curse_state_ids.as_slice()));
        }
    }
    for (&rid, ids) in &remote.curses {
        if !remote.dead.contains(&rid) && !ids.is_empty() {
            if let Some(&pos) = remote.render_positions.get(&rid).or_else(|| remote.positions.get(&rid)) {
                alive_npcs.insert(rid, (pos, ids.as_slice()));
            }
        }
    }

    let dt = time.delta_secs();
    let mut active_pairs: std::collections::HashSet<(u32, u16)> = std::collections::HashSet::new();
    for (e, mut tf, mut sp, mut vis, mut c) in &mut effects {
        let Some(&(pos, ids)) = alive_npcs.get(&c.npc_id) else {
            commands.entity(e).despawn();
            continue;
        };
        if !ids.contains(&c.state_id) {
            commands.entity(e).despawn();
            continue;
        }
        active_pairs.insert((c.npc_id, c.state_id));
        c.t += dt;
        if let Some(spr) = files.spr(&c.spr_path) {
            let dirs = (spr.directions as usize).max(1);
            let fpd = (spr.frames.len() / dirs).max(1);
            let frame_idx = ((c.t * c.fps) as usize) % fpd;
            let (h, z_bias) = match c.layer {
                StateLayer::Foot => (0, -0.015),
                StateLayer::Body => (22, 0.04),
                StateLayer::Head => (60, 0.06),
            };
            position_spr_effect(
                &files,
                &mut cache,
                &mut images,
                &c.spr_path,
                frame_idx,
                pos,
                h,
                z_bias,
                &mut tf,
                &mut sp,
                &mut vis,
            );
            sp.color = Color::WHITE;
        }
    }

    for (&npc_id, &(pos, ids)) in &alive_npcs {
        for &state_id in ids {
            if active_pairs.contains(&(npc_id, state_id)) {
                continue;
            }
            let Some(st) = states.0.get(&state_id) else {
                continue;
            };
            if files.spr(&st.spr_path).is_none() {
                continue;
            }
            commands.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::from_xyz(pos.x, -pos.y * 0.5, crate::world::depth(pos.y * 0.5)),
                Visibility::Hidden,
                NpcCurseEffect {
                    npc_id,
                    state_id,
                    layer: st.layer,
                    spr_path: st.spr_path.clone(),
                    t: 0.0,
                    fps: st.fps,
                },
            ));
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
    fn emei_child_origins_keep_caster_and_target_distinct() {
        let caster = Vec2::new(32.0, 64.0);
        let target = Vec2::new(400.0, 320.0);
        let (origin, end) = start_skill_points(6, 331, caster, target);
        assert_eq!(end, target);
        for i in 0..3 {
            let angle = std::f32::consts::TAU * i as f32 / 3.0;
            let offset = frost_petal_start(origin, angle) - caster;
            let radius = Vec2::new(offset.x, offset.y * 0.5).length();
            assert!((radius - 34.0).abs() < 0.001);
        }
        assert_eq!(start_skill_points(0, 329, caster, target), (caster, caster));
        assert_eq!(start_skill_points(6, 243, caster, target), (target, target));
    }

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
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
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

        // 63 (Độc Sa Chưởng) -> M30, VLOFFLINE 16-dir flying poison orb 玄冥吸星.spr + hit burst bz_du1_爆炸.spr
        let m63 = missles.for_skill(&skills, 63).expect("skill 63 missle");
        assert_eq!(m63.id, 30);
        assert!(m63.fly_spr.ends_with("玄冥吸星.spr"), "got {}", m63.fly_spr);
        assert!(files.spr(&m63.fly_spr).is_some());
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
    fn physical_world_map_layout_is_valid_and_non_overlapping() {
        for (wid, expected_name) in [
            (174, "Long Tuyền Thôn"),
            (179, "La Tiêu Sơn"),
            (193, "Vũ Di Sơn"),
            (195, "Nhạn Đãng Sơn"),
        ] {
            assert!(
                WORLD_MAP_NODES
                    .iter()
                    .any(|n| n.world_id == wid && n.name == expected_name),
                "{expected_name} ({wid}) missing from WORLD_MAP_NODES"
            );
        }
        let mut seen_ids = std::collections::HashSet::new();
        for n in WORLD_MAP_NODES {
            assert!(seen_ids.insert(n.world_id), "duplicate world_id {}", n.world_id);
        }
        let placed = resolve_world_map_layout(WORLD_MAP_NODES);
        for b in &placed {
            assert!(
                b.cx - b.w * 0.5 >= 0.0
                    && b.cx + b.w * 0.5 <= WORLD_MAP_CANVAS_W
                    && b.cy - b.h * 0.5 >= 0.0
                    && b.cy + b.h * 0.5 <= WORLD_MAP_CANVAS_H,
                "box {} out of canvas bounds",
                b.node.name
            );
        }
        for i in 0..placed.len() {
            for j in (i + 1)..placed.len() {
                let a = &placed[i];
                let b = &placed[j];
                let ox = (a.w + b.w) * 0.5 - (a.cx - b.cx).abs();
                let oy = (a.h + b.h) * 0.5 - (a.cy - b.cy).abs();
                assert!(
                    !(ox > 0.0 && oy > 0.0),
                    "overlap between {} and {} (ox={ox:.1}, oy={oy:.1})",
                    a.node.name,
                    b.node.name
                );
            }
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn authentic_skill_formations_chains_and_weapon_limits_match_vltk1() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let skills = SkillCatalog::load(&files);
        let missles = MissleCatalog::load(&files);

        // Authentic weapon requirements (EqtLimit)
        assert_eq!(skills.0[&302].eqt_limit, 102, "Bạo Vũ Lê Hoa requires Nỏ (102)");
        assert_eq!(skills.0[&342].eqt_limit, 100, "Cửu Cung Phi Tinh requires Phi Tiêu (100)");
        assert_eq!(skills.0[&339].eqt_limit, 101, "Nhiếp Hồn Nguyệt Ảnh requires Phi Đao (101)");
        assert_eq!(skills.0[&249].eqt_limit, 101, "Tiểu Lý Phi Đao requires Phi Đao (101)");
        assert_eq!(skills.0[&318].eqt_limit, -1, "Đạt Ma Độ Giang requires Tay không (-1)");
        assert_eq!(skills.0[&45].eqt_limit, -2, "Phích Lịch Đơn accepts any weapon (-2)");
        assert!(skills.0[&302].check_weapon(102).is_ok());
        assert!(skills.0[&302].check_weapon(101).is_err());

        // Multi-stage skill chains & multi-missile formations (SHXT 2006 90x skills)
        assert_eq!(skills.0[&302].fly_skill_id, 301);
        assert_eq!(skills.0[&301].missles_form, 3);
        assert_eq!(skills.0[&301].child_skill_num, 8);
        assert_eq!(skills.0[&342].missles_form, 2);
        assert_eq!(skills.0[&342].child_skill_num, 5);
        assert_eq!(skills.0[&357].missles_form, 0);
        assert_eq!(skills.0[&357].child_skill_num, 3);
        assert_eq!(skills.0[&362].vanished_skill_id, 363);
        assert_eq!(skills.0[&148].start_skill_id, 192);
        assert_eq!(skills.0[&192].missles_form, 3);
        assert_eq!(skills.0[&192].child_skill_num, 8);
        assert_eq!(skills.0[&138].missles_form, 0);
        assert_eq!(skills.0[&138].child_skill_num, 10);
        assert_eq!(skills.0[&141].missles_form, 3);
        assert_eq!(skills.0[&141].child_skill_num, 16);

        // Parabolic arc & sky-drop vertical physics + sub-missile SPR presence
        let m45 = missles.for_skill(&skills, 45).expect("M35");
        assert_eq!(m45.move_kind, 7);
        assert!(m45.z_speed > 0);
        let m362 = missles.for_skill(&skills, 362).expect("M171");
        assert!(m362.height >= 300 && m362.z_speed < 0);

        for sid in [138u16, 141, 192, 301, 302, 329, 342, 357, 362, 363, 371] {
            let m = missles.for_skill(&skills, sid).unwrap_or_else(|| panic!("missing missle for {sid}"));
            assert!(
                files.spr(&m.fly_spr).is_some(),
                "missing fly SPR for skill {sid}: {}",
                m.fly_spr
            );
        }

        // Melee SkillStyle == 1 sub-skill indirection for Thiếu Lâm & Thiên Vương 90x
        for (sid, expect_mid) in [
            (318u16, 134u16),
            (322, 138),
            (323, 139),
            (324, 140),
            (325, 141),
        ] {
            let m = missles
                .for_skill(&skills, sid)
                .unwrap_or_else(|| panic!("missing melee sub-missle for skill {sid}"));
            assert_eq!(m.id, expect_mid, "skill {sid} should resolve to M{expect_mid}");
            let any_spr = (!m.fly_spr.is_empty() && files.spr(&m.fly_spr).is_some())
                || (!m.collide_spr.is_empty() && files.spr(&m.collide_spr).is_some());
            assert!(any_spr, "skill {sid} (M{expect_mid}) has no loadable fly/collide SPR");
        }

        // Converging Bézier curve math: Phong Sương Toái Ảnh petal loop & Cửu Cung Phi Tinh fan
        let target = Vec2::new(500.0, 500.0);
        let c1 = target + rotate_iso(Vec2::new(165.0, 0.0), 0.2);
        let c2 = target + rotate_iso(Vec2::new(165.0, 0.0), 1.3);
        let (p_start, _) = eval_cubic_bezier(target, c1, c2, target, 0.0);
        let (p_mid, _) = eval_cubic_bezier(target, c1, c2, target, 0.5);
        let (p_end, _) = eval_cubic_bezier(target, c1, c2, target, 1.0);
        assert!(p_start.distance(target) < 0.01);
        assert!(p_mid.distance(target) > 80.0, "petal should arc outward before converging");
        assert!(p_end.distance(target) < 0.01, "petal must converge back onto target");

        // Authentic 10x-120x converging trajectories
        assert_eq!(skills.0[&380].start_skill_id, 331, "Phong Sương Toái Ảnh -> 331");
        assert_eq!(skills.0[&331].missles_form, 3);
        assert_eq!(skills.0[&331].child_skill_num, 4);
        assert_eq!(missles.for_skill(&skills, 331).expect("M144").move_kind, 5);
        assert_eq!(skills.0[&82].start_skill_id, 243, "Tứ Tượng Đồng Quy -> 243");
        assert_eq!(skills.0[&243].child_skill_num, 4);
        assert_eq!(missles.for_skill(&skills, 342).expect("M152").move_kind, 100);
        assert_eq!(missles.for_skill(&skills, 341).expect("M151").move_kind, 100);
        assert_eq!(missles.for_skill(&skills, 58).expect("M67").move_kind, 5);
        assert_eq!(missles.for_skill(&skills, 357).expect("M166").move_kind, 5);
        assert_eq!(missles.for_skill(&skills, 359).expect("M168").move_kind, 5);

        // CollideEvent chains (Nhiếp Hồn Nguyệt Ảnh 339 -> 340 golden falling blade, traps, Thiên La, Huyền Âm, Lôi Động)
        for (sid, expect_colide, expect_mid) in [
            (339u16, 340u16, 150u16),
            (58, 227, 36),
            (303, 304, 128),
            (343, 344, 154),
            (345, 346, 156),
            (347, 348, 158),
            (349, 350, 160),
            (351, 352, 162),
            (355, 383, 204),
            (375, 387, 193),
        ] {
            assert_eq!(
                skills.0[&sid].colide_skill_id, expect_colide,
                "skill {sid} should chain CollideSkillId={expect_colide}"
            );
            let m = missles
                .for_skill(&skills, expect_colide)
                .unwrap_or_else(|| panic!("missing missle for collide skill {expect_colide}"));
            assert_eq!(m.id, expect_mid);
            assert!(
                files.spr(&m.fly_spr).is_some(),
                "missing collide sub-skill SPR for {expect_colide}: {}",
                m.fly_spr
            );
        }

        // Support / Buff / Aura StateGraphicCatalog (状态图形对照表.txt) across all 10 sects
        let states = StateGraphicCatalog::load(&files);
        assert!(states.0.len() >= 60, "expected full StateGraphicCatalog, got {}", states.0.len());
        for (sid, expect_state_id) in [
            (16u16, 45u16),  // La Hán Trận (Thiếu Lâm)
            (15, 52),        // Bất Động Minh Vương (Thiếu Lâm)
            (273, 53),       // Như Lai Thiên Diệp (Thiếu Lâm)
            (33, 46),        // Tĩnh Tâm Quyết (Thiên Vương)
            (42, 49),        // Kim Chung Tráo (Thiên Vương)
            (69, 6),         // Vô Hình Cổ (Ngũ Độc)
            (86, 39),        // Lưu Thủy (Nga Mi)
            (89, 40),        // Mộng Điệp (Nga Mi)
            (92, 41),        // Phật Tâm Từ Hữu (Nga Mi)
            (282, 55),       // Thanh Âm Phạn Xướng (Nga Mi)
            (332, 56),       // Phổ Độ Chúng Sinh (Nga Mi)
            (100, 31),       // Hộ Thể Hàn Băng (Thúy Yên)
            (109, 33),       // Tuyết Ảnh (Thúy Yên)
            (277, 57),       // Hoạt Bất Lưu Thủ (Cái Bang)
            (130, 43),       // Túy Điệp Cuồng Vũ (Cái Bang)
            (150, 30),       // Thiên Ma Giải Thể (Thiên Nhẫn)
            (157, 19),       // Tọa Vọng Vô Ngã (Võ Đang)
            (159, 20),       // Thất Tinh Trận (Võ Đang)
            (178, 16),       // Nhất Khí Tam Thanh (Côn Lôn)
        ] {
            let meta = skills.0.get(&sid).unwrap_or_else(|| panic!("missing support skill {sid}"));
            assert_eq!(meta.state_special_id, expect_state_id, "skill {sid} StateSpecialId");
            let st = states
                .0
                .get(&expect_state_id)
                .unwrap_or_else(|| panic!("missing StateGraphic {expect_state_id} for skill {sid}"));
            assert!(
                files.spr(&st.spr_path).is_some(),
                "missing buff/aura SPR for skill {sid} (state {expect_state_id}): {}",
                st.spr_path
            );
        }
        // PreCastSpr instant support skills (Sư Tử Hống 20)
        for sid in [20u16] {
            let pc = &skills.0[&sid].pre_cast_spr;
            assert!(!pc.is_empty() && files.spr(pc).is_some(), "missing PreCastSpr for {sid}: {pc}");
        }

        // Authentic VLTK 1 HorseLimit rules
        for no_horse_sid in [210u16, 339, 342, 357, 380, 328, 336, 362, 365, 375] {
            assert_eq!(skills.0[&no_horse_sid].horse_limit, 1, "skill {no_horse_sid} requires dismounted");
            assert!(skills.0[&no_horse_sid].check_horse(true).is_err());
            assert!(skills.0[&no_horse_sid].check_horse(false).is_ok());
        }
        for horse_ok_sid in [302u16, 58, 321, 322, 40, 355, 361] {
            assert_eq!(skills.0[&horse_ok_sid].horse_limit, 0, "skill {horse_ok_sid} works on horseback");
            assert!(skills.0[&horse_ok_sid].check_horse(true).is_ok());
        }

        // Authentic VLOFFLINE 9x hidden Lua collide chains + extracted SPR verification
        for (sid, lv, expect_sub, expect_mid) in [
            (336u16, 20, 382u16, 188u16), // Băng Tung Vô Ảnh -> Băng Tâm Tuyết Liên (冰心雪莲爆炸.spr)
            (357, 20, 389, 195),          // Phi Long Tại Thiên -> Long Chiến Vu Dã
            (368, 20, 162, 27),           // Nhân Kiếm Hợp Nhất -> Huyền Nhất Vô Tượng
            (372, 20, 373, 179),          // Ngạo Tuyết Tiêu Phong -> Khiếu Phong Tam Liên Kích (傲雪萧风.spr)
            (375, 20, 387, 193),          // Lôi Động Cửu Thiên -> 387
        ] {
            let sub = skills.0[&sid].effective_collide_skill(lv);
            assert_eq!(sub, expect_sub, "skill {sid} Lv.{lv} collide sub-skill");
            let m = missles.for_skill(&skills, sub).unwrap_or_else(|| panic!("missing missle for sub {sub}"));
            assert_eq!(m.id, expect_mid);
            let spr = if !m.fly_spr.is_empty() { &m.fly_spr } else { &m.collide_spr };
            assert!(files.spr(spr).is_some(), "missing SPR for VLOFFLINE sub-skill {sub}: {spr}");
        }

        // SHXT 2006 Melee_ManyAttack multi-hit combos & TimePerCast cooldowns & level scaling
        assert!(skills.0[&323].is_melee_many_attack() && skills.0[&323].child_skill_num == 5);
        assert_eq!(skills.0[&325].child_skill_num, 1);
        assert!(skills.0[&318].is_melee_many_attack() && skills.0[&318].child_skill_num == 2);
        assert!(skills.0[&35].is_melee_many_attack() && skills.0[&35].child_skill_num == 3);
        assert!(skills.0[&41].is_melee_many_attack() && skills.0[&41].child_skill_num == 4);
        assert_eq!(skills.0[&20].cooldown_secs(false), 0.0, "Sư Tử Hống TimePerCast=0 in SHXT 2006");
        assert!((skills.0[&40].cooldown_secs(false) - 1.5).abs() < 0.05, "Đoạn Hồn Thích 1.5s CD");
        assert_eq!(skills.0[&357].effective_missile_count(1), 1);
        assert_eq!(skills.0[&357].effective_missile_count(12), 2);
        assert_eq!(skills.0[&357].effective_missile_count(16), 3);
        assert_eq!(skills.0[&357].effective_missile_count(20), 4);
        assert_eq!(skills.0[&336].effective_missile_count(1), 1);
        assert_eq!(skills.0[&336].effective_missile_count(20), 5);
        // cuiyan.lua: 336 has 2 blades at Lv.10 and 3 at Lv.16. Both child skills start at Lv.11.
        assert_eq!([6, 9, 10, 16, 19].map(|lv| skills.0[&336].effective_missile_count(lv)), [1, 2, 2, 3, 4]);
        assert_eq!([10, 11].map(|lv| skills.0[&336].effective_collide_skill(lv)), [0, 382]);
        assert_eq!([10, 11].map(|lv| skills.0[&337].effective_fly_skill(lv)), [0, 338]);
        // VLOFFLINE enemy-targeted curses (Bùa Ngũ Độc/Thiên Nhẫn/Côn Lôn) must NOT self-cast!
        for curse_sid in [20u16, 64, 67, 70, 72, 73, 90, 136, 137, 140, 143, 174, 175, 181] {
            assert!(!skills.0[&curse_sid].is_self_cast(), "curse {curse_sid} must target enemies");
        }
        // SHXT 2006 self/ally buffs & heals must self-cast
        for buff_sid in [15u16, 93, 171, 173, 178, 269, 277] {
            assert!(skills.0[&buff_sid].is_self_cast(), "buff {buff_sid} must self-cast");
        }
        // ClientWeaponSkill.txt basic attacks: 53 short melee, 1 long melee (Côn/Thương), 2 ranged (Ám khí)
        let mut st = PlayerStats::default();
        st.set_weapon_mode(false, false);
        assert_eq!(st.basic_skill_id(), 53);
        st.set_weapon_mode(false, true);
        assert_eq!(st.basic_skill_id(), 1);
        st.set_weapon_mode(true, false);
        assert_eq!(st.basic_skill_id(), 2);
    }
}
