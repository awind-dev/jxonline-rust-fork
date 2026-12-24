//! Moving the bag, the chest, the skills, the equipment, the khảm nạm window, the shop, the trade window, Kỳ Trân Các and its purchase box with the mouse (`Moveable=1`, `KWndWindow::OnLBtnDown` and
//! `OnMoveWnd`). A press on a bare part of the window holds it, the last pressed window is on
//! top, and a closed window goes back to its own place (`KWndShowAnimate::Hide`).

use bevy::prelude::*;

use crate::bag_layout::{self, tab_rect, BagBtn, BtnSpec, GRID_LEFT, GRID_ROWS, GRID_TOP, GRID_W, CELL, SCALE, TAB_COUNT};
use crate::hud_ui::{InGameUiState, StatusPanel};
use crate::inv_ui::{InventoryPanel, InventoryState};
use crate::p0_ui::P0State;
use crate::status_ui::{field_spec, slot_rect, StatusBtn, FACE_RECT, FIELDS, SLOT_COUNT, STATUS_H, STATUS_W};
use crate::skill_layout::{self, SkillBtn};
use crate::skill_ui::SkillsPanel;
use crate::jx_features::{ShopOverlay, ShopState};
use crate::shop_layout::{self, ShopBtn};
use crate::store_box_layout::{self, BoxBtn, Rect4};
use crate::store_box_ui::StoreBoxPanelRoot;
use crate::enchase_ui::{self, EnchaseRoot};
use crate::trade_ui::{self, TradeRoot};
use crate::ktc_ui::{self, KtcCartRoot, KtcRoot};
use crate::ui_manager::{
    UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind, INV_PANEL_H, INV_PANEL_W, SKILLS_PANEL_H,
    SKILLS_PANEL_W, STOREBOX_PANEL_H, STOREBOX_PANEL_W,
};
use crate::Form;

/// This much of a window stays on the screen, so that a smaller game window cannot lose it.
const KEPT_ON_SCREEN: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovableWindow {
    Status,
    Bag,
    Chest,
    Skills,
    Enchase,
    Shop,
    Trade,
    Ktc,
    KtcCart,
}

impl MovableWindow {
    const COUNT: usize = 9;
    const ALL: [Self; Self::COUNT] = [
        Self::Status,
        Self::Bag,
        Self::Chest,
        Self::Skills,
        Self::Enchase,
        Self::Shop,
        Self::Trade,
        Self::Ktc,
        Self::KtcCart,
    ];

    fn surface(self) -> UiSurfaceKind {
        match self {
            Self::Status => UiSurfaceKind::StatusPanel,
            Self::Bag => UiSurfaceKind::InventoryPanel,
            Self::Chest => UiSurfaceKind::StoreBoxPanel,
            Self::Skills => UiSurfaceKind::SkillsPanel,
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
            Self::Status => return Vec2::new(m.left_dock_left, m.left_dock_top),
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
            Self::Chest => m.storebox_right,
        };
        Vec2::new(m.win_w - right - self.size().x, m.right_dock_top)
    }

    /// No child window (grid, slot, text, button, tab) is at this point of the window, so a press
    /// there reaches the window itself.
    fn is_bare_at(self, p: Vec2) -> bool {
        let p = p / SCALE;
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
        };
        !on_child
    }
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
}

impl Default for MovedWindows {
    fn default() -> Self {
        Self { moved: [None; MovableWindow::COUNT], open: [false; MovableWindow::COUNT], held: None, order: MovableWindow::ALL }
    }
}

impl MovedWindows {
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

    /// An open window is over the closed ones; closing one puts it back in its own place.
    fn set_open(&mut self, w: MovableWindow, open: bool) {
        if open && !self.open[w as usize] {
            self.bring_to_front(w);
        }
        if !open {
            self.moved[w as usize] = None;
            self.held = self.held.filter(|(held, _)| *held != w);
            self.order.sort_by_key(|o| *o != w);
        }
        self.open[w as usize] = open;
    }

