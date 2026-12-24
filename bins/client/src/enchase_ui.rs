//! Khảm nạm window of VLOFFLINE (`KUiEnchase`): five pages with boxes for the materials. The
//! places, texts and pictures come from `UiEnchase.ini` and the ini file of each page.
//!
//! The materials stay in the bag of the player until the server takes them. The window only
//! remembers their IDs, and the bag does not draw them, so closing the window returns them.

use std::collections::HashMap;

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bag_layout::{btn_frame, BtnSpec, CELL, SCALE};
use crate::bitmap_font::BitmapText;
use crate::chat_ui::ChatState;
use crate::files::Files;
use crate::hud_ui::{PlayerStats, UiBlocker};
use crate::inv_ui::{rgb, spawn_ini_text, stack_text, sync_item_icon, ClientItem, HeldItem, HeldOrigin, InvSlotRef, InventoryState};
use crate::item_face::{item_back, item_glow, spawn_item_back, spawn_item_ring, ItemFace, GRID_INSET};
use crate::item_hover::{CELL_PUT_DOWN, CELL_REFUSED};
use crate::p0_ui::P0State;
use crate::rich_text::{self, RichLine, Slider, SliderPart};
use crate::ui::{Ini, Rect4};
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};
use crate::window_drag::{MovableWindow, MovedWindows};
use crate::{Form, Net};

/// `[Main]` of `UiEnchase.ini`: place on the 800x600 screen and size.
pub const WINDOW: Rect4 = Rect4 { x: 132.0, y: 100.0, w: 433.0, h: 301.0 };
/// Above and below the pages the window can be held, except on its tabs and buttons.
const PAGE_TOP: f32 = 24.0;
const PAGE_BOTTOM: f32 = 276.0;
/// `[VTPurpleTitle]` and `[VTPurplePreview]` of the loose `UiEnchase.ini` of VLOFFLINE. The
/// ini in its pak has rules that fit the prices of the 6.0 scripts, but not these two texts.
const TITLE: Rect4 = Rect4 { x: 22.0, y: 3.0, w: 380.0, h: 18.0 };
const TITLE_RGB: (u8, u8, u8) = (255, 220, 120);
const PREVIEW: Rect4 = Rect4 { x: 20.0, y: 276.0, w: 110.0, h: 19.0 };
const PREVIEW_RGB: (u8, u8, u8) = (228, 214, 174);
const PREVIEW_OVER_RGB: (u8, u8, u8) = (255, 235, 160);
/// Menu of the "Tinh luyện" tab (`0x47c600`), under the tab.
const MENU: [&str; 3] =
    ["Luyện chế Huyền tinh khoáng thạch", "Thăng cấp Huyền tinh khoáng thạch", "Thăng cấp Khoáng thạch thuộc tính"];
const MENU_AT: Rect4 = Rect4 { x: 98.0, y: 44.0, w: 214.0, h: 54.0 };
const MENU_ROW: f32 = 18.0;

const LABEL_FONT: f32 = 12.0;
const GUIDE_LINE: f32 = 16.0;
/// The action button is over the lowest part of `[GuideList]`.
const GUIDE_ROWS: usize = 12;
/// `Interval` of the effect sprites, in seconds.
const EFFECT_STEP: f32 = 0.06;
const EXTRA_COLS: usize = 2;
const EXTRA_CELLS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    Upgrade,
    #[default]
    Compound,
    Distill,
    Forge,
    Enchase,
}

impl Tab {
    const ALL: [Tab; 5] = [Tab::Upgrade, Tab::Compound, Tab::Distill, Tab::Forge, Tab::Enchase];

