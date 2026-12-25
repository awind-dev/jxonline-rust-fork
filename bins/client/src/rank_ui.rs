//! The ranking window (original `KUiStrengthRank`, `Ui/Ui3/UiStrengthRank.ini`). "Hạng" in the top
//! bar opens it with the boards of `Ui/排名ID.ini`; each board shows the ten best characters.
//! The layout and the Vietnamese art are those of the VLOFFLINE client. The art lives in `vltk_vi`,
//! because Chinese art has the original paths.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bitmap_font::{Align, BitmapText};
use crate::files::Files;
use crate::hud_ui::UiBlocker;
use crate::rich_text::{Slider, SliderPart};
use crate::ui::{load_spr_frame, load_spr_frames, parse_ini, Ini, Rect4};
use crate::ui_manager::{
    place_tooltip_near_cursor, UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind,
};
use crate::{Form, Net};

/// A board without a result is asked for again after this time (`GET_RANK_TIME_OUT`).
const ASK_AGAIN: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, Default, PartialEq)]
struct Board {
    id: usize,
    title: String,
    unit: String,
}

#[derive(Clone, Copy, Debug)]
enum Drag {
    Slider,
}

#[derive(Resource, Default)]
pub struct RankState {
    pub open: bool,
    requested_board: Option<usize>,
    selected: usize,
    top: usize,
    drag: Option<Drag>,
    /// Boards with a result. As in the original, they stay until the player leaves the game.
    results: HashMap<usize, Vec<(String, i64)>>,
    incoming: Vec<(String, i64)>,
    asked: HashMap<usize, Instant>,
}

impl RankState {
    /// Handles ranking rows, completion, and requests to open a board.
    pub fn handle_line(&mut self, line: &str) -> bool {
        if let Some(rest) = line.strip_prefix("ladder_open ") {
            // Server sends `ladder_open <id1> [<id2> ...]` matching `ShowLadder` (`0x081236e0`).
            self.requested_board = rest
                .split_whitespace()
                .find_map(|tok| tok.parse::<usize>().ok());
            return true;
        }
        if let Some(rest) = line.strip_prefix("ladder ") {
            let mut parts = rest.splitn(3, '|').skip(1);
            let value = parts.next().and_then(|v| v.parse().ok());
            if let Some((value, name)) = value.zip(parts.next()) {
                self.incoming.push((name.to_string(), value));
            }
            return true;
        }
        let Some(id) = line.strip_prefix("ladder_end ") else { return false };
        let rows = std::mem::take(&mut self.incoming);
        if let Some(id) = id.trim().parse().ok().filter(|_| !rows.is_empty()) {
            self.results.insert(id, rows);
        }
        true
    }

    /// `OpenDefaultWindow`: always starts at the first board. Returns the query to send.
    fn open(&mut self, boards: &[Board], now: Instant) -> Option<String> {
        self.open = true;
        self.top = 0;
        self.drag = None;
        self.select(0, boards, now)
    }

    fn select(&mut self, index: usize, boards: &[Board], now: Instant) -> Option<String> {
        self.selected = index;
        let id = boards.get(index)?.id;
        let waiting = self.asked.get(&id).is_some_and(|at| now.duration_since(*at) < ASK_AGAIN);
        if waiting || self.results.contains_key(&id) {
            return None;
        }
        self.asked.insert(id, now);
        Some(format!("ladder {id}"))
    }
}

/// `UiStrengthRank.ini` and `排名ID.ini`.
#[derive(Resource)]
pub struct RankLayout {
    panel: Rect4,
    index: Rect4,
    index_colors: (Color, Color, Color, Color),
    rows: Rect4,
    row_color: Color,
    font: u32,
    line_h: f32,
    index_slider: Slider,
    rows_slider: Slider,
    close: Rect4,
    boards: Vec<Board>,
}

pub const WINDOW_SIZE: Vec2 = Vec2::new(480.0, 300.0);