    fn layer(&self, w: MovableWindow) -> i32 {
        self.order.iter().position(|o| *o == w).map_or(UiLayer::DOCK_LEFT, |i| UiLayer::DOCK_LEFT + i as i32)
    }
}

/// Runs before the other mouse systems, so that the release of a held window clicks nothing.
#[allow(clippy::too_many_arguments)]
pub fn drag_windows(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    ui_state: Res<InGameUiState>,
    p0: Res<P0State>,
    inv: Res<InventoryState>,
    shop: Res<ShopState>,
    layout: Res<UiLayoutMetrics>,
    mut pointer: ResMut<UiPointerState>,
    mut windows: ResMut<MovedWindows>,
) {
    // Kỳ Trân Các opens the bag and then goes over it (`0x45ccb0`). `enforce_window_exclusivity`
    // opens the bag only later in this frame.
    let ktc_opens = shop.ktc_open() && !windows.open[MovableWindow::Ktc as usize];
    for w in MovableWindow::ALL {
        let open = match w {
            MovableWindow::Status => ui_state.status_open,
            MovableWindow::Bag => ui_state.inventory_open || ktc_opens,
            MovableWindow::Chest => p0.box_open,
            MovableWindow::Skills => ui_state.skills_open,
            MovableWindow::Enchase => p0.enchase.open,
            MovableWindow::Shop => shop.open && !shop.ktc_open(),
            MovableWindow::Trade => p0.trade.open,
            MovableWindow::Ktc => shop.ktc_open(),
            MovableWindow::KtcCart => shop.ktc_open() && p0.ktc.cart_open,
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
        if inv.held.is_none() {
            windows.bring_to_front(w);
        }
        if let Some(p) = pointer.cursor_logical.filter(|_| mouse.just_pressed(MouseButton::Left)) {
            let grab = p - windows.place(w, &layout);
            windows.held = w.is_bare_at(grab).then_some((w, grab));
        }
    }

    let Some((w, grab)) = windows.held else { return };
    if let Some(to) = pointer.cursor_logical.map(|p| p - grab).filter(|to| *to != windows.place(w, &layout)) {
        windows.moved[w as usize] = Some(to);
    }
    if !mouse.pressed(MouseButton::Left) {
        windows.held = None;
        pointer.consume_left();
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
            p0.enchase.show();
            p0.trade.open = true;
            world.insert_resource(p0);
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
            let mut c = Client::with(w);
            let others = MovableWindow::ALL.map(|o| (o, c.place(o))).into_iter().filter(|(o, _)| *o != w).collect::<Vec<_>>();
            let (start, by) = (c.place(w), Vec2::new(-200.0, 50.0));
            assert!(c.drag(w, TITLE, by), "{w:?}: the release clicks nothing");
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
    fn a_closed_window_goes_back_to_its_place() {
        let mut c = Client::new();
        let closed = [MovableWindow::Chest, MovableWindow::Skills];
        let start = closed.map(|w| c.place(w));
        for w in closed {
            c.drag(w, TITLE, Vec2::new(-90.0, 20.0));
        }
        assert!(closed.map(|w| c.place(w)) != start);
        c.world.resource_mut::<P0State>().box_open = false;
        c.world.resource_mut::<InGameUiState>().skills_open = false;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        c.world.resource_mut::<P0State>().box_open = true;
        c.world.resource_mut::<InGameUiState>().skills_open = true;
        assert_eq!(closed.map(|w| c.place(w)), start);
    }

    #[test]
    fn a_window_opens_over_the_open_ones() {
        let mut c = Client::new();
        let layers = |c: &Client| MovableWindow::ALL.map(|w| c.world.resource::<MovedWindows>().layer(w));
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        assert_eq!(layers(&c), [27, 28, 29, 30, 31, 32, 33, 26, 25], "the chest is over the bag that it opens");
        c.world.resource_mut::<InGameUiState>().status_open = false;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        c.world.resource_mut::<InGameUiState>().status_open = true;
        c.frame(Vec2::ZERO, MovableWindow::Bag);
        assert_eq!(layers(&c), [33, 27, 28, 29, 30, 31, 32, 26, 25]);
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
