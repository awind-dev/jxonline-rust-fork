//! Moving the in-game HUD windows with the mouse (`Moveable=1`, `KWndWindow::OnLBtnDown` and
//! `OnMoveWnd`). A press on a bare part of the window holds it, the last pressed window is on
//! top, and moved positions persist across close/reopen and restarts via `windows.ini`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::bag_layout::{self, tab_rect, BagBtn, BtnSpec, GRID_LEFT, GRID_ROWS, GRID_TOP, GRID_W, CELL, SCALE, TAB_COUNT};
use crate::chat_ui::ChatState;
use crate::enchase_ui::{self, EnchaseRoot};
use crate::hud_ui::{InGameUiState, StatusPanel};
use crate::inv_ui::{InventoryPanel, InventoryState};
use crate::jx_features::{ShopOverlay, ShopState};
use crate::ktc_ui::{self, KtcCartRoot, KtcRoot};
use crate::p0_ui::{self, AutoSettingsPanelRoot, DaTauPanelRoot, P0State};
use crate::quest_ui::{self, QuestJournalState, QuestPanel};
use crate::rank_ui::{self, RankLayout, RankPanel, RankState};
use crate::shop_layout::{self, ShopBtn};
use crate::skill_layout::{self, SkillBtn};
use crate::skill_ui::SkillsPanel;
use crate::status_ui::{field_spec, slot_rect, StatusBtn, FACE_RECT, FIELDS, SLOT_COUNT, STATUS_H, STATUS_W};
use crate::store_box_layout::{self, BoxBtn, Rect4};
use crate::store_box_ui::StoreBoxPanelRoot;
use crate::team_ui::panel::{self as team_panel, TeamPanelRoot};
use crate::team_ui::TeamState;
use crate::trade_ui::{self, TradeRoot};
use crate::ui::parse_ini;
use crate::ui_manager::{
    UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind, INV_PANEL_H, INV_PANEL_W,
    SKILLS_PANEL_H, SKILLS_PANEL_W, STOREBOX_PANEL_H, STOREBOX_PANEL_W,
};
use crate::Form;

/// This much of a window stays on the screen, so that a smaller game window cannot lose it.
const KEPT_ON_SCREEN: f32 = 40.0;
const WINDOWS_INI: &str = "windows.ini";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovableWindow {
    Status,
    Bag,
    Chest,
    Skills,
    Quest,
    Team,
    Rank,
    AutoSettings,
    DaTau,
    Enchase,
    Shop,
    Trade,
    Ktc,
    KtcCart,
}

