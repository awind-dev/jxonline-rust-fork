//! Back colour and moving border of an item cell, as the VLOFFLINE `Game.exe` draws them in
//! `KWndObjectBox` (`0x40fbc0`) and `KWndObjectMatrix` (`0x40fdf0`). Lengths are in original
//! pixels (800x600 UI) and scaled by `SCALE`.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::ui::{AngularColorStop, BorderGradient, ConicGradient, Gradient, InterpolationColorSpace, UiPosition};

use crate::bag_layout::SCALE;
use crate::hud_ui::PlayerStats;
use crate::inv_ui::ClientItem;
use crate::item_hover::{is_not_useable, CELL_MOUSE_OVER, CELL_NORMAL, CELL_NOT_USEABLE};

/// `UnitBorder=2` of the item grids. An equipment slot has no such border.
pub const GRID_INSET: f32 = 2.0;
/// `0x405e30` moves the light by 30/50 px a frame; at 60 frames a second:
const LIGHT_SPEED: f32 = 36.0;
/// The base frame changes its shade every 2 of 60 frames.
const SHADES_PER_SEC: f32 = 30.0;
/// Colour stops of one tail. The gradient is linear in the angle and the tail in the length.
const TAIL_STEPS: usize = 8;

type Rgb = [f32; 3];

/// One row of the colour table at `0x4c0028`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    base: Rgb,
    base_dark: Rgb,
    head: Rgb,
    tail: Rgb,
}

const PURPLE: Glow = Glow {
    base: [100.0, 78.0, 107.0],
    base_dark: [66.0, 48.0, 74.0],
    head: [189.0, 40.0, 255.0],
    tail: [49.0, 24.0, 66.0],
};
const HOANG_KIM: Glow = Glow {
    base: [97.0, 83.0, 29.0],
    base_dark: [56.0, 48.0, 16.0],
    head: [243.0, 194.0, 70.0],
    tail: [56.0, 48.0, 16.0],
};

/// The border of `item`. White and blue items have none; a broken item keeps its own.
pub fn item_glow(item: &ClientItem) -> Option<Glow> {
    match item.quality {
        _ if item.genre != 0 => None,
        2 => Some(HOANG_KIM),
        3 => Some(PURPLE),
        _ => None,
    }
}

/// The back of the cell: only equipment has one when the mouse is elsewhere.
pub fn item_back(item: &ClientItem, stats: &PlayerStats, hovered: bool) -> Color {
    if hovered {
        CELL_MOUSE_OVER
    } else if item.genre != 0 {
        Color::NONE
    } else if is_not_useable(item, stats) {
        CELL_NOT_USEABLE
    } else {
        CELL_NORMAL
    }
}

/// What an item tile or an equipment slot shows behind and around its icon.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct ItemFace {
    pub back: Color,
    pub glow: Option<Glow>,
}

impl Default for ItemFace {
    fn default() -> Self {
        Self { back: Color::NONE, glow: None }
    }
}

#[derive(Component)]
pub struct ItemBack;

/// The outer line of the frame, with the light.
#[derive(Component)]
pub struct ItemRing;

/// The inner line of the frame.
#[derive(Component)]
pub struct ItemInnerRing;

fn inset_node(inset: f32, border: f32) -> Node {
    let px = Val::Px(inset * SCALE);
    Node {
        position_type: PositionType::Absolute,
        left: px,
        right: px,
        top: px,
        bottom: px,
        border: UiRect::all(Val::Px(border * SCALE)),
        ..default()
    }
}

/// First child of a node with an [`ItemFace`]: it is under the icon.
pub fn spawn_item_back(cell: &mut ChildSpawnerCommands, inset: f32) {
    cell.spawn((inset_node(inset, 0.0), BackgroundColor(Color::NONE), ItemBack));
}

/// Last child of a node with an [`ItemFace`]: it is over the icon.
pub fn spawn_item_ring(cell: &mut ChildSpawnerCommands, inset: f32) {
    cell.spawn((Node { display: Display::None, ..inset_node(inset - 1.0, 1.0) }, BorderGradient::default(), ItemRing))
        .with_children(|ring| {
            ring.spawn((inset_node(0.0, 1.0), BorderColor::all(Color::NONE), ItemInnerRing));
        });
}

fn mix(from: Rgb, to: Rgb, t: f32) -> Color {
    let c = |i: usize| (from[i] + (to[i] - from[i]) * t) / 255.0;
    Color::srgb(c(0), c(1), c(2))
}

fn base_color(glow: &Glow, secs: f64) -> Color {
    let shade = (secs * SHADES_PER_SEC as f64) as u64 % 2;
    mix(glow.base, glow.base_dark, shade as f32 / 8.0)
}

/// Length of the line that the light follows on a ring of `size`, outer edge to outer edge.
fn ring_length(size: Vec2) -> f32 {
    2.0 * (size.x - 1.0 + size.y - 1.0)
}

