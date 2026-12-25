//! Skill window ("Kỹ năng võ công", `KUiSkills`) and the skill list over the Left/Right slots
//! (`KUiSkillTree`). Both are spawned once, hidden, and follow [`InGameUiState`] every frame.
//! The keys F2..F8 are in `hud_ui::update_ui_input`, which reads `InGameUiState::hovered_skill`.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bag_layout::{btn_frame, SCALE};
use crate::bitmap_font::BitmapText;
use crate::files::Files;
use crate::hud_ui::{
    load_icon, HudActions, InGameUiState, PlayerStats, SkillCatalog, SkillEntry, SkillSlotSide, UiBlocker, HUD_FRAME_W,
};
use crate::inv_ui::{rgb, spawn_ini_text, spawn_spr_at};
use crate::skill_layout::{
    cell_rect, level_rect, page_skills, picker_cell, plus_rect, SkillBtn, CELLS, ICON, KEY_FONT, KEY_RGB,
    LEVEL_BORDER_RGB, LEVEL_RGB, PAGE_IMG, PAGE_RECT, PAGES, PANEL_H, PANEL_IMG, PANEL_W, PICKER_COLS, PLUS_BG_RGB,
    PLUS_BORDER_RGB, PLUS_OVER_RGB, PLUS_RGB, PLUS_SEL_RGB, POINTS_BORDER_RGB, POINTS_RECT, POINTS_RGB, SLOT_RIGHT,
    TEXT_FONT,
};
use crate::store_box_layout::Rect4;
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind, BOTTOM_HUD_H};
use crate::Form;

/// More than a character can learn.
const PICKER_TILES: usize = CELLS * PAGES as usize;
const KHINH_CONG: u16 = 210;
const PASSIVE: i32 = 3;
const DEFAULT_ICON: &str = r"\spr\Ui\技能图标\icon_sk_ty_ap.spr";

#[derive(Component)]
pub struct SkillsPanel;

#[derive(Component)]
pub struct SkillPickerRoot;

/// A part that takes the mouse. A cell and a "+" have the place on the shown page, a tile the
/// place in the skill list.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillHit {
    Cell(usize),
    Plus(usize),
    Btn(SkillBtn),
    Tile(usize),
}

/// The picture of a cell or a tile.
#[derive(Component)]
pub struct SkillIcon(SkillHit);

#[derive(Component)]
pub struct SkillBtnArt {
    btn: SkillBtn,
    frames: Vec<Handle<Image>>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillText {
    Points,
    Level(usize),
    Plus(usize),
    Key(usize),
}

fn node_at((l, t, w, h): Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(l * SCALE),
        top: Val::Px(t * SCALE),
        width: Val::Px(w * SCALE),
        height: Val::Px(h * SCALE),
        ..default()
    }
}

fn spawn_icon(w: &mut ChildSpawnerCommands, hit: SkillHit) {
    w.spawn((node_at((0.0, 0.0, ICON, ICON)), ImageNode::default(), SkillIcon(hit)));
}

