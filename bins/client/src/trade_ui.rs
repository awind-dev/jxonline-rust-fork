//! Trade window ("Giao dịch", `KUiTrade`) from the VLOFFLINE `UiTrade.ini`. Values are in
//! original pixels (800x600 UI); the window scales them by `bag_layout::SCALE`. It is spawned
//! once, hidden, and follows [`TradeState`] every frame.

use std::collections::HashMap;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bag_layout::{btn_frame, money_text, tab_colors, BtnSpec, CELL, SCALE, TAB_COUNT, TAB_FONT, TAB_TEXT_RGB};
use crate::bitmap_font::BitmapText;
use crate::files::Files;
use crate::hud_ui::{PlayerStats, UiBlocker};
use crate::inv_ui::{
    item_grid_pos, place_item_tile, rgb, spawn_ini_text, spawn_item_grid_at, stack_text, sync_item_icon, ClientItem,
    HeldItem, HeldOrigin, InventoryState, BAG_GRID_H, BAG_GRID_W,
};
use crate::item_face::{item_back, item_glow, ItemFace};
use crate::item_hover::DropPreview;
use crate::p0_ui::{P0State, SplitPrompt};
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};
use crate::window_drag::{MovableWindow, MovedWindows};
use crate::{Form, Net};

type Rect4 = (f32, f32, f32, f32);
type Rgb = (u8, u8, u8);

/// `[Main]`. The art lives in `vltk_vi`, as other art has the names of the ini.
const MAIN_IMG: &str = r"\Spr\Ui3\vltk_vi\trade_panel.spr";
pub const MAIN: Rect4 = (186.0, 100.0, 428.0, 376.0);

const OTHER_NAME: Rect4 = (10.0, 39.0, 138.0, 14.0);
const OTHER_MONEY: Rect4 = (38.0, 166.0, 138.0, 14.0);
const MY_MONEY: Rect4 = (38.0, 323.0, 138.0, 14.0);
const BAG_MONEY: Rect4 = (279.0, 321.0, 138.0, 14.0);
/// `Color` and `BorderColor` of the names and the money.
const TEXT_FONT: f32 = 14.0;
const TEXT_RGB: Rgb = (218, 255, 165);
const TEXT_BORDER_RGB: Rgb = (23, 68, 0);
/// `[SelfMoney]`: `MaxLen=9`.
const MAX_MONEY: i32 = 999_999_999;

const INFO: Rect4 = (2.0, 181.0, 238.0, 14.0);
const INFO_FONT: f32 = 16.0;
/// `WaitTradeMsgColor`, `LockMsgColor` and `UnlockMsgColor` with their `BorderColor`.
const WAIT_RGB: (Rgb, Rgb) = ((218, 255, 165), (23, 68, 0));
const LOCK_RGB: (Rgb, Rgb) = ((255, 253, 122), (255, 0, 0));
const UNLOCK_RGB: (Rgb, Rgb) = ((125, 125, 125), (0, 0, 0));

/// The tabs of my bag: `KUiTrade::LoadScheme` (`0x45e5b0`) puts them 23 px over the box, 34 px apart.
const TAB_SIZE: (f32, f32) = (30.0, 22.0);
const TAB_PITCH: f32 = 34.0;
const TAB_RISE: f32 = 23.0;

/// Seconds between two steps of a held money button (one frame of the original game).
const MONEY_STEP: f32 = 1.0 / 18.0;

/// The three item boxes of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    /// `[OtherItemsBox]`
    Theirs,
    /// `[SelfItemsBox]`
    Mine,
    /// `[TakewithItemsBox]`: a page of my bag.
    Bag,
}

impl Grid {
    const ALL: [Self; 3] = [Self::Theirs, Self::Mine, Self::Bag];

    fn corner(self) -> (f32, f32) {
        match self {
            Self::Theirs => (9.0, 53.0),
            Self::Mine => (9.0, 210.0),
            Self::Bag => (250.0, 40.0),
        }
    }

    /// Columns and rows.
    fn cells(self) -> (usize, usize) {
        if self == Self::Bag { (BAG_GRID_W, BAG_GRID_H) } else { (8, 4) }
    }