/// The point at `pos` on that line, from the centre. It starts at the top left, clockwise.
fn ring_point(size: Vec2, pos: f32) -> Vec2 {
    let (w, h) = (size.x - 1.0, size.y - 1.0);
    let p = pos.rem_euclid(ring_length(size));
    let from_corner = if p < w {
        Vec2::new(p, 0.0)
    } else if p < w + h {
        Vec2::new(w, p - w)
    } else if p < 2.0 * w + h {
        Vec2::new(2.0 * w + h - p, h)
    } else {
        Vec2::new(0.0, 2.0 * (w + h) - p)
    };
    from_corner - Vec2::new(w, h) / 2.0
}

/// Clockwise from the top, as `conic_distance` of `gradient.wesl` measures it.
fn clockwise_angle(p: Vec2) -> f32 {
    p.x.atan2(-p.y).rem_euclid(TAU)
}

/// The ring with the front of the light at `head`. Behind it are two equal tails, together
/// half of the ring; the rest shows the base colour.
fn ring_gradient(glow: &Glow, size: Vec2, head: f32, base: Color) -> ConicGradient {
    let length = ring_length(size);
    let start = clockwise_angle(ring_point(size, head));
    // `ahead` runs clockwise from the front and comes back to it from behind.
    let angle = |ahead: f32| {
        if ahead >= length {
            TAU
        } else {
            (clockwise_angle(ring_point(size, head + ahead)) - start).rem_euclid(TAU)
        }
    };
    let mut stops = vec![AngularColorStop::new(base, 0.0), AngularColorStop::new(base, angle(length / 2.0))];
    for tail in [2.0, 3.0] {
        for step in 0..=TAIL_STEPS {
            let t = step as f32 / TAIL_STEPS as f32;
            stops.push(AngularColorStop::new(mix(glow.tail, glow.head, t), angle(length * (tail + t) / 4.0)));
        }
    }
    ConicGradient::new(UiPosition::CENTER, stops).with_start(start).in_color_space(InterpolationColorSpace::Srgba)
}