impl RankLayout {
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.panel.w.max(1.0), self.panel.h.max(1.0))
    }

    pub fn is_bare_at(&self, p: Vec2) -> bool {
        if p.x < 0.0 || p.y < 0.0 || p.x >= self.panel.w || p.y >= self.panel.h {
            return false;
        }
        !self.close.contains(p)
            && !self.index.contains(p)
            && !self.index_slider.bar.contains(p)
            && !self.rows.contains(p)
            && !self.rows_slider.bar.contains(p)
    }

    fn load(files: &Files) -> Self {
        let ini = Ini::load(files, "UiStrengthRank");
        let slider = |name: &str| {
            let thumb = ini.rect(&format!("{name}_Btn"));
            Slider {
                bar: ini.rect(name),
                begin: ini.num(name, "SlideBegin"),
                end: ini.num(name, "SlideEnd"),
                thumb: Vec2::new(thumb.w, thumb.h),
            }
        };
        let font = ini.num("IndexList", "Font").max(1.0);
        Self {
            panel: ini.rect("Main"),
            index: ini.rect("IndexList"),
            index_colors: (
                ini.color("IndexList", "Color"),
                ini.color("IndexList", "SelColor"),
                ini.color("IndexList", "SelBorderColor"),
                ini.color("IndexList", "SelItemBgColor"),
            ),
            rows: ini.rect("MessageList"),
            row_color: ini.color("MessageList", "MsgColor"),
            font: font as u32,
            line_h: font + 1.0,
            index_slider: slider("IndexScroll"),
            rows_slider: slider("MessageScroll"),
            close: ini.rect("BtnClose"),
            boards: load_boards(&files.text(r"\Ui\排名ID.ini").unwrap_or_default()),
        }
    }

    fn lines(&self, r: Rect4) -> usize {
        (r.h / self.line_h) as usize
    }

    fn max_top(&self) -> usize {
        self.boards.len().saturating_sub(self.lines(self.index))
    }

    fn board_at(&self, p: Vec2, top: usize) -> Option<usize> {
        let row = ((p.y - self.index.y) / self.line_h) as usize;
        let inside = self.index.contains(p) && row < self.lines(self.index);
        Some(top + row).filter(|i| inside && *i < self.boards.len())
    }

    /// Top left of the window. The ini is for 800×600; a larger screen keeps it in the middle.
    fn origin(&self, moved_to: Option<Vec2>, win: Vec2) -> Vec2 {
        let spare = ((win - Vec2::new(crate::ui::W, crate::ui::H)) / 2.0).max(Vec2::ZERO);
        let at = moved_to.unwrap_or(Vec2::new(self.panel.x, self.panel.y) + spare);
        at.clamp(Vec2::ZERO, (win - Vec2::new(self.panel.w, self.panel.h)).max(Vec2::ZERO)).floor()
    }
}

fn load_boards(text: &str) -> Vec<Board> {
    let sections = parse_ini(text);
    let find = |name: &str| sections.iter().find(|s| s.name.eq_ignore_ascii_case(name));
    let Some((main, index)) = find("Main").zip(find("Index")) else {
        warn!("no ranking boards in 排名ID.ini");
        return Vec::new();
    };
    (1..=main.num("ListCount").unwrap_or(0.0) as usize)
        .map(|id| {
            let text = |key: &str| index.str(&format!("{id}_{key}")).unwrap_or_default().trim().to_string();
            Board { id, title: text("Title"), unit: text("Unit") }
        })
        .collect()
}

/// "Hạng" in the top bar, with its `Tip`.
#[derive(Component)]
pub struct RankButton(pub String);

#[derive(Component)]
pub struct RankTip;

#[derive(Component)]
pub struct RankPanel;

#[derive(Component)]
pub struct RankIndexRow(usize);

#[derive(Component)]
pub struct RankName(usize);

#[derive(Component)]
pub struct RankValue(usize);

#[derive(Component)]
pub struct RankThumb;

/// Frames of the close button: normal, pressed, under the mouse.
#[derive(Component)]
pub struct RankClose([Handle<Image>; 3]);

fn at(r: Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.x),
        top: Val::Px(r.y),
        width: Val::Px(r.w),
        height: Val::Px(r.h),
        ..default()
    }
}

