//! Người chơi gần đó, từ `Ui/ui3/选择附近玩家.ini` của client SHXT 2006.
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bitmap_font::BitmapText;
use crate::files::Files;
use crate::team_ui::TeamState;
use crate::ui::{load_spr_frame, load_spr_frames, Ini, Rect4};
use crate::ui_manager::{UiLayer, UiPointerState, UiSurface, UiSurfaceKind};
use crate::{Form, Net};

const ROWS: usize = 9;
const COLUMNS: usize = 3;
const CELLS: usize = ROWS * COLUMNS;

pub(crate) fn scroll_offset(current: usize, count: usize, delta: f32) -> usize {
    let step = if delta > 0.0 {
        1
    } else if delta < 0.0 {
        -1
    } else {
        0
    };
    let max = count.saturating_sub(CELLS).div_ceil(COLUMNS);
    (current as i32 - step).clamp(0, max as i32) as usize
}

#[derive(Component)]
pub struct NearbyRoot;
#[derive(Component)]
pub struct NearbyRow(usize);
#[derive(Component)]
pub struct NearbyButton {
    action: i32,
    frames: Vec<Handle<Image>>,
}

#[derive(Resource)]
pub struct NearbyLayout {
    ini: Ini,
}

fn node(r: Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.x),
        top: Val::Px(r.y),
        width: Val::Px(r.w),
        height: Val::Px(r.h),
        ..default()
    }
}

fn command(action: i32, target: Option<u32>, can_invite: bool) -> Option<String> {
    let id = target?;
    match action {
        2 => Some(format!("trade {id}")),
        4 if can_invite => Some(format!("team_invite {id}")),
        9 => Some(format!("pk_revenge {id}")),
        _ => None, // Chỉ mở các hành động server đã hỗ trợ.
    }
}