    fn cell_at(self, p: Vec2) -> Option<(u8, u8)> {
        let ((l, t), (cols, rows)) = (self.corner(), self.cells());
        let (x, y) = (((p.x - l) / CELL).floor(), ((p.y - t) / CELL).floor());
        (x >= 0.0 && y >= 0.0 && x < cols as f32 && y < rows as f32).then_some((x as u8, y as u8))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeBtn {
    /// `[OkBtn]`, a check box.
    Lock,
    /// `[TradeBtn]`, a check box.
    Confirm,
    Cancel,
    AddMoney,
    ReduceMoney,
}

impl TradeBtn {
    const ALL: [Self; 5] = [Self::Lock, Self::Confirm, Self::Cancel, Self::AddMoney, Self::ReduceMoney];

    fn spec(self) -> BtnSpec {
        let b = |path, (left, top, w, h): Rect4, over| BtnSpec { path, left, top, w, h, up: 0, down: 1, over, disable: None };
        match self {
            Self::Lock => b(r"\Spr\Ui3\vltk_vi\trade_lock.spr", (7.0, 342.0, 137.0, 29.0), None),
            Self::Confirm => b(r"\Spr\Ui3\vltk_vi\trade_final.spr", (144.0, 342.0, 140.0, 29.0), None),
            Self::Cancel => b(r"\Spr\Ui3\vltk_vi\trade_cancel.spr", (284.0, 342.0, 137.0, 29.0), Some(2)),
            Self::AddMoney => b(r"\Spr\Ui3\vltk_vi\trade_add.spr", (179.0, 324.0, 12.0, 12.0), Some(2)),
            Self::ReduceMoney => b(r"\Spr\Ui3\vltk_vi\trade_sub.spr", (195.0, 324.0, 12.0, 12.0), Some(2)),
        }
    }

    fn rect(self) -> Rect4 {
        let s = self.spec();
        (s.left, s.top, s.w, s.h)
    }
}

fn tab_rect(i: u8) -> Rect4 {
    let (l, t) = Grid::Bag.corner();
    (l + i as f32 * TAB_PITCH, t - TAB_RISE, TAB_SIZE.0, TAB_SIZE.1)
}

/// The part of the window under the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hot {
    Btn(TradeBtn),
    Tab(u8),
    Cell(Grid, (u8, u8)),
    Money,
}

fn hot_at(p: Vec2) -> Option<Hot> {
    let inside = |(l, t, w, h): Rect4| p.x >= l && p.x < l + w && p.y >= t && p.y < t + h;
    let btn = || TradeBtn::ALL.into_iter().find(|b| inside(b.rect())).map(Hot::Btn);
    let tab = || (0..TAB_COUNT).find(|i| inside(tab_rect(*i))).map(Hot::Tab);
    let cell = || Grid::ALL.into_iter().find_map(|g| g.cell_at(p).map(|c| Hot::Cell(g, c)));
    btn().or_else(tab).or_else(cell).or_else(|| inside(MY_MONEY).then_some(Hot::Money))
}

/// The window itself is under this point (original pixels), and not a box, a button or a tab.
pub fn is_bare_at(p: Vec2) -> bool {
    hot_at(p).is_none()
}

/// What one player gives.
#[derive(Default, Debug)]
pub struct Offer {
    pub items: Vec<ClientItem>,
    cash: i32,
    locked: bool,
    confirmed: bool,
}

#[derive(Default, Debug)]
pub struct TradeState {
    pub open: bool,
    other: String,
    pub mine: Offer,
    theirs: Offer,
    /// The shown page of my bag.
    tab: u8,
    /// The money that I change now. The server gets it when I am ready.
    editing: Option<i32>,
    /// The held money button, and the time to its next step.
    step: Option<(TradeBtn, f32)>,
    /// A key of this frame went to the money.
    key_used: bool,
    hot: Option<Hot>,
}

impl TradeState {
    /// Applies a `trade_*` line of the server. Returns the line for the chat.
    pub fn handle_line(&mut self, parts: &[&str]) -> Option<String> {
        let num = |i: usize| parts.get(i).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
        let me = parts.get(1) == Some(&"me");
        let side = if me { &mut self.mine } else { &mut self.theirs };
        match *parts.first()? {
            "trade_open" => {
                let other = parts.get(2)?.replace('_', " ");
                *self = Self { open: true, other, ..Self::default() };
                return Some(format!("Mở giao dịch với [{}].", self.other));
            }
            "trade_item" => {
                let item = ClientItem::parse_fields(parts.get(2..)?)?;
                match side.items.iter_mut().find(|it| it.uid == item.uid) {
                    Some(it) => *it = item,
                    None => side.items.push(item),
                }
            }
            "trade_item_remove" => side.items.retain(|it| it.uid as i32 != num(2)),
            "trade_cash" => side.cash = num(2),
            "trade_locked" => {
                side.locked = num(2) == 1;
                if me && side.locked {
                    (self.editing, self.step) = (None, None);
                }
            }
            "trade_confirmed" => side.confirmed = num(2) == 1,
            "trade_result" => {
                let ok = parts.get(1) == Some(&"ok");
                return (!ok).then(|| format!("Giao dịch thất bại: {}", parts.get(2).copied().unwrap_or_default()));
            }
            "trade_closed" => {
                self.close();
                let text = match *parts.get(1)? {
                    "declined" => "Lời mời giao dịch bị từ chối.",
                    "cancelled" => "Giao dịch đã bị hủy.",
                    "timeout" => "Giao dịch đã hết thời gian.",
                    _ => return None,
                };
                return Some(text.into());
            }
            _ => {}
        }
        None
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// The keyboard writes the money.
    pub fn has_keyboard(&self) -> bool {
        self.open && (self.editing.is_some() || self.key_used)
    }

    /// Esc lets go of the changed money. Returns `false` when there is none.
    pub fn stop_editing(&mut self) -> bool {
        self.step = None;
        self.editing.take().is_some()
    }

    fn enabled(&self, btn: TradeBtn) -> bool {
        match btn {
            TradeBtn::Lock | TradeBtn::Cancel => true,
            TradeBtn::Confirm => self.mine.confirmed || (self.mine.locked && self.theirs.locked),
            TradeBtn::AddMoney | TradeBtn::ReduceMoney => !self.mine.locked,
        }
    }

    /// `KUiTrade::UpdateOperData` (`0x45f050`).
    fn info(&self) -> (&'static str, (Rgb, Rgb)) {
        if self.mine.confirmed {
            ("Chờ xác nhận", WAIT_RGB)
        } else if !self.theirs.locked {
            ("Chờ đối phương khóa giao dịch", UNLOCK_RGB)
        } else if self.theirs.confirmed {
            ("Đối phương đã xác nhận", LOCK_RGB)
        } else {
            ("Đối phương đã khóa giao dịch", LOCK_RGB)
        }
    }

    /// The items of a box with their number in `bag` or the offer.
    fn shown<'a>(&'a self, grid: Grid, bag: &'a [ClientItem]) -> Vec<(usize, &'a ClientItem)> {
        let (items, tab) = match grid {
            Grid::Theirs => (self.theirs.items.as_slice(), None),
            Grid::Mine => (self.mine.items.as_slice(), None),
            Grid::Bag => (bag, Some(self.tab)),
        };
        items.iter().enumerate().filter(|(_, it)| tab.is_none_or(|t| it.grid_tab == t)).collect()
    }