pub fn spawn_rank_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let layout = RankLayout::load(files);
    let ini = Ini::load(files, "UiStrengthRank");
    let image = |name: &str| ini.find(name).and_then(|s| s.str("Image")).unwrap_or_default();

    let mut root = commands.spawn((
        Node { display: Display::None, ..at(layout.panel) },
        GlobalZIndex(UiLayer::RANK),
        UiSurface::new(UiSurfaceKind::RankPanel, UiLayer::RANK),
        UiBlocker,
        RankPanel,
    ));
    match load_spr_frame(files, images, image("Main"), 0) {
        Some(h) => root.insert(ImageNode::new(h)),
        None => root.insert(BackgroundColor(crate::hud_ui::BG_PANEL)),
    };
    root.with_children(|panel| {
        let line = |r: Rect4, i: usize| at(Rect4 { y: r.y + i as f32 * layout.line_h, h: layout.line_h, ..r });
        for i in 0..layout.lines(layout.index) {
            panel.spawn((
                line(layout.index, i),
                BackgroundColor(Color::NONE),
                BitmapText::default(),
                RankIndexRow(i),
            ));
        }
        for i in 0..layout.lines(layout.rows) {
            panel.spawn((line(layout.rows, i), BitmapText::default(), RankName(i)));
            panel.spawn((line(layout.rows, i), BitmapText::default(), RankValue(i)));
        }
        for (name, slider) in [("IndexScroll_Btn", layout.index_slider), ("MessageScroll_Btn", layout.rows_slider)] {
            let Some(h) = load_spr_frame(files, images, image(name), 0) else { continue };
            let r = Rect4 { x: slider.bar.x, y: slider.thumb_y(0, 0), w: slider.thumb.x, h: slider.thumb.y };
            let mut thumb = panel.spawn((at(r), ImageNode::new(h)));
            // Ten lines always fit, so the second thumb never moves.
            if name == "IndexScroll_Btn" {
                thumb.insert(RankThumb);
            }
        }
        let frames = load_spr_frames(files, images, image("BtnClose"));
        let frame = |key: &str| frames.get(ini.num("BtnClose", key) as usize).cloned();
        if let Some(((up, down), over)) = frame("Up").zip(frame("Down")).zip(frame("Over")) {
            panel.spawn((at(layout.close), ImageNode::new(up.clone()), RankClose([up, down, over])));
        }
    });
    commands.insert_resource(layout);

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        GlobalZIndex(UiLayer::TOOLTIP),
        RankTip,
        children![(Node::default(), BitmapText::default())],
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn update_rank_ui(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    net: Res<Net>,
    audio: Res<Audio>,
    layout: Res<RankLayout>,
    metrics: Res<UiLayoutMetrics>,
    windows: Res<crate::window_drag::MovedWindows>,
    mut state: ResMut<RankState>,
    mut ui_pointer: ResMut<UiPointerState>,
    mut pressed: Local<Option<UiSurfaceKind>>,
    button: Query<(&ComputedNode, &UiGlobalTransform), With<RankButton>>,
) {
    let notches: f32 = wheel.read().map(|w| if w.unit == MouseScrollUnit::Line { w.y } else { w.y / 20.0 }).sum();
    if !f.in_game {
        return;
    }
    let now = Instant::now();
    let left_down = mouse.just_pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left);
    let _win = Vec2::new(metrics.win_w, metrics.win_h);
    if let Some(id) = state.requested_board.take() {
        if let Some(index) = layout.boards.iter().position(|board| board.id == id) {
            state.open = true;
            state.top = index.min(layout.max_top());
            state.drag = None;
            if let Some(query) = state.select(index, &layout.boards, now) {
                let _ = net.tx.send(query);
            }
        }
    }
    let mut query = None;

    // `KWndButton` fires only when the mouse goes down and up on the same control.
    let on_button = ui_pointer.allows_left(UiSurfaceKind::TopHud)
        && ui_pointer.cursor_phys.is_some_and(|pt| button.iter().any(|(cn, tf)| cn.contains_point(*tf, pt)));
    let cursor = ui_pointer
        .cursor_logical
        .map(|p| p - windows.place(crate::window_drag::MovableWindow::Rank, &metrics));
    let inside = cursor.filter(|_| ui_pointer.allows_left(UiSurfaceKind::RankPanel));
    let on_close = inside.is_some_and(|p| layout.close.contains(p));
    if left_down {
        *pressed = if on_button {
            Some(UiSurfaceKind::TopHud)
        } else {
            on_close.then_some(UiSurfaceKind::RankPanel)
        };
    }
    if released {
        match pressed.take() {
            Some(UiSurfaceKind::TopHud) if on_button => {
                audio.play_ui(UiSound::WndOpenClose);
                ui_pointer.consume_left();
                query = state.open(&layout.boards, now);
            }
            Some(UiSurfaceKind::RankPanel) if on_close => {
                audio.play_ui(UiSound::WndOpenClose);
                ui_pointer.consume_left();
                state.open = false;
            }
            _ => {}
        }
    }

    if !state.open || !mouse.pressed(MouseButton::Left) {
        state.drag = None;
    }
    let max_top = layout.max_top();
    if let Some(p) = inside.filter(|p| state.open && left_down && !layout.close.contains(*p)) {
        let step = match layout.index_slider.part_at(p) {
            Some(SliderPart::Up) => Some(state.top.saturating_sub(1)),
            Some(SliderPart::Down) => Some(state.top + 1),
            Some(SliderPart::Track) => {
                state.drag = Some(Drag::Slider);
                None
            }
            None => {
                if let Some(i) = layout.board_at(p, state.top) {
                    query = state.select(i, &layout.boards, now);
                }
                None
            }
        };
        state.top = step.unwrap_or(state.top).min(max_top);
        ui_pointer.consume_left();
    }
    if notches != 0.0 && inside.is_some_and(|p| layout.index.contains(p) || layout.index_slider.bar.contains(p)) {
        state.top = if notches > 0.0 { state.top.saturating_sub(1) } else { (state.top + 1).min(max_top) };
    }
    if let Some((p, drag)) = cursor.zip(state.drag) {
        match drag {
            Drag::Slider => state.top = layout.index_slider.top_at(p.y, max_top),
        }
    }
    if let Some(q) = query {
        let _ = net.tx.send(q);
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_rank_ui(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    state: Res<RankState>,
    layout: Res<RankLayout>,
    metrics: Res<UiLayoutMetrics>,
    windows: Res<crate::window_drag::MovedWindows>,
    ui_pointer: Res<UiPointerState>,
    button: Query<(&RankButton, &ComputedNode, &UiGlobalTransform)>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<RankPanel>>,
        Query<&mut Node, With<RankThumb>>,
        Query<(&mut Node, &ComputedNode, &Children), With<RankTip>>,
    )>,
    mut texts: ParamSet<(
        Query<(&RankIndexRow, &mut BitmapText, &mut BackgroundColor)>,
        Query<(&RankName, &mut BitmapText)>,
        Query<(&RankValue, &mut BitmapText)>,
        Query<&mut BitmapText>,
    )>,
    mut close: Query<(&RankClose, &mut ImageNode)>,
) {
    if !f.in_game {
        return;
    }
    let win = Vec2::new(metrics.win_w, metrics.win_h);

    let tip = ui_pointer.cursor_phys.filter(|_| ui_pointer.allows(UiSurfaceKind::TopHud)).and_then(|pt| {
        button.iter().find(|(_, cn, tf)| cn.contains_point(**tf, pt)).map(|(b, ..)| b.0.clone())
    });
    for (mut node, cn, children) in &mut nodes.p2() {
        node.display = if tip.is_some() { Display::Flex } else { Display::None };
        if let Some((tip, cursor)) = tip.as_ref().zip(ui_pointer.cursor_logical) {
            let p = place_tooltip_near_cursor(cursor, cn.size * cn.inverse_scale_factor, win);
            (node.left, node.top) = (Val::Px(p.x), Val::Px(p.y));
            for child in children {
                if let Ok(mut text) = texts.p3().get_mut(*child) {
                    text.set_if_neq(BitmapText::label(tip.clone(), 12.0, Color::WHITE));
                }
            }
        }
    }

    let origin = windows.place(crate::window_drag::MovableWindow::Rank, &metrics);
    for mut node in &mut nodes.p0() {
        node.display = if state.open { Display::Flex } else { Display::None };
    }
    if !state.open {
        return;
    }
    for mut node in &mut nodes.p1() {
        node.top = Val::Px(layout.index_slider.thumb_y(state.top, layout.max_top()));
    }
    let (color, sel_color, sel_border, sel_back) = layout.index_colors;
    for (row, mut text, mut back) in &mut texts.p0() {
        let i = state.top + row.0;
        let title = layout.boards.get(i).map(|b| b.title.clone()).unwrap_or_default();
        let selected = i == state.selected && !title.is_empty();
        let mut label = BitmapText { text: title, size: layout.font, color, ..default() };
        if selected {
            (label.color, label.border) = (sel_color, sel_border);
        }
        text.set_if_neq(label);
        back.set_if_neq(BackgroundColor(if selected { sel_back } else { Color::NONE }));
    }
    let board = layout.boards.get(state.selected);
    let rows = board.and_then(|b| state.results.get(&b.id)).map_or(&[][..], Vec::as_slice);
    let unit = board.map_or("", |b| b.unit.as_str());
    let label = |text: String, align| BitmapText { text, size: layout.font, color: layout.row_color, align, ..default() };
    for (row, mut text) in &mut texts.p1() {
        let name = rows.get(row.0).map(|r| r.0.clone()).unwrap_or_default();
        text.set_if_neq(label(name, Align::Left));
    }
    for (row, mut text) in &mut texts.p2() {
        let value = rows.get(row.0).map(|r| format!("{} {unit}", r.1)).unwrap_or_default();
        text.set_if_neq(label(value, Align::Right));
    }
    let hot = ui_pointer.allows(UiSurfaceKind::RankPanel)
        && ui_pointer.cursor_logical.is_some_and(|p| layout.close.contains(p - origin));
    for (frames, mut image) in &mut close {
        let frame = if !hot { 0 } else if mouse.pressed(MouseButton::Left) { 1 } else { 2 };
        if image.image != frames.0[frame] {
            image.image = frames.0[frame].clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> RankLayout {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        RankLayout::load(&Files::scan_with_pak(&root, None))
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn all_boards_have_a_title_and_a_unit() {
        let l = layout();
        assert_eq!(l.boards.len(), 25);
        assert!(l.boards.iter().all(|b| !b.title.is_empty() && !b.unit.is_empty()));
        let board = |id: usize, title: &str, unit: &str| Board { id, title: title.into(), unit: unit.into() };
        assert_eq!(l.boards[0], board(1, "Võ Lâm Cao Thủ", "Cấp"));
        assert_eq!(l.boards[6], board(7, "Đường Môn Cao Thủ", "Cấp"));
        assert_eq!(l.boards[24], board(25, "Côn Lôn Phú Hộ", "Lượng"));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_window_stays_on_the_screen() {
        let l = layout();
        let small = Vec2::new(800.0, 600.0);
        assert_eq!(l.origin(None, small), Vec2::new(182.0, 100.0));
        assert_eq!(l.origin(None, Vec2::new(1920.0, 1080.0)), Vec2::new(742.0, 340.0));
        assert_eq!(l.origin(Some(Vec2::new(-50.0, 900.0)), small), Vec2::new(0.0, 300.0));
        assert_eq!((l.panel.w, l.panel.h), (480.0, 300.0));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_art_fits_the_layout() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan_with_pak(&root, None);
        let ini = Ini::load(&files, "UiStrengthRank");
        for (name, frames) in [("Main", 1), ("BtnClose", 3), ("IndexScroll_Btn", 1), ("MessageScroll_Btn", 1)] {
            let spr = files.spr(ini.find(name).and_then(|s| s.str("Image")).unwrap()).expect(name);
            let r = ini.rect(name);
            assert_eq!((spr.width as f32, spr.height as f32, spr.frames.len()), (r.w, r.h, frames), "{name}");
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn every_board_can_be_reached() {
        let l = layout();
        assert_eq!((l.lines(l.index), l.max_top()), (19, 6));
        assert_eq!(l.board_at(Vec2::new(21.0, 25.0), 0), Some(0));
        assert_eq!(l.board_at(Vec2::new(21.0, 24.0 + 18.5 * l.line_h), l.max_top()), Some(24));
        assert_eq!(l.board_at(Vec2::new(21.0, 273.0), 0), None, "below the last whole line");
        assert_eq!(l.board_at(Vec2::new(200.0, 25.0), 0), None);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn a_result_is_asked_for_once_and_a_missing_one_again_after_a_while() {
        let l = layout();
        let (mut s, now) = (RankState::default(), Instant::now());
        assert_eq!(s.open(&l.boards, now).as_deref(), Some("ladder 1"));
        assert_eq!(s.select(1, &l.boards, now).as_deref(), Some("ladder 2"));
        assert_eq!(s.select(0, &l.boards, now), None, "the first answer is on its way");

        for line in ["ladder 1|150|Đại Hiệp", "ladder 1|9|a|b", "ladder_end 1", "ladder_end 2"] {
            assert!(s.handle_line(line));
        }
        assert!(!s.handle_line("ok ladder"));
        assert_eq!(s.results[&1], [("Đại Hiệp".to_string(), 150), ("a|b".to_string(), 9)]);
        let later = now + ASK_AGAIN;
        assert_eq!(s.select(0, &l.boards, later), None);
        assert_eq!(s.select(1, &l.boards, later).as_deref(), Some("ladder 2"));
    }
}