pub fn spawn(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let ini = Ini::load(files, "选择附近玩家");
    let main = ini.rect("Main");
    let image = |section: &str| ini.find(section).and_then(|s| s.str("Image"));
    let bg = image("Main").and_then(|p| load_spr_frame(files, images, p, 0));
    let mut buttons = Vec::new();
    for (section, action) in [("Close", -1), ("Refresh", -2)] {
        let frames = image(section)
            .map(|p| load_spr_frames(files, images, p))
            .unwrap_or_default();
        buttons.push((ini.rect(section), NearbyButton { action, frames }));
    }
    // Main=300 nhưng nút cuối đến y=310 và sprite cao 314: vùng nhận chuột
    // phải chứa cả nút, không chỉ phần Main trong ini.
    let h = buttons.iter().fold(main.h, |h, (r, _)| h.max(r.y + r.h));
    commands
        .spawn((
            Node {
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(main.w),
                height: Val::Px(h),
                margin: UiRect {
                    left: Val::Px(-main.w / 2.0),
                    top: Val::Px(-h / 2.0),
                    ..default()
                },
                position_type: PositionType::Absolute,
                display: Display::None,
                ..default()
            },
            GlobalZIndex(UiLayer::POPUP - 1),
            UiSurface::new(UiSurfaceKind::NearbyPanel, UiLayer::POPUP - 1),
            NearbyRoot,
        ))
        .with_children(|panel| {
            if let Some(bg) = bg {
                panel.spawn((
                    node(Rect4 {
                        x: 0.0,
                        y: 0.0,
                        w: main.w,
                        h: 314.0,
                    }),
                    ImageNode::new(bg),
                ));
            }
            let list = ini.rect("PlayerList");
            for i in 0..CELLS {
                panel.spawn((
                    node(Rect4 {
                        x: list.x + (i % COLUMNS) as f32 * list.w / COLUMNS as f32,
                        y: list.y + (i / COLUMNS) as f32 * list.h / ROWS as f32,
                        w: list.w / COLUMNS as f32,
                        h: list.h / ROWS as f32,
                    }),
                    BitmapText::label("", 12.0, ini.color("PlayerList", "Color")),
                    BackgroundColor(Color::NONE),
                    NearbyRow(i),
                ));
            }
            for (r, button) in buttons {
                let image = button
                    .frames
                    .first()
                    .cloned()
                    .map(ImageNode::new)
                    .unwrap_or_default();
                panel.spawn((node(r), image, BackgroundColor(Color::NONE), button));
            }
            let actions = ini.find("InterPlayerAction");
            for i in 0..ini.num("InterPlayerAction", "Count") as usize {
                let id = actions
                    .and_then(|s| s.num(&format!("{i}_Id")))
                    .unwrap_or(0.0) as i32;
                let label = actions
                    .and_then(|s| s.str(&format!("{i}_Name")))
                    .unwrap_or("");
                let section = format!("ActionBtn_{i}");
                panel.spawn((
                    node(ini.rect(&section)),
                    BitmapText::label(label.trim(), 14.0, Color::WHITE),
                    BackgroundColor(Color::NONE),
                    NearbyButton {
                        action: id,
                        frames: Vec::new(),
                    },
                ));
            }
        });
    commands.insert_resource(NearbyLayout { ini });
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    mut team: ResMut<TeamState>,
    mut pointer: ResMut<UiPointerState>,
    net: Res<Net>,
    audio: Res<Audio>,
    buttons: Query<(&NearbyButton, &ComputedNode, &UiGlobalTransform)>,
    rows: Query<(&NearbyRow, &ComputedNode, &UiGlobalTransform)>,
) {
    let scroll: f32 = wheel.read().map(|w| w.y).sum();
    if !f.in_game {
        team.nearby_open = false;
    }
    if !team.nearby_open || !pointer.allows(UiSurfaceKind::NearbyPanel) {
        return;
    }
    team.nearby_scroll = scroll_offset(team.nearby_scroll, team.nearby.len(), scroll);
    if !mouse.just_released(MouseButton::Left) || !pointer.allows_left(UiSurfaceKind::NearbyPanel) {
        return;
    }
    let hot = |cn: &ComputedNode, tf: &UiGlobalTransform| {
        pointer
            .cursor_phys
            .is_some_and(|p| cn.contains_point(*tf, p))
    };
    for (row, cn, tf) in &rows {
        if hot(cn, tf) {
            team.near_selected = team
                .nearby
                .get(team.nearby_scroll * COLUMNS + row.0)
                .map(|p| p.id);
            pointer.consume_left();
            return;
        }
    }
    let action = buttons
        .iter()
        .find_map(|(b, cn, tf)| hot(cn, tf).then_some(b.action));
    if let Some(action) = action {
        match action {
            -1 => team.nearby_open = false,
            -2 => {
                let _ = net.tx.send("team_nearby".into());
            }
            a => {
                if let Some(cmd) = command(a, team.near_selected, team.can_invite(&f.role)) {
                    let _ = net.tx.send(cmd);
                }
            }
        }
        pointer.consume_left();
        audio.play_ui(UiSound::WndOpenClose);
    }
}