    fn item_at<'a>(&'a self, grid: Grid, (x, y): (u8, u8), bag: &'a [ClientItem]) -> Option<&'a ClientItem> {
        let (cols, rows) = grid.cells();
        self.shown(grid, bag).into_iter().map(|(i, it)| (item_grid_pos(it, i, cols, rows), it)).find_map(|((ix, iy), it)| {
            let (w, h) = it.dims();
            ((ix..ix + w).contains(&(x as usize)) && (iy..iy + h).contains(&(y as usize))).then_some(it)
        })
    }

    /// The item under the mouse.
    pub fn hovered_item<'a>(&'a self, bag: &'a [ClientItem]) -> Option<&'a ClientItem> {
        match self.hot? {
            Hot::Cell(grid, cell) => self.item_at(grid, cell, bag),
            _ => None,
        }
    }

    /// The place of the carried item in the box under the mouse.
    fn preview(&self, inv: &InventoryState, held: &ClientItem) -> Option<(Grid, DropPreview)> {
        let Some(Hot::Cell(grid, cell)) = self.hot else { return None };
        let origin = inv.held?.origin;
        let mut place = match (grid, origin) {
            (Grid::Bag, HeldOrigin::Bag) => DropPreview::new(held, (&inv.bag, TAB_COUNT), self.tab, cell, None),
            (Grid::Bag, _) => DropPreview::of_worn(held, &inv.bag, self.tab, cell),
            (Grid::Mine | Grid::Theirs, _) => DropPreview::in_room(held, &self.mine.items, cell, grid.cells()),
        };
        place.ok &= grid != Grid::Theirs && !self.mine.locked;
        Some((grid, place))
    }

    /// The command that puts the carried item down at the mouse.
    fn put_down(&self, inv: &InventoryState, held: &ClientItem) -> Option<String> {
        let (grid, place) = self.preview(inv, held).filter(|(_, p)| p.ok)?;
        let (uid, tab, (x, y)) = (held.uid, self.tab, place.place());
        Some(match (grid, inv.held?.origin) {
            (Grid::Bag, HeldOrigin::Bag) => format!("bag_move {uid} {tab} {x} {y}"),
            (Grid::Bag, _) => format!("trade_remove {uid} {tab} {x} {y}"),
            (_, HeldOrigin::Trade) => format!("trade_move {uid} {x} {y}"),
            _ => format!("trade_offer {uid} {} {x} {y}", held.count.max(1)),
        })
    }

    /// `KUiTrade::OnMoneyChanged` (`0x45e930`): one more or one less, up to the money in the bag.
    fn step_money(&mut self, btn: TradeBtn, max: i32) {
        let by = if btn == TradeBtn::AddMoney { 1 } else { -1 };
        self.editing = Some((self.editing.unwrap_or(self.mine.cash) + by).clamp(0, max));
    }