    /// Ini file of the page.
    fn page(self) -> &'static str {
        match self {
            Tab::Upgrade => "分页图谱",
            Tab::Compound => "分页合成",
            Tab::Distill => "分页提取",
            Tab::Forge => "分页打造",
            Tab::Enchase => "分页镶嵌",
        }
    }

    /// Section of the tab in `UiEnchase.ini`, and of the action button in the page.
    fn button(self) -> &'static str {
        match self {
            Tab::Upgrade => "UpgradeBtn",
            Tab::Compound => "CompoundBtn",
            Tab::Distill => "DistillBtn",
            Tab::Forge => "ForgeBtn",
            Tab::Enchase => "EnchaseBtn",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Material in the order of the request.
    Main(usize),
    /// Cell of the optional materials.
    Extra(usize),
    /// The new stone or ore.
    Product,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hot {
    Tab(Tab),
    Menu(usize),
    Slot(Slot),
    Action,
    Cancel,
    Close,
    Preview,
}

#[derive(Default)]
pub struct EnchaseState {
    pub open: bool,
    tab: Tab,
    /// Choice of the "Tinh luyện" menu.
    mode: usize,
    menu: bool,
    main: [Option<u32>; 3],
    extra: [Option<u32>; EXTRA_CELLS],
    product: Option<u32>,
    /// Seconds since the action started; the request goes out when the effect ends.
    effect: Option<f32>,
    /// Answer of the server: action, code, ID of the new item.
    result: Option<(u8, i32, u32)>,
    hot: Option<Hot>,
    guide_top: usize,
    dragging: bool,
    /// Text of the stones and ores from the server, by item ID. `None` = asked, no answer yet.
    descs: HashMap<u32, Option<Vec<(String, Color)>>>,
}

impl EnchaseState {
    pub fn show(&mut self) {
        self.close();
        self.open = true;
    }

    /// The materials go back to the bag.
    pub fn close(&mut self) {
        let descs = std::mem::take(&mut self.descs);
        *self = Self { descs, ..default() };
    }

    fn clear(&mut self) {
        (self.main, self.extra, self.product, self.effect) = ([None; 3], [None; EXTRA_CELLS], None, None);
    }

    fn turn_to(&mut self, tab: Tab, mode: usize) {
        self.clear();
        (self.tab, self.mode, self.menu, self.guide_top, self.dragging) = (tab, mode, false, 0, false);
    }

    /// The bag does not show an item that lies in the window.
    pub fn holds(&self, uid: u32) -> bool {
        self.open && self.main.iter().chain(&self.extra).chain([&self.product]).any(|u| *u == Some(uid))
    }

    fn cell(&mut self, slot: Slot) -> &mut Option<u32> {
        match slot {
            Slot::Main(i) => &mut self.main[i],
            Slot::Extra(i) => &mut self.extra[i],
            Slot::Product => &mut self.product,
        }
    }

    fn at(&self, slot: Slot) -> Option<u32> {
        match slot {
            Slot::Main(i) => self.main[i],
            Slot::Extra(i) => self.extra[i],
            Slot::Product => self.product,
        }
    }

    pub fn hovered_uid(&self) -> Option<u32> {
        match self.hot {
            Some(Hot::Slot(slot)) if self.open => self.at(slot),
            _ => None,
        }
    }

    pub fn desc(&self, uid: u32) -> Option<&[(String, Color)]> {
        self.descs.get(&uid)?.as_deref()
    }

    /// Forgets the items that left the bag.
    fn sync_bag(&mut self, bag: &[ClientItem]) {
        for cell in self.main.iter_mut().chain(&mut self.extra).chain([&mut self.product]) {
            *cell = cell.filter(|uid| bag.iter().any(|i| i.uid == *uid));
        }
    }

    /// `EQUIP_UPGRADE_TYPE` of the page. The "Nâng cấp" tab of VLOFFLINE raises the level of
    /// equipment, which this game does not have; here it raises stones and ores.
    fn kind(&self, bag: &[ClientItem]) -> u8 {
        match self.tab {
            Tab::Compound => self.mode as u8,
            Tab::Upgrade => {
                let first = self.main.iter().flatten().next();
                let ore = first.and_then(|uid| bag.iter().find(|i| i.uid == *uid)).is_some_and(is_line_ore);
                if ore { 2 } else { 1 }
            }
            Tab::Distill => 3,
            Tab::Forge => 4,
            Tab::Enchase => 5,
        }
    }

    fn main_count(&self) -> usize {
        if self.tab == Tab::Forge { 2 } else { 3 }
    }

    /// `None` while a box for a needed material is empty.
    fn request(&self, verb: &str, bag: &[ClientItem]) -> Option<String> {
        let main = self.main[..self.main_count()].iter().copied().collect::<Option<Vec<u32>>>()?;
        let extra: Vec<u32> = self.extra.iter().flatten().copied().collect();
        let list = |v: &[u32]| v.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(",");
        Some(format!("{verb} {} {} {}", self.kind(bag), list(&main), list(&extra)).trim_end().to_string())
    }

    /// Which items a box takes (`foundryresdemand.ini`). The server checks the rest.
    fn fits(&self, slot: Slot, it: &ClientItem) -> bool {
        let normal = it.genre == 0 && it.quality < 2;
        let jewel = matches!(it.detail, 3 | 4 | 9);
        let armour = matches!(it.detail, 0..=2 | 5..=8);
        match (slot, self.tab) {
            _ if self.effect.is_some() => false,
            (Slot::Product, _) => false,
            (Slot::Extra(_), _) => match it.genre {
                6 => matches!(it.particular, 122..=124 | 398),
                4 => matches!(it.detail, 238..=240),
                _ => false,
            },
            (Slot::Main(_), Tab::Upgrade) => is_stone(it) || is_line_ore(it),
            (Slot::Main(i), Tab::Compound) => match self.mode {
                0 => normal && it.detail == [3, 4, 9][i],
                1 => is_stone(it),
                _ => is_line_ore(it),
            },
            (Slot::Main(0), Tab::Distill) => normal && (armour || jewel),
            (Slot::Main(0), Tab::Forge) => normal && armour,
            (Slot::Main(0), Tab::Enchase) => it.genre == 0 && it.quality == 3 && armour,
            (Slot::Main(1), _) => is_stone(it),
            (Slot::Main(_), Tab::Distill) => it.genre == 6 && matches!(it.particular, 149..=154),
            (Slot::Main(_), _) => is_line_ore(it),
        }
    }

    /// Name of the material on an empty box.
    fn label(&self, slot: Slot) -> &'static str {
        const JEWELS: [&str; 3] = ["Nhẫn", "Dây chuyền/hộ thân phù", "Ngọc bội/hương nang"];
        const STONES: [&str; 3] = ["Huyền tinh 1", "Huyền tinh 2", "Huyền tinh 3"];
        const ORES: [&str; 3] = ["Khoáng thạch 1", "Khoáng thạch 2", "Khoáng thạch 3"];
        match (self.tab, slot) {
            (Tab::Compound, Slot::Main(i)) => [JEWELS, STONES, ORES][self.mode][i],
            (Tab::Upgrade, Slot::Main(i)) => ORES[i],
            (Tab::Distill, Slot::Main(i)) => ["Trang bị màu xanh", "Huyền tinh", "Nguyên khoáng"][i],
            (Tab::Forge, Slot::Main(i)) => ["Trang bị xanh trắng", "Huyền tinh", ""][i],
            (Tab::Enchase, Slot::Main(i)) => ["Phôi tím", "Huyền tinh", "Đá thuộc tính"][i],
            (_, Slot::Extra(_)) => "Có thể chọn nguyên liệu",
            (_, Slot::Product) => "",
        }
    }

    /// Keys of `[RuleInfo]`.
    fn rules(&self) -> &'static [&'static str] {
        match self.tab {
            Tab::Upgrade => &["UpCryolite", "UpPropMine"],
            Tab::Compound => [&["Compound"], &["UpCryolite"], &["UpPropMine"]][self.mode],
            Tab::Distill => &["Distill"],
            Tab::Forge => &["Forge"],
            Tab::Enchase => &["Enchase"],
        }
    }

    pub fn handle_server_line(&mut self, msg: &str) -> bool {
        if msg == "enchase_open" {
            self.show();
        } else if let Some(rest) = msg.strip_prefix("enchase_result ") {
            let mut n = rest.split_whitespace().map(|v| v.parse::<i64>().unwrap_or(0));
            let mut next = || n.next().unwrap_or(0);
            self.result = Some((next() as u8, next() as i32, next() as u32));
        } else if let Some((uid, text)) = msg.strip_prefix("itemdesc ").and_then(|r| r.split_once(' ')) {
            let chars = rich_text::parse(text, Color::WHITE);
            let lines = chars
                .split(|c| c.0 == '\n')
                .filter(|l| !l.is_empty())
                .map(|l| (l.iter().map(|c| c.0).collect::<String>(), l[0].1))
                .collect();
            self.descs.insert(uid.parse().unwrap_or(0), Some(lines));
        } else {
            return false;
        }
        true
    }
}