pub fn spawn_skill_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let panel = crate::ui::load_spr_frame(files, images, PANEL_IMG, 0);
    commands
        .spawn((
            Node { display: Display::None, ..node_at((0.0, 0.0, PANEL_W, PANEL_H)) },
            panel.map(ImageNode::new).unwrap_or_else(|| ImageNode::solid_color(Color::srgba(0.11, 0.11, 0.10, 0.96))),
            GlobalZIndex(UiLayer::DOCK_RIGHT),
            UiBlocker,
            UiSurface::new(UiSurfaceKind::SkillsPanel, UiLayer::DOCK_RIGHT),
            SkillsPanel,
        ))
        .with_children(|w| {
            spawn_spr_at(w, files, images, PAGE_IMG, PAGE_RECT.0, PAGE_RECT.1);
            spawn_ini_text(w, POINTS_RECT, TEXT_FONT, POINTS_RGB, "", SkillText::Points);
            for btn in SkillBtn::ALL {
                let spec = btn.spec();
                let frames = crate::ui::load_spr_frames(files, images, spec.path);
                let art = files.spr(spec.path).map_or((spec.w, spec.h), |s| (s.width as f32, s.height as f32));
                w.spawn((node_at((spec.left, spec.top, spec.w, spec.h)), SkillHit::Btn(btn))).with_children(|area| {
                    area.spawn((node_at((0.0, 0.0, art.0, art.1)), ImageNode::default(), SkillBtnArt { btn, frames }));
                });
            }
            for i in 0..CELLS {
                w.spawn((node_at(cell_rect(i)), SkillHit::Cell(i))).with_children(|c| spawn_icon(c, SkillHit::Cell(i)));
                spawn_ini_text(w, level_rect(i), TEXT_FONT, LEVEL_RGB, "", SkillText::Level(i));
                w.spawn((
                    Node {
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        display: Display::None,
                        ..node_at(plus_rect(i))
                    },
                    BackgroundColor(rgb(PLUS_BG_RGB)),
                    SkillHit::Plus(i),
                ))
                .with_children(|p| {
                    p.spawn((BitmapText::label("+", TEXT_FONT * SCALE, rgb(PLUS_RGB)), SkillText::Plus(i)));
                });
            }
        });

    // `KUiSkillTree::PtInWindow`: only the icons take the mouse, not the empty end of a row.
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, display: Display::None, ..default() },
            GlobalZIndex(UiLayer::POPUP),
            SkillPickerRoot,
        ))
        .with_children(|w| {
            for i in 0..PICKER_TILES {
                let (col, row) = picker_cell(i);
                let left = (PICKER_COLS - 1 - col) as f32 * ICON;
                w.spawn((
                    Node { display: Display::None, ..node_at((left, row as f32 * ICON, ICON, ICON)) },
                    UiSurface::new(UiSurfaceKind::SkillPicker, UiLayer::POPUP),
                    SkillHit::Tile(i),
                ))
                .with_children(|t| {
                    spawn_icon(t, SkillHit::Tile(i));
                    t.spawn((
                        BitmapText::label("", KEY_FONT * SCALE, rgb(KEY_RGB)),
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            ..default()
                        },
                        SkillText::Key(i),
                    ));
                });
            }
        });
}

