//! Kỳ Trân Các: the shop window (`KUiSuperShop`, `UiSuperShop.ini`) and its purchase box
//! (`KUiShoppingCart`, `UiShopPing.ini`) of VLOFFLINE. Values are in original pixels (800x600 UI);
//! the windows scale them by `bag_layout::SCALE`. Both are spawned once, hidden, and follow
//! [`KtcState`] every frame. The window is open while `ShopState::ktc_open` is true.

use std::collections::HashMap;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bag_layout::{btn_frame, BtnSpec, SCALE};
use crate::bitmap_font::{Align, BitmapText};
use crate::files::Files;
use crate::hud_ui::{load_icon, PlayerStats, UiBlocker};
use crate::inv_ui::rgb;
use crate::item_face::{item_back, item_glow, spawn_item_back, spawn_item_ring, ItemFace};
use crate::jx_features::{ShopCatalog, ShopEntryView, ShopState};
use crate::p0_ui::P0State;
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};
use crate::window_drag::{MovableWindow, MovedWindows};
use crate::{Form, Net};

type Rect4 = (f32, f32, f32, f32);
type Rgb = (u8, u8, u8);

/// `[Main]` of both files. The art lives in `vltk_vi`, as other art has the names of the ini.
const MAIN_IMG: &str = r"\Spr\Ui3\vltk_vi\ktc_panel.spr";
pub const MAIN: Rect4 = (1.0, 5.0, 579.0, 524.0);
const CART_IMG: &str = r"\Spr\Ui3\vltk_vi\cart_panel.spr";
pub const CART: Rect4 = (225.0, 30.0, 366.0, 508.0);

const TAB_IMG: &str = r"\Spr\Ui3\vltk_vi\ktc_tab.spr";
const TAB: Rect4 = (28.0, 52.0, 60.0, 20.0);
/// `KUiSuperShop::LoadScheme` (`0x45c0d0`) puts each tab 1 px after the one before.
const TAB_GAP: f32 = 1.0;
/// The arrows move the tabs when there are more than 8, so here they stay disabled.
const ARROWS: [(&str, Rect4); 2] = [
    (r"\Spr\Ui3\vltk_vi\ktc_left.spr", (517.0, 52.0, 15.0, 20.0)),
    (r"\Spr\Ui3\vltk_vi\ktc_right.spr", (536.0, 52.0, 15.0, 20.0)),
];
const ARROW_DISABLED: usize = 1;

const PAGE_TEXT: Rect4 = (400.0, 80.0, 60.0, LINE);

/// `[MarketGoods]`: 3 cards in a row, 5 rows (`0x45c3e5`).
const CARD_IMG: &str = r"\Spr\Ui3\vltk_vi\ktc_card.spr";
const CARD_START: (f32, f32) = (28.0, 102.0);
const CARD_DIFF: (f32, f32) = (5.0, 4.0);
const CARD_SIZE: (f32, f32) = (171.0, 75.0);
const CARD_COLS: usize = 3;
const CARDS: usize = 15;
/// Parts of a card, from its corner.
const CARD_ITEM: Rect4 = (13.0, 24.0, ITEM_BOX, ITEM_BOX);
const CARD_NAME: Rect4 = (8.0, 4.0, 160.0, LINE);
const CARD_LIST_LABEL: Rect4 = (40.0, 21.0, 125.0, LINE);
const CARD_PRICE_LABEL: Rect4 = (40.0, 35.0, 125.0, LINE);
const CARD_LIST: Rect4 = (73.0, 21.0, 95.0, LINE);
const CARD_PRICE: Rect4 = (73.0, 35.0, 95.0, LINE);
const CARD_BUY: Rect4 = (110.0, 52.0, 53.0, 20.0);

/// `[GoodsInfo]` and the texts of the purchase box.
const ROW_IMG: &str = r"\Spr\Ui3\vltk_vi\cart_row.spr";
const ROW: Rect4 = (14.0, 65.0, 323.0, 54.0);
/// `[DynamicsGoodsWnd]` with its visible height (`Intercept_Height`).
const ROWS: Rect4 = (11.0, 62.0, 330.0, 297.0);
const ROW_ITEM: Rect4 = (25.0, 80.0, ITEM_BOX, ITEM_BOX);
const ROW_NAME: Rect4 = (54.0, 84.0, 75.0, LINE);
const ROW_PRICE: Rect4 = (199.0, 84.0, 80.0, LINE);
const ROW_COUNT: Rect4 = (154.0, 84.0, 24.0, LINE);
const CART_TITLE: Rect4 = (11.0, 46.0, 345.0, LINE);
const CART_LABELS: [(Rect4, &str); 3] = [
    ((120.0, 373.0, 120.0, LINE), "Hiện có:"),
    ((120.0, 393.0, 70.0, LINE), "Phải trả:"),
    ((120.0, 413.0, 150.0, LINE), "Tiền còn lại:"),
];
const CART_OWN: Rect4 = (200.0, 373.0, 140.0, LINE);
const CART_COST: Rect4 = (200.0, 393.0, 140.0, LINE);
const CART_LEFT: Rect4 = (200.0, 413.0, 140.0, LINE);

const FONT: f32 = 12.0;
/// Height of a line of text: the texts of both files have no `Height`.
const LINE: f32 = 14.0;
const LABEL_RGB: Rgb = (202, 230, 171);
const NAME_RGB: Rgb = (255, 237, 165);
const LIST_RGB: Rgb = (0, 134, 132);
const PRICE_RGB: Rgb = (34, 228, 36);
const ROW_RGB: Rgb = (204, 255, 238);
/// `0x45b374` writes these two colours, not the one of `[OwnValueText]`.
const LEFT_RGB: Rgb = (255, 217, 79);
const SHORT_RGB: Rgb = (0, 135, 133);
/// `FocusBKColor` of `[GoodsInfo_CountEdit]` with its alpha.
const FOCUS_RGBA: (u8, u8, u8, u8) = (192, 192, 192, 180);

/// The box of an item. For a box of this size `CoreClient.dll` (`0x10093ab9`) makes a picture of
/// more than 20 px smaller (`0x10093f10`).
const ITEM_BOX: f32 = 22.0;
const ICON_MAX: f32 = ITEM_BOX - 2.0;

/// `MaxLen=2` of `[GoodsInfo_CountEdit]`.
const MAX_COUNT: u16 = 99;
/// The server sells this many of a good for one `buy`, and equipment one by one.
const MAX_PER_BUY: u16 = 20;

/// The first column of `buysell.txt` of VLOFFLINE. The table of SHXT 2006 has no names.
const TAB_NAMES: [&str; 3] = ["Thường", "Bảo thạch", "Thư tịch"];