impl MovableWindow {
    pub const COUNT: usize = 14;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Status,
        Self::Bag,
        Self::Chest,
        Self::Skills,
        Self::Quest,
        Self::Team,
        Self::Rank,
        Self::AutoSettings,
        Self::DaTau,
        Self::Enchase,
        Self::Shop,
        Self::Trade,
        Self::Ktc,
        Self::KtcCart,
    ];

    fn config_key(self) -> &'static str {
        match self {
            Self::Status => "Status",
            Self::Bag => "Bag",
            Self::Chest => "Chest",
            Self::Skills => "Skills",
            Self::Quest => "Quest",
            Self::Team => "Team",
            Self::Rank => "Rank",
            Self::AutoSettings => "AutoSettings",
            Self::DaTau => "DaTau",
            Self::Enchase => "Enchase",
            Self::Shop => "Shop",
            Self::Trade => "Trade",
            Self::Ktc => "Ktc",
            Self::KtcCart => "KtcCart",
        }
    }

    fn surface(self) -> UiSurfaceKind {
        match self {
            Self::Status => UiSurfaceKind::StatusPanel,
            Self::Bag => UiSurfaceKind::InventoryPanel,
            Self::Chest => UiSurfaceKind::StoreBoxPanel,
            Self::Skills => UiSurfaceKind::SkillsPanel,
            Self::Quest => UiSurfaceKind::QuestPanel,
            Self::Team => UiSurfaceKind::TeamPanel,
            Self::Rank => UiSurfaceKind::RankPanel,
            Self::AutoSettings => UiSurfaceKind::AutoSettingsPanel,
            Self::DaTau => UiSurfaceKind::DaTauPanel,
            Self::Enchase => UiSurfaceKind::EnchasePanel,
            Self::Shop => UiSurfaceKind::ShopModal,
            Self::Trade => UiSurfaceKind::TradePanel,
            Self::Ktc => UiSurfaceKind::KtcPanel,
            Self::KtcCart => UiSurfaceKind::KtcCart,
        }
    }

    pub fn size(self) -> Vec2 {
        match self {
            Self::Status => Vec2::new(STATUS_W, STATUS_H) * SCALE,
            Self::Bag => Vec2::new(INV_PANEL_W, INV_PANEL_H),
            Self::Chest => Vec2::new(STOREBOX_PANEL_W, STOREBOX_PANEL_H),
            Self::Skills => Vec2::new(SKILLS_PANEL_W, SKILLS_PANEL_H),
            Self::Quest => quest_ui::WINDOW_SIZE,
            Self::Team => Vec2::new(team_panel::PANEL_W, team_panel::PANEL_H) * team_panel::SCALE,
            Self::Rank => rank_ui::WINDOW_SIZE,
            Self::AutoSettings => p0_ui::AUTO_PANEL_SIZE,
            Self::DaTau => p0_ui::DATAU_PANEL_SIZE,
            Self::Enchase => Vec2::new(enchase_ui::WINDOW.w, enchase_ui::WINDOW.h) * SCALE,
            Self::Shop => Vec2::new(shop_layout::SHOP_W, shop_layout::SHOP_H) * SCALE,
            Self::Trade => Vec2::new(trade_ui::MAIN.2, trade_ui::MAIN.3) * SCALE,
            Self::Ktc => Vec2::new(ktc_ui::MAIN.2, ktc_ui::MAIN.3) * SCALE,
            Self::KtcCart => Vec2::new(ktc_ui::CART.2, ktc_ui::CART.3) * SCALE,
        }
    }

    /// The place of a window that the player did not move.
    fn docked(self, m: &UiLayoutMetrics) -> Vec2 {
        let right = match self {
            Self::Status | Self::Chest | Self::Quest | Self::AutoSettings => {
                return Vec2::new(m.left_dock_left, m.left_dock_top);
            }
            Self::Team | Self::Rank => {
                let sz = self.size();
                return Vec2::new(
                    ((m.win_w - sz.x) * 0.5).floor().max(0.0),
                    ((m.win_h - sz.y) * 0.5).floor().max(0.0),
                );
            }
            Self::DaTau => {
                let spare_x = ((m.win_w - crate::ui::W) * 0.5).max(0.0);
                let spare_y = ((m.win_h - crate::ui::H) * 0.5).max(0.0);
                return Vec2::new((200.0 + spare_x).floor(), (150.0 + spare_y).floor());
            }
            Self::Shop => return Vec2::new(shop_layout::SHOP_LEFT, shop_layout::SHOP_TOP) * SCALE,
            Self::Trade => return Vec2::new(trade_ui::MAIN.0, trade_ui::MAIN.1) * SCALE,
            Self::Ktc => return Vec2::new(ktc_ui::MAIN.0, ktc_ui::MAIN.1) * SCALE,
            Self::KtcCart => return Vec2::new(ktc_ui::CART.0, ktc_ui::CART.1) * SCALE,
            // The place of the ini, but never under the bag.
            Self::Enchase => {
                let room = m.win_w - m.right_dock_right - INV_PANEL_W - self.size().x;
                let at = Vec2::new(enchase_ui::WINDOW.x, enchase_ui::WINDOW.y) * SCALE;
                return Vec2::new(at.x.min(room).max(0.0), at.y);
            }
            Self::Bag | Self::Skills => m.right_dock_right,
        };
        Vec2::new(m.win_w - right - self.size().x, m.right_dock_top)
    }

    /// No child window (grid, slot, text, button, tab) is at this point of the window, so a press
    /// there reaches the window itself.
    fn is_bare_at(self, p_logical: Vec2, rank_layout: Option<&RankLayout>) -> bool {
        match self {
            Self::Quest => return quest_ui::is_bare_at(p_logical),
            Self::Team => return team_panel::is_bare_at(p_logical),
            Self::Rank => {
                return rank_layout.is_some_and(|l| l.is_bare_at(p_logical));
            }
            Self::AutoSettings => return p0_ui::auto_is_bare_at(p_logical),
            Self::DaTau => return p0_ui::datau_is_bare_at(p_logical),
            _ => {}
        }
        let p = p_logical / SCALE;
        let inside = |(l, t, w, h): Rect4| p.x >= l && p.x < l + w && p.y >= t && p.y < t + h;
        let on_btn = |s: BtnSpec| inside((s.left, s.top, s.w, s.h));
        let on_grid = || inside((GRID_LEFT, GRID_TOP, GRID_W, GRID_ROWS as f32 * CELL));
        let on_child = match self {
            Self::Enchase => !enchase_ui::is_bare_at(p),
            Self::Trade => !trade_ui::is_bare_at(p),
            Self::Ktc => !ktc_ui::is_bare_at(p),
            Self::KtcCart => !ktc_ui::is_cart_bare_at(p),
            Self::Shop => on_grid() || ShopBtn::ALL.into_iter().any(|b| on_btn(b.spec())),
            Self::Status => {
                inside(FACE_RECT)
                    || FIELDS.into_iter().any(|f| inside(field_spec(f).rect))
                    || (0..SLOT_COUNT).any(|i| inside(slot_rect(i)))
                    || StatusBtn::ALL.into_iter().any(|b| on_btn(b.spec()))
            }
            Self::Bag => {
                on_grid()
                    || inside(bag_layout::MONEY_RECT)
                    || inside(bag_layout::GOLD_RECT)
                    || BagBtn::ALL.into_iter().any(|b| on_btn(b.spec()))
                    || (0..TAB_COUNT).any(|i| inside(tab_rect(i)))
            }
            Self::Chest => {
                on_grid()
                    || inside(store_box_layout::MONEY_RECT)
                    || inside(store_box_layout::PAGE_RECT)
                    || BoxBtn::CHEST.into_iter().any(|b| on_btn(b.spec()))
            }
            Self::Skills => {
                inside(skill_layout::POINTS_RECT)
                    || SkillBtn::ALL.into_iter().any(|b| on_btn(b.spec()))
                    || (0..skill_layout::CELLS).any(|i| inside(skill_layout::cell_rect(i)) || inside(skill_layout::plus_rect(i)))
            }
            Self::Quest | Self::Team | Self::Rank | Self::AutoSettings | Self::DaTau => unreachable!(),
        };
        !on_child
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SavedChatLayout {
    pub moved: Option<Vec2>,
    pub height: Option<f32>,
}

pub fn parse_saved_layout(text: &str) -> ([Option<Vec2>; MovableWindow::COUNT], SavedChatLayout) {
    let sections = parse_ini(text);
    let mut moved = [None; MovableWindow::COUNT];
    if let Some(sec) = sections.iter().find(|s| s.name == "Windows") {
        for w in MovableWindow::ALL {
            let Some(raw) = sec.str(w.config_key()) else { continue };
            let Some((xs, ys)) = raw.split_once(',') else { continue };
            if let (Ok(x), Ok(y)) = (xs.trim().parse::<f32>(), ys.trim().parse::<f32>()) {
                if x.is_finite() && y.is_finite() {
                    moved[w as usize] = Some(Vec2::new(x, y));
                }
            }
        }
    }
    let mut chat = SavedChatLayout::default();
    if let Some(sec) = sections.iter().find(|s| s.name == "Chat") {
        let num = |k: &str| sec.str(k)?.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        if let (Some(x), Some(y)) = (num("MovedX"), num("MovedY")) {
            chat.moved = Some(Vec2::new(x, y));
        }
        chat.height = num("Height");
    }
    (moved, chat)
}

pub fn format_saved_layout(
    moved: &[Option<Vec2>; MovableWindow::COUNT],
    chat_moved: Vec2,
    chat_height: f32,
) -> String {
    let mut out = String::from("[Windows]\n");
    for w in MovableWindow::ALL {
        if let Some(at) = moved[w as usize] {
            if at.x.is_finite() && at.y.is_finite() {
                out.push_str(&format!("{}={},{}\n", w.config_key(), at.x.round(), at.y.round()));
            }
        }
    }
    out.push_str("\n[Chat]\n");
    if chat_moved.x.is_finite() && chat_moved.y.is_finite() {
        out.push_str(&format!("MovedX={}\nMovedY={}\n", chat_moved.x.round(), chat_moved.y.round()));
    }
    if chat_height.is_finite() {
        out.push_str(&format!("Height={}\n", chat_height.round()));
    }
    out
}

pub fn load_saved_layout() -> (MovedWindows, SavedChatLayout) {
    let text = crate::options::config_file(WINDOWS_INI)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    let (moved, chat) = parse_saved_layout(&text);
    (
        MovedWindows {
            moved,
            persist: true,
            ..Default::default()
        },
        chat,
    )
}

#[derive(Resource)]
pub struct MovedWindows {
    /// Top left corner of each window that the player moved, by `MovableWindow`.
    moved: [Option<Vec2>; MovableWindow::COUNT],
    open: [bool; MovableWindow::COUNT],
    /// The held window and the point of it under the mouse.
    held: Option<(MovableWindow, Vec2)>,
    /// The windows from the back to the front.
    order: [MovableWindow; MovableWindow::COUNT],
    /// Enabled only for the live app via [`load_saved_layout`] so unit tests never touch disk.
    persist: bool,
}

impl Default for MovedWindows {
    fn default() -> Self {
        Self {
            moved: [None; MovableWindow::COUNT],
            open: [false; MovableWindow::COUNT],
            held: None,
            order: MovableWindow::ALL,
            persist: false,
        }
    }
}

impl MovedWindows {
    pub fn is_dragging(&self) -> bool {
        self.held.is_some()
    }

    /// Top left corner of a window.
    pub fn place(&self, w: MovableWindow, m: &UiLayoutMetrics) -> Vec2 {
        let kept = Vec2::splat(KEPT_ON_SCREEN);
        let on_screen = |at: Vec2| at.clamp(kept - w.size(), Vec2::new(m.win_w, m.win_h) - kept);
        self.moved[w as usize].map_or_else(|| w.docked(m), on_screen)
    }

    /// `KWndWindow::BringToTop`.
    fn bring_to_front(&mut self, w: MovableWindow) {
        self.order.sort_by_key(|o| *o == w);
    }

    /// An open window rises to the front; closing keeps its moved position for the next open.
    fn set_open(&mut self, w: MovableWindow, open: bool) {
        if open && !self.open[w as usize] {
            self.bring_to_front(w);
        }
        if !open {
            self.held = self.held.filter(|(held, _)| *held != w);
            self.order.sort_by_key(|o| *o != w);
        }
        self.open[w as usize] = open;
    }

    fn layer(&self, w: MovableWindow) -> i32 {
        self.order.iter().position(|o| *o == w).map_or(UiLayer::DOCK_LEFT, |i| UiLayer::DOCK_LEFT + i as i32)
    }

    pub fn save_layout(&self, chat_moved: Vec2, chat_height: f32) {
        if !self.persist {
            return;
        }
        let Some(path) = crate::options::config_file(WINDOWS_INI) else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let content = format_saved_layout(&self.moved, chat_moved, chat_height);
        if let Err(e) = std::fs::write(&path, content) {
            warn!("could not save window layout: {e}");
        }
    }
}

#[derive(SystemParam)]
pub struct DragWindowsState<'w> {
    ui_state: Res<'w, InGameUiState>,
    p0: Res<'w, P0State>,
    inv: Res<'w, InventoryState>,
    shop: Res<'w, ShopState>,
    quest: Res<'w, QuestJournalState>,
    team: Res<'w, TeamState>,
    rank: Res<'w, RankState>,
    chat: Res<'w, ChatState>,
    rank_layout: Option<Res<'w, RankLayout>>,
}