/// Huyền Tinh Khoáng Thạch.
fn is_stone(it: &ClientItem) -> bool {
    it.genre == 6 && it.particular == 147
}

/// Khoáng thạch thuộc tính.
fn is_line_ore(it: &ClientItem) -> bool {
    it.genre == 6 && matches!(it.particular, 200..=205)
}

struct Page {
    slots: Vec<(Slot, Rect4)>,
    /// `[ItemBox]`.
    extra: Option<Rect4>,
    action: Rect4,
    cancel: Rect4,
    guide: Rect4,
    slider: Slider,
    effects: Vec<Rect4>,
    label: (Color, Color),
    guide_color: (Color, Color),
    /// `[ReturnInfo]`, by key.
    returns: HashMap<i32, String>,
}

/// All places in original pixels of the window.
#[derive(Resource)]
pub struct EnchaseLayout {
    tabs: [Rect4; 5],
    close: Rect4,
    rules: HashMap<String, String>,
    pages: [Page; 5],
    effect_frames: usize,
}

fn moved(r: Rect4, by: Rect4) -> Rect4 {
    Rect4 { x: r.x + by.x, y: r.y + by.y, ..r }
}

impl Page {
    fn load(files: &Files, tab: Tab) -> Self {
        let ini = Ini::load(files, tab.page());
        let main = ini.rect("Main");
        let rect = |name: &str| moved(ini.rect(name), main);
        let boxes = ["Box1", "Box2", "Box3"].map(rect);
        let mut slots: Vec<(Slot, Rect4)> = match tab {
            // The page has a box for equipment and one for a stone. Two stones share the first.
            Tab::Upgrade => {
                let half = Rect4 { h: (boxes[0].h - 1.0) / 2.0, ..boxes[0] };
                let low = Rect4 { y: half.y + half.h + 1.0, ..half };
                [half, low, boxes[1]].into_iter().enumerate().map(|(i, r)| (Slot::Main(i), r)).collect()
            }
            _ => boxes.into_iter().enumerate().filter(|(_, r)| r.w > 0.0).map(|(i, r)| (Slot::Main(i), r)).collect(),
        };
        slots.extend(["NewOre", "NewMineBox"].into_iter().filter(|n| ini.find(n).is_some()).map(|n| (Slot::Product, rect(n))));
        let extra = ini.find("ItemBox").map(|_| rect("ItemBox"));
        if let Some(b) = extra {
            slots.extend((0..EXTRA_CELLS).map(|i| {
                let (x, y) = ((i % EXTRA_COLS) as f32, (i / EXTRA_COLS) as f32);
                (Slot::Extra(i), Rect4 { x: b.x + x * CELL, y: b.y + y * CELL, w: CELL, h: CELL })
            }));
        }
        let thumb = ini.rect("GuideList_Scroll_Btn");
        let cancel = if ini.find("CancelBtn").is_some() { "CancelBtn" } else { "CancleBtn" };
        let effects = ["Effect_0", "Effect_1", "Effect_2", "EquipEffect", "ConsumeEffect"];
        Self {
            slots,
            extra,
            action: rect(tab.button()),
            cancel: rect(cancel),
            guide: rect("GuideList"),
            slider: Slider {
                bar: rect("GuideList_Scroll"),
                begin: ini.num("GuideList_Scroll", "SlideBegin"),
                end: ini.num("GuideList_Scroll", "SlideEnd"),
                thumb: Vec2::new(thumb.w, thumb.h),
            },
            effects: effects.into_iter().filter(|n| ini.find(n).is_some()).map(rect).collect(),
            label: (ini.color("TextColor", "Font"), ini.color("TextColor", "Border")),
            guide_color: (ini.color("GuideList", "MsgColor"), ini.color("GuideList", "MsgBorderColor")),
            returns: ini
                .find("ReturnInfo")
                .into_iter()
                .flat_map(|s| &s.keys)
                .filter_map(|(k, v)| Some((k.parse().ok()?, v.clone())))
                .collect(),
        }
    }
}

impl EnchaseLayout {
    pub fn load(files: &Files) -> Self {
        let ini = Ini::load(files, "UiEnchase");
        Self {
            tabs: Tab::ALL.map(|t| ini.rect(t.button())),
            close: ini.rect("CloseBtn"),
            rules: ini.find("RuleInfo").map(|s| s.keys.clone()).unwrap_or_default(),
            pages: Tab::ALL.map(|t| Page::load(files, t)),
            effect_frames: 0,
        }
    }

    fn page(&self, state: &EnchaseState) -> &Page {
        &self.pages[state.tab as usize]
    }

    fn hot_at(&self, state: &EnchaseState, p: Vec2) -> Option<Hot> {
        if state.menu && MENU_AT.contains(p) {
            return Some(Hot::Menu((((p.y - MENU_AT.y) / MENU_ROW) as usize).min(MENU.len() - 1)));
        }
        let page = self.page(state);
        let fixed = [
            (Hot::Close, self.close),
            (Hot::Preview, PREVIEW),
            (Hot::Action, page.action),
            (Hot::Cancel, page.cancel),
        ];
        let tabs = Tab::ALL.into_iter().zip(self.tabs).map(|(t, r)| (Hot::Tab(t), r));
        let slots = page.slots.iter().map(|(s, r)| (Hot::Slot(*s), *r));
        tabs.chain(fixed).chain(slots).find(|(_, r)| r.contains(p)).map(|(h, _)| h)
    }

    /// The materials and the rule of the page, in lines that fit the list.
    fn guide(&self, state: &EnchaseState) -> Vec<RichLine> {
        let page = self.page(state);
        let text = state.rules().iter().filter_map(|k| self.rules.get(&k.to_ascii_lowercase()));
        let text = text.map(String::as_str).collect::<Vec<_>>().join("<enter><enter>");
        // Font 14 is drawn at 17 px, 8.5 px for a character.
        rich_text::wrap(&rich_text::parse(&text, page.guide_color.0), (page.guide.w * SCALE / 8.5) as usize)
    }