/// The tab of a good: VLOFFLINE has the same stones and the same books in these tabs.
fn tab_of(entry: &ShopEntryView) -> usize {
    let it = &entry.preview;
    match (it.genre, it.detail, it.particular) {
        (4, 238 | 239 | 240 | 353, _) => 1,
        (6, 1, 27 | 28 | 33..=43 | 45..=59) => 2,
        _ => 0,
    }
}

/// The tabs that have goods, with the numbers of their goods in `entries`.
fn tabs(entries: &[ShopEntryView]) -> Vec<(&'static str, Vec<usize>)> {
    let goods = |tab: usize| (0..entries.len()).filter(|&i| tab_of(&entries[i]) == tab).collect::<Vec<_>>();
    TAB_NAMES.into_iter().enumerate().map(|(i, name)| (name, goods(i))).filter(|(_, g)| !g.is_empty()).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KtcBtn {
    Tab(usize),
    PrevPage,
    NextPage,
    Cart,
    Close,
    Buy(usize),
    CartClose,
    Confirm,
    Remove,
    More,
    Less,
}

impl KtcBtn {
    fn all() -> impl Iterator<Item = Self> {
        [Self::PrevPage, Self::NextPage, Self::Cart, Self::Close]
            .into_iter()
            .chain((0..TAB_NAMES.len()).map(Self::Tab))
            .chain((0..CARDS).map(Self::Buy))
            .chain(Self::CART)
    }

    /// The buttons of the purchase box.
    const CART: [Self; 5] = [Self::CartClose, Self::Confirm, Self::Remove, Self::More, Self::Less];

    fn in_cart(self) -> bool {
        Self::CART.contains(&self)
    }

    fn spec(self) -> BtnSpec {
        const BTN: &str = r"\Spr\Ui3\vltk_vi\ktc_btn.spr";
        let (path, (left, top, w, h), frames) = match self {
            Self::Tab(i) => (TAB_IMG, (TAB.0 + i as f32 * (TAB.2 + TAB_GAP), TAB.1, TAB.2, TAB.3), (1, 0, None)),
            Self::PrevPage => (BTN, (345.0, 78.0, 53.0, 20.0), (0, 2, None)),
            Self::NextPage => (BTN, (463.0, 78.0, 53.0, 20.0), (0, 2, None)),
            Self::Cart => (r"\Spr\Ui3\vltk_vi\ktc_cart.spr", (463.0, 50.0, 90.0, 25.0), (0, 2, None)),
            Self::Close => (r"\Spr\Ui3\vltk_vi\ktc_close.spr", (18.0, 500.0, 543.0, 21.0), (0, 1, Some(2))),
            Self::Buy(i) => {
                let (x, y) = card_corner(i);
                (BTN, (x + CARD_BUY.0, y + CARD_BUY.1, CARD_BUY.2, CARD_BUY.3), (0, 2, None))
            }
            // The ini has the width of the wide window. The art is as wide as the box.
            Self::CartClose => (r"\Spr\Ui3\vltk_vi\cart_close.spr", (6.0, 470.0, 354.0, 30.0), (0, 1, Some(2))),
            Self::Confirm => (r"\Spr\Ui3\vltk_vi\ktc_btn_long.spr", (202.0, 438.0, 149.0, 25.0), (0, 1, Some(2))),
            Self::Remove => (BTN, (279.0, 82.0, 53.0, 20.0), (0, 2, None)),
            Self::More => (r"\Spr\Ui3\vltk_vi\cart_inc.spr", (181.0, 83.0, 17.0, 17.0), (0, 1, Some(2))),
            Self::Less => (r"\Spr\Ui3\vltk_vi\cart_dec.spr", (132.0, 83.0, 17.0, 17.0), (0, 1, Some(2))),
        };
        let (up, down, over) = frames;
        BtnSpec { path, left, top, w, h, up, down, over, disable: None }
    }

    fn rect(self) -> Rect4 {
        let s = self.spec();
        (s.left, s.top, s.w, s.h)
    }

    /// `Label`, and `Color`, `OverColor`, `SelectColor`, `DisableColor`.
    fn label(self) -> (&'static str, [Rgb; 4]) {
        const GREY: Rgb = (77, 77, 77);
        const MINT: Rgb = (169, 211, 190);
        const LIME: Rgb = (124, 255, 125);
        const YELLOW: Rgb = (255, 255, 0);
        let small = [MINT, MINT, LIME, GREY];
        match self {
            Self::Tab(_) => ("", [LABEL_RGB, LABEL_RGB, PRICE_RGB, (170, 211, 187)]),
            Self::PrevPage => ("Trước", small),
            Self::NextPage => ("Kế", small),
            Self::Buy(_) => ("Mua", small),
            Self::Remove => ("Xoá bỏ", small),
            Self::Cart => ("Giỏ hàng", [YELLOW, (30, 30, 30), YELLOW, (30, 30, 30)]),
            Self::Confirm => ("Xác nhận", [MINT, LIME, GREY, GREY]),
            Self::Close | Self::CartClose | Self::More | Self::Less => ("", small),
        }
    }

    /// `BorderColor` and `DisableBorderColor`.
    fn label_border(self, enabled: bool) -> Color {
        match (self, enabled) {
            (Self::Cart, true) => rgb((255, 90, 0)),
            (Self::Cart, false) => rgb((51, 68, 51)),
            _ => BitmapText::default().border,
        }
    }
}

fn card_corner(i: usize) -> (f32, f32) {
    let (col, row) = ((i % CARD_COLS) as f32, (i / CARD_COLS) as f32);
    (CARD_START.0 + col * (CARD_SIZE.0 + CARD_DIFF.0), CARD_START.1 + row * (CARD_SIZE.1 + CARD_DIFF.1))
}

fn part_of_card(i: usize, (l, t, w, h): Rect4) -> Rect4 {
    let (x, y) = card_corner(i);
    (x + l, y + t, w, h)
}

fn inside(p: Vec2, (l, t, w, h): Rect4) -> bool {
    p.x >= l && p.x < l + w && p.y >= t && p.y < t + h
}

/// What is under the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hot {
    Btn(KtcBtn),
    /// The item box of a card.
    Item(usize),
    CartItem,
    Count,
}

fn hot_at(p: Vec2, cart: bool) -> Option<Hot> {
    let btn = KtcBtn::all().find(|b| b.in_cart() == cart && inside(p, b.rect())).map(Hot::Btn);
    btn.or_else(|| match cart {
        true if inside(p, ROW_ITEM) => Some(Hot::CartItem),
        true => inside(p, ROW_COUNT).then_some(Hot::Count),
        false => (0..CARDS).find(|&i| inside(p, part_of_card(i, CARD_ITEM))).map(Hot::Item),
    })
}

/// A press here holds the shop window, to move it. A card is a window of its own.
pub fn is_bare_at(p: Vec2) -> bool {
    let on_card = (0..CARDS).any(|i| inside(p, part_of_card(i, (0.0, 0.0, CARD_SIZE.0, CARD_SIZE.1))));
    !on_card && hot_at(p, false).is_none()
}