pub fn sync(
    team: Res<TeamState>,
    layout: Res<NearbyLayout>,
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<UiPointerState>,
    mut roots: Query<&mut Node, With<NearbyRoot>>,
    mut rows: Query<(&NearbyRow, &mut BitmapText, &mut BackgroundColor), Without<NearbyButton>>,
    mut buttons: Query<
        (
            &NearbyButton,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&mut BitmapText>,
            &mut BackgroundColor,
            Option<&mut ImageNode>,
        ),
        Without<NearbyRow>,
    >,
) {
    for mut n in &mut roots {
        let display = if team.nearby_open && f.in_game {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != display {
            n.display = display;
        }
    }
    for (row, mut text, mut bg) in &mut rows {
        let person = team.nearby.get(team.nearby_scroll * COLUMNS + row.0);
        let label = person.map(|p| p.row_label()).unwrap_or_default();
        if text.text != label {
            text.text = label;
        }
        let selected = person.is_some_and(|p| team.near_selected == Some(p.id));
        let color = layout
            .ini
            .color("PlayerList", if selected { "SelColor" } else { "Color" });
        if text.color != color {
            text.color = color;
        }
        let color = if selected {
            layout.ini.color("PlayerList", "SelItemBgColor")
        } else {
            Color::NONE
        };
        if bg.0 != color {
            bg.0 = color;
        }
    }
    for (button, cn, tf, text, mut bg, image) in &mut buttons {
        let enabled = button.action < 0
            || command(button.action, team.near_selected, team.can_invite(&f.role)).is_some();
        let hot = enabled
            && pointer.allows(UiSurfaceKind::NearbyPanel)
            && pointer
                .cursor_phys
                .is_some_and(|p| cn.contains_point(*tf, p));
        if let Some(mut image) = image {
            let frame = if hot && mouse.pressed(MouseButton::Left) {
                1
            } else if hot {
                2
            } else {
                0
            };
            if let Some(h) = button.frames.get(frame).or_else(|| button.frames.first()) {
                if image.image != *h {
                    image.image = h.clone();
                }
            }
        }
        if let Some(mut text) = text {
            let color = if !enabled {
                Color::srgb_u8(115, 115, 115)
            } else if hot {
                Color::srgb_u8(255, 247, 112)
            } else {
                Color::srgb_u8(202, 230, 171)
            };
            if text.color != color {
                text.color = color;
            }
        }
        let color = if hot {
            Color::srgba(0.6, 0.5, 0.3, 0.3)
        } else {
            Color::NONE
        };
        if bg.0 != color {
            bg.0 = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolling_stays_put_without_wheel_and_clamps_after_refresh() {
        assert_eq!(scroll_offset(2, 40, 0.0), 2);
        assert_eq!(scroll_offset(2, 40, 1.0), 1);
        assert_eq!(scroll_offset(2, 40, -1.0), 3);
        assert_eq!(scroll_offset(9, 40, 0.0), 5);
        assert_eq!(scroll_offset(2, 5, 0.0), 0);
    }
    #[test]
    fn actions_require_selection_and_keep_unsupported_features_closed() {
        assert_eq!(command(2, Some(7), false).as_deref(), Some("trade 7"));
        assert_eq!(command(4, Some(7), true).as_deref(), Some("team_invite 7"));
        assert_eq!(command(9, Some(7), false).as_deref(), Some("pk_revenge 7"));
        assert_eq!(command(4, Some(7), false), None);
        for action in [1, 2, 3, 4, 5, 6, 8, 9] {
            assert_eq!(command(action, None, true), None);
        }
        for action in [1, 3, 5, 6, 8] {
            assert_eq!(command(action, Some(7), true), None);
        }
    }
    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn original_layout_and_sprites_are_available() {
        let files = Files::scan(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client"),
        );
        let ini = Ini::load(&files, "选择附近玩家");
        let main = ini.rect("Main");
        assert_eq!((main.w, main.h), (433.0, 300.0));
        assert_eq!(ini.num("PlayerList", "NumColumn"), COLUMNS as f32);
        for section in ["Main", "Refresh", "Close"] {
            let path = ini.find(section).unwrap().str("Image").unwrap();
            assert!(files.spr(path).is_some(), "{path}");
        }
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(files);
        world.init_resource::<Assets<Image>>();
        world.init_resource::<TeamState>();
        world.insert_resource(Form {
            in_game: true,
            ..Default::default()
        });
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<UiPointerState>();
        world
            .run_system_once(
                |mut commands: Commands, files: Res<Files>, mut images: ResMut<Assets<Image>>| {
                    spawn(&mut commands, &files, &mut images);
                },
            )
            .unwrap();
        {
            let mut team = world.resource_mut::<TeamState>();
            for line in [
                "team_near_begin",
                "team_near 7 12 Nguoi_Thu",
                "team_near_end",
            ] {
                assert!(team.handle_line(line));
            }
            team.nearby_open = true;
        }
        world.run_system_once(sync).unwrap();
        assert!(world
            .query::<(&NearbyRow, &BitmapText)>()
            .iter(&world)
            .any(|(row, text)| row.0 == 0 && text.text == "Nguoi Thu (12)"));
        assert_eq!(
            world
                .query_filtered::<&Node, With<NearbyRoot>>()
                .single(&world)
                .unwrap()
                .display,
            Display::Flex
        );
        world.resource_mut::<TeamState>().nearby_open = false;
        world.run_system_once(sync).unwrap();
        assert_eq!(
            world
                .query_filtered::<&Node, With<NearbyRoot>>()
                .single(&world)
                .unwrap()
                .display,
            Display::None
        );
    }
}