    fn guide_max(&self, state: &EnchaseState) -> usize {
        self.guide(state).len().saturating_sub(GUIDE_ROWS)
    }

    /// `KScriptEnchaser` counts its results from -1, `[ReturnInfo]` from 1.
    fn result_text(&self, kind: u8, code: i32) -> Option<&str> {
        let tab = match kind {
            0..=2 => Tab::Compound,
            3 => Tab::Distill,
            4 => Tab::Forge,
            _ => Tab::Enchase,
        };
        self.pages[tab as usize].returns.get(&(code + 2)).map(String::as_str)
    }
}

/// The window itself is under this point (original pixels), and not a tab, a button or a page.
pub fn is_bare_at(p: Vec2) -> bool {
    p.y < PAGE_TOP || (p.y >= PAGE_BOTTOM && !PREVIEW.contains(p) && !(145.0..=265.0).contains(&p.x))
}

#[derive(Component)]
pub struct EnchaseRoot;

#[derive(Component)]
pub struct PageRoot(Tab);

#[derive(Component)]
pub struct SlotTile(Tab, Slot);

#[derive(Component)]
pub struct SlotIcon(Tab, Slot);

#[derive(Component)]
pub struct EnchaseMenu;

#[derive(Component)]
pub struct MenuRow(usize);

#[derive(Component)]
pub struct GuideThumb(Tab);

#[derive(Component)]
pub struct EffectImage(Vec<Handle<Image>>);

#[derive(Component)]
pub struct EnchaseBtn {
    hot: Hot,
    spec: BtnSpec,
    frames: Vec<Handle<Image>>,
}

#[derive(Component)]
pub enum EnchaseText {
    Label(Tab, Slot),
    Count(Tab, Slot),
    Guide(Tab, usize),
    Preview,
}

fn at(r: Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.x * SCALE),
        top: Val::Px(r.y * SCALE),
        width: Val::Px(r.w * SCALE),
        height: Val::Px(r.h * SCALE),
        ..default()
    }
}

fn centred(r: Rect4) -> Node {
    Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..at(r) }
}

fn tuple(r: Rect4) -> (f32, f32, f32, f32) {
    (r.x, r.y, r.w, r.h)
}

pub fn spawn_enchase_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let mut layout = EnchaseLayout::load(files);
    let main = Ini::load(files, "UiEnchase");
    let image = |ini: &Ini, section: &str| ini.find(section).and_then(|s| s.str("Image")).unwrap_or_default().to_string();
    let button = |ini: &Ini, section: &str, hot: Hot, images: &mut Assets<Image>| {
        let over = ini.find(section).and_then(|s| s.num("Over")).map(|v| v as usize);
        let spec = BtnSpec { path: "", left: 0.0, top: 0.0, w: 0.0, h: 0.0, up: 0, down: 1, over, disable: None };
        EnchaseBtn { hot, spec, frames: crate::ui::load_spr_frames(files, images, &image(ini, section)) }
    };
    let picture = |frame: Option<Handle<Image>>| frame.map(ImageNode::new).unwrap_or_else(|| ImageNode::solid_color(Color::NONE));

    let window = Rect4 { x: 0.0, y: 0.0, ..WINDOW };
    let mut root = commands.spawn((
        Node { display: Display::None, ..at(window) },
        picture(crate::ui::load_spr_frame(files, images, &image(&main, "Main"), 0)),
        GlobalZIndex(UiLayer::DOCK_LEFT),
        UiBlocker,
        UiSurface::new(UiSurfaceKind::EnchasePanel, UiLayer::DOCK_LEFT),
        EnchaseRoot,
    ));
    root.with_children(|w| {
        w.spawn(centred(TITLE)).with_children(|c| {
            c.spawn(BitmapText::label("Khảm nạm trang bị tím", LABEL_FONT * SCALE, rgb(TITLE_RGB)));
        });
        for (tab, rect) in Tab::ALL.into_iter().zip(layout.tabs) {
            let btn = button(&main, tab.button(), Hot::Tab(tab), images);
            w.spawn((at(rect), picture(btn.frames.first().cloned()), btn));
        }
        let close = button(&main, "CloseBtn", Hot::Close, images);
        w.spawn((at(layout.close), picture(close.frames.first().cloned()), close));
        spawn_ini_text(w, tuple(PREVIEW), LABEL_FONT, PREVIEW_RGB, "Xem tỷ lệ", EnchaseText::Preview);

        for (tab, page) in Tab::ALL.into_iter().zip(&layout.pages) {
            let ini = Ini::load(files, tab.page());
            w.spawn((Node { display: Display::None, ..at(window) }, PageRoot(tab))).with_children(|p| {
                p.spawn((at(ini.rect("Main")), picture(crate::ui::load_spr_frame(files, images, &image(&ini, "Main"), 0))));
                for (slot, rect) in &page.slots {
                    if *slot != Slot::Product && !matches!(slot, Slot::Extra(_)) {
                        spawn_label(p, *rect, tab, *slot);
                    }
                }
                if let Some(rect) = page.extra {
                    spawn_label(p, rect, tab, Slot::Extra(0));
                }
                for (slot, rect) in &page.slots {
                    p.spawn((centred(*rect), ItemFace::default(), SlotTile(tab, *slot))).with_children(|c| {
                        spawn_item_back(c, GRID_INSET);
                        c.spawn((ImageNode::default(), Node::default(), Visibility::Hidden, SlotIcon(tab, *slot)));
                        c.spawn((
                            BitmapText::label("", 9.0 * SCALE, Color::WHITE),
                            Node { position_type: PositionType::Absolute, right: Val::Px(1.0), bottom: Val::Px(0.0), ..default() },
                            EnchaseText::Count(tab, *slot),
                        ));
                        spawn_item_ring(c, GRID_INSET);
                    });
                }
                for row in 0..GUIDE_ROWS {
                    let line = Rect4 { y: page.guide.y + row as f32 * GUIDE_LINE, h: GUIDE_LINE, ..page.guide };
                    p.spawn((at(line), BitmapText::default(), EnchaseText::Guide(tab, row)));
                }
                let bar = page.slider;
                p.spawn((
                    at(Rect4 { x: bar.bar.x, y: bar.thumb_y(0, 0), w: bar.thumb.x, h: bar.thumb.y }),
                    picture(crate::ui::load_spr_frame(files, images, &image(&ini, "GuideList_Scroll_Btn"), 0)),
                    GuideThumb(tab),
                ));
                let cancel = if ini.find("CancelBtn").is_some() { "CancelBtn" } else { "CancleBtn" };
                for (hot, section, rect) in [(Hot::Action, tab.button(), page.action), (Hot::Cancel, cancel, page.cancel)] {
                    let btn = button(&ini, section, hot, images);
                    p.spawn((at(rect), picture(btn.frames.first().cloned()), btn));
                }
                let effect = ["Effect_0", "ConsumeEffect", "EquipEffect"].into_iter().find(|n| ini.find(n).is_some());
                let frames = crate::ui::load_spr_frames(files, images, &image(&ini, effect.unwrap_or_default()));
                layout.effect_frames = layout.effect_frames.max(frames.len());
                for rect in &page.effects {
                    p.spawn((at(*rect), ImageNode::default(), Visibility::Hidden, EffectImage(frames.clone())));
                }
            });
        }

        w.spawn((
            Node { display: Display::None, border: UiRect::all(Val::Px(1.0)), ..at(MENU_AT) },
            BackgroundColor(Color::srgba(0.06, 0.05, 0.03, 0.97)),
            BorderColor::all(rgb(PREVIEW_RGB)),
            EnchaseMenu,
        ))
        .with_children(|m| {
            for (i, text) in MENU.into_iter().enumerate() {
                let row = Rect4 { x: 0.0, y: i as f32 * MENU_ROW, w: MENU_AT.w, h: MENU_ROW };
                m.spawn(centred(row)).with_children(|c| {
                    c.spawn((BitmapText::label(text, LABEL_FONT * SCALE, rgb(PREVIEW_RGB)), MenuRow(i)));
                });
            }
        });
    });
    commands.insert_resource(layout);
}