/// The same for the purchase box.
pub fn is_cart_bare_at(p: Vec2) -> bool {
    !inside(p, ROWS) && hot_at(p, true).is_none()
}

/// The good of the purchase box. It has room for one (`0x45dfa0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Good {
    /// Its number in the goods list of Kỳ Trân Các.
    index: usize,
    count: u16,
}

#[derive(Default)]
pub struct KtcState {
    tab: usize,
    page: usize,
    good: Option<Good>,
    pub cart_open: bool,
    /// The keyboard writes the count.
    focus: bool,
    /// The box used a key in this frame, so other windows must not.
    key_used: bool,
    hot: Option<Hot>,
    /// A button works only when the mouse goes down and up on it.
    pressed: Option<Hot>,
}

/// The goods on the screen.
struct View<'a> {
    entries: &'a [ShopEntryView],
    tabs: Vec<(&'static str, Vec<usize>)>,
}

impl<'a> View<'a> {
    fn new(catalog: &'a ShopCatalog) -> Self {
        let entries = catalog.shops.get(&0).map_or(&[][..], Vec::as_slice);
        Self { entries, tabs: tabs(entries) }
    }

    fn goods(&self, tab: usize) -> &[usize] {
        self.tabs.get(tab).map_or(&[], |(_, g)| g.as_slice())
    }

    fn pages(&self, tab: usize) -> usize {
        self.goods(tab).len().div_ceil(CARDS)
    }
}

/// The money line of the purchase box.
struct Bill {
    own: i64,
    cost: i64,
}

impl Bill {
    fn left(&self) -> i64 {
        self.own - self.cost
    }
}

impl KtcState {
    /// The good in a card of the shown page.
    fn card(&self, view: &View, i: usize) -> Option<usize> {
        view.goods(self.tab).get(self.page * CARDS + i).copied()
    }

    /// The good under the mouse, as its number in the goods list.
    pub fn hovered_good(&self, catalog: &ShopCatalog) -> Option<usize> {
        match self.hot? {
            Hot::Item(i) => self.card(&View::new(catalog), i),
            Hot::CartItem => self.good.map(|g| g.index),
            _ => None,
        }
    }

    pub fn has_keyboard(&self) -> bool {
        self.key_used || (self.cart_open && self.focus)
    }

    /// Returns `false` when the box was not open.
    pub fn close_cart(&mut self) -> bool {
        self.focus = false;
        std::mem::take(&mut self.cart_open)
    }

    /// `0x45cb60`: another good starts with a count of 1.
    fn open_cart(&mut self, index: usize) {
        let count = self.good.filter(|g| g.index == index).map_or(1, |g| g.count);
        self.good = Some(Good { index, count });
        (self.cart_open, self.focus) = (true, true);
    }

    fn drop_good(&mut self) {
        self.good = None;
        self.close_cart();
    }

    fn bill(&self, view: &View, stats: &PlayerStats) -> Option<Bill> {
        let good = self.good?;
        let price = view.entries.get(good.index)?.price as i64;
        Some(Bill { own: stats.cash as i64, cost: price * good.count as i64 })
    }

    fn enabled(&self, btn: KtcBtn, view: &View, stats: &PlayerStats) -> bool {
        match btn {
            KtcBtn::PrevPage => self.page > 0,
            KtcBtn::NextPage => self.page + 1 < view.pages(self.tab),
            KtcBtn::Tab(i) => i < view.tabs.len(),
            KtcBtn::Buy(i) => self.card(view, i).is_some(),
            KtcBtn::Cart => self.good.is_some(),
            // `0x45b33e`
            KtcBtn::Confirm => {
                self.good.is_some_and(|g| g.count > 0) && self.bill(view, stats).is_some_and(|b| b.left() >= 0)
            }
            _ => true,
        }
    }

    /// Buys the good and empties the box (`0x45b3e0`). Returns the commands for the server.
    fn confirm(&mut self, view: &View, stats: &PlayerStats) -> Vec<String> {
        let (true, Some(good)) = (self.enabled(KtcBtn::Confirm, view, stats), self.good) else { return Vec::new() };
        self.drop_good();
        let Some(entry) = view.entries.get(good.index) else { return Vec::new() };
        let most = if entry.preview.genre == 0 { 1 } else { MAX_PER_BUY };
        (0..good.count.div_ceil(most))
            .map(|i| match (good.count - i * most).min(most) {
                1 => format!("buy {}", entry.buy_key),
                n => format!("buy {} {n}", entry.buy_key),
            })
            .collect()
    }

    fn change_count(&mut self, change: impl FnOnce(u16) -> u16) {
        if let Some(good) = &mut self.good {
            good.count = change(good.count).min(MAX_COUNT);
        }
    }
}

#[derive(Component)]
pub struct KtcRoot;

#[derive(Component)]
pub struct KtcCartRoot;

#[derive(Component)]
pub struct KtcBtnArt {
    btn: KtcBtn,
    frames: Vec<Handle<Image>>,
}

#[derive(Component)]
pub struct KtcBtnLabel(KtcBtn);

/// An item box: of a card, or of the purchase box.
#[derive(Component, Clone, Copy)]
pub struct KtcItem(Option<usize>);

#[derive(Component)]
pub struct KtcIcon(Option<usize>);

#[derive(Component, Clone, Copy)]
pub enum KtcText {
    Page,
    Name(usize),
    ListLabel(usize),
    PriceLabel(usize),
    List(usize),
    Price(usize),
    RowName,
    RowPrice,
    Count,
    Own,
    Cost,
    Left,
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

fn text(content: &str, color: Rgb, align: Align) -> BitmapText {
    BitmapText { align, ..BitmapText::label(content, FONT * SCALE, rgb(color)) }
}

fn line_at(rect: Rect4) -> Node {
    Node { overflow: Overflow::clip_x(), ..node_at(rect) }
}

struct Art<'a> {
    files: &'a Files,
    images: &'a mut Assets<Image>,
}

impl Art<'_> {
    fn frames(&mut self, path: &str) -> Vec<Handle<Image>> {
        crate::ui::load_spr_frames(self.files, self.images, path)
    }

    fn picture(&mut self, path: &str, frame: usize) -> ImageNode {
        self.frames(path).get(frame).cloned().map(ImageNode::new).unwrap_or_default()
    }

    /// The window itself. Without its art it is a dark box.
    fn panel(&mut self, path: &str) -> ImageNode {
        let art = self.frames(path).first().cloned();
        art.map(ImageNode::new).unwrap_or_else(|| ImageNode::solid_color(Color::srgba(0.11, 0.11, 0.10, 0.96)))
    }

    /// A picture in its own size.
    fn size(&self, path: &str) -> Option<(f32, f32)> {
        self.files.spr(path).map(|s| (s.width as f32, s.height as f32))
    }

    fn spawn_btn(&mut self, w: &mut ChildSpawnerCommands, btn: KtcBtn) {
        let (l, t, bw, bh) = btn.rect();
        let (aw, ah) = self.size(btn.spec().path).unwrap_or((bw, bh));
        let frames = self.frames(btn.spec().path);
        let art = frames.first().cloned().map(ImageNode::new).unwrap_or_default();
        w.spawn((node_at((l, t, aw, ah)), art, KtcBtnArt { btn, frames }));
        let (label, colors) = btn.label();
        let node = Node { align_items: AlignItems::Center, ..node_at(btn.rect()) };
        w.spawn((node, text(label, colors[0], Align::Center), KtcBtnLabel(btn)));
    }
}