/// Runs before the other mouse systems, so that the release of a held window clicks nothing.
pub fn drag_windows(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    state: DragWindowsState,
    layout: Res<UiLayoutMetrics>,
    mut pointer: ResMut<UiPointerState>,
    mut windows: ResMut<MovedWindows>,
) {
    // Kỳ Trân Các opens the bag and then goes over it (`0x45ccb0`). `enforce_window_exclusivity`
    // opens the bag only later in this frame.
    let ktc_opens = state.shop.ktc_open() && !windows.open[MovableWindow::Ktc as usize];
    for w in MovableWindow::ALL {
        let open = match w {
            MovableWindow::Status => state.ui_state.status_open,
            MovableWindow::Bag => state.ui_state.inventory_open || ktc_opens,
            MovableWindow::Chest => state.p0.box_open,
            MovableWindow::Skills => state.ui_state.skills_open,
            MovableWindow::Quest => state.quest.open,
            MovableWindow::Team => state.team.panel_open,
            MovableWindow::Rank => state.rank.open,
            MovableWindow::AutoSettings => state.p0.auto.settings_open,
            MovableWindow::DaTau => state.p0.datau.open,
            MovableWindow::Enchase => state.p0.enchase.open,
            MovableWindow::Shop => state.shop.open && !state.shop.ktc_open(),
            MovableWindow::Trade => state.p0.trade.open,
            MovableWindow::Ktc => state.shop.ktc_open(),
            MovableWindow::KtcCart => state.shop.ktc_open() && state.p0.ktc.cart_open,
        };
        // The chest comes after the bag that it opens, so it is over it.
        windows.set_open(w, f.in_game && open);
    }
    // `WND_M_CAPTURECHANGED`: a window that takes the whole mouse ends the move.
    if pointer.active_modal.is_some() {
        windows.held = None;
    }

    let pressed = mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    let under = MovableWindow::ALL.into_iter().find(|w| pointer.allows(w.surface()));
    if let Some(w) = under.filter(|_| pressed) {
        if state.inv.held.is_none() {
            windows.bring_to_front(w);
        }
        if let Some(p) = pointer.cursor_logical.filter(|_| mouse.just_pressed(MouseButton::Left)) {
            let grab = p - windows.place(w, &layout);
            windows.held = w.is_bare_at(grab, state.rank_layout.as_deref()).then_some((w, grab));
        }
    }

    let Some((w, grab)) = windows.held else { return };
    if let Some(to) = pointer.cursor_logical.map(|p| p - grab).filter(|to| *to != windows.place(w, &layout)) {
        windows.moved[w as usize] = Some(to);
    }
    if !mouse.pressed(MouseButton::Left) {
        windows.held = None;
        pointer.consume_left();
        windows.save_layout(state.chat.moved(), state.chat.height());
    }
}