    /// Ends the change of the money. Returns the command for the server.
    fn commit_money(&mut self) -> Option<String> {
        let amount = self.editing.take()?;
        (amount != self.mine.cash).then(|| format!("trade_cash {amount}"))
    }
}

#[derive(Component)]
pub struct TradeRoot;

#[derive(Component)]
pub struct TradeCell(Grid, u8, u8);

/// Tile `k` of a box shows its item `k`.
#[derive(Component)]
pub struct TradeTile(Grid, usize);

#[derive(Component)]
pub struct TradeIcon(Grid, usize);

#[derive(Component, Clone, Copy)]
pub enum TradeText {
    Info,
    OtherName,
    OtherMoney,
    MyMoney,
    BagMoney,
    Count(Grid, usize),
}

#[derive(Component)]
pub struct TradeTab(u8);

#[derive(Component)]
pub struct TradeBtnArt {
    btn: TradeBtn,
    frames: Vec<Handle<Image>>,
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

/// The art has "Chờ xác nhận" painted in the bar of `[InfoText]`. The window writes there itself,
/// so the bar gets its own colour back.
fn clear_info_bar(image: &mut Image) {
    const BAR: (usize, usize, usize, usize) = (2, 182, 238, 12);
    let width = image.width() as usize;
    let Some(data) = image.data.as_mut() else { return };
    let at = |x: usize, y: usize| (y * width + x) * 4;
    let (l, t, w, h) = BAR;
    let from = at(l + w - 2, t + h / 2);
    let Some(colour) = data.get(from..from + 4).map(<[u8]>::to_vec) else { return };
    for y in t..t + h {
        for px in data[at(l, y)..at(l + w, y)].chunks_exact_mut(4) {
            px.copy_from_slice(&colour);
        }
    }
}

pub fn spawn_trade_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let art = crate::ui::load_spr_frame(files, images, MAIN_IMG, 0);
    if let Some(mut image) = art.as_ref().and_then(|h| images.get_mut(h)) {
        clear_info_bar(&mut image);
    }
    let mut root = commands.spawn((
        Node { display: Display::None, ..node_at((0.0, 0.0, MAIN.2, MAIN.3)) },
        art.map(ImageNode::new).unwrap_or_else(|| ImageNode::solid_color(Color::srgba(0.11, 0.11, 0.10, 0.96))),
        GlobalZIndex(UiLayer::DOCK_LEFT),
        UiBlocker,
        UiSurface::new(UiSurfaceKind::TradePanel, UiLayer::DOCK_LEFT),
        TradeRoot,
    ));
    root.with_children(|w| {
        for i in 0..TAB_COUNT {
            let node = Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..node_at(tab_rect(i))
            };
            w.spawn((node, BackgroundColor::default(), BorderColor::default(), TradeTab(i))).with_children(|t| {
                t.spawn(BitmapText::label((i + 1).to_string(), TAB_FONT * SCALE, rgb(TAB_TEXT_RGB)));
            });
        }
        for grid in Grid::ALL {
            spawn_item_grid_at(
                w,
                grid.corner(),
                grid.cells(),
                |x, y| TradeCell(grid, x, y),
                |k| TradeTile(grid, k),
                |k| TradeIcon(grid, k),
                |k| TradeText::Count(grid, k),
            );
        }
        spawn_ini_text(w, INFO, INFO_FONT, WAIT_RGB.0, "", TradeText::Info);
        for (rect, tag) in [
            (OTHER_NAME, TradeText::OtherName),
            (OTHER_MONEY, TradeText::OtherMoney),
            (MY_MONEY, TradeText::MyMoney),
            (BAG_MONEY, TradeText::BagMoney),
        ] {
            spawn_ini_text(w, rect, TEXT_FONT, TEXT_RGB, "", tag);
        }
        for btn in TradeBtn::ALL {
            let frames = crate::ui::load_spr_frames(files, images, btn.spec().path);
            let art = frames.first().cloned().map(ImageNode::new).unwrap_or_default();
            w.spawn((node_at(btn.rect()), art, TradeBtnArt { btn, frames }));
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub fn update_trade(
    f: Res<Form>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut kb: MessageReader<KeyboardInput>,
    audio: Res<Audio>,
    net: Res<Net>,
    metrics: Res<UiLayoutMetrics>,
    windows: Res<MovedWindows>,
    stats: Res<PlayerStats>,
    mut p0: ResMut<P0State>,
    mut inv: ResMut<InventoryState>,
    mut pointer: ResMut<UiPointerState>,
) {
    let p0 = &mut *p0;
    let state = &mut p0.trade;
    state.key_used = false;
    if !f.in_game {
        state.close();
    }
    if !state.open {
        kb.clear();
        return;
    }
    let send = |cmd: Option<String>| {
        if let Some(cmd) = cmd {
            let _ = net.tx.send(cmd);
        }
    };

    let max = stats.cash.clamp(0, MAX_MONEY);
    for ev in kb.read().filter(|ev| ev.state.is_pressed()) {
        let Some(amount) = state.editing.as_mut() else { break };
        state.key_used = true;
        match &ev.logical_key {
            Key::Enter => {
                send(state.commit_money());
                audio.play_ui(UiSound::WndOpenClose);
            }
            Key::Backspace => *amount /= 10,
            _ => {
                for d in ev.text.iter().flat_map(|t| t.chars()).filter_map(|c| c.to_digit(10)) {
                    *amount = (*amount as i64 * 10 + d as i64).min(max as i64) as i32;
                }
            }
        }
    }

    let origin = windows.place(MovableWindow::Trade, &metrics);
    let p = pointer.cursor_logical.filter(|_| pointer.allows(UiSurfaceKind::TradePanel)).map(|c| (c - origin) / SCALE);
    let hot = p.and_then(hot_at);
    if matches!(hot, Some(Hot::Btn(_))) && hot != state.hot {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    state.hot = hot;

    if mouse.just_pressed(MouseButton::Left) {
        match hot {
            Some(Hot::Btn(btn @ (TradeBtn::AddMoney | TradeBtn::ReduceMoney))) if state.enabled(btn) => {
                state.step_money(btn, max);
                state.step = Some((btn, MONEY_STEP));
            }
            Some(Hot::Money) => {}
            // The focus goes away from the money.
            _ => send(state.commit_money()),
        }
    }
    if let Some((btn, left)) = state.step {
        if mouse.pressed(MouseButton::Left) {
            let mut left = left - time.delta_secs();
            while left <= 0.0 {
                state.step_money(btn, max);
                left += MONEY_STEP;
            }
            state.step = Some((btn, left));
        } else {
            state.step = None;
            pointer.consume_left();
            send(state.commit_money());
        }
    }

    if !mouse.just_released(MouseButton::Left) || !pointer.allows_left(UiSurfaceKind::TradePanel) {
        return;
    }
    pointer.consume_left();
    let Some(hot) = hot else { return };
    match hot {
        Hot::Tab(tab) => {
            state.tab = tab;
            audio.play_ui(UiSound::PickPutItem);
        }
        Hot::Cell(..) if inv.held.is_some() => {
            if matches!(inv.held, Some(HeldItem { origin: HeldOrigin::QuickSlot(_), .. })) {
                return;
            }
            let held = inv.held.and_then(|h| match h.origin {
                HeldOrigin::Trade => state.mine.items.iter().find(|it| it.uid == h.uid),
                _ => inv.bag.iter().find(|it| it.uid == h.uid),
            });
            // On other cells the item stays on the mouse.
            if let Some(cmd) = held.and_then(|it| state.put_down(&inv, it)) {
                send(Some(cmd));
                inv.held = None;
                audio.play_ui(UiSound::PickPutItem);
            }
        }
        Hot::Cell(grid, cell) if grid != Grid::Theirs && !state.mine.locked => {
            let Some(it) = state.item_at(grid, cell, &inv.bag) else { return };
            let stack = grid == Grid::Bag && matches!(it.genre, 1 | 5) && it.count > 1;
            if stack && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
                let max_qty = it.count - 1;
                p0.split = Some(SplitPrompt {
                    origin: HeldOrigin::Bag,
                    uid: it.uid,
                    name: it.name.clone(),
                    max_qty,
                    input: (it.count / 2).clamp(1, max_qty).to_string(),
                });
                p0.ui_dirty = true;
                audio.play_ui(UiSound::WndOpenClose);
                return;
            }
            let origin = if grid == Grid::Mine { HeldOrigin::Trade } else { HeldOrigin::Bag };
            inv.held = Some(HeldItem { origin, uid: it.uid });
            audio.play_ui(UiSound::PickPutItem);
        }
        Hot::Money if !state.mine.locked => {
            state.editing.get_or_insert(state.mine.cash);
        }
        Hot::Btn(btn) if state.enabled(btn) => {
            let cmd = match btn {
                TradeBtn::Lock if state.mine.locked => "trade_unlock",
                TradeBtn::Lock => "trade_lock",
                TradeBtn::Confirm if state.mine.confirmed => "trade_unconfirm",
                TradeBtn::Confirm => "trade_confirm",
                TradeBtn::Cancel => "trade_cancel",
                TradeBtn::AddMoney | TradeBtn::ReduceMoney => return,
            };
            send(Some(cmd.into()));
            if btn == TradeBtn::Cancel {
                state.close();
                inv.held = None;
            }
            audio.play_ui(UiSound::WndOpenClose);
        }
        _ => {}
    }
}

fn show(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_trade(
    p0: Res<P0State>,
    inv: Res<InventoryState>,
    stats: Res<PlayerStats>,
    mouse: Res<ButtonInput<MouseButton>>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<TradeRoot>>,
        Query<(&TradeTile, &mut Node, &mut ItemFace)>,
        Query<(&TradeIcon, &mut Node, &mut ImageNode, &mut Visibility)>,
        Query<(&TradeBtnArt, &mut ImageNode)>,
    )>,
    mut cells: Query<(&TradeCell, &mut BackgroundColor), Without<TradeTab>>,
    mut tabs: Query<(&TradeTab, &mut BackgroundColor, &mut BorderColor), Without<TradeCell>>,
    mut texts: Query<(&TradeText, &mut BitmapText)>,
) {
    let state = &p0.trade;
    for mut node in &mut nodes.p0() {
        show(&mut node, state.open);
    }
    if !state.open {
        return;
    }

    for (tab, mut bg, mut border) in &mut tabs {
        let (fill, line) = tab_colors(tab.0 == state.tab);
        bg.set_if_neq(BackgroundColor(rgb(fill)));
        border.set_if_neq(BorderColor::all(rgb(line)));
    }
    let place = inv.find_held_item(&p0).and_then(|it| state.preview(&inv, it));
    let over = |grid: Grid, (x, y, w, h): (usize, usize, usize, usize)| {
        place.as_ref().filter(|(g, _)| *g == grid).and_then(|(_, p)| p.color_over(x, y, w, h))
    };
    for (cell, mut bg) in &mut cells {
        let color = over(cell.0, (cell.1 as usize, cell.2 as usize, 1, 1)).unwrap_or(Color::NONE);
        bg.set_if_neq(BackgroundColor(color));
    }

    let shown = Grid::ALL.map(|g| state.shown(g, &inv.bag));
    let item = |grid: Grid, k: usize| shown[grid as usize].get(k).copied();
    let hovered = state.hovered_item(&inv.bag).map(|it| it.uid);
    for (tile, mut node, mut face) in &mut nodes.p1() {
        // The carried item is on the mouse, not in its cells.
        let free = |it: &ClientItem| inv.held.is_none_or(|h| h.uid != it.uid);
        let Some((i, it)) = item(tile.0, tile.1).filter(|(_, it)| free(it)) else {
            show(&mut node, false);
            continue;
        };
        let on = place_item_tile(&mut node, it, i, tile.0.cells());
        let back = over(tile.0, on).unwrap_or_else(|| item_back(it, &stats, hovered == Some(it.uid)));
        face.set_if_neq(ItemFace { back, glow: item_glow(it) });
    }
    for (icon, mut node, mut img, mut vis) in &mut nodes.p2() {
        let it = item(icon.0, icon.1).map(|(_, it)| it);
        sync_item_icon(it, &files, &mut images, &mut icon_cache, &mut node, &mut img, &mut vis);
    }
    let pressed = mouse.pressed(MouseButton::Left);
    for (art, mut img) in &mut nodes.p3() {
        let spec = art.btn.spec();
        let checked = match art.btn {
            TradeBtn::Lock => state.mine.locked,
            TradeBtn::Confirm => state.mine.confirmed,
            _ => false,
        };
        let hot = state.hot == Some(Hot::Btn(art.btn));
        let frame = if checked { spec.down } else { btn_frame(&spec, state.enabled(art.btn), hot, pressed) };
        // The money buttons have one frame.
        if let Some(h) = art.frames.get(frame).or(art.frames.first()).filter(|h| img.image != **h) {
            img.image = h.clone();
        }
    }

    let my_cash = state.editing.unwrap_or(state.mine.cash);
    for (kind, mut t) in &mut texts {
        let mut want = t.clone();
        want.border = rgb(TEXT_BORDER_RGB);
        want.text = match *kind {
            TradeText::Info => {
                let (text, (color, border)) = state.info();
                (want.color, want.border) = (rgb(color), rgb(border));
                text.into()
            }
            TradeText::OtherName => state.other.clone(),
            TradeText::OtherMoney => money_text(state.theirs.cash as i64),
            TradeText::MyMoney if state.editing.is_some() => my_cash.to_string(),
            TradeText::MyMoney => money_text(my_cash as i64),
            TradeText::BagMoney => money_text((stats.cash - my_cash).max(0) as i64),
            TradeText::Count(grid, k) => {
                want.border = BitmapText::default().border;
                item(grid, k).map(|(_, it)| stack_text(it)).unwrap_or_default()
            }
        };
        t.set_if_neq(want);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Ini;
    use bevy::input::{keyboard::NativeKeyCode, ButtonState};

    fn client_files() -> Option<Files> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        root.is_dir().then(|| Files::scan(&root))
    }

    fn mid((l, t, w, h): Rect4) -> Vec2 {
        Vec2::new(l + w / 2.0, t + h / 2.0)
    }

    fn cell(grid: Grid, x: u8, y: u8) -> Vec2 {
        let (l, t) = grid.corner();
        Vec2::new(l, t) + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL
    }

    /// A sword of 1x3 cells at (`x`, `y`).
    fn sword(uid: u32, x: u8, y: u8) -> String {
        format!("{uid} 0 1 0 1 1 -1 0 0 5 10 0 80 none sword.spr g0:1:18:25:1:3:{x}:{y} Sword")
    }

    fn item(line: &str) -> ClientItem {
        ClientItem::parse_fields(&line.split_whitespace().collect::<Vec<_>>()).unwrap()
    }

    fn feed(state: &mut TradeState, line: &str) -> Option<String> {
        state.handle_line(&line.split_whitespace().collect::<Vec<_>>())
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_is_the_one_of_the_ini() {
        let Some(files) = client_files() else { return };
        let ini = Ini::load(&files, "UiTrade");
        let rect = |s: &str| {
            let r = ini.rect(s);
            (r.x, r.y, r.w, r.h)
        };
        assert_eq!(rect("Main"), MAIN);
        let places = [
            ("OtherName", OTHER_NAME),
            ("OtherMoney", OTHER_MONEY),
            ("SelfMoney", MY_MONEY),
            ("TakewithMoney", BAG_MONEY),
            ("InfoText", INFO),
            ("OkBtn", TradeBtn::Lock.rect()),
            ("TradeBtn", TradeBtn::Confirm.rect()),
            ("CancelBtn", TradeBtn::Cancel.rect()),
            ("AddMoney", TradeBtn::AddMoney.rect()),
            ("ReduceMoney", TradeBtn::ReduceMoney.rect()),
        ];
        for (section, place) in places {
            assert_eq!(rect(section), place, "{section}");
        }
        for (section, grid) in [("OtherItemsBox", Grid::Theirs), ("SelfItemsBox", Grid::Mine), ("TakewithItemsBox", Grid::Bag)] {
            let ((l, t), (cols, rows)) = (grid.corner(), grid.cells());
            assert_eq!(rect(section), (l, t, cols as f32 * CELL, rows as f32 * CELL), "{section}");
        }
        for (key, want) in [("WaitTradeMsgColor", WAIT_RGB.0), ("LockMsgColor", LOCK_RGB.0), ("UnlockMsgColor", UNLOCK_RGB.0)] {
            assert_eq!(ini.color("InfoText", key), rgb(want), "{key}");
        }
        assert_eq!((ini.num("InfoText", "Font"), ini.num("SelfMoney", "Font")), (INFO_FONT, TEXT_FONT));
        assert_eq!(ini.num("SelfMoney", "MaxLen"), MAX_MONEY.to_string().len() as f32);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_art_is_in_the_client_data() {
        let Some(files) = client_files() else { return };
        let art = |path: &str| {
            let spr = files.spr(path).unwrap_or_else(|| panic!("{path} is missing"));
            (spr.width, spr.height, spr.frames.len())
        };
        assert_eq!(art(MAIN_IMG), (428, 376, 1));
        let sizes = TradeBtn::ALL.map(|b| art(b.spec().path));
        assert_eq!(sizes, [(137, 29, 2), (140, 29, 2), (137, 29, 3), (12, 12, 1), (12, 12, 1)]);
    }

    #[test]
    fn the_text_of_the_bar_follows_the_other_player_until_i_confirm() {
        let mut s = TradeState::default();
        assert!(feed(&mut s, "trade_open 3 Tieu_Phong").is_some_and(|t| t.contains("Tieu Phong")));
        assert_eq!(s.info().0, "Chờ đối phương khóa giao dịch");
        assert!(!s.enabled(TradeBtn::Confirm));
        feed(&mut s, "trade_locked them 1");
        assert_eq!(s.info(), ("Đối phương đã khóa giao dịch", LOCK_RGB));
        feed(&mut s, "trade_locked me 1");
        assert!(s.enabled(TradeBtn::Confirm) && !s.enabled(TradeBtn::AddMoney));
        feed(&mut s, "trade_confirmed them 1");
        assert_eq!(s.info().0, "Đối phương đã xác nhận");
        feed(&mut s, "trade_confirmed me 1");
        assert_eq!(s.info(), ("Chờ xác nhận", WAIT_RGB));
        assert!(feed(&mut s, "trade_closed ok").is_none() && !s.open);
    }

    #[test]
    fn the_lines_of_the_server_change_both_offers() {
        let mut s = TradeState::default();
        feed(&mut s, "trade_open 3 B");
        feed(&mut s, &format!("trade_item me {}", sword(7, 0, 0)));
        feed(&mut s, &format!("trade_item them {}", sword(8, 7, 1)));
        feed(&mut s, &format!("trade_item me {}", sword(7, 2, 1)));
        assert_eq!((s.mine.items.len(), s.mine.items[0].grid_x), (1, 2), "a moved item is not a second one");
        let at = |g, c| s.item_at(g, c, &[]).map(|it| it.uid);
        assert_eq!((at(Grid::Mine, (2, 3)), at(Grid::Mine, (0, 0))), (Some(7), None));
        assert_eq!(at(Grid::Theirs, (7, 1)), Some(8), "the last of the 8 columns");
        feed(&mut s, "trade_cash them 50");
        feed(&mut s, "trade_item_remove them 8");
        assert!(s.theirs.cash == 50 && s.theirs.items.is_empty() && s.mine.cash == 0);
    }

    struct Client {
        world: World,
        schedule: Schedule,
        sent: std::sync::mpsc::Receiver<String>,
    }

    impl Client {
        /// An open trade, 500 lượng, and item 1 at (1, 0) of the first page of the bag.
        fn new() -> Self {
            let mut world = World::new();
            let (tx, sent) = std::sync::mpsc::channel();
            let (_, rx) = std::sync::mpsc::channel();
            world.insert_resource(Net { tx, rx: std::sync::Mutex::new(rx) });
            world.insert_resource(Form { in_game: true, ..Default::default() });
            world.insert_resource(Audio::silent());
            let mut p0 = P0State::default();
            feed(&mut p0.trade, "trade_open 1 B");
            world.insert_resource(p0);
            world.insert_resource(InventoryState { bag: vec![item(&sword(1, 1, 0))], ..Default::default() });
            world.insert_resource(PlayerStats { cash: 500, ..Default::default() });
            world.init_resource::<Time>();
            world.init_resource::<UiLayoutMetrics>();
            world.init_resource::<MovedWindows>();
            world.init_resource::<ButtonInput<KeyCode>>();
            world.init_resource::<ButtonInput<MouseButton>>();
            world.init_resource::<Messages<KeyboardInput>>();
            world.insert_resource(UiPointerState { top_surface: Some(UiSurfaceKind::TradePanel), ..Default::default() });
            let mut schedule = Schedule::default();
            schedule.add_systems(update_trade);
            Self { world, schedule, sent }
        }

        fn trade(&mut self) -> &mut TradeState {
            &mut self.world.resource_mut::<P0State>().into_inner().trade
        }

        fn frame(&mut self) {
            self.world.resource_mut::<UiPointerState>().left_consumed = false;
            self.schedule.run(&mut self.world);
            self.world.resource_mut::<ButtonInput<MouseButton>>().clear();
        }

        fn click(&mut self, p: Vec2) -> Vec<String> {
            let at = self.world.resource::<MovedWindows>().place(MovableWindow::Trade, self.world.resource()) + p * SCALE;
            self.world.resource_mut::<UiPointerState>().cursor_logical = Some(at);
            self.world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            self.frame();
            self.world.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
            self.frame();
            self.sent.try_iter().collect()
        }

        fn key(&mut self, logical_key: Key, text: Option<&str>) -> Vec<String> {
            let key_code = KeyCode::Unidentified(NativeKeyCode::Unidentified);
            let (text, state, window) = (text.map(Into::into), ButtonState::Pressed, Entity::PLACEHOLDER);
            self.world.write_message(KeyboardInput { key_code, logical_key, state, text, repeat: false, window });
            self.frame();
            self.sent.try_iter().collect()
        }

        fn held(&self) -> Option<HeldItem> {
            self.world.resource::<InventoryState>().held
        }
    }

    #[test]
    fn an_item_goes_from_the_bag_to_my_box_and_back() {
        let mut c = Client::new();
        assert!(c.click(cell(Grid::Bag, 1, 2)).is_empty());
        assert_eq!(c.held(), Some(HeldItem { origin: HeldOrigin::Bag, uid: 1 }));
        assert!(c.click(cell(Grid::Theirs, 3, 1)).is_empty() && c.held().is_some(), "not in the box of the other");
        let sent = c.click(cell(Grid::Mine, 7, 1));
        assert_eq!(sent, ["trade_offer 1 1 7 0"]);
        assert!(c.held().is_none());

        c.world.resource_mut::<InventoryState>().bag.clear();
        feed(c.trade(), &format!("trade_item me {}", sword(1, 7, 0)));
        assert!(c.click(cell(Grid::Mine, 7, 2)).is_empty());
        assert_eq!(c.held(), Some(HeldItem { origin: HeldOrigin::Trade, uid: 1 }));
        assert_eq!(c.click(cell(Grid::Mine, 0, 1)), ["trade_move 1 0 0"]);
        c.click(cell(Grid::Mine, 7, 2));
        c.click(mid(tab_rect(3)));
        assert_eq!(c.click(cell(Grid::Bag, 2, 5)), ["trade_remove 1 3 2 4"]);
    }

    #[test]
    fn nothing_moves_after_i_lock_the_trade() {
        let mut c = Client::new();
        assert_eq!(c.click(mid(TradeBtn::Lock.rect())), ["trade_lock"]);
        feed(c.trade(), "trade_locked me 1");
        assert!(c.click(cell(Grid::Bag, 1, 0)).is_empty() && c.held().is_none());
        assert!(c.click(mid(MY_MONEY)).is_empty() && !c.trade().has_keyboard());
        assert!(c.click(mid(TradeBtn::AddMoney.rect())).is_empty());
        assert!(c.click(mid(TradeBtn::Confirm.rect())).is_empty(), "the other has not locked yet");
        feed(c.trade(), "trade_locked them 1");
        assert_eq!(c.click(mid(TradeBtn::Confirm.rect())), ["trade_confirm"]);
        feed(c.trade(), "trade_confirmed me 1");
        assert_eq!(c.click(mid(TradeBtn::Confirm.rect())), ["trade_unconfirm"]);
        assert_eq!(c.click(mid(TradeBtn::Lock.rect())), ["trade_unlock"]);
        assert_eq!(c.click(mid(TradeBtn::Cancel.rect())), ["trade_cancel"]);
        assert!(!c.trade().open);
    }

    #[test]
    fn money_is_typed_or_changed_by_one_and_never_more_than_i_have() {
        let mut c = Client::new();
        assert!(c.click(mid(MY_MONEY)).is_empty() && c.trade().has_keyboard());
        for d in ["4", "x", "2"] {
            assert!(c.key(Key::Character(d.into()), Some(d)).is_empty());
        }
        assert_eq!(c.key(Key::Enter, None), ["trade_cash 42"]);
        assert!(c.trade().has_keyboard(), "the same Enter must not open the chat");
        c.frame();
        assert!(!c.trade().has_keyboard());

        feed(c.trade(), "trade_cash me 42");
        assert_eq!(c.click(mid(TradeBtn::AddMoney.rect())), ["trade_cash 43"]);
        assert_eq!(c.click(mid(TradeBtn::ReduceMoney.rect())), ["trade_cash 41"]);

        c.click(mid(MY_MONEY));
        c.key(Key::Character("999".into()), Some("999"));
        let sent = c.click(mid(TradeBtn::Lock.rect()));
        assert_eq!(sent, ["trade_cash 500", "trade_lock"], "the money goes before the lock");
    }

    /// The window is spawned once, so every change of the state must reach its nodes.
    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_window_follows_the_state() {
        let Some(files) = client_files() else { return };
        let mut c = Client::new();
        c.world.insert_resource(files);
        c.world.init_resource::<Assets<Image>>();
        let mut setup = Schedule::default();
        setup.add_systems(|mut c: Commands, f: Res<Files>, mut i: ResMut<Assets<Image>>| spawn_trade_ui(&mut c, &f, &mut i));
        setup.run(&mut c.world);
        feed(c.trade(), &format!("trade_item them {}", sword(8, 7, 1)));
        feed(c.trade(), "trade_cash them 50");
        let mut sync = Schedule::default();
        sync.add_systems(sync_trade);
        sync.run(&mut c.world);

        let mut tiles = c.world.query::<(&TradeTile, &Node)>();
        let shown: Vec<_> = tiles.iter(&c.world).filter(|(_, n)| n.display == Display::Flex).collect();
        assert_eq!(shown.len(), 2, "one in my bag and one of the other player");
        let theirs = shown.iter().find(|(t, _)| t.0 == Grid::Theirs).unwrap().1;
        assert_eq!((theirs.left, theirs.top), (Val::Px(7.0 * CELL * SCALE), Val::Px(CELL * SCALE)));
        let mut texts = c.world.query::<(&TradeText, &BitmapText)>();
        let text = |want: fn(&TradeText) -> bool| texts.iter(&c.world).find(|(k, _)| want(k)).unwrap().1.text.clone();
        let mut text = text;
        assert_eq!(text(|k| matches!(k, TradeText::OtherMoney)), "50 lượng");
        assert_eq!(text(|k| matches!(k, TradeText::BagMoney)), "500 lượng");

        c.trade().close();
        sync.run(&mut c.world);
        assert_eq!(c.world.query_filtered::<&Node, With<TradeRoot>>().single(&c.world).unwrap().display, Display::None);
    }
}