fn spawn_item_box(w: &mut ChildSpawnerCommands, rect: Rect4, card: Option<usize>) {
    let node = Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..node_at(rect) };
    w.spawn((node, ItemFace::default(), KtcItem(card))).with_children(|c| {
        spawn_item_back(c, 0.0);
        c.spawn((Node { flex_shrink: 0.0, ..default() }, ImageNode::default(), Visibility::Hidden, KtcIcon(card)));
        spawn_item_ring(c, 0.0);
    });
}

pub fn spawn_ktc_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let mut art = Art { files, images };
    let mut root = commands.spawn((
        Node { display: Display::None, ..node_at((0.0, 0.0, MAIN.2, MAIN.3)) },
        art.panel(MAIN_IMG),
        GlobalZIndex(UiLayer::DOCK_LEFT),
        UiBlocker,
        UiSurface::new(UiSurfaceKind::KtcPanel, UiLayer::DOCK_LEFT),
        KtcRoot,
    ));
    root.with_children(|w| {
        for (path, (l, t, aw, ah)) in ARROWS {
            let (aw, ah) = art.size(path).unwrap_or((aw, ah));
            w.spawn((node_at((l, t, aw, ah)), art.picture(path, ARROW_DISABLED)));
        }
        w.spawn((line_at(PAGE_TEXT), text("", LABEL_RGB, Align::Center), KtcText::Page));
        for i in 0..CARDS {
            w.spawn((node_at(part_of_card(i, (0.0, 0.0, CARD_SIZE.0, CARD_SIZE.1))), art.picture(CARD_IMG, 0)));
            spawn_item_box(w, part_of_card(i, CARD_ITEM), Some(i));
            for (rect, color, align, tag) in [
                (CARD_NAME, NAME_RGB, Align::Center, KtcText::Name(i)),
                (CARD_LIST_LABEL, LABEL_RGB, Align::Left, KtcText::ListLabel(i)),
                (CARD_PRICE_LABEL, LABEL_RGB, Align::Left, KtcText::PriceLabel(i)),
                (CARD_LIST, LIST_RGB, Align::Right, KtcText::List(i)),
                (CARD_PRICE, PRICE_RGB, Align::Right, KtcText::Price(i)),
            ] {
                w.spawn((line_at(part_of_card(i, rect)), text("", color, align), tag));
            }
        }
        KtcBtn::all().filter(|b| !b.in_cart()).for_each(|b| art.spawn_btn(w, b));
    });

    let mut cart = commands.spawn((
        Node { display: Display::None, ..node_at((0.0, 0.0, CART.2, CART.3)) },
        art.panel(CART_IMG),
        GlobalZIndex(UiLayer::DOCK_LEFT),
        UiBlocker,
        UiSurface::new(UiSurfaceKind::KtcCart, UiLayer::DOCK_LEFT),
        KtcCartRoot,
    ));
    cart.with_children(|w| {
        let title = "Vật phẩm    Tên      Số lượng     Đơn giá";
        w.spawn((line_at(CART_TITLE), text(title, LABEL_RGB, Align::Left)));
        for (rect, label) in CART_LABELS {
            w.spawn((line_at(rect), text(label, LABEL_RGB, Align::Left)));
        }
        w.spawn((node_at(ROW), art.picture(ROW_IMG, 0)));
        spawn_item_box(w, ROW_ITEM, None);
        for (rect, color, tag) in [
            (ROW_NAME, NAME_RGB, KtcText::RowName),
            (ROW_PRICE, ROW_RGB, KtcText::RowPrice),
            (ROW_COUNT, ROW_RGB, KtcText::Count),
            (CART_OWN, PRICE_RGB, KtcText::Own),
            (CART_COST, PRICE_RGB, KtcText::Cost),
            (CART_LEFT, LEFT_RGB, KtcText::Left),
        ] {
            w.spawn((line_at(rect), BackgroundColor::default(), text("", color, Align::Center), tag));
        }
        KtcBtn::CART.into_iter().for_each(|b| art.spawn_btn(w, b));
    });
}