#[allow(clippy::type_complexity)]
pub fn place_windows(
    windows: Res<MovedWindows>,
    layout: Res<UiLayoutMetrics>,
    mut roots: Query<
        (&mut Node, &mut GlobalZIndex, &mut UiSurface),
        Or<(
            With<StatusPanel>,
            With<InventoryPanel>,
            With<StoreBoxPanelRoot>,
            With<SkillsPanel>,
            With<QuestPanel>,
            With<TeamPanelRoot>,
            With<RankPanel>,
            With<AutoSettingsPanelRoot>,
            With<DaTauPanelRoot>,
            With<EnchaseRoot>,
            With<ShopOverlay>,
            With<TradeRoot>,
            With<KtcRoot>,
            With<KtcCartRoot>,
        )>,
    >,
) {
    for (mut node, mut z, mut surface) in &mut roots {
        let Some(w) = MovableWindow::ALL.into_iter().find(|w| w.surface() == surface.kind) else { continue };
        let at = windows.place(w, &layout);
        node.right = Val::Auto;
        node.left = Val::Px(at.x);
        node.top = Val::Px(at.y);
        let layer = windows.layer(w);
        z.set_if_neq(GlobalZIndex(layer));
        surface.layer = layer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE: Vec2 = Vec2::new(100.0, 26.0);

    struct Client {
        world: World,
        schedule: Schedule,
    }

    impl Client {
        /// All the windows are open in a 1280x720 window, but not Kỳ Trân Các: it takes the
        /// place of the shop.
        fn new() -> Self {
            let mut world = World::new();
            world.insert_resource(Form { in_game: true, ..Default::default() });
            world.init_resource::<ButtonInput<MouseButton>>();
            world.insert_resource(InGameUiState { inventory_open: true, status_open: true, skills_open: true, ..Default::default() });
            let mut p0 = P0State { box_open: true, ..Default::default() };
            p0.auto.settings_open = true;
            p0.datau.open = true;
            p0.enchase.show();
            p0.trade.open = true;
            world.insert_resource(p0);
            world.insert_resource(QuestJournalState { open: true, ..Default::default() });
            let mut team = TeamState::default();
            team.panel_open = true;
            world.insert_resource(team);
            let mut rank = RankState::default();
            rank.open = true;
            world.insert_resource(rank);
            world.init_resource::<ChatState>();
            world.init_resource::<InventoryState>();
            world.insert_resource(ShopState { open: true, shop_id: 1, ..Default::default() });
            world.insert_resource(crate::ui_manager::compute_layout(1280.0, 720.0, true, false, true));
            world.init_resource::<UiPointerState>();
            world.init_resource::<MovedWindows>();
            let mut schedule = Schedule::default();
            schedule.add_systems(drag_windows);
            Self { world, schedule }
        }

        /// `w` is one of the open windows.
        fn with(w: MovableWindow) -> Self {
            let mut c = Self::new();
            if matches!(w, MovableWindow::Ktc | MovableWindow::KtcCart) {
                c.world.resource_mut::<ShopState>().shop_id = 0;
                c.world.resource_mut::<P0State>().ktc.cart_open = true;
            }
            c
        }

        fn place(&self, w: MovableWindow) -> Vec2 {
            self.world.resource::<MovedWindows>().place(w, self.world.resource())
        }

        fn frame(&mut self, at: Vec2, top: MovableWindow) -> bool {
            let mut pointer = self.world.resource_mut::<UiPointerState>();
            pointer.cursor_logical = Some(at);
            pointer.top_surface = Some(top.surface());
            pointer.left_consumed = false;
            self.schedule.run(&mut self.world);
            self.world.resource_mut::<ButtonInput<MouseButton>>().clear();
            self.world.resource::<UiPointerState>().left_consumed
        }

        /// Presses at `from` of the window and lets go `by` further. Returns whether the
        /// release was taken from the other systems.
        fn drag(&mut self, w: MovableWindow, from: Vec2, by: Vec2) -> bool {
            let at = self.place(w) + from;
            self.world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            self.frame(at, w);
            self.frame(at + by, w);
            self.world.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
            self.frame(at + by, w)
        }
    }

    #[test]
    fn a_window_follows_the_mouse_and_the_others_stay() {
        for w in MovableWindow::ALL {
            if w == MovableWindow::Rank {
                // Rank bare-area check uses RankLayout (tested separately when client data is loaded).
                continue;
            }
            let mut c = Client::with(w);
            let others = MovableWindow::ALL.map(|o| (o, c.place(o))).into_iter().filter(|(o, _)| *o != w).collect::<Vec<_>>();
            let (start, by) = (c.place(w), Vec2::new(-200.0, 50.0));
            let grab = if matches!(w, MovableWindow::Quest | MovableWindow::Team | MovableWindow::AutoSettings | MovableWindow::DaTau) {
                Vec2::new(60.0, 12.0)
            } else {
                TITLE
            };
            assert!(c.drag(w, grab, by), "{w:?}: the release clicks nothing");
            assert!(c.place(w).abs_diff_eq(start + by, 0.01), "{w:?}");
            assert!(others.iter().all(|(o, at)| c.place(*o) == *at), "{w:?}");
            c.frame(Vec2::new(5.0, 5.0), w);
            assert!(c.place(w).abs_diff_eq(start + by, 0.01), "{w:?} stays where it was let go");
            let m = c.world.resource::<MovedWindows>();
            assert!(others.iter().all(|(o, _)| m.layer(w) > m.layer(*o)), "{w:?} is on top");
        }
    }

    #[test]
    fn a_press_on_a_child_of_the_window_does_not_hold_the_window() {
        let mid = |(l, t, w, h): Rect4| Vec2::new(l + w / 2.0, t + h / 2.0) * SCALE;
        let btn = |s: BtnSpec| mid((s.left, s.top, s.w, s.h));
        let cell = mid(bag_layout::cell_rect(2, 3));
        let bag = [cell, mid(tab_rect(4)), btn(BagBtn::Close.spec()), mid(bag_layout::MONEY_RECT)];
        let chest = [cell, btn(BoxBtn::NextPage.spec()), btn(BoxBtn::Close.spec()), mid(store_box_layout::PAGE_RECT)];
        let name = mid(field_spec(FIELDS[0]).rect);
        let status = [mid(slot_rect(2)), btn(StatusBtn::Close.spec()), name, mid(FACE_RECT)];
        let skills = [
            mid(skill_layout::cell_rect(24)),
            mid(skill_layout::plus_rect(0)),
            btn(SkillBtn::Page(1).spec()),
            btn(SkillBtn::Close.spec()),
        ];
        let windows = [
            (MovableWindow::Status, status),
            (MovableWindow::Bag, bag),
            (MovableWindow::Chest, chest),
            (MovableWindow::Skills, skills),
            (MovableWindow::Enchase, [(60.0, 34.0), (60.0, 285.0), (200.0, 285.0), (120.0, 150.0)].map(|(x, y)| Vec2::new(x, y) * SCALE)),
            (MovableWindow::Shop, [cell, btn(ShopBtn::Buy.spec()), btn(ShopBtn::NextPage.spec()), btn(ShopBtn::Close.spec())]),
            (MovableWindow::Ktc, [(40.0, 60.0), (370.0, 88.0), (100.0, 150.0), (300.0, 510.0)].map(|(x, y)| Vec2::new(x, y) * SCALE)),
            (MovableWindow::KtcCart, [(300.0, 90.0), (165.0, 90.0), (100.0, 250.0), (270.0, 450.0)].map(|(x, y)| Vec2::new(x, y) * SCALE)),
            (MovableWindow::Trade, [(100.0, 60.0), (100.0, 330.0), (300.0, 100.0), (300.0, 355.0)].map(|(x, y)| Vec2::new(x, y) * SCALE)),
        ];
        for (w, points) in windows {
            for p in points {
                let mut c = Client::with(w);
                let start = c.place(w);
                assert!(!c.drag(w, p, Vec2::splat(30.0)), "{w:?} {p}: the click is left to the window");
                assert_eq!(c.place(w), start, "{w:?} {p}");
            }
        }
    }

    #[test]
    fn a_closed_window_keeps_its_moved_place() {
        let mut c = Client::new();
        let moved_wins = [MovableWindow::Chest, MovableWindow::Skills, MovableWindow::Quest];
        let start = moved_wins.map(|w| c.place(w));
        for w in moved_wins {
            let grab = if w == MovableWindow::Quest { Vec2::new(60.0, 12.0) } else { TITLE };
            c.drag(w, grab, Vec2::new(120.0, 30.0));
        }
        let after_drag = moved_wins.map(|w| c.place(w));
        assert_ne!(after_drag, start);

        c.world.resource_mut::<P0State>().box_open = false;
        c.world.resource_mut::<InGameUiState>().skills_open = false;
        c.world.resource_mut::<QuestJournalState>().open = false;
        c.frame(Vec2::ZERO, MovableWindow::Bag);

        c.world.resource_mut::<P0State>().box_open = true;
        c.world.resource_mut::<InGameUiState>().skills_open = true;
        c.world.resource_mut::<QuestJournalState>().open = true;
        c.frame(Vec2::ZERO, MovableWindow::Bag);

        assert_eq!(moved_wins.map(|w| c.place(w)), after_drag);
    }

    #[test]
    fn saved_layout_round_trips_skips_bad_lines_and_clamps_on_small_screen() {
        let mut moved = [None; MovableWindow::COUNT];
        for (i, w) in MovableWindow::ALL.into_iter().enumerate() {
            moved[w as usize] = Some(Vec2::new(50.0 + i as f32 * 10.0, 60.0 + i as f32 * 5.0));
        }
        let raw = format_saved_layout(&moved, Vec2::new(18.0, -40.0), 182.0);
        let (parsed, chat) = parse_saved_layout(&raw);
        assert_eq!(parsed, moved);
        assert_eq!(chat.moved, Some(Vec2::new(18.0, -40.0)));
        assert_eq!(chat.height, Some(182.0));

        let corrupted = "[Windows]\nBag=oops\nChest=NaN,10\nQuest=120,45\n[Chat]\nMovedX=bad\nMovedY=5\nHeight=inf\n";
        let (parsed_bad, chat_bad) = parse_saved_layout(corrupted);
        assert_eq!(parsed_bad[MovableWindow::Bag as usize], None);
        assert_eq!(parsed_bad[MovableWindow::Chest as usize], None);
        assert_eq!(parsed_bad[MovableWindow::Quest as usize], Some(Vec2::new(120.0, 45.0)));
        assert_eq!(chat_bad, SavedChatLayout::default());

        // Clamping when shrinking resolution keeps KEPT_ON_SCREEN visible.
        let mw = MovedWindows {
            moved: {
                let mut m = [None; MovableWindow::COUNT];
                m[MovableWindow::Bag as usize] = Some(Vec2::new(2000.0, 1500.0));
                m
            },
            ..Default::default()
        };
        let small = crate::ui_manager::compute_layout(800.0, 600.0, true, false, false);
        assert_eq!(mw.place(MovableWindow::Bag, &small), Vec2::new(760.0, 560.0));
    }

    #[test]
    fn a_window_opens_over_the_open_ones() {
        let mut c = Client::new();
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        let layer_of = |c: &Client, w: MovableWindow| c.world.resource::<MovedWindows>().layer(w);
        assert!(layer_of(&c, MovableWindow::Chest) > layer_of(&c, MovableWindow::Bag), "the chest is over the bag that it opens");
        assert!(MovableWindow::ALL.into_iter().all(|w| layer_of(&c, w) <= UiLayer::DOCK_FRONT));
        c.world.resource_mut::<InGameUiState>().status_open = false;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        c.world.resource_mut::<InGameUiState>().status_open = true;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        assert_eq!(layer_of(&c, MovableWindow::Status), UiLayer::DOCK_FRONT);
    }

    #[test]
    fn ktc_opens_over_the_bag_that_it_opens() {
        let mut c = Client::new();
        c.world.resource_mut::<InGameUiState>().inventory_open = false;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        c.world.resource_mut::<ShopState>().shop_id = 0;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        c.world.resource_mut::<InGameUiState>().inventory_open = true;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        let m = c.world.resource::<MovedWindows>();
        assert!(m.layer(MovableWindow::Ktc) > m.layer(MovableWindow::Bag));
    }

    #[test]
    fn a_modal_window_ends_the_move() {
        let mut c = Client::new();
        let at = c.place(MovableWindow::Bag) + TITLE;
        c.world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        c.frame(at, MovableWindow::Bag);
        c.world.resource_mut::<UiPointerState>().active_modal = Some(UiSurfaceKind::DialogModal);
        let start = c.place(MovableWindow::Bag);
        c.frame(at + 80.0, MovableWindow::Bag);
        assert_eq!(c.place(MovableWindow::Bag), start);
    }

    #[test]
    fn a_part_of_a_moved_window_stays_on_a_smaller_screen() {
        let mut c = Client::new();
        c.drag(MovableWindow::Bag, TITLE, Vec2::new(150.0, 500.0));
        c.world.insert_resource(crate::ui_manager::compute_layout(800.0, 600.0, true, false, true));
        assert_eq!(c.place(MovableWindow::Bag), Vec2::new(760.0, 546.0));
    }
}