/// Puts a learned active skill in a slot. An aura works only in the right one (`LRSkill=2`).
fn put_in_slot(stats: &mut PlayerStats, catalog: &SkillCatalog, skill: &SkillEntry, side: SkillSlotSide) -> bool {
    let meta = catalog.0.get(&skill.id);
    let passive = skill.skill_style == PASSIVE || meta.is_some_and(|m| m.skill_style == PASSIVE);
    let is_aura = meta.is_some_and(|m| m.is_aura);
    if skill.level < 1 || passive || (side == SkillSlotSide::Left && is_aura) {
        return false;
    }
    match side {
        SkillSlotSide::Left => stats.left_skill = skill.id,
        SkillSlotSide::Right => stats.right_skill = Some(skill.id),
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub fn update_skill_ui(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    audio: Res<Audio>,
    catalog: Res<SkillCatalog>,
    mut pointer: ResMut<UiPointerState>,
    mut stats: ResMut<PlayerStats>,
    mut ui_state: ResMut<InGameUiState>,
    mut actions: ResMut<HudActions>,
    hits: Query<(&SkillHit, &ComputedNode, &UiGlobalTransform)>,
) {
    let on_window = f.in_game && ui_state.skills_open && pointer.allows(UiSurfaceKind::SkillsPanel);
    let on_list = f.in_game && ui_state.skill_picker.is_some() && pointer.allows(UiSurfaceKind::SkillPicker);
    let skills = stats.window_skills();
    let shown = page_skills(&skills, ui_state.skill_page);
    let listed = stats.usable_skills_for_side(ui_state.skill_picker, &catalog);

    let hot = hits
        .iter()
        .filter(|(hit, ..)| match **hit {
            SkillHit::Cell(i) => on_window && i < shown.len(),
            SkillHit::Plus(i) => on_window && i < shown.len() && stats.skill_pts > 0,
            SkillHit::Btn(btn) => on_window && btn != SkillBtn::Fight,
            SkillHit::Tile(i) => on_list && i < listed.len(),
        })
        .find(|(_, cn, tf)| cn.size.x > 0.0 && pointer.cursor_phys.is_some_and(|pt| cn.contains_point(**tf, pt)))
        .map(|(hit, ..)| *hit);
    if hot.is_some() && hot != ui_state.skill_hot {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    ui_state.skill_hot = hot;
    let hovered = match hot {
        Some(SkillHit::Cell(i)) => Some(&shown[i]),
        Some(SkillHit::Tile(i)) => Some(&listed[i]),
        _ => None,
    };
    ui_state.hovered_skill = hovered.map(|s| s.id);
    let Some(hot) = hot else { return };

    if mouse.just_released(MouseButton::Right) && !pointer.right_consumed {
        let done = match hot {
            SkillHit::Cell(i) => put_in_slot(&mut stats, &catalog, &shown[i], SkillSlotSide::Right),
            SkillHit::Tile(_) => ui_state.skill_picker.take().is_some(),
            SkillHit::Plus(_) | SkillHit::Btn(_) => false,
        };
        if done {
            pointer.consume_right();
            audio.play_ui(UiSound::WndOpenClose);
        }
    }
    if !mouse.just_released(MouseButton::Left) || pointer.left_consumed {
        return;
    }
    pointer.consume_left();
    audio.play_ui(UiSound::WndOpenClose);
    match hot {
        // The server checks the level and the limit of the skill.
        SkillHit::Plus(i) => actions.add_skill = Some(shown[i].id),
        SkillHit::Cell(i) => {
            let s = &shown[i];
            let right = s.id == KHINH_CONG || catalog.0.get(&s.id).is_some_and(|m| m.is_aura);
            put_in_slot(&mut stats, &catalog, s, if right { SkillSlotSide::Right } else { SkillSlotSide::Left });
        }
        SkillHit::Tile(i) => {
            if let Some(side) = ui_state.skill_picker.take() {
                put_in_slot(&mut stats, &catalog, &listed[i], side);
            }
        }
        SkillHit::Btn(SkillBtn::Page(page)) => ui_state.skill_page = page,
        SkillHit::Btn(SkillBtn::Close) => ui_state.skills_open = false,
        SkillHit::Btn(SkillBtn::Fight) => {}
    }
}

fn show(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

/// Left edge of the skill list: its last column is over the slot (`KUiSkillTree::UpdateWndRect`).
fn picker_left(side: SkillSlotSide, win_w: f32) -> f32 {
    let slot = SLOT_RIGHT[usize::from(side == SkillSlotSide::Right)];
    ((win_w - HUD_FRAME_W) / 2.0 + slot - PICKER_COLS as f32 * ICON * SCALE).max(0.0)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_skill_ui(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    catalog: Res<SkillCatalog>,
    layout: Res<UiLayoutMetrics>,
    mouse: Res<ButtonInput<MouseButton>>,
    options: Option<Res<crate::options::Options>>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<SkillsPanel>>,
        Query<&mut Node, With<SkillPickerRoot>>,
        Query<(&SkillHit, &mut Node)>,
    )>,
    mut icons: Query<(&SkillIcon, &mut ImageNode, &mut Visibility), Without<SkillBtnArt>>,
    mut texts: Query<(&SkillText, &mut BitmapText)>,
    mut btns: Query<(&SkillBtnArt, &mut ImageNode), Without<SkillIcon>>,
) {
    let window_open = f.in_game && ui_state.skills_open;
    let side = ui_state.skill_picker.filter(|_| f.in_game);
    for mut node in &mut nodes.p0() {
        show(&mut node, window_open);
    }
    let skills = stats.window_skills();
    let shown = page_skills(&skills, ui_state.skill_page);
    let listed = side.map(|s| stats.usable_skills_for_side(Some(s), &catalog)).unwrap_or_default();
    for mut node in &mut nodes.p1() {
        show(&mut node, side.is_some());
        if let Some(side) = side {
            let rows = listed.len().min(PICKER_TILES).div_ceil(PICKER_COLS);
            node.left = Val::Px(picker_left(side, layout.win_w));
            node.bottom = Val::Px(BOTTOM_HUD_H + 4.0);
            node.width = Val::Px(PICKER_COLS as f32 * ICON * SCALE);
            node.height = Val::Px(rows as f32 * ICON * SCALE);
        }
    }
    if !window_open && side.is_none() {
        return;
    }

    for (hit, mut node) in &mut nodes.p2() {
        match *hit {
            SkillHit::Plus(i) => show(&mut node, i < shown.len() && stats.skill_pts > 0),
            SkillHit::Tile(i) => show(&mut node, i < listed.len()),
            SkillHit::Cell(_) | SkillHit::Btn(_) => {}
        }
    }
    for (icon, mut img, mut vis) in &mut icons {
        let skill = match icon.0 {
            SkillHit::Cell(i) => shown.get(i),
            SkillHit::Tile(i) => listed.get(i),
            SkillHit::Plus(_) | SkillHit::Btn(_) => None,
        };
        let picture = skill.and_then(|s| {
            let path = catalog.0.get(&s.id).map_or("", |m| &m.icon);
            load_icon(&files, &mut images, &mut icon_cache, path)
                .or_else(|| load_icon(&files, &mut images, &mut icon_cache, DEFAULT_ICON))
        });
        vis.set_if_neq(if picture.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((h, s)) = picture.zip(skill) {
            if img.image != h {
                img.image = h;
            }
            // A skill without a level cannot be used yet.
            img.color = if s.level > 0 { Color::WHITE } else { Color::srgba(0.55, 0.55, 0.55, 0.9) };
        }
    }

    let shortcut_set = crate::hotkeys::active_set(options.as_deref());
    let pressed = mouse.pressed(MouseButton::Left);
    for (kind, mut t) in &mut texts {
        let (text, color, border) = match *kind {
            SkillText::Points => (stats.skill_pts.to_string(), POINTS_RGB, POINTS_BORDER_RGB),
            SkillText::Level(i) => {
                let level = shown.get(i).map(|s| s.level).filter(|l| *l > 0);
                (level.map(|l| l.to_string()).unwrap_or_default(), LEVEL_RGB, LEVEL_BORDER_RGB)
            }
            SkillText::Plus(i) => {
                let color = match (ui_state.skill_hot == Some(SkillHit::Plus(i)), pressed) {
                    (false, _) => PLUS_RGB,
                    (true, false) => PLUS_OVER_RGB,
                    (true, true) => PLUS_SEL_RGB,
                };
                ("+".into(), color, PLUS_BORDER_RGB)
            }
            SkillText::Key(i) => {
                let key = listed
                    .get(i)
                    .and_then(|s| stats.hotkey_label(s.id, shortcut_set))
                    .unwrap_or_default();
                (key.into(), KEY_RGB, (0, 0, 0))
            }
        };
        let new = BitmapText { text, color: rgb(color), border: rgb(border), ..t.clone() };
        t.set_if_neq(new);
    }

    for (art, mut img) in &mut btns {
        let spec = art.btn.spec();
        let frame = match art.btn {
            SkillBtn::Fight => spec.down,
            SkillBtn::Page(p) if p == ui_state.skill_page => spec.down,
            SkillBtn::Page(_) => spec.up,
            SkillBtn::Close => btn_frame(&spec, true, ui_state.skill_hot == Some(SkillHit::Btn(art.btn)), pressed),
        };
        if let Some(h) = art.frames.get(frame).filter(|h| img.image != **h) {
            img.image = h.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_ui::ChatState;
    use crate::dialog_ui::DialogState;
    use crate::hud_ui::SkillMeta;

    /// `VO_HINH_DOC` is an aura.
    const VO_HINH_DOC: u16 = 69;

    struct Client {
        world: World,
        schedule: Schedule,
        node: Entity,
    }

    fn skill(id: u16, level: i32) -> SkillEntry {
        SkillEntry { id, level, max_level: 20, req_level: 10, skill_style: 0, is_aura: false }
    }

    /// The skill window is open with the mouse over `hit`, and 3 points are left. The skills are
    /// the basic attack and 101..=130, all with level 1.
    fn client(hit: SkillHit) -> Client {
        let mut world = World::new();
        world.insert_resource(Form { in_game: true, ..Default::default() });
        world.insert_resource(Audio::silent());
        let mut catalog = SkillCatalog::default();
        catalog.0.insert(VO_HINH_DOC, SkillMeta { is_aura: true, ..Default::default() });
        world.insert_resource(catalog);
        let mut skills = vec![skill(53, 1)];
        skills.extend((101..=130).map(|id| skill(id, 1)));
        world.insert_resource(PlayerStats { skill_pts: 3, skills, ..Default::default() });
        world.insert_resource(InGameUiState { skills_open: true, ..Default::default() });
        world.init_resource::<HudActions>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<ChatState>();
        world.init_resource::<DialogState>();
        world.init_resource::<crate::minimap::MinimapState>();
        world.init_resource::<crate::p0_ui::P0State>();
        world.init_resource::<crate::inv_ui::InventoryState>();
        world.init_resource::<crate::hud_ui::MagicItemCatalog>();
        let top_surface = Some(match hit {
            SkillHit::Tile(_) => UiSurfaceKind::SkillPicker,
            _ => UiSurfaceKind::SkillsPanel,
        });
        world.insert_resource(UiPointerState { cursor_phys: Some(Vec2::ZERO), top_surface, ..Default::default() });
        let size = ComputedNode { size: Vec2::splat(10.0), ..ComputedNode::DEFAULT };
        let node = world.spawn((size, UiGlobalTransform::default(), hit)).id();
        let mut schedule = Schedule::default();
        schedule.add_systems((update_skill_ui, crate::hud_ui::update_ui_input).chain());
        Client { world, schedule, node }
    }

    impl Client {
        fn frame(&mut self) {
            let mut pointer = self.world.resource_mut::<UiPointerState>();
            (pointer.left_consumed, pointer.right_consumed) = (false, false);
            self.schedule.run(&mut self.world);
        }

        /// Returns the skill that gets a point.
        fn click(&mut self, button: MouseButton) -> Option<u16> {
            let mut mouse = ButtonInput::default();
            mouse.press(button);
            mouse.clear();
            mouse.release(button);
            self.world.insert_resource(mouse);
            self.frame();
            self.world.insert_resource(ButtonInput::<MouseButton>::default());
            self.world.resource_mut::<HudActions>().add_skill.take()
        }

        fn press(&mut self, key: KeyCode) {
            let mut keys = ButtonInput::default();
            keys.press(key);
            self.world.insert_resource(keys);
            self.frame();
            self.world.insert_resource(ButtonInput::<KeyCode>::default());
        }

        fn over(&mut self, hit: SkillHit) {
            self.world.entity_mut(self.node).insert(hit);
        }

        fn ui(&mut self) -> Mut<'_, InGameUiState> {
            self.world.resource_mut()
        }

        fn stats(&mut self) -> Mut<'_, PlayerStats> {
            self.world.resource_mut()
        }
    }

    #[test]
    fn only_the_plus_adds_a_point() {
        let mut c = client(SkillHit::Plus(1));
        assert_eq!(c.click(MouseButton::Left), Some(102));
        assert_eq!(c.click(MouseButton::Right), None);
        assert_eq!(c.stats().left_skill, 53, "the + puts no skill in a slot");
        c.over(SkillHit::Cell(1));
        assert_eq!(c.click(MouseButton::Left), None);
        assert_eq!(c.click(MouseButton::Right), None);
        c.over(SkillHit::Plus(1));
        c.stats().skill_pts = 0;
        assert_eq!(c.click(MouseButton::Left), None);
        c.stats().skill_pts = 3;
        c.stats().skills.truncate(2);
        assert_eq!(c.click(MouseButton::Left), None, "an empty cell has no +");
    }

    #[test]
    fn the_second_page_starts_at_the_26th_skill() {
        let mut c = client(SkillHit::Btn(SkillBtn::Page(1)));
        c.click(MouseButton::Left);
        assert_eq!(c.ui().skill_page, 1);
        c.over(SkillHit::Cell(0));
        c.frame();
        assert_eq!(c.ui().hovered_skill, Some(126));
        c.click(MouseButton::Left);
        assert_eq!(c.stats().left_skill, 126);
        c.over(SkillHit::Plus(0));
        assert_eq!(c.click(MouseButton::Left), Some(126));
        c.over(SkillHit::Cell(5));
        c.frame();
        assert_eq!(c.ui().hovered_skill, None, "the cell is empty");
    }

    #[test]
    fn the_second_page_opens_without_skills_on_it() {
        let mut c = client(SkillHit::Btn(SkillBtn::Page(1)));
        c.stats().skills.truncate(20);
        c.click(MouseButton::Left);
        c.frame();
        assert_eq!(c.ui().skill_page, 1);
        c.over(SkillHit::Cell(0));
        assert_eq!(c.click(MouseButton::Left), None);
        assert_eq!((c.ui().hovered_skill, c.stats().left_skill), (None, 53));
        c.over(SkillHit::Btn(SkillBtn::Page(0)));
        c.click(MouseButton::Left);
        assert_eq!(c.ui().skill_page, 0);
    }

    #[test]
    fn a_click_on_an_icon_puts_the_skill_in_a_slot() {
        let mut c = client(SkillHit::Cell(0));
        let mut passive = skill(62, 5);
        passive.skill_style = PASSIVE;
        c.stats().skills = vec![skill(45, 1), skill(VO_HINH_DOC, 1), skill(KHINH_CONG, 1), passive, skill(46, 0)];
        c.click(MouseButton::Left);
        assert_eq!((c.stats().left_skill, c.stats().right_skill), (45, None));
        for (cell, id) in [(1, VO_HINH_DOC), (2, KHINH_CONG)] {
            c.over(SkillHit::Cell(cell));
            c.click(MouseButton::Left);
            assert_eq!((c.stats().left_skill, c.stats().right_skill), (45, Some(id)));
        }
        for cell in [3, 4] {
            c.over(SkillHit::Cell(cell));
            c.click(MouseButton::Left);
            c.click(MouseButton::Right);
            assert_eq!((c.stats().left_skill, c.stats().right_skill), (45, Some(KHINH_CONG)), "cell {cell}");
        }
        c.over(SkillHit::Cell(0));
        c.click(MouseButton::Right);
        assert_eq!(c.stats().right_skill, Some(45));
    }

    #[test]
    fn the_skill_list_starts_with_the_basic_attack_and_closes_on_a_click() {
        let mut c = client(SkillHit::Tile(0));
        c.stats().skills.rotate_left(1);
        c.ui().skill_picker = Some(SkillSlotSide::Right);
        c.frame();
        assert_eq!(c.ui().hovered_skill, Some(53));
        c.over(SkillHit::Tile(1));
        c.click(MouseButton::Left);
        assert!(c.ui().skill_picker.is_none());
        assert_eq!((c.stats().left_skill, c.stats().right_skill), (53, Some(101)));
        c.ui().skill_picker = Some(SkillSlotSide::Left);
        c.click(MouseButton::Right);
        assert!(c.ui().skill_picker.is_none());
        assert_eq!(c.stats().left_skill, 53, "the right button only closes the list");
    }

    #[test]
    fn default_and_mix_skill_hotkeys_bind_select_cast_and_respect_p0_block() {
        let mut c = client(SkillHit::Btn(SkillBtn::Fight));
        c.world.insert_resource(crate::options::Options {
            shortcut_set: crate::options::ShortcutSet::Default,
            ..Default::default()
        });
        // In Default mode, F5 opens/closes Skills while Q binds/selects right-click skill.
        c.press(KeyCode::F5);
        assert!(!c.ui().skills_open);
        c.ui().inventory_open = true;
        c.press(KeyCode::F5);
        assert!(c.ui().skills_open && c.ui().inventory_open);
        c.press(KeyCode::F2);
        assert!(c.ui().skills_open, "F2 does not toggle skills");

        c.over(SkillHit::Cell(2));
        c.press(KeyCode::KeyQ);
        assert_eq!(c.stats().hotkey_label(103, crate::options::ShortcutSet::Default), Some("Q"));

        // While p0.blocks_keyboard() is true (e.g. split modal), letter skill keys are blocked.
        c.over(SkillHit::Btn(SkillBtn::Fight));
        c.stats().right_skill = None;
        c.world.resource_mut::<crate::p0_ui::P0State>().split = Some(crate::p0_ui::SplitPrompt {
            origin: crate::inv_ui::HeldOrigin::Bag,
            uid: 1,
            name: "x".into(),
            max_qty: 5,
            input: "1".into(),
        });
        c.press(KeyCode::KeyQ);
        assert_eq!(c.stats().right_skill, None, "p0.blocks_keyboard must block Q skill hotkey");
        c.world.resource_mut::<crate::p0_ui::P0State>().split = None;

        // With p0 unblocked, Q selects right_skill without direct cast.
        c.world.resource_mut::<HudActions>().cast_skill = None;
        c.press(KeyCode::KeyQ);
        assert_eq!(c.stats().right_skill, Some(103));
        assert_eq!(c.world.resource::<HudActions>().cast_skill, None);

        // Mix mode uses E to toggle Skills and casts F5/F9 directly.
        c.world.resource_mut::<crate::options::Options>().shortcut_set =
            crate::options::ShortcutSet::Mix;
        c.press(KeyCode::KeyE);
        assert!(!c.ui().skills_open);
        c.press(KeyCode::KeyE);
        assert!(c.ui().skills_open);
        c.over(SkillHit::Cell(2));
        c.press(KeyCode::F5);
        assert_eq!(c.stats().hotkey_label(103, crate::options::ShortcutSet::Mix), Some("F5"));
        c.over(SkillHit::Btn(SkillBtn::Fight));
        c.press(KeyCode::F5);
        assert_eq!(c.world.resource::<HudActions>().cast_skill, Some(103));
        c.stats().bind_quick_key(7, 103);
        c.world.resource_mut::<HudActions>().cast_skill = None;
        c.press(KeyCode::F9);
        assert_eq!(c.world.resource::<HudActions>().cast_skill, Some(103));
    }

    /// The nodes are spawned once, so every change of the state must reach them.
    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_windows_follow_the_state() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let mut world = World::new();
        let files = Files::scan(&root);
        world.insert_resource(SkillCatalog::load(&files));
        world.insert_resource(files);
        world.insert_resource(Form { in_game: true, ..Default::default() });
        world.init_resource::<Assets<Image>>();
        world.init_resource::<InGameUiState>();
        world.init_resource::<UiLayoutMetrics>();
        world.init_resource::<ButtonInput<MouseButton>>();
        let mut skills = vec![skill(53, 1), skill(45, 0)];
        skills.extend((101..=130).map(|id| skill(id, 7)));
        let mut stats = PlayerStats { skill_pts: 4, skills, ..Default::default() };
        stats.bind_quick_key(1, 53);
        world.insert_resource(stats);
        let mut setup = Schedule::default();
        setup.add_systems(|mut c: Commands, f: Res<Files>, mut i: ResMut<Assets<Image>>| spawn_skill_ui(&mut c, &f, &mut i));
        setup.run(&mut world);
        let mut sync = Schedule::default();
        sync.add_systems(sync_skill_ui);

        fn root_shown<M: Component>(world: &mut World) -> bool {
            world.query_filtered::<&Node, With<M>>().single(world).unwrap().display != Display::None
        }
        fn shown(world: &mut World, want: fn(&SkillHit) -> bool) -> usize {
            world.query::<(&SkillHit, &Node)>().iter(world).filter(|(h, n)| want(h) && n.display != Display::None).count()
        }
        fn text(world: &mut World, want: SkillText) -> String {
            world.query::<(&SkillText, &BitmapText)>().iter(world).find(|(k, _)| **k == want).unwrap().1.text.clone()
        }
        let is_plus: fn(&SkillHit) -> bool = |h| matches!(h, SkillHit::Plus(_));
        let is_tile: fn(&SkillHit) -> bool = |h| matches!(h, SkillHit::Tile(_));

        sync.run(&mut world);
        assert!(!root_shown::<SkillsPanel>(&mut world) && !root_shown::<SkillPickerRoot>(&mut world));

        world.resource_mut::<InGameUiState>().skills_open = true;
        sync.run(&mut world);
        assert!(root_shown::<SkillsPanel>(&mut world));
        assert_eq!(shown(&mut world, is_plus), 25);
        assert_eq!(text(&mut world, SkillText::Points), "4");
        assert_eq!(text(&mut world, SkillText::Level(0)), "", "no number for a skill without a level");
        assert_eq!(text(&mut world, SkillText::Level(1)), "7");

        world.resource_mut::<InGameUiState>().skill_page = 1;
        sync.run(&mut world);
        assert_eq!(shown(&mut world, is_plus), 6);
        assert_eq!(text(&mut world, SkillText::Level(6)), "");
        world.resource_mut::<PlayerStats>().skill_pts = 0;
        sync.run(&mut world);
        assert_eq!(shown(&mut world, is_plus), 0);
        assert_eq!(text(&mut world, SkillText::Points), "0");

        world.resource_mut::<InGameUiState>().skills_open = false;
        world.resource_mut::<InGameUiState>().skill_picker = Some(SkillSlotSide::Left);
        sync.run(&mut world);
        assert!(!root_shown::<SkillsPanel>(&mut world) && root_shown::<SkillPickerRoot>(&mut world));
        assert_eq!(shown(&mut world, is_tile), 11, "left-slot picker excludes passive and right-only skills");
        assert_eq!(text(&mut world, SkillText::Key(0)), "W");
        world.insert_resource(crate::options::Options {
            shortcut_set: crate::options::ShortcutSet::Mix,
            ..Default::default()
        });
        sync.run(&mut world);
        assert_eq!(text(&mut world, SkillText::Key(0)), "F3");
        let list = world.query_filtered::<&Node, With<SkillPickerRoot>>().single(&world).unwrap().clone();
        assert_eq!(list.height, Val::Px(2.0 * ICON * SCALE), "11 icons are 2 rows");
    }

    #[test]
    fn the_skill_list_stays_on_the_smallest_screen() {
        for side in [SkillSlotSide::Left, SkillSlotSide::Right] {
            assert!(picker_left(side, 640.0) >= 0.0);
            let right = picker_left(side, 800.0) + PICKER_COLS as f32 * ICON * SCALE;
            assert!((right - SLOT_RIGHT[usize::from(side == SkillSlotSide::Right)]).abs() < 0.01);
        }
    }
}