#[allow(clippy::too_many_arguments)]
pub fn update_ktc(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut kb: MessageReader<KeyboardInput>,
    audio: Res<Audio>,
    net: Res<Net>,
    metrics: Res<UiLayoutMetrics>,
    windows: Res<MovedWindows>,
    stats: Res<PlayerStats>,
    catalog: Res<ShopCatalog>,
    mut shop: ResMut<ShopState>,
    mut p0: ResMut<P0State>,
    mut pointer: ResMut<UiPointerState>,
) {
    if !f.in_game || !shop.ktc_open() {
        kb.clear();
        p0.ktc = KtcState::default();
        return;
    }
    let modal = pointer.active_modal.is_some();
    let state = &mut p0.ktc;
    let view = View::new(&catalog);
    let buy = |state: &mut KtcState| {
        let commands = state.confirm(&view, &stats);
        if !commands.is_empty() {
            audio.play_ui(UiSound::PickPutItem);
        }
        for cmd in commands {
            let _ = net.tx.send(cmd);
        }
    };

    state.key_used = false;
    for ev in kb.read().filter(|ev| ev.state.is_pressed()) {
        if modal || !(state.cart_open && state.focus) {
            continue;
        }
        state.key_used = true;
        match &ev.logical_key {
            Key::Enter => buy(state),
            Key::Backspace => state.change_count(|n| n / 10),
            _ => {
                for d in ev.text.iter().flat_map(|t| t.chars()).filter_map(|c| c.to_digit(10)) {
                    // `MaxLen=2`: a third digit is not written.
                    state.change_count(|n| if n < 10 { n * 10 + d as u16 } else { n });
                }
            }
        }
    }

    let cart = pointer.allows(UiSurfaceKind::KtcCart);
    let on_window = cart || pointer.allows(UiSurfaceKind::KtcPanel);
    let window = if cart { MovableWindow::KtcCart } else { MovableWindow::Ktc };
    let p = pointer.cursor_logical.filter(|_| on_window).map(|c| (c - windows.place(window, &metrics)) / SCALE);
    let hot = p.and_then(|p| hot_at(p, cart));
    if matches!(hot, Some(Hot::Btn(b)) if hot != state.hot && state.enabled(b, &view, &stats)) {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    state.hot = hot;
    if mouse.just_pressed(MouseButton::Left) {
        state.pressed = hot;
        state.focus = state.cart_open && cart;
    }
    if !mouse.just_released(MouseButton::Left) {
        return;
    }
    let pressed = state.pressed.take();
    let surface = if cart { UiSurfaceKind::KtcCart } else { UiSurfaceKind::KtcPanel };
    if !on_window || !pointer.allows_left(surface) {
        return;
    }
    pointer.consume_left();
    let Some(Hot::Btn(btn)) = hot.filter(|_| hot == pressed) else { return };
    if !state.enabled(btn, &view, &stats) {
        return;
    }
    match btn {
        KtcBtn::Tab(i) => (state.tab, state.page) = (i, 0),
        KtcBtn::PrevPage => state.page -= 1,
        KtcBtn::NextPage => state.page += 1,
        KtcBtn::Buy(i) => {
            if let Some(index) = state.card(&view, i) {
                state.open_cart(index);
            }
        }
        KtcBtn::Cart => {
            if let Some(good) = state.good {
                state.open_cart(good.index);
            }
        }
        KtcBtn::More => return state.change_count(|n| n + 1),
        KtcBtn::Less => return state.change_count(|n| n.saturating_sub(1)),
        KtcBtn::Remove => state.drop_good(),
        KtcBtn::CartClose => {
            state.close_cart();
        }
        KtcBtn::Confirm => return buy(state),
        KtcBtn::Close => {
            shop.open = false;
            p0.ktc = KtcState::default();
            let _ = net.tx.send("shop_close".into());
        }
    }
    audio.play_ui(UiSound::WndOpenClose);
}

/// The size of a picture in an item box.
fn icon_size(image: &Image) -> (f32, f32) {
    let (w, h) = (image.width() as f32, image.height() as f32);
    let fit = (ICON_MAX / w.max(h)).min(1.0);
    (w * fit, h * fit)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_ktc(
    p0: Res<P0State>,
    shop: Res<ShopState>,
    stats: Res<PlayerStats>,
    catalog: Res<ShopCatalog>,
    mouse: Res<ButtonInput<MouseButton>>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut roots: Query<(&mut Node, Has<KtcCartRoot>), (Or<(With<KtcRoot>, With<KtcCartRoot>)>, Without<KtcIcon>)>,
    mut faces: Query<(&KtcItem, &mut ItemFace)>,
    mut icons: Query<(&KtcIcon, &mut Node, &mut ImageNode, &mut Visibility), Without<KtcBtnArt>>,
    mut btns: Query<(&KtcBtnArt, &mut ImageNode, &mut Visibility), Without<KtcIcon>>,
    mut labels: Query<(&KtcBtnLabel, &mut BitmapText), Without<KtcText>>,
    mut texts: Query<(&KtcText, &mut BitmapText, Option<&mut BackgroundColor>)>,
) {
    let state = &p0.ktc;
    let open = shop.ktc_open();
    for (mut node, is_cart) in &mut roots {
        let on = open && (!is_cart || state.cart_open);
        let want = if on { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    if !open {
        return;
    }

    let view = View::new(&catalog);
    let good = state.good.and_then(|g| view.entries.get(g.index));
    let shown = |card: Option<usize>| match card {
        Some(i) => state.card(&view, i).map(|g| &view.entries[g]),
        None => good,
    };
    for (item, mut face) in &mut faces {
        let hot = state.hot == Some(item.0.map_or(Hot::CartItem, Hot::Item));
        let want = shown(item.0).map(|e| ItemFace { back: item_back(&e.preview, &stats, hot), glow: item_glow(&e.preview) });
        face.set_if_neq(want.unwrap_or_default());
    }
    for (icon, mut node, mut img, mut vis) in &mut icons {
        let path = shown(icon.0).and_then(|e| e.icon_spr.as_deref());
        let handle = path.and_then(|p| load_icon(&files, &mut images, &mut icon_cache, p));
        vis.set_if_neq(if handle.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(h) = handle.filter(|h| img.image != *h) {
            if let Some((w, h)) = images.get(&h).map(icon_size) {
                (node.width, node.height) = (Val::Px(w * SCALE), Val::Px(h * SCALE));
            }
            img.image = h;
        }
    }

    let held = mouse.pressed(MouseButton::Left);
    let look = |btn: KtcBtn| {
        let hot = state.hot == Some(Hot::Btn(btn));
        let down = held && hot && state.pressed == state.hot;
        (state.enabled(btn, &view, &stats), hot, down)
    };
    for (art, mut img, mut vis) in &mut btns {
        let spec = art.btn.spec();
        let (enabled, hot, down) = look(art.btn);
        let frame = match art.btn {
            KtcBtn::Tab(i) if i == state.tab => spec.down,
            _ => btn_frame(&spec, enabled, hot, down),
        };
        let empty_tab = matches!(art.btn, KtcBtn::Tab(_)) && !enabled;
        vis.set_if_neq(if empty_tab { Visibility::Hidden } else { Visibility::Inherited });
        if let Some(h) = art.frames.get(frame).or(art.frames.first()).filter(|h| img.image != **h) {
            img.image = h.clone();
        }
    }
    for (label, mut t) in &mut labels {
        let mut want = t.clone();
        let (enabled, hot, down) = look(label.0);
        let (_, [normal, over, select, disabled]) = label.0.label();
        let selected = matches!(label.0, KtcBtn::Tab(i) if i == state.tab);
        want.color = rgb(match (enabled, selected || down, hot) {
            (false, ..) => disabled,
            (_, true, _) => select,
            (_, _, true) => over,
            _ => normal,
        });
        want.border = label.0.label_border(enabled);
        if let KtcBtn::Tab(i) = label.0 {
            want.text = view.tabs.get(i).map(|(name, _)| name.to_string()).unwrap_or_default();
        }
        t.set_if_neq(want);
    }

    // `0x413e60` writes the unit of the money that the shop takes. Our server takes lượng.
    let money = |n: i64| format!("{n} lượng");
    let bill = state.bill(&view, &stats);
    let of_bill = |value: fn(&Bill) -> i64| bill.as_ref().map(value).map(money).unwrap_or_default();
    let of_card = |i: usize, value: &dyn Fn(&ShopEntryView) -> String| shown(Some(i)).map(value).unwrap_or_default();
    for (kind, mut t, back) in &mut texts {
        let mut want = t.clone();
        want.text = match *kind {
            KtcText::Page if view.pages(state.tab) == 0 => "_/_".into(),
            KtcText::Page => format!("{}/{}", state.page + 1, view.pages(state.tab)),
            KtcText::Name(i) => of_card(i, &|e| e.name.clone()),
            KtcText::ListLabel(i) => of_card(i, &|_| "Giá gốc:".into()),
            KtcText::PriceLabel(i) => of_card(i, &|_| "Giá thực:".into()),
            // SHXT 2006 has no discounts, so both prices are the same.
            KtcText::List(i) | KtcText::Price(i) => of_card(i, &|e| money(e.price as i64)),
            KtcText::RowName => good.map(|e| e.name.clone()).unwrap_or_default(),
            KtcText::RowPrice => good.map(|e| money(e.price as i64)).unwrap_or_default(),
            KtcText::Count => state.good.map(|g| g.count.to_string()).unwrap_or_default(),
            KtcText::Own => of_bill(|b| b.own),
            KtcText::Cost => of_bill(|b| b.cost),
            KtcText::Left => {
                want.color = rgb(if bill.as_ref().is_some_and(|b| b.left() < 0) { SHORT_RGB } else { LEFT_RGB });
                of_bill(Bill::left)
            }
        };
        // A name that is too long shows its start.
        let room = match kind {
            KtcText::Name(_) => Some(CARD_NAME.2),
            KtcText::RowName => Some(ROW_NAME.2),
            _ => None,
        };
        if let Some(room) = room {
            let long = want.text.chars().count() as f32 * FONT / 2.0 > room;
            want.align = if long { Align::Left } else { Align::Center };
        }
        t.set_if_neq(want);
        if let (KtcText::Count, Some(mut back)) = (kind, back) {
            let (r, g, b, a) = FOCUS_RGBA;
            let color = if state.focus { Color::srgba_u8(r, g, b, a) } else { Color::NONE };
            back.set_if_neq(BackgroundColor(color));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_ui::PotionCatalog;
    use crate::ui::Ini;
    use bevy::input::{keyboard::NativeKeyCode, ButtonState};

    fn client_files() -> Option<Files> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        root.is_dir().then(|| Files::scan(&root))
    }

    fn mid((l, t, w, h): Rect4) -> Vec2 {
        Vec2::new(l + w / 2.0, t + h / 2.0)
    }

    /// Good `n` of the catalog costs `price`.
    fn good(n: usize, (genre, detail, particular): (u16, u16, u16), price: i32) -> ShopEntryView {
        let line = format!("{n} {genre} {detail} 0 1 1 -1 0 0 0 0 0 0 none good.spr g0:1:1:1:1:1:0:0 Good");
        let mut preview = crate::inv_ui::ClientItem::parse_fields(&line.split_whitespace().collect::<Vec<_>>()).unwrap();
        (preview.genre, preview.detail, preview.particular) = (genre as _, detail as _, particular as _);
        ShopEntryView {
            buy_key: format!("good_{n}"),
            name: format!("Good {n}"),
            subtitle: String::new(),
            price,
            icon_spr: None,
            stackable: false,
            width: 1,
            height: 1,
            preview,
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_is_the_one_of_the_ini() {
        let Some(files) = client_files() else { return };
        let (shop, cart) = (Ini::load(&files, "UiSuperShop"), Ini::load(&files, "UiShopPing"));
        let str_of = |ini: &Ini, sec: &str, key: &str| ini.find(sec).and_then(|s| s.str(key)).map(str::to_string);
        let nums = |ini: &Ini, sec: &str, key: &str| -> Vec<f32> {
            let v = str_of(ini, sec, key).unwrap_or_else(|| panic!("[{sec}] {key}"));
            v.split(',').map(|n| n.trim().parse().unwrap()).collect()
        };
        let has = |ini: &Ini, sec: &str, (l, t, w, h): Rect4| {
            let num = |key: &str| nums(ini, sec, key)[0];
            assert_eq!((l, t, w), (num("Left"), num("Top"), num("Width")), "[{sec}]");
            if h != LINE {
                assert_eq!(h, num("Height"), "[{sec}]");
            }
        };
        let color = |ini: &Ini, sec: &str, key: &str, (r, g, b): Rgb| {
            assert_eq!(nums(ini, sec, key), [r as f32, g as f32, b as f32], "[{sec}] {key}");
        };
        let btn = |ini: &Ini, sec: &str, btn: KtcBtn, rect: Rect4| {
            has(ini, sec, rect);
            let (s, (label, [normal, over, select, disabled])) = (btn.spec(), btn.label());
            let num = |key: &str| str_of(ini, sec, key).map(|v| v.trim().parse::<usize>().unwrap());
            assert_eq!((Some(s.up), Some(s.down)), (num("Up"), num("Down")), "[{sec}]");
            assert_eq!(s.over, num("Over").filter(|&o| o != s.up), "[{sec}]");
            assert_eq!(label, str_of(ini, sec, "Label").unwrap_or_default().trim(), "[{sec}]");
            if !label.is_empty() {
                for (key, rgb) in [("Color", normal), ("OverColor", over), ("SelectColor", select), ("DisableColor", disabled)] {
                    color(ini, sec, key, rgb);
                }
            }
        };
        has(&shop, "Main", MAIN);
        has(&shop, "Left", ARROWS[0].1);
        has(&shop, "Right", ARROWS[1].1);
        has(&shop, "PageInfo", PAGE_TEXT);
        has(&shop, "SellType", TAB);
        let (_, [normal, over, select, disabled]) = KtcBtn::Tab(0).label();
        for (key, rgb) in [("Color", normal), ("OverColor", over), ("SelectColor", select), ("DisableColor", disabled)] {
            color(&shop, "SellType", key, rgb);
        }
        for (sec, b) in [("LeftBtn", KtcBtn::PrevPage), ("RightBtn", KtcBtn::NextPage), ("CloseBtn", KtcBtn::Close), ("ShoppingCart", KtcBtn::Cart)] {
            btn(&shop, sec, b, b.rect());
        }
        btn(&shop, "MarketGoods_Buy", KtcBtn::Buy(0), CARD_BUY);
        assert_eq!(nums(&shop, "MarketGoods", "Start"), [CARD_START.0, CARD_START.1]);
        assert_eq!(nums(&shop, "MarketGoods", "Diff"), [CARD_DIFF.0, CARD_DIFF.1]);
        assert_eq!((CARD_SIZE.0, CARD_SIZE.1), (nums(&shop, "MarketGoods", "Width")[0], nums(&shop, "MarketGoods", "Height")[0]));
        has(&shop, "MarketGoods_ItemBox", CARD_ITEM);
        for (sec, rect, rgb) in [
            ("MarketGoods_GoodsName", CARD_NAME, NAME_RGB),
            ("MarketGoods_OriginalPrice", CARD_LIST_LABEL, LABEL_RGB),
            ("MarketGoods_Price", CARD_PRICE_LABEL, LABEL_RGB),
            ("MarketGoods_OriginalPrice_Number", CARD_LIST, LIST_RGB),
            ("MarketGoods_Price_Number", CARD_PRICE, PRICE_RGB),
        ] {
            has(&shop, sec, rect);
            color(&shop, sec, "Color", rgb);
        }

        has(&cart, "Main", CART);
        has(&cart, "GoodsInfo", ROW);
        has(&cart, "GoodsInfo_ItemBox", ROW_ITEM);
        btn(&cart, "ConfirmBuy", KtcBtn::Confirm, KtcBtn::Confirm.rect());
        btn(&cart, "GoodsInfo_DelItem", KtcBtn::Remove, KtcBtn::Remove.rect());
        btn(&cart, "GoodsInfo_AddCount", KtcBtn::More, KtcBtn::More.rect());
        btn(&cart, "GoodsInfo_DelCount", KtcBtn::Less, KtcBtn::Less.rect());
        let close = KtcBtn::CartClose.rect();
        btn(&cart, "CloseBtn", KtcBtn::CartClose, (close.0, close.1, 543.0, close.3));
        for (sec, rect, rgb) in [
            ("Title", CART_TITLE, LABEL_RGB),
            ("GoodsInfo_GoodsName", ROW_NAME, NAME_RGB),
            ("GoodsInfo_TotalPrice", ROW_PRICE, ROW_RGB),
            ("GoodsInfo_CountEdit", ROW_COUNT, ROW_RGB),
            ("TotalCostValueText", CART_OWN, PRICE_RGB),
            ("TotalSaveValueText", CART_COST, PRICE_RGB),
        ] {
            has(&cart, sec, rect);
            color(&cart, sec, "Color", rgb);
        }
        has(&cart, "OwnValueText", CART_LEFT);
        for (sec, (rect, label)) in ["TotalCostTitleText", "TotalSaveTitleText", "OwnTitleText"].into_iter().zip(CART_LABELS) {
            has(&cart, sec, rect);
            assert_eq!(str_of(&cart, sec, "Text").map(|t| t.trim().to_string()).as_deref(), Some(label));
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_art_is_in_the_client_data() {
        let Some(files) = client_files() else { return };
        let btns = KtcBtn::all().map(|b| b.spec()).map(|s| (s.path, s.up.max(s.down).max(s.over.unwrap_or(0))));
        let pictures = [(MAIN_IMG, 0), (CART_IMG, 0), (CARD_IMG, 0), (ROW_IMG, 0), (ARROWS[0].0, ARROW_DISABLED), (ARROWS[1].0, ARROW_DISABLED)];
        for (path, last) in btns.chain(pictures) {
            let mut images = Assets::<Image>::default();
            assert!(crate::ui::load_spr_frames(&files, &mut images, path).len() > last, "{path}");
        }
        let size = |path: &str| files.spr(path).map(|s| (s.width as f32, s.height as f32)).unwrap();
        assert_eq!(size(MAIN_IMG), (MAIN.2, MAIN.3));
        assert_eq!(size(CART_IMG), (CART.2, CART.3));
        assert_eq!(size(CARD_IMG), CARD_SIZE);
        assert_eq!(size(KtcBtn::CartClose.spec().path), (354.0, 30.0));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_goods_of_the_client_are_in_three_tabs_and_have_a_picture() {
        let Some(files) = client_files() else { return };
        let catalog = ShopCatalog::load(&files, &PotionCatalog::load(&files));
        let view = View::new(&catalog);
        assert_eq!(view.tabs.iter().map(|(name, _)| *name).collect::<Vec<_>>(), TAB_NAMES);
        assert_eq!((view.goods(1).len(), view.goods(2).len()), (4, 28));
        let mut all: Vec<usize> = view.tabs.iter().flat_map(|(_, g)| g.clone()).collect();
        all.sort();
        assert_eq!(all, (0..view.entries.len()).collect::<Vec<_>>(), "each good is in one tab");
        for e in view.entries {
            assert!(e.icon_spr.as_deref().is_some_and(|p| files.spr(p).is_some()), "{}", e.name);
        }
    }

    #[test]
    fn a_big_picture_is_made_smaller_and_a_small_one_stays() {
        let image = |w, h| Image::new_target_texture(w, h, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None);
        assert_eq!(icon_size(&image(16, 20)), (16.0, 20.0));
        assert_eq!(icon_size(&image(40, 80)), (10.0, 20.0));
    }

    struct Client {
        world: World,
        schedule: Schedule,
        sent: std::sync::mpsc::Receiver<String>,
    }

    impl Client {
        /// 20 potions (goods 0 to 19) of 10 lượng, a dress of 100 (good 20) and a stone of 15 (good 21).
        fn new(cash: i32) -> Self {
            let mut world = World::new();
            let (tx, sent) = std::sync::mpsc::channel();
            let (_, rx) = std::sync::mpsc::channel();
            world.insert_resource(Net { tx, rx: std::sync::Mutex::new(rx) });
            world.insert_resource(Form { in_game: true, ..Default::default() });
            world.insert_resource(Audio::silent());
            world.insert_resource(ShopState { open: true, shop_id: 0, ..Default::default() });
            let mut goods: Vec<_> = (0..20).map(|n| good(n, (6, 0, 1), 10)).collect();
            goods.push(good(20, (0, 2, 28), 100));
            goods.push(good(21, (4, 238, 0), 15));
            world.insert_resource(ShopCatalog { shops: HashMap::from([(0, goods)]) });
            world.insert_resource(PlayerStats { cash, ..Default::default() });
            world.init_resource::<P0State>();
            world.init_resource::<UiLayoutMetrics>();
            world.init_resource::<MovedWindows>();
            world.init_resource::<ButtonInput<MouseButton>>();
            world.init_resource::<Messages<KeyboardInput>>();
            world.init_resource::<UiPointerState>();
            let mut schedule = Schedule::default();
            schedule.add_systems(update_ktc);
            Self { world, schedule, sent }
        }

        fn ktc(&self) -> &KtcState {
            &self.world.resource::<P0State>().ktc
        }

        fn frame(&mut self) -> Vec<String> {
            self.world.resource_mut::<UiPointerState>().left_consumed = false;
            self.schedule.run(&mut self.world);
            self.world.resource_mut::<ButtonInput<MouseButton>>().clear();
            self.sent.try_iter().collect()
        }

        fn point(&mut self, cart: bool, p: Vec2) {
            let window = if cart { MovableWindow::KtcCart } else { MovableWindow::Ktc };
            let at = self.world.resource::<MovedWindows>().place(window, self.world.resource()) + p * SCALE;
            let mut pointer = self.world.resource_mut::<UiPointerState>();
            pointer.cursor_logical = Some(at);
            pointer.top_surface = Some(if cart { UiSurfaceKind::KtcCart } else { UiSurfaceKind::KtcPanel });
        }

        fn click(&mut self, btn: KtcBtn) -> Vec<String> {
            self.point(btn.in_cart(), mid(btn.rect()));
            self.world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            self.frame();
            self.world.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
            self.frame()
        }

        fn key(&mut self, logical_key: Key, text: Option<&str>) -> Vec<String> {
            let key_code = KeyCode::Unidentified(NativeKeyCode::Unidentified);
            let (text, state, window) = (text.map(Into::into), ButtonState::Pressed, Entity::PLACEHOLDER);
            self.world.write_message(KeyboardInput { key_code, logical_key, state, text, repeat: false, window });
            self.frame()
        }

        fn digits(&mut self, digits: &str) {
            for d in digits.split_inclusive(|_| true) {
                assert!(self.key(Key::Character(d.into()), Some(d)).is_empty());
            }
        }

        fn count(&self) -> Option<u16> {
            self.ktc().good.map(|g| g.count)
        }
    }

    #[test]
    fn the_pages_stop_at_both_ends_and_a_tab_starts_at_the_first_page() {
        let mut c = Client::new(0);
        c.click(KtcBtn::PrevPage);
        assert_eq!(c.ktc().page, 0);
        c.click(KtcBtn::NextPage);
        c.click(KtcBtn::NextPage);
        assert_eq!(c.ktc().page, 1, "21 goods are on two pages");
        c.click(KtcBtn::Buy(6));
        assert!(!c.ktc().cart_open, "this card is empty");
        c.click(KtcBtn::Tab(1));
        assert_eq!((c.ktc().tab, c.ktc().page), (1, 0));
        c.click(KtcBtn::Tab(2));
        assert_eq!(c.ktc().tab, 1, "there are no books");
        c.click(KtcBtn::Buy(0));
        assert_eq!(c.ktc().good, Some(Good { index: 21, count: 1 }));
    }

    #[test]
    fn the_count_is_typed_or_changed_and_bought_in_parts() {
        let mut c = Client::new(1000);
        c.click(KtcBtn::Buy(3));
        assert!(c.ktc().has_keyboard());
        c.key(Key::Backspace, None);
        assert!(c.key(Key::Enter, None).is_empty(), "nothing to buy");
        c.digits("4x57");
        assert_eq!(c.count(), Some(45), "two digits");
        c.click(KtcBtn::More);
        c.click(KtcBtn::Less);
        c.click(KtcBtn::Less);
        assert_eq!(c.click(KtcBtn::Confirm), ["buy good_3 20", "buy good_3 20", "buy good_3 4"]);
        assert!(!c.ktc().cart_open && c.count().is_none());
    }

    #[test]
    fn equipment_is_bought_one_by_one() {
        let mut c = Client::new(1000);
        c.click(KtcBtn::NextPage);
        c.click(KtcBtn::Buy(5));
        c.click(KtcBtn::More);
        assert_eq!(c.key(Key::Enter, None), ["buy good_20", "buy good_20"]);
        assert!(c.ktc().has_keyboard(), "the same Enter must not open the chat");
        c.frame();
        assert!(!c.ktc().has_keyboard());
    }

    #[test]
    fn i_cannot_buy_more_than_my_money() {
        let mut c = Client::new(25);
        c.click(KtcBtn::Buy(0));
        c.digits("0");
        c.key(Key::Backspace, None);
        c.click(KtcBtn::More);
        c.click(KtcBtn::More);
        assert_eq!(c.count(), Some(3));
        assert!(c.click(KtcBtn::Confirm).is_empty() && c.key(Key::Enter, None).is_empty());
        c.click(KtcBtn::Less);
        assert_eq!(c.click(KtcBtn::Confirm), ["buy good_0 2"]);
    }

    #[test]
    fn the_box_keeps_its_good_until_it_is_removed() {
        let mut c = Client::new(1000);
        c.click(KtcBtn::Cart);
        assert!(!c.ktc().cart_open, "nothing was chosen yet");
        c.click(KtcBtn::Buy(0));
        c.click(KtcBtn::More);
        c.click(KtcBtn::CartClose);
        assert!(!c.ktc().cart_open);
        c.click(KtcBtn::Cart);
        assert_eq!((c.ktc().cart_open, c.count()), (true, Some(2)));
        c.click(KtcBtn::Buy(1));
        assert_eq!(c.count(), Some(1), "another good starts again");
        c.click(KtcBtn::Remove);
        assert!(!c.ktc().cart_open && c.count().is_none());
    }

    #[test]
    fn a_button_needs_the_press_and_the_release() {
        let mut c = Client::new(1000);
        c.point(false, mid(KtcBtn::Buy(0).rect()));
        c.world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        c.world.resource_mut::<ButtonInput<MouseButton>>().clear();
        c.world.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        c.frame();
        assert!(!c.ktc().cart_open, "the press was before the window opened");
        assert_eq!(c.click(KtcBtn::Close), ["shop_close"]);
        assert!(!c.world.resource::<ShopState>().open);
    }

    /// The windows are spawned once, so every change of the state must reach their nodes.
    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_windows_follow_the_state() {
        let Some(files) = client_files() else { return };
        let mut c = Client::new(25);
        c.world.insert_resource(files);
        c.world.init_resource::<Assets<Image>>();
        let mut setup = Schedule::default();
        setup.add_systems(|mut c: Commands, f: Res<Files>, mut i: ResMut<Assets<Image>>| spawn_ktc_ui(&mut c, &f, &mut i));
        setup.run(&mut c.world);
        c.click(KtcBtn::Buy(2));
        c.digits("5");
        let mut sync = Schedule::default();
        sync.add_systems(sync_ktc);
        sync.run(&mut c.world);

        let text = |c: &mut Client, want: fn(&KtcText) -> bool| {
            let mut texts = c.world.query::<(&KtcText, &BitmapText)>();
            texts.iter(&c.world).find(|(k, _)| want(k)).unwrap().1.clone()
        };
        assert_eq!(text(&mut c, |k| matches!(k, KtcText::Page)).text, "1/2");
        assert_eq!(text(&mut c, |k| matches!(k, KtcText::Name(14))).text, "Good 14");
        assert_eq!(text(&mut c, |k| matches!(k, KtcText::Price(0))).text, "10 lượng");
        assert_eq!(text(&mut c, |k| matches!(k, KtcText::Count)).text, "15");
        assert_eq!(text(&mut c, |k| matches!(k, KtcText::Cost)).text, "150 lượng");
        let left = text(&mut c, |k| matches!(k, KtcText::Left));
        assert_eq!((left.text.as_str(), left.color), ("-125 lượng", rgb(SHORT_RGB)));

        let shown = |c: &mut Client| {
            let mut roots = c.world.query_filtered::<(&Node, Has<KtcCartRoot>), Or<(With<KtcRoot>, With<KtcCartRoot>)>>();
            roots.iter(&c.world).filter(|(n, _)| n.display == Display::Flex).count()
        };
        assert_eq!(shown(&mut c), 2);
        c.click(KtcBtn::CartClose);
        sync.run(&mut c.world);
        assert_eq!(shown(&mut c), 1);
        c.world.resource_mut::<ShopState>().shop_id = 5;
        sync.run(&mut c.world);
        assert_eq!(shown(&mut c), 0, "another shop has the normal window");
    }
}