fn spawn_label(p: &mut ChildSpawnerCommands, rect: Rect4, tab: Tab, slot: Slot) {
    // A small box is narrower than its text.
    let wide = Rect4 { x: rect.x + rect.w / 2.0 - 40.0, w: 80.0, ..rect };
    let rect = if rect.w < 50.0 { wide } else { rect };
    p.spawn(centred(rect)).with_children(|c| {
        let text = BitmapText::label("", LABEL_FONT, Color::WHITE).wrapped(rect.w * SCALE);
        c.spawn((BitmapText { align: crate::bitmap_font::Align::Center, ..text }, EnchaseText::Label(tab, slot)));
    });
}

#[allow(clippy::too_many_arguments)]
pub fn update_enchase(
    f: Res<Form>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    audio: Res<Audio>,
    net: Res<Net>,
    layout: Res<EnchaseLayout>,
    metrics: Res<UiLayoutMetrics>,
    windows: Res<MovedWindows>,
    mut p0: ResMut<P0State>,
    mut inv: ResMut<InventoryState>,
    mut chat: ResMut<ChatState>,
    mut pointer: ResMut<UiPointerState>,
) {
    let notches: f32 =
        wheel.read().map(|w| if w.unit == MouseScrollUnit::Line { w.y } else { w.y / 20.0 }).sum();
    let state = &mut p0.enchase;
    if !f.in_game {
        *state = EnchaseState::default();
        return;
    }

    // The text of a stone or an ore is made by its script on the server.
    let on_bag = pointer.allows(UiSurfaceKind::InventoryPanel);
    let in_bag = match inv.hovered {
        Some(InvSlotRef::Bag(i)) if on_bag => inv.bag.get(i).map(|it| it.uid),
        _ => None,
    };
    if let Some(it) = in_bag.or(state.hovered_uid()).and_then(|uid| inv.bag.iter().find(|i| i.uid == uid)) {
        let has_text = is_stone(it) || is_line_ore(it) || (it.genre == 6 && matches!(it.particular, 149..=154));
        if has_text && !state.descs.contains_key(&it.uid) {
            state.descs.insert(it.uid, None);
            let _ = net.tx.send(format!("itemdesc {}", it.uid));
        }
    }

    state.sync_bag(&inv.bag);
    if let Some((kind, code, uid)) = state.result.take() {
        if let Some(text) = layout.result_text(kind, code) {
            chat.push_sys(text);
        }
        if state.open && uid != 0 && kind == state.kind(&inv.bag) {
            let has_product = layout.page(state).slots.iter().any(|(s, _)| *s == Slot::Product);
            let slot = if has_product { Slot::Product } else { Slot::Main(0) };
            *state.cell(slot) = Some(uid);
        }
    }
    if !state.open {
        state.hot = None;
        return;
    }

    if let Some(t) = state.effect {
        let t = t + time.delta_secs();
        state.effect = Some(t);
        if t >= layout.effect_frames as f32 * EFFECT_STEP {
            state.effect = None;
            if let Some(cmd) = state.request("enchase", &inv.bag) {
                let _ = net.tx.send(cmd);
            }
        }
    }

    let on_window = pointer.allows(UiSurfaceKind::EnchasePanel);
    let origin = windows.place(MovableWindow::Enchase, &metrics);
    let p = pointer.cursor_logical.filter(|_| on_window).map(|c| (c - origin) / SCALE);
    let hot = p.and_then(|p| layout.hot_at(state, p));
    if hot.is_some_and(|h| !matches!(h, Hot::Slot(_))) && hot != state.hot {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    state.hot = hot;

    let max = layout.guide_max(state);
    let slider = layout.page(state).slider;
    if on_window && notches != 0.0 {
        state.guide_top = if notches > 0.0 { state.guide_top.saturating_sub(1) } else { state.guide_top + 1 };
    }
    state.dragging &= mouse.pressed(MouseButton::Left);
    if let Some(part) = p.filter(|_| mouse.just_pressed(MouseButton::Left)).and_then(|p| slider.part_at(p)) {
        match part {
            SliderPart::Up => state.guide_top = state.guide_top.saturating_sub(1),
            SliderPart::Down => state.guide_top += 1,
            SliderPart::Track => state.dragging = true,
        }
    }
    if let Some(p) = p.filter(|_| state.dragging) {
        state.guide_top = slider.top_at(p.y, max);
    }
    state.guide_top = state.guide_top.min(max);

    if !mouse.just_released(MouseButton::Left) || !pointer.allows_left(UiSurfaceKind::EnchasePanel) {
        return;
    }
    pointer.consume_left();
    let menu_was_open = std::mem::take(&mut state.menu);
    let Some(hot) = hot else { return };
    if let Hot::Slot(slot) = hot {
        click_slot(state, &mut inv, slot, &audio);
        return;
    }
    audio.play_ui(UiSound::WndOpenClose);
    match hot {
        Hot::Tab(Tab::Compound) => state.menu = !menu_was_open,
        Hot::Tab(tab) => state.turn_to(tab, 0),
        Hot::Menu(mode) => state.turn_to(Tab::Compound, mode),
        Hot::Close => state.close(),
        Hot::Cancel => state.clear(),
        // The materials are in use.
        Hot::Action | Hot::Preview if state.effect.is_some() => {}
        Hot::Action | Hot::Preview => match state.request("enchase_preview", &inv.bag) {
            None => {
                const LACK: i32 = 4;
                chat.push_sys(layout.result_text(state.kind(&inv.bag), LACK).unwrap_or_default());
            }
            Some(cmd) if hot == Hot::Preview => {
                let _ = net.tx.send(cmd);
            }
            Some(_) => state.effect = Some(0.0),
        },
        Hot::Slot(_) => {}
    }
}

/// Puts the item of the mouse in the box and takes the one that lay there.
fn click_slot(state: &mut EnchaseState, inv: &mut InventoryState, slot: Slot, audio: &Audio) {
    if state.effect.is_some() {
        return;
    }
    let old = state.at(slot);
    let new = match inv.held {
        // Only an item of the bag can lie in the window.
        Some(h) if h.origin != HeldOrigin::Bag => return,
        Some(h) if !inv.bag.iter().any(|i| i.uid == h.uid && state.fits(slot, i)) => return,
        held => held.map(|h| h.uid),
    };
    if old.is_none() && new.is_none() {
        return;
    }
    *state.cell(slot) = new;
    inv.held = old.map(|uid| HeldItem { origin: HeldOrigin::Bag, uid });
    audio.play_ui(UiSound::PickPutItem);
}

fn show(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_enchase(
    p0: Res<P0State>,
    inv: Res<InventoryState>,
    stats: Res<PlayerStats>,
    layout: Res<EnchaseLayout>,
    mouse: Res<ButtonInput<MouseButton>>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<EnchaseRoot>>,
        Query<(&PageRoot, &mut Node)>,
        Query<&mut Node, With<EnchaseMenu>>,
        Query<(&GuideThumb, &mut Node)>,
        Query<(&SlotIcon, &mut Node, &mut ImageNode, &mut Visibility)>,
        Query<(&EffectImage, &mut ImageNode, &mut Visibility)>,
        Query<(&EnchaseBtn, &mut ImageNode)>,
    )>,
    mut tiles: Query<(&SlotTile, &mut ItemFace)>,
    mut texts: Query<(&EnchaseText, &mut BitmapText), Without<MenuRow>>,
    mut rows: Query<(&MenuRow, &mut BitmapText)>,
) {
    let state = &p0.enchase;
    for mut node in &mut nodes.p0() {
        show(&mut node, state.open);
    }
    if !state.open {
        return;
    }
    let page = layout.page(state);
    for (root, mut node) in &mut nodes.p1() {
        show(&mut node, root.0 == state.tab);
    }
    for mut node in &mut nodes.p2() {
        show(&mut node, state.menu);
    }
    let guide = layout.guide(state);
    for (thumb, mut node) in &mut nodes.p3() {
        if thumb.0 == state.tab {
            let y = Val::Px(page.slider.thumb_y(state.guide_top, guide.len().saturating_sub(GUIDE_ROWS)) * SCALE);
            if node.top != y {
                node.top = y;
            }
        }
    }

    let item = |tab: Tab, slot: Slot| {
        let uid = state.at(slot).filter(|_| tab == state.tab)?;
        inv.bag.iter().find(|i| i.uid == uid)
    };
    let held = inv.held.and_then(|h| Some((h.origin, inv.find_held_item(&p0)?)));
    for (tile, mut face) in &mut tiles {
        let hot = tile.0 == state.tab && state.hot == Some(Hot::Slot(tile.1));
        let it = item(tile.0, tile.1);
        let back = match held.filter(|_| hot) {
            Some((HeldOrigin::Bag, held)) if state.fits(tile.1, held) => CELL_PUT_DOWN,
            Some(_) => CELL_REFUSED,
            None => it.map_or(Color::NONE, |it| item_back(it, &stats, hot)),
        };
        face.set_if_neq(ItemFace { back, glow: it.and_then(item_glow) });
    }
    for (icon, mut node, mut img, mut vis) in &mut nodes.p4() {
        sync_item_icon(item(icon.0, icon.1), &files, &mut images, &mut icon_cache, &mut node, &mut img, &mut vis);
    }
    let frame = state.effect.map(|t| (t / EFFECT_STEP) as usize);
    for (effect, mut img, mut vis) in &mut nodes.p5() {
        let picture = frame.and_then(|i| effect.0.get(i));
        vis.set_if_neq(if picture.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(h) = picture.filter(|h| img.image != **h) {
            img.image = h.clone();
        }
    }
    let pressed = mouse.pressed(MouseButton::Left);
    for (btn, mut img) in &mut nodes.p6() {
        let on = matches!(btn.hot, Hot::Tab(t) if t == state.tab);
        let frame = if on { btn.spec.down } else { btn_frame(&btn.spec, true, state.hot == Some(btn.hot), pressed) };
        if let Some(h) = btn.frames.get(frame).filter(|h| img.image != **h) {
            img.image = h.clone();
        }
    }

    for (kind, mut t) in &mut texts {
        let mut want = t.clone();
        match *kind {
            EnchaseText::Label(tab, slot) if tab == state.tab => {
                let used = match slot {
                    Slot::Extra(_) => state.extra.iter().any(Option::is_some),
                    slot => state.at(slot).is_some(),
                };
                want.text = if used { String::new() } else { state.label(slot).into() };
                (want.color, want.border) = page.label;
            }
            EnchaseText::Count(tab, slot) => {
                want.text = item(tab, slot).filter(|it| it.count > 1).map(stack_text).unwrap_or_default();
            }
            EnchaseText::Guide(tab, row) if tab == state.tab => {
                want = guide.get(state.guide_top + row).map(|l| l.label((14.0 * SCALE) as u32, None)).unwrap_or_default();
                want.border = page.guide_color.1;
            }
            EnchaseText::Preview => {
                want.color = rgb(if state.hot == Some(Hot::Preview) { PREVIEW_OVER_RGB } else { PREVIEW_RGB });
                want.border = rgb((12, 10, 6));
            }
            _ => {}
        }
        t.set_if_neq(want);
    }
    for (row, mut t) in &mut rows {
        let color = rgb(if state.hot == Some(Hot::Menu(row.0)) { PREVIEW_OVER_RGB } else { PREVIEW_RGB });
        if t.color != color {
            t.color = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client_files() -> Option<Files> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = root.is_dir().then(|| Files::scan(&root))?;
        // The window art is not in the SHXT 2006 client; see `DATA.md`.
        files.text(r"\Ui\ui3\UiEnchase.ini").is_some().then_some(files)
    }

    fn item(uid: u32, genre: u8, detail: u16, particular: u16, quality: u8) -> ClientItem {
        ClientItem { uid, genre, detail, particular, quality, count: 1, ..Default::default() }
    }

    struct Client {
        world: World,
        schedule: Schedule,
        sent: std::sync::mpsc::Receiver<String>,
    }

    impl Client {
        /// The open window with these items in the bag.
        fn new(bag: Vec<ClientItem>) -> Option<Self> {
            let mut layout = EnchaseLayout::load(&client_files()?);
            layout.effect_frames = 27;
            let (tx, sent) = std::sync::mpsc::channel();
            let (_, rx) = std::sync::mpsc::channel();
            let mut world = World::new();
            world.insert_resource(Net { tx, rx: std::sync::Mutex::new(rx) });
            world.insert_resource(Form { in_game: true, ..Default::default() });
            world.insert_resource(Audio::silent());
            world.insert_resource(layout);
            world.insert_resource(crate::ui_manager::compute_layout(1280.0, 720.0, true, false, false));
            world.insert_resource(InventoryState { bag, ..Default::default() });
            world.insert_resource(UiPointerState { top_surface: Some(UiSurfaceKind::EnchasePanel), ..Default::default() });
            world.init_resource::<Time>();
            world.init_resource::<MovedWindows>();
            world.init_resource::<P0State>();
            world.init_resource::<ChatState>();
            world.init_resource::<ButtonInput<MouseButton>>();
            world.init_resource::<Messages<MouseWheel>>();
            world.resource_mut::<P0State>().handle_server_line("enchase_open");
            let mut schedule = Schedule::default();
            schedule.add_systems(update_enchase);
            Some(Self { world, schedule, sent })
        }

        fn state(&mut self) -> &mut EnchaseState {
            &mut self.world.resource_mut::<P0State>().into_inner().enchase
        }

        fn click(&mut self, hot: Hot) {
            let layout = self.world.resource::<EnchaseLayout>();
            let state = &self.world.resource::<P0State>().enchase;
            let r = match hot {
                Hot::Tab(t) => layout.tabs[t as usize],
                Hot::Menu(i) => Rect4 { y: MENU_AT.y + i as f32 * MENU_ROW, h: MENU_ROW - 1.0, ..MENU_AT },
                Hot::Slot(s) => layout.page(state).slots.iter().find(|(o, _)| *o == s).unwrap().1,
                Hot::Action => layout.page(state).action,
                Hot::Cancel => layout.page(state).cancel,
                Hot::Close => layout.close,
                Hot::Preview => PREVIEW,
            };
            let place = self.world.resource::<MovedWindows>().place(MovableWindow::Enchase, self.world.resource());
            let at = place + Vec2::new(r.x + r.w / 2.0, r.y + r.h / 2.0) * SCALE;
            let mut pointer = self.world.resource_mut::<UiPointerState>();
            (pointer.cursor_logical, pointer.left_consumed) = (Some(at), false);
            let mut mouse = self.world.resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(MouseButton::Left);
            mouse.release(MouseButton::Left);
            self.schedule.run(&mut self.world);
            self.world.resource_mut::<ButtonInput<MouseButton>>().clear();
        }

        fn put(&mut self, slot: Slot, uid: u32) {
            self.world.resource_mut::<InventoryState>().held = Some(HeldItem { origin: HeldOrigin::Bag, uid });
            self.click(Hot::Slot(slot));
        }

        fn wait(&mut self, secs: f32) {
            self.world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
            self.schedule.run(&mut self.world);
            self.world.resource_mut::<Time>().advance_by(std::time::Duration::ZERO);
        }

        /// The next command, without the questions for the text of an item under the mouse.
        fn sent(&self) -> Option<String> {
            self.sent.try_iter().find(|cmd| !cmd.starts_with("itemdesc "))
        }

        fn held(&self) -> Option<u32> {
            self.world.resource::<InventoryState>().held.map(|h| h.uid)
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_places_are_the_ones_of_the_ini_files() {
        let Some(files) = client_files() else { return };
        let ini = Ini::load(&files, "UiEnchase");
        assert_eq!(tuple(ini.rect("Main")), tuple(WINDOW));
        let layout = EnchaseLayout::load(&files);
        assert_eq!(layout.tabs.map(|r| r.x), [19.0, 98.0, 177.0, 256.0, 336.0]);
        let slots = |t: Tab| layout.pages[t as usize].slots.iter().map(|(s, r)| (*s, tuple(*r))).collect::<Vec<_>>();
        // Page at 18,43 or 18,42.
        assert_eq!(slots(Tab::Compound), [
            (Slot::Main(0), (107.0, 66.0, 55.0, 54.0)),
            (Slot::Main(1), (43.0, 176.0, 55.0, 54.0)),
            (Slot::Main(2), (168.0, 176.0, 55.0, 54.0)),
            (Slot::Product, (116.0, 145.0, 33.0, 33.0)),
        ]);
        assert_eq!(slots(Tab::Forge), [
            (Slot::Main(0), (100.0, 90.0, 55.0, 111.0)),
            (Slot::Main(1), (198.0, 51.0, 27.0, 27.0)),
        ]);
        let enchase = slots(Tab::Enchase);
        assert_eq!(enchase.len(), 3 + EXTRA_CELLS);
        assert_eq!(enchase[2], (Slot::Main(2), (120.0, 149.0, 27.0, 27.0)));
        assert_eq!(enchase[3], (Slot::Extra(0), (166.0, 86.0, 28.0, 28.0)));
        for (tab, page) in Tab::ALL.into_iter().zip(&layout.pages) {
            assert_eq!(tuple(page.action), (263.0, page.cancel.y, 64.0, 20.0), "{tab:?}");
            assert_eq!(page.returns.len(), 12, "{tab:?}");
            assert!(page.guide.y + GUIDE_ROWS as f32 * GUIDE_LINE <= page.action.y, "{tab:?}");
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_art_and_the_guide_texts_are_in_the_client_data() {
        let Some(files) = client_files() else { return };
        let layout = EnchaseLayout::load(&files);
        for tab in Tab::ALL {
            for ini in [Ini::load(&files, "UiEnchase"), Ini::load(&files, tab.page())] {
                for section in ["Main", "CloseBtn", "Effect_0", "EquipEffect", "ConsumeEffect", tab.button()] {
                    if let Some(path) = ini.find(section).and_then(|s| s.str("Image")) {
                        assert!(files.spr(path).is_some(), "{path}");
                    }
                }
            }
            let state = EnchaseState { tab, ..Default::default() };
            assert!(layout.guide(&state).len() > 5, "{tab:?}");
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn an_enchase_request_goes_out_when_the_effect_ends() {
        let bag = vec![item(1, 0, 2, 0, 3), item(2, 6, 1, 147, 0), item(3, 6, 1, 200, 0), item(4, 6, 1, 122, 0)];
        let Some(mut c) = Client::new(bag) else { return };
        c.click(Hot::Tab(Tab::Enchase));
        c.put(Slot::Main(0), 1);
        c.put(Slot::Main(1), 3);
        assert_eq!((c.held(), c.state().at(Slot::Main(1))), (Some(3), None), "an ore is no Huyền Tinh");
        c.put(Slot::Main(1), 2);
        c.click(Hot::Action);
        assert!(c.sent().is_none() && c.state().effect.is_none(), "the ore is missing");
        c.put(Slot::Main(2), 3);
        c.put(Slot::Extra(5), 4);
        assert!([1, 2, 3, 4].into_iter().all(|uid| c.state().holds(uid)));
        c.click(Hot::Preview);
        assert_eq!(c.sent().as_deref(), Some("enchase_preview 5 1,2,3 4"));

        c.click(Hot::Action);
        c.wait(1.0);
        c.click(Hot::Slot(Slot::Main(0)));
        assert_eq!((c.held(), c.sent().is_none()), (None, true), "the materials are locked");
        c.wait(1.0);
        assert_eq!(c.sent().as_deref(), Some("enchase 5 1,2,3 4"));

        c.world.resource_mut::<InventoryState>().bag = vec![item(9, 0, 2, 0, 3)];
        c.world.resource_mut::<P0State>().handle_server_line("enchase_result 5 0 9");
        c.wait(0.0);
        assert_eq!((c.state().main, c.state().extra), ([Some(9), None, None], [None; EXTRA_CELLS]));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn cancel_close_and_another_tab_return_the_items() {
        let Some(mut c) = Client::new(vec![item(1, 0, 3, 0, 1)]) else { return };
        for out in [Hot::Cancel, Hot::Tab(Tab::Forge), Hot::Close] {
            c.click(Hot::Tab(Tab::Compound));
            c.click(Hot::Menu(0));
            c.put(Slot::Main(0), 1);
            assert!(c.state().holds(1) && c.held().is_none());
            c.click(out);
            assert!(!c.state().holds(1), "{out:?}");
        }
        assert!(!c.state().open && c.sent().is_none());
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn a_click_on_a_full_box_takes_the_item_on_the_mouse() {
        let Some(mut c) = Client::new(vec![item(1, 6, 1, 147, 0), item(2, 6, 1, 147, 0)]) else { return };
        c.click(Hot::Tab(Tab::Compound));
        c.click(Hot::Menu(1));
        c.put(Slot::Main(0), 1);
        c.put(Slot::Main(0), 2);
        assert_eq!((c.held(), c.state().at(Slot::Main(0))), (Some(1), Some(2)));
        c.world.resource_mut::<InventoryState>().held = None;
        c.click(Hot::Slot(Slot::Main(0)));
        assert_eq!((c.held(), c.state().at(Slot::Main(0))), (Some(2), None));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_upgrade_tab_takes_three_stones_or_three_ores() {
        for (particular, kind) in [(147, 1), (204, 2)] {
            let bag = (1..=3).map(|uid| item(uid, 6, 1, particular, 0)).collect();
            let Some(mut c) = Client::new(bag) else { return };
            c.click(Hot::Tab(Tab::Upgrade));
            (0..3).for_each(|i| c.put(Slot::Main(i), i as u32 + 1));
            c.click(Hot::Preview);
            assert_eq!(c.sent().unwrap(), format!("enchase_preview {kind} 1,2,3"));
        }
    }

    #[test]
    fn the_text_of_an_ore_has_the_colours_of_the_script() {
        let mut state = EnchaseState::default();
        assert!(state.handle_server_line("itemdesc 7 <color=blue>Thuộc tính: Sinh lực<enter><color=yellow>Cấp 3"));
        let desc = state.desc(7).unwrap();
        assert_eq!(desc.iter().map(|l| l.0.as_str()).collect::<Vec<_>>(), ["Thuộc tính: Sinh lực", "Cấp 3"]);
        assert_eq!(desc[1].1, Color::srgb_u8(255, 255, 0));
    }
}