/// Draws each [`ItemFace`] on its children.
#[allow(clippy::type_complexity)]
pub fn draw_item_faces(
    time: Res<Time>,
    faces: Query<(&ItemFace, &InheritedVisibility, &Children)>,
    mut backs: Query<&mut BackgroundColor, With<ItemBack>>,
    mut rings: Query<(&mut Node, &ComputedNode, &mut BorderGradient, &Children), With<ItemRing>>,
    mut inner: Query<&mut BorderColor, With<ItemInnerRing>>,
) {
    let secs = time.elapsed_secs_f64();
    for (face, visible, children) in &faces {
        if !visible.get() {
            continue;
        }
        for child in children.iter() {
            if let Ok(mut back) = backs.get_mut(child) {
                back.set_if_neq(BackgroundColor(face.back));
            }
            let Ok((mut node, computed, mut gradient, lines)) = rings.get_mut(child) else { continue };
            let display = if face.glow.is_some() { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
            let Some(glow) = &face.glow else { continue };
            let base = base_color(glow, secs);
            for line in lines.iter() {
                if let Ok(mut border) = inner.get_mut(line) {
                    border.set_if_neq(BorderColor::all(base));
                }
            }
            let size = computed.size() * computed.inverse_scale_factor() / SCALE;
            // The first frame of a ring has no layout yet.
            if size.min_element() > 1.0 {
                let head = (secs * LIGHT_SPEED as f64).rem_euclid(ring_length(size) as f64) as f32;
                gradient.0 = vec![Gradient::Conic(ring_gradient(glow, size, head, base))];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(genre: u8, quality: u8, durability: i32) -> ClientItem {
        let line = format!("7 0 1 0 3 20 -1 {quality} 0 5 10 0 80 none a.spr g{genre}:1:{durability}:25:1:3:0:0 Kiem");
        ClientItem::parse_fields(&line.split_whitespace().collect::<Vec<_>>()).expect("item")
    }

    /// Ring sizes of items of 1x1, 2x3 and 1x3 cells, and of the weapon slot.
    const SIZES: [Vec2; 4] =
        [Vec2::new(26.0, 26.0), Vec2::new(54.0, 82.0), Vec2::new(26.0, 82.0), Vec2::new(52.0, 104.0)];

    #[test]
    fn only_purple_and_hoang_kim_equipment_has_a_border() {
        assert_eq!([0, 1, 2, 3].map(|q| item_glow(&item(0, q, 25))), [None, None, Some(HOANG_KIM), Some(PURPLE)]);
        assert_eq!(item_glow(&item(0, 2, 0)), Some(HOANG_KIM), "a broken item keeps it");
        assert_eq!(item_glow(&item(1, 2, 25)), None, "a potion is not equipment");
    }

    #[test]
    fn the_back_follows_the_mouse_then_the_requirements() {
        let low = PlayerStats { level: 1, ..Default::default() };
        let high = PlayerStats { level: 90, ..Default::default() };
        for quality in 0..=3 {
            let it = item(0, quality, 25);
            assert_eq!(item_back(&it, &high, false), CELL_NORMAL);
            assert_eq!(item_back(&it, &low, false), CELL_NOT_USEABLE);
            assert_eq!(item_back(&it, &low, true), CELL_MOUSE_OVER);
        }
        assert_eq!(item_back(&item(0, 1, 0), &high, false), CELL_NORMAL, "broken");
        assert_eq!(item_back(&item(1, 0, 25), &high, false), Color::NONE);
        assert_eq!(item_back(&item(1, 0, 25), &high, true), CELL_MOUSE_OVER);
    }

    #[test]
    fn the_light_goes_clockwise_at_one_speed_on_every_size() {
        for size in SIZES {
            let length = ring_length(size);
            assert_eq!(length, 2.0 * (size.x + size.y) - 4.0);
            let half = (size - 1.0) / 2.0;
            assert_eq!(ring_point(size, 0.0), -half, "it starts at the top left");
            assert_eq!(ring_point(size, length / 2.0), half);
            let mut turned = 0.0;
            for i in 0..length as i32 {
                let (a, b) = (ring_point(size, i as f32), ring_point(size, i as f32 + 1.0));
                assert!((a.distance(b) - 1.0).abs() < 1e-3, "{size}: a jump at {i}");
                let turn = (clockwise_angle(b) - clockwise_angle(a)).rem_euclid(TAU);
                assert!(turn > 0.0 && turn < 1.0, "{size}: not clockwise at {i}");
                turned += turn;
            }
            assert!((turned - TAU).abs() < 1e-2);
        }
    }

    #[test]
    fn two_tails_cover_half_of_the_ring_behind_the_light() {
        let base = Color::BLACK;
        for size in SIZES {
            let length = ring_length(size);
            for head in [0.0, 13.0, length * 0.4, length - 1.0] {
                let g = ring_gradient(&HOANG_KIM, size, head, base);
                let angles: Vec<f32> = g.stops.iter().map(|s| s.angle.unwrap()).collect();
                assert!(angles.is_sorted(), "{size} {head}: {angles:?}");
                assert_eq!((angles[0], *angles.last().unwrap()), (0.0, TAU));
                // On the ring, where the base ends, and where the first tail meets the second.
                let on_ring = |ahead: f32| clockwise_angle(ring_point(size, head + ahead));
                let same = |a: f32, b: f32| ((a - b + 1.0).rem_euclid(TAU) - 1.0).abs() < 1e-3;
                assert!(same(g.start + angles[1], on_ring(length / 2.0)));
                assert!(same(g.start + angles[2 + TAIL_STEPS], on_ring(length * 0.75)));

                let (bright, dark) = (mix(HOANG_KIM.head, HOANG_KIM.head, 0.0), mix(HOANG_KIM.tail, HOANG_KIM.tail, 0.0));
                let colors: Vec<Color> = g.stops.iter().map(|s| s.color).collect();
                assert_eq!(colors[..2], [base, base]);
                for tail in colors[2..].chunks(TAIL_STEPS + 1) {
                    assert_eq!((tail[0], tail[TAIL_STEPS]), (dark, bright), "each tail is bright in front");
                }
            }
        }
    }

    #[test]
    fn a_face_is_drawn_on_its_children() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, draw_item_faces);
        let face = |glow| (ItemFace { back: CELL_NORMAL, glow }, InheritedVisibility::VISIBLE);
        let spawn = |app: &mut App, glow| {
            let mut commands = app.world_mut().commands();
            let id = commands
                .spawn(face(glow))
                .with_children(|c| {
                    spawn_item_back(c, GRID_INSET);
                    spawn_item_ring(c, GRID_INSET);
                })
                .id();
            app.world_mut().flush();
            id
        };
        let (gold, white) = (spawn(&mut app, Some(HOANG_KIM)), spawn(&mut app, None));
        let ring = |app: &App, tile| {
            let children = app.world().get::<Children>(tile).unwrap();
            assert_eq!(app.world().get::<BackgroundColor>(children[0]).unwrap().0, CELL_NORMAL);
            children[1]
        };
        let size = Vec2::new(26.0, 82.0) * SCALE;
        let gold_ring = {
            app.update();
            ring(&app, gold)
        };
        app.world_mut().get_mut::<ComputedNode>(gold_ring).unwrap().size = size;
        app.world_mut().get_mut::<ComputedNode>(gold_ring).unwrap().inverse_scale_factor = 1.0;
        let front = |app: &App| {
            let [Gradient::Conic(g)] = app.world().get::<BorderGradient>(gold_ring).unwrap().0.as_slice() else {
                panic!("one conic gradient")
            };
            g.start
        };
        app.update();
        assert_eq!(app.world().get::<Node>(gold_ring).unwrap().display, Display::Flex);
        let white_ring = ring(&app, white);
        assert_eq!(app.world().get::<Node>(white_ring).unwrap().display, Display::None);

        let one_second = std::time::Duration::from_secs(1);
        app.world_mut().resource_mut::<Time>().advance_by(one_second);
        app.update();
        let expected = clockwise_angle(ring_point(size / SCALE, LIGHT_SPEED));
        assert!((front(&app) - expected).abs() < 1e-3, "36 px in a second");
    }
}
