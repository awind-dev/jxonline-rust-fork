//! The popup of items and skills, and the item carried by the mouse.
//!
//! Originals: `MouseHover.cpp` (size and background), `AutoLocateWnd.cpp` (place),
//! `KItem::GetDesc` (text) and `Wnd_DragBegin` / `Wnd_RenderWindows` (carried item).

use std::collections::HashMap;

use bevy::prelude::*;

use crate::bag_layout::{item_rect, SCALE};
use crate::bitmap_font::{text_columns, wrap_words, Align, BitmapText};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    load_icon, quick_slot_icon, HudBtn, HudBtnAction, InGameUiState, MagicItemCatalog, PlayerStats,
    PotionCatalog, SkillCatalog, SkillSlotSide,
};
use crate::inv_ui::{
    activators, bag_or_status_has_pointer, client_faction_id, equip_slot_for_detail, faction_label,
    format_magic_line_with_param3, grid_can_place_items,
    item_grid_pos, accrued_by, series_name, ClientItem, InvSlotRef, InventoryState, BAG_GRID_H,
    BAG_GRID_W, BAG_TABS, EQUIP_SLOT_LABELS,
};
use crate::jx_features::{ShopCatalog, ShopState};
use crate::p0_ui::P0State;
use crate::rich_text::RichLine;
use crate::skill_tooltip::{SkillLevelCache, SkillTexts, SkillTipSource};
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurfaceKind};
use crate::Form;

const FONT: f32 = 12.0;
const LINE_H: f32 = FONT + 1.0;
/// `弹出说明文字.ini`: `Indent` and the background of all parts.
const INDENT: f32 = 6.0;
const BACKGROUND: Color = Color::srgba(0.0, 30.0 / 255.0, 19.0 / 255.0, 0.7);
/// `INFO_MIN_LEN`, in half-width characters.
const MIN_CHARS: usize = 26;
/// Longer lines, such as the item story, wrap.
const MAX_CHARS: usize = 40;
/// `弹出说明文字.ini`: the strip along the top and the bottom, one tile wide.
const BORDER_IMAGE: &str = r"\Spr\Ui\物品装备说明菜单\物品装备说明菜单边条3.spr";
const BORDER: Vec2 = Vec2::new(12.0, 9.0);
const ICON_FRAME: Color = Color::srgb(0.0, 168.0 / 255.0, 120.0 / 255.0);
const ICON_BACK: Color = Color::srgba(0.0, 70.0 / 255.0, 52.0 / 255.0, 0.8);
const CURSOR_H: f32 = 32.0;

/// `[ObjContColor]` of `UiPubLicSetting.ini`.
pub const CELL_MOUSE_OVER: Color = Color::srgba(3.0 / 255.0, 0.0, 68.0 / 255.0, 120.0 / 255.0);
pub const CELL_PUT_DOWN: Color = Color::srgba(138.0 / 255.0, 92.0 / 255.0, 25.0 / 255.0, 120.0 / 255.0);
pub const CELL_NORMAL: Color = Color::srgba(0.0, 93.0 / 255.0, 57.0 / 255.0, 120.0 / 255.0);
pub const CELL_NOT_USEABLE: Color = Color::srgba(97.0 / 255.0, 2.0 / 255.0, 0.0, 120.0 / 255.0);
pub const CELL_REFUSED: Color = Color::srgba(0.48, 0.12, 0.12, 0.92);

// `s_ColorTable` of `Text.cpp`.
const WHITE: Color = Color::WHITE;
const YELLOW: Color = Color::srgb(1.0, 1.0, 0.0);
const RED: Color = Color::srgb(1.0, 0.0, 0.0);
const BLUE: Color = Color::srgb(100.0 / 255.0, 100.0 / 255.0, 1.0);
/// Name colours of the VLOFFLINE `KItem::GetDesc` (`CoreClient.dll` `0x10055640`).
const PURPLE: Color = Color::srgb(170.0 / 255.0, 30.0 / 255.0, 1.0);
const BROKEN: Color = Color::srgb(1.0, 0.0, 66.0 / 255.0);

/// Colours of a line that works and of a hidden line that sleeps, by quality (`0x10056779`).
fn magic_colors(quality: u8) -> (Color, Color) {
    match quality {
        2 => (YELLOW, Color::srgb_u8(123, 125, 90)),
        3 => (PURPLE, Color::srgb_u8(170, 135, 184)),
        _ => (BLUE, Color::srgb_u8(120, 120, 120)),
    }
}

fn series_text_color(series: u8) -> Color {
    match series {
        0 => Color::srgb_u8(246, 255, 117),
        1 => Color::srgb_u8(0, 255, 120),
        2 => Color::srgb_u8(78, 124, 255),
        3 => Color::srgb_u8(255, 90, 0),
        _ => Color::srgb_u8(254, 207, 179),
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TipLine {
    pub text: String,
    pub color: Color,
}

fn line(text: impl Into<String>, color: Color) -> TipLine {
    TipLine { text: text.into(), color }
}

/// The item stories (`m_szIntro`) from the tables of the client; the server does not send them.
#[derive(Resource, Default)]
pub struct ItemStories {
    /// Plain equipment by `(detail, particular, level)`.
    equips: HashMap<(u16, u16, i32), String>,
    /// Everything else by name, with the level when the table has one.
    named: HashMap<(String, Option<i32>), String>,
}

impl ItemStories {
    pub fn load(files: &Files) -> Self {
        let mut out = Self::default();
        for name in [
            "meleeweapon", "rangeweapon", "armor", "ring", "amulet", "boot", "belt", "helm", "cuff", "pendant", "horse",
            "004/goldequip", "potion", "TownPortal", "questkey", "magicscript",
        ] {
            let path = format!("settings/item/{name}.txt");
            let Some(text) = files.text(&path) else {
                warn!("missing {path}; its items have no story");
                continue;
            };
            let mut rows = text.lines().map(|l| l.split('\t').map(str::trim).collect::<Vec<_>>());
            let Some(head) = rows.next() else { continue };
            let col = |n: &str| head.iter().position(|h| *h == n);
            let (c_name, c_story, c_level) = (col("名称"), col("说明文字"), col("等级"));
            let (c_detail, c_particular) = (col("具体类别"), col("详细类别"));
            let equip = !matches!(name, "004/goldequip" | "potion" | "TownPortal" | "questkey" | "magicscript");
            for row in rows {
                let cell = |c: Option<usize>| c.and_then(|c| row.get(c)).copied().unwrap_or("");
                let story = story_text(cell(c_story));
                if story.is_empty() {
                    continue;
                }
                let level = cell(c_level).parse::<i32>().ok();
                if equip {
                    if let (Ok(d), Ok(p), Some(l)) = (cell(c_detail).parse(), cell(c_particular).parse(), level) {
                        out.equips.entry((d, p, l)).or_insert(story);
                    }
                    continue;
                }
                let name = crate::vi::item_name(cell(c_name));
                out.named.entry((name.clone(), level)).or_insert_with(|| story.clone());
                out.named.entry((name, None)).or_insert(story);
            }
        }
        out
    }

    pub fn by_name(&self, name: &str) -> Option<&str> {
        let key = (name.to_string(), None);
        self.named.get(&key).map(String::as_str)
    }

    pub fn of(&self, item: &ClientItem) -> Option<&str> {
        let plain = || (item.genre == 0).then(|| self.equips.get(&(item.detail, item.particular, item.level))).flatten();
        let named = || {
            let key = |level| (item.name.clone(), level);
            self.named.get(&key(Some(item.level))).or_else(|| self.named.get(&key(None)))
        };
        // A golden item shares its numbers with a plain one.
        let story = if item.genre == 0 && item.quality != 2 { plain() } else { named() };
        story.map(String::as_str)
    }
}

/// Keeps the text and the line breaks. Untranslated stories are left out.
fn story_text(raw: &str) -> String {
    if crate::vi::has_cjk(raw) {
        return String::new();
    }
    let mut out = String::new();
    let mut rest = raw;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        // Skill names also stand between these brackets, and stay.
        let tag = rest.find('>').map(|end| &rest[1..end]);
        match tag.map(str::to_ascii_lowercase) {
            Some(t) if t == "enter" => out.push('\n'),
            Some(t) if t.starts_with("color") || t.starts_with("bclr") => {}
            _ => {
                out.push('<');
                rest = &rest[1..];
                continue;
            }
        }
        rest = &rest[tag.map_or(0, str::len) + 2..];
    }
    out.push_str(rest);
    out.trim().to_string()
}

/// `KItemList::EnoughAttrib`: what the player has of the things that an item requires.
#[derive(Clone, Copy)]
struct Meets {
    level: bool,
    strength: bool,
    dexterity: bool,
    sex: bool,
    faction: bool,
}

impl Meets {
    fn new(item: &ClientItem, stats: &PlayerStats) -> Self {
        Self {
            level: stats.level >= item.req_level,
            strength: item.req_str <= 0 || stats.strength >= item.req_str,
            dexterity: item.req_dex <= 0 || stats.dexterity >= item.req_dex,
            sex: item.req_sex.is_none_or(|sex| stats.sex == sex as i32),
            faction: item.req_faction.is_none_or(|f| client_faction_id(&stats.faction) == Some(f)),
        }
    }
}

/// `IIEP_NOT_USEABLE`: equipment that the player cannot wear (`KItemList::CanEquip`).
pub fn is_not_useable(item: &ClientItem, stats: &PlayerStats) -> bool {
    let m = Meets::new(item, stats);
    item.genre == 0 && !(m.level && m.strength && m.dexterity && m.sex && m.faction)
}

/// `KItem::GetDesc`: name, price while trading, element, story, base values, requirements, magic.
pub fn item_lines(
    item: &ClientItem,
    story: Option<&str>,
    worn: Option<usize>,
    stats: &PlayerStats,
    trading: bool,
) -> Vec<TipLine> {
    let name_color = match item.quality {
        _ if item.genre != 0 => WHITE,
        _ if item.is_broken() => BROKEN,
        0 => WHITE,
        1 => BLUE,
        3 => PURPLE,
        _ => YELLOW,
    };
    let mut out = vec![line(item.name.clone(), name_color)];
    if trading && item.is_sellable() {
        out.push(line(format!("Giá: {}", item.sell_price()), WHITE));
    }
    if item.can_be_repaired() {
        let cost = item.repair_price();
        if cost > 0 {
            out.push(line(format!("Giá sửa: {cost} lượng"), YELLOW));
        }
    }
    let story = story.map(|s| line(s, WHITE));
    if item.genre != 0 {
        out.extend(story);
        if item.genre == 1 {
            out.push(line(format!("Cấp: {}", item.level), WHITE));
        }
        if item.count > 1 {
            out.push(line(format!("Số lượng: {}", item.count), WHITE));
        }
        if item.genre == 1 {
            out.extend((0..item.magic.len()).filter_map(|i| item.format_medicine_effect(i)).map(|t| line(t, BLUE)));
        }
        return out;
    }

    out.push(line(format!("Ngũ hành: {}", series_name(item.series)), series_text_color(item.series)));
    out.extend(story);
    out.push(line(format!("Cấp: {}", item.level), WHITE));
    if item.max_dmg > 0 {
        out.push(line(format!("Sát thương: {} - {}", item.min_dmg, item.max_dmg), WHITE));
    }
    if item.attack_rating_pct != 0 {
        out.push(line(format!("Độ chính xác: {:+}%", item.attack_rating_pct), WHITE));
    }
    if item.defense > 0 {
        out.push(line(format!("Né tránh: {}", item.defense), WHITE));
    }
    if item.max_durability > 0 {
        out.push(if item.is_indestructible() {
            line("Không thể phá hủy", YELLOW)
        } else {
            let color = if item.is_broken() { RED } else { WHITE };
            line(format!("Độ bền: {} / {}", item.durability.max(0), item.max_durability), color)
        });
    }

    let meets = Meets::new(item, stats);
    let need = |ok: bool| if ok { WHITE } else { RED };
    if item.req_level > 0 {
        out.push(line(format!("Yêu cầu cấp: {}", item.req_level), need(meets.level)));
    }
    if item.req_str > 0 {
        out.push(line(format!("Yêu cầu sức mạnh: {}", item.req_str), need(meets.strength)));
    }
    if item.req_dex > 0 {
        out.push(line(format!("Yêu cầu thân pháp: {}", item.req_dex), need(meets.dexterity)));
    }
    if let Some(label) = item.req_sex_label() {
        out.push(line(format!("Yêu cầu giới tính: {label}"), need(meets.sex)));
    }
    if let Some(faction) = item.req_faction {
        out.push(line(format!("Yêu cầu môn phái: {}", faction_label(faction)), need(meets.faction)));
    }

    let (awake, asleep) = magic_colors(item.quality);
    let hidden = if item.detail == 10 { 0 } else { item.magic.len() / 2 };
    let active = if worn.is_some() { (item.active_count as usize).min(hidden) } else { 0 };
    for (i, &(attr, value)) in item.magic.iter().enumerate() {
        // Every second line is hidden until a worn item of the right element wakes it.
        let on = item.detail == 10 || i % 2 == 0 || i / 2 < active;
        let param3 = item.magic_times.get(i).copied().unwrap_or(0);
        out.push(line(format_magic_line_with_param3(attr, value, param3), if on { awake } else { asleep }));
    }
    for _ in item.magic.len()..item.enchase_slots as usize {
        out.push(line("Chưa khảm nạm", YELLOW));
    }
    if hidden > 0 {
        let [a, b] = activators(worn.unwrap_or_else(|| equip_slot_for_detail(item.detail)));
        let need = accrued_by(item.series);
        let own = if need == stats.series { ", nhân vật" } else { "" };
        out.push(line(
            format!(
                "Kích ẩn {active}/{hidden}: hệ {} ({}, {}{own})",
                series_name(need),
                EQUIP_SLOT_LABELS[a],
                EQUIP_SLOT_LABELS[b],
            ),
            YELLOW,
        ));
    }
    out
}

/// Splits the lines that are too wide for the popup.
fn wrap_lines(lines: Vec<TipLine>) -> Vec<TipLine> {
    lines.into_iter().flat_map(|l| wrap_words(&l.text, MAX_CHARS).into_iter().map(move |t| line(t, l.color))).collect()
}

/// Where the parts of the popup go: the picture on the left, the text centred beside it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PopupLayout {
    pub size: Vec2,
    pub icon: Rect,
    pub text: Rect,
}

/// `KMouseOver::Update`: font 12 is 6 px per character and 13 px per line.
fn popup_layout(lines: &[BitmapText], icon: Vec2) -> PopupLayout {
    let widest = lines.iter().map(|l| text_columns(&l.text)).max().unwrap_or(0).max(MIN_CHARS);
    let text = Vec2::new(widest as f32 * FONT / 2.0, lines.len() as f32 * LINE_H);
    // The picture has a frame of 1 px.
    let frame = if icon == Vec2::ZERO { Vec2::ZERO } else { icon + Vec2::splat(2.0) };
    let icon_column = if icon == Vec2::ZERO { 0.0 } else { frame.x + INDENT };
    let inside = text.y.max(frame.y);
    // Whole tiles, so that the pattern of the border is not cut.
    let width = ((INDENT * 2.0 + icon_column + text.x) / BORDER.x).ceil() * BORDER.x;
    let text_left = INDENT + icon_column;
    let middle = |h: f32| BORDER.y + ((inside - h) / 2.0).floor();
    PopupLayout {
        size: Vec2::new(width, inside + BORDER.y * 2.0),
        icon: Rect::from_corners(Vec2::new(INDENT, BORDER.y), Vec2::new(INDENT, BORDER.y) + frame),
        text: Rect::new(text_left, middle(text.y), width - INDENT, middle(text.y) + text.y),
    }
}

/// `ALW_GetWndPosition`: centred on the cursor, above it in the lower half of the screen and
/// below it in the upper half, then kept inside the screen.
pub fn popup_position(cursor: Vec2, size: Vec2, screen: Vec2) -> Vec2 {
    let x = (cursor.x - size.x / 2.0).min(screen.x - size.x).max(0.0);
    let y = if cursor.y > (screen.y - CURSOR_H) / 2.0 { cursor.y - size.y } else { cursor.y + CURSOR_H };
    Vec2::new(x.floor(), y.min(screen.y - size.y).max(0.0).floor())
}

/// `KWndObjectMatrix::DropObject`: the item is centred on the cell under the cursor, then
/// kept inside the grid. Returns its top left cell.
pub fn put_down_cell(item: &ClientItem, cell: (u8, u8)) -> (u8, u8) {
    put_down_cell_in(item, cell, (BAG_GRID_W, BAG_GRID_H))
}

fn put_down_cell_in(item: &ClientItem, cell: (u8, u8), (cols, rows): (usize, usize)) -> (u8, u8) {
    let (w, h) = item.dims();
    let first = |at: u8, size: usize, grid: usize| (at as usize + size.div_ceil(2)).min(grid).saturating_sub(size) as u8;
    (first(cell.0, w, cols), first(cell.1, h, rows))
}

/// The cells that a carried item would take in a grid.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DropPreview {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    pub ok: bool,
}

impl DropPreview {
    /// `cell` is the one under the cursor. `from` is the grid the item comes from with its
    /// number of pages, or `None` when the item is moved inside `items`, which has `tabs` pages.
    pub fn new(
        item: &ClientItem,
        (items, tabs): (&[ClientItem], u8),
        tab: u8,
        cell: (u8, u8),
        from: Option<(&[ClientItem], u8)>,
    ) -> Self {
        let own = from.is_none().then_some(item.uid);
        let cell = put_down_cell(item, cell);
        let (x, y) = (cell.0 as usize, cell.1 as usize);
        let (w, h) = item.dims();
        // The server adds a stack to the same item in that cell.
        let stacks = |it: &ClientItem, i: usize| {
            let (ix, iy) = item_grid_pos(it, i, BAG_GRID_W, BAG_GRID_H);
            let (iw, ih) = it.dims();
            it.grid_tab == tab
                && own != Some(it.uid)
                && matches!(item.genre, 1 | 5)
                && (it.genre, it.detail, it.particular, it.level)
                    == (item.genre, item.detail, item.particular, item.level)
                && (ix..ix + iw).contains(&x)
                && (iy..iy + ih).contains(&y)
        };
        let ok = grid_can_place_items(items, tab, BAG_GRID_W, BAG_GRID_H, x, y, w, h, own)
            || items.iter().enumerate().any(|(i, it)| stacks(it, i))
            || Self::exchanges(item, (items, tabs), (tab, x, y), from);
        Self { x, y, w, h, ok }
    }

    /// The server puts the only item in the way in the old place of `item`, or in the first
    /// free place of the grid `item` comes from (`plan_exchange` in the GameServer).
    fn exchanges(
        item: &ClientItem,
        (items, tabs): (&[ClientItem], u8),
        (tab, x, y): (u8, usize, usize),
        from: Option<(&[ClientItem], u8)>,
    ) -> bool {
        let (w, h) = item.dims();
        let fits = |items: &[ClientItem], tab, x, y, (w, h)| {
            grid_can_place_items(items, tab, BAG_GRID_W, BAG_GRID_H, x, y, w, h, None)
        };
        if x + w > BAG_GRID_W || y + h > BAG_GRID_H {
            return false;
        }
        let mut in_the_way =
            items.iter().filter(|i| i.uid != item.uid && !fits(std::slice::from_ref(*i), tab, x, y, (w, h)));
        let (Some(other), None) = (in_the_way.next(), in_the_way.next()) else { return false };
        let (source, tabs) = from.unwrap_or((items, tabs));
        let mut after: Vec<ClientItem> =
            source.iter().filter(|i| i.uid != item.uid && i.uid != other.uid).cloned().collect();
        if from.is_none() {
            after.push(ClientItem { grid_tab: tab, grid_x: x as u8, grid_y: y as u8, ..item.clone() });
        }
        (0..tabs).any(|t| {
            (0..BAG_GRID_H).any(|y| (0..BAG_GRID_W).any(|x| fits(&after, t, x, y, other.dims())))
        })
    }

    /// A worn item goes only to free cells of the bag.
    pub fn of_worn(item: &ClientItem, bag: &[ClientItem], tab: u8, cell: (u8, u8)) -> Self {
        Self::new(item, (bag, BAG_TABS), tab, cell, Some((&[], 0)))
    }

    /// The free cells for an item in a box of `cols` x `rows` cells that has one page.
    pub fn in_room(item: &ClientItem, items: &[ClientItem], cell: (u8, u8), (cols, rows): (usize, usize)) -> Self {
        let cell = put_down_cell_in(item, cell, (cols, rows));
        let (x, y) = (cell.0 as usize, cell.1 as usize);
        let (w, h) = item.dims();
        let ok = x + w <= cols
            && y + h <= rows
            && items.iter().filter(|it| it.uid != item.uid).all(|it| {
                let (ix, iy, (iw, ih)) = (it.grid_x as usize, it.grid_y as usize, it.dims());
                x + w <= ix || ix + iw <= x || y + h <= iy || iy + ih <= y
            });
        Self { x, y, w, h, ok }
    }

    /// Top left cell of the place.
    pub fn place(&self) -> (u8, u8) {
        (self.x as u8, self.y as u8)
    }

    /// Colour of the cells `x..x + w`, `y..y + h` when the carried item covers any of them.
    pub fn color_over(&self, x: usize, y: usize, w: usize, h: usize) -> Option<Color> {
        let hit = x < self.x + self.w && self.x < x + w && y < self.y + self.h && self.y < y + h;
        hit.then_some(if self.ok { CELL_PUT_DOWN } else { CELL_REFUSED })
    }
}

/// Whether the mouse is carrying any item (bag, storebox, worn, trade, or quickbar slot).
pub fn is_carrying_item(f: &Form, inv: &InventoryState, p0: &P0State, stats: &PlayerStats) -> bool {
    if !f.in_game {
        return false;
    }
    match inv.held {
        Some(h) if matches!(h.origin, crate::inv_ui::HeldOrigin::QuickSlot(_)) => {
            let crate::inv_ui::HeldOrigin::QuickSlot(slot) = h.origin else { unreachable!() };
            stats
                .quick_potions
                .get(slot.saturating_sub(1) as usize)
                .and_then(|o| *o)
                .is_some()
        }
        _ => inv.find_held_item(p0).is_some(),
    }
}

/// Icon path and cell dimensions for the item carried by the mouse.
pub fn carried_item_visual<'a>(
    f: &Form,
    inv: &'a InventoryState,
    p0: &'a P0State,
    stats: &PlayerStats,
    potions: &'a PotionCatalog,
    magics: &'a MagicItemCatalog,
) -> Option<(&'a str, (usize, usize))> {
    if !f.in_game {
        return None;
    }
    if let Some(crate::inv_ui::HeldItem { origin: crate::inv_ui::HeldOrigin::QuickSlot(slot), .. }) = inv.held {
        let q = (*stats.quick_potions.get(slot.saturating_sub(1) as usize)?)?;
        let icon = quick_slot_icon(q, potions, magics)?;
        return Some((icon, (1, 1)));
    }
    let it = inv.find_held_item(p0)?;
    Some((it.icon.as_str(), it.dims()))
}

/// The item on the mouse. While there is one, it is drawn and the cursor is hidden.
#[allow(dead_code)]
pub fn carried_item<'a>(f: &Form, inv: &'a InventoryState, p0: &'a P0State) -> Option<&'a ClientItem> {
    inv.find_held_item(p0).filter(|_| f.in_game)
}

/// Lets go of the carried item when its window closes, a shop opens, the player dies or talks,
/// or the right button is clicked anywhere. The item never left its grid, so nothing is sent.
#[allow(clippy::too_many_arguments)]
pub fn release_held_item(
    mouse: Res<ButtonInput<MouseButton>>,
    f: Res<Form>,
    ui_state: Res<InGameUiState>,
    dialog: Res<DialogState>,
    shop: Res<ShopState>,
    stats: Res<PlayerStats>,
    mut p0: ResMut<P0State>,
    mut inv: ResMut<InventoryState>,
    mut shop_was_open: Local<bool>,
) {
    let shop_opened = shop.open && !*shop_was_open;
    *shop_was_open = shop.open;
    let Some(held) = inv.held else { return };
    let missing = match held.origin {
        crate::inv_ui::HeldOrigin::QuickSlot(slot) => stats
            .quick_potions
            .get(slot.saturating_sub(1) as usize)
            .and_then(|o| *o)
            .is_none(),
        _ => inv.find_held_item(&p0).is_none(),
    };
    let quick_blocked = matches!(held.origin, crate::inv_ui::HeldOrigin::QuickSlot(_)) && p0.trade.open;
    if !f.in_game
        || !held.origin.window_open(&ui_state, &p0)
        || shop_opened
        || dialog.open
        || dialog.dead
        || quick_blocked
        || mouse.just_released(MouseButton::Right)
        || missing
    {
        inv.held = None;
        inv.quick_drag_armed = false;
        p0.ui_dirty = true;
    }
}

#[derive(Component)]
pub struct ItemHoverPanel;

#[derive(Component)]
pub struct CarriedItemIcon;

pub fn spawn_item_hover(commands: &mut Commands) {
    let hidden = || Node { position_type: PositionType::Absolute, display: Display::None, ..default() };
    // Neither has a `UiSurface`, so the mouse goes through both.
    commands.spawn((hidden(), ImageNode::default(), GlobalZIndex(UiLayer::CARRIED_ITEM), CarriedItemIcon));
    commands.spawn((hidden(), BackgroundColor(BACKGROUND), GlobalZIndex(UiLayer::TOOLTIP), ItemHoverPanel));
}

#[allow(clippy::too_many_arguments)]
pub fn sync_carried_item(
    f: Res<Form>,
    inv: Res<InventoryState>,
    p0: Res<P0State>,
    stats: Res<PlayerStats>,
    potions: Res<PotionCatalog>,
    magics: Res<MagicItemCatalog>,
    pointer: Res<UiPointerState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<HashMap<String, Handle<Image>>>,
    mut icon: Query<(&mut Node, &mut ImageNode), With<CarriedItemIcon>>,
) {
    for (mut node, mut img) in &mut icon {
        let shown = carried_item_visual(&f, &inv, &p0, &stats, &potions, &magics).zip(pointer.cursor_logical);
        let Some(((icon_path, dims), at)) = shown else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        node.display = Display::Flex;
        // `CoreDrawGameObj`: the cursor is hidden, so the middle of the item is what the player aims with.
        let size = icon_size(dims);
        node.left = Val::Px((at.x - size.x / 2.0).floor());
        node.top = Val::Px((at.y - size.y / 2.0).floor());
        node.width = Val::Px(size.x);
        node.height = Val::Px(size.y);
        if let Some(h) = load_icon(&files, &mut images, &mut cache, icon_path) {
            if img.image != h {
                img.image = h;
            }
        }
    }
}

/// Size of an item picture on the screen.
fn icon_size((w, h): (usize, usize)) -> Vec2 {
    let (_, _, px_w, px_h) = item_rect(0, 0, w, h);
    (Vec2::new(px_w - 2.0, px_h - 2.0) * SCALE).floor()
}

/// What the popup describes. A new one takes a new place; the same one stays where it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HoverTarget {
    Worn(usize),
    Item(u32),
    QuickSlot(u8),
    Shop(i32, usize),
    Skill(SkillPlace, u16),
}

/// Where the mouse finds a skill.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SkillPlace {
    Window,
    List,
    Slot(SkillSlotSide),
}

#[derive(Default)]
pub struct ShownPopup {
    target: Option<HoverTarget>,
    cursor: Vec2,
    tip: Tip,
}

/// What the box shows: a picture on the left when `icon` names one, and the lines.
#[derive(Clone, PartialEq, Debug, Default)]
struct Tip {
    icon: String,
    cells: (usize, usize),
    lines: Vec<BitmapText>,
    border: Color,
}

impl Tip {
    fn of_item(icon: &str, cells: (usize, usize), lines: Vec<TipLine>) -> Self {
        let border = if lines.first().is_some_and(|l| l.color == YELLOW) { YELLOW } else { WHITE };
        let lines = lines.into_iter().map(|l| BitmapText { text: l.text, color: l.color, align: Align::Center, ..default() });
        Self { icon: icon.into(), cells, lines: lines.collect(), border }
    }

    /// The core of the original gives no picture for a skill (`CoreClient.dll` `0x10076fe3`).
    fn of_skill(lines: &[RichLine]) -> Self {
        let lines = lines.iter().map(|l| BitmapText { align: Align::Center, ..l.label(FONT as u32, None) });
        Self { lines: lines.collect(), border: WHITE, ..default() }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct SkillHover<'w> {
    dialog: Res<'w, DialogState>,
    files: Res<'w, Files>,
    catalog: Res<'w, SkillCatalog>,
    texts: Res<'w, SkillTexts>,
    cache: ResMut<'w, SkillLevelCache>,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct HoverSources<'w, 's> {
    f: Res<'w, Form>,
    ui_state: Res<'w, InGameUiState>,
    stats: Res<'w, PlayerStats>,
    inv: Res<'w, InventoryState>,
    p0: Res<'w, P0State>,
    shop: Res<'w, ShopState>,
    catalog: Res<'w, ShopCatalog>,
    pointer: Res<'w, UiPointerState>,
    potions: Res<'w, PotionCatalog>,
    magics: Res<'w, MagicItemCatalog>,
    stories: Res<'w, ItemStories>,
    hud_btns: Query<'w, 's, &'static HudBtn>,
    skill: SkillHover<'w>,
}

impl HoverSources<'_, '_> {
    fn hovered_skill(&self) -> Option<(SkillPlace, u16)> {
        if !self.f.in_game || self.skill.dialog.open || self.skill.dialog.dead {
            return None;
        }
        if self.ui_state.skills_open && self.pointer.allows(UiSurfaceKind::SkillsPanel) {
            return Some((SkillPlace::Window, self.ui_state.hovered_skill?));
        }
        if self.ui_state.skill_picker.is_some() && self.pointer.allows(UiSurfaceKind::SkillPicker) {
            return Some((SkillPlace::List, self.ui_state.hovered_skill?));
        }
        // A slot must not set `hovered_skill`, or F2..F8 would bind its skill and not cast.
        if !self.pointer.allows(UiSurfaceKind::BottomHud) {
            return None;
        }
        let side = self.hud_btns.iter().filter(|b| b.was_hot).find_map(|b| match b.action {
            HudBtnAction::OpenSkillPicker(side) => Some(side),
            _ => None,
        })?;
        let id = match side {
            SkillSlotSide::Left => self.stats.left_skill,
            SkillSlotSide::Right => self.stats.right_skill?,
        };
        Some((SkillPlace::Slot(side), id))
    }

    fn current_skill(&mut self) -> Option<(HoverTarget, Tip)> {
        let (place, id) = self.hovered_skill()?;
        let entry = self.stats.skills.iter().find(|s| s.id == id)?;
        let meta = self.skill.catalog.0.get(&id)?;
        let mut source = SkillTipSource {
            files: &self.skill.files,
            catalog: &self.skill.catalog,
            texts: &self.skill.texts,
            cache: &mut self.skill.cache,
        };
        let support = source.support(&self.stats, id);
        let added = self.stats.added_skill_level(id, meta.series);
        let lines = source.lines(meta, entry.level, added, support, self.stats.level);
        Some((HoverTarget::Skill(place, id), Tip::of_skill(&lines)))
    }

    fn describe(&self, item: &ClientItem, worn: Option<usize>) -> Tip {
        let trading = self.shop.open && worn.is_none();
        let mut lines = item_lines(item, self.stories.of(item), worn, &self.stats, trading);
        let desc = self.p0.enchase.desc(item.uid).unwrap_or_default();
        lines.extend(desc.iter().map(|(text, color)| line(text.clone(), *color)));
        Tip::of_item(&item.icon, item.dims(), wrap_lines(lines))
    }

    fn current(&mut self) -> Option<(HoverTarget, Tip)> {
        self.current_skill().or_else(|| self.current_item())
    }

    fn current_item(&self) -> Option<(HoverTarget, Tip)> {
        if !self.f.in_game {
            return None;
        }
        let of_item = |it: &ClientItem| Some((HoverTarget::Item(it.uid), self.describe(it, None)));
        if bag_or_status_has_pointer(&self.pointer) {
            match self.inv.hovered {
                Some(InvSlotRef::Equip(s)) => {
                    let it = self.inv.equipped_in_slot(s)?;
                    return Some((HoverTarget::Worn(s), self.describe(it, Some(s))));
                }
                Some(InvSlotRef::Bag(i)) => return of_item(self.inv.bag.get(i)?),
                None => {}
            }
        }
        let on_ktc = [UiSurfaceKind::KtcPanel, UiSurfaceKind::KtcCart].into_iter().any(|s| self.pointer.allows(s));
        if self.shop.open && (on_ktc || self.pointer.allows(UiSurfaceKind::ShopModal)) {
            let ktc = || self.p0.ktc.hovered_good(&self.catalog).map(|i| (0, i));
            if let Some((shop_id, idx)) = if on_ktc { ktc() } else { self.shop.hovered_entry } {
                if let Some(entry) = self.catalog.shops.get(&shop_id).and_then(|v| v.get(idx)) {
                    let item = &entry.preview;
                    let mut lines = item_lines(item, self.stories.of(item), None, &self.stats, false);
                    let insert_at = usize::from(!lines.is_empty());
                    lines.insert(insert_at, line(format!("Giá: {} lượng", entry.price), YELLOW));
                    let tip = Tip::of_item(&item.icon, item.dims(), wrap_lines(lines));
                    return Some((HoverTarget::Shop(shop_id, idx), tip));
                }
            }
        }
        if self.pointer.allows(UiSurfaceKind::EnchasePanel) {
            let uid = self.p0.enchase.hovered_uid()?;
            return of_item(self.inv.bag.iter().find(|it| it.uid == uid)?);
        }
        if self.pointer.allows(UiSurfaceKind::TradePanel) {
            return of_item(self.p0.trade.hovered_item(&self.inv.bag)?);
        }
        if self.p0.box_open && self.pointer.allows(UiSurfaceKind::StoreBoxPanel) {
            let uid = self.p0.hovered_box_uid?;
            return of_item(self.p0.box_items.iter().find(|it| it.uid == uid)?);
        }
        if let Some(slot) = self.hovered_quick_slot() {
            let (genre, detail, particular, level) = (*self.stats.quick_potions.get(slot as usize - 1)?)?;
            let in_bag = self.inv.bag.iter().find(|it| match genre {
                1 => it.genre == 1 && it.detail == detail && it.level == level,
                5 => it.genre == 5,
                6 => it.genre == 6 && it.detail == detail && it.particular == particular,
                _ => false,
            });
            let tip = match in_bag {
                Some(it) => self.describe(it, None),
                None => fallback_quick_slot_tip(
                    (genre, detail, particular, level),
                    &self.potions,
                    &self.magics,
                    &self.stories,
                )?,
            };
            return Some((HoverTarget::QuickSlot(slot), tip));
        }
        if std::env::var_os("JX_SHOW_TIP").is_some() && self.ui_state.inventory_open {
            let worn = self.inv.equipped.iter().enumerate().find_map(|(s, it)| Some((s, it.as_ref()?)));
            return match worn {
                Some((s, it)) => Some((HoverTarget::Worn(s), self.describe(it, Some(s)))),
                None => of_item(self.inv.bag.first()?),
            };
        }
        None
    }

    fn hovered_quick_slot(&self) -> Option<u8> {
        self.hud_btns.iter().filter(|b| b.was_hot).find_map(|b| match b.action {
            HudBtnAction::UsePotion(slot) => Some(slot),
            _ => None,
        })
    }
}

/// Builds a full tooltip for a quick-slot binding whose bag count has reached zero.
fn fallback_quick_slot_tip(
    (genre, detail, particular, level): (u8, u16, u16, i32),
    potions: &PotionCatalog,
    magics: &MagicItemCatalog,
    stories: &ItemStories,
) -> Option<Tip> {
    match genre {
        1 => {
            let p = potions.0.get(&(detail as u8, level))?;
            let mut lines = vec![line(p.name.clone(), WHITE)];
            let eff = p.effect_summary();
            if !eff.is_empty() {
                lines.push(line(eff, BLUE));
            }
            if let Some(story) = stories.by_name(&p.name) {
                lines.push(line(story, WHITE));
            }
            Some(Tip::of_item(&p.icon, (1, 1), wrap_lines(lines)))
        }
        5 => {
            let name = "Thổ Địa Phù";
            let mut lines = vec![line(name, WHITE)];
            if let Some(story) = stories.by_name(name) {
                lines.push(line(story, WHITE));
            }
            Some(Tip::of_item(r"\spr\item\special\Obj_TownPortal.spr", (1, 1), wrap_lines(lines)))
        }
        6 => {
            let m = magics.0.get(&(detail, particular))?;
            let mut lines = vec![line(m.name.clone(), WHITE)];
            let story = stories
                .by_name(&m.name)
                .map(str::to_string)
                .unwrap_or_else(|| story_text(&m.desc));
            if !story.is_empty() {
                lines.push(line(story, WHITE));
            }
            Some(Tip::of_item(&m.icon, (1, 1), wrap_lines(lines)))
        }
        _ => None,
    }
}

pub fn sync_item_hover(
    mut commands: Commands,
    mut sources: HoverSources,
    layout: Res<UiLayoutMetrics>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<HashMap<String, Handle<Image>>>,
    mut shown: Local<ShownPopup>,
    mut panel: Query<(Entity, &mut Node, &mut Visibility), With<ItemHoverPanel>>,
) {
    let Ok((entity, mut node, mut visibility)) = panel.single_mut() else { return };
    let Some((target, tip)) = sources.current() else {
        if node.display != Display::None {
            node.display = Display::None;
            *visibility = Visibility::Hidden;
        }
        shown.target = None;
        return;
    };
    // New text reaches the screen one frame after it is made; the box waits for it.
    if shown.target.is_some() && *visibility == Visibility::Hidden {
        *visibility = Visibility::Inherited;
    }
    let screen = Vec2::new(layout.win_w, layout.win_h);
    let moved = shown.target != Some(target);
    if moved {
        shown.cursor = sources.pointer.cursor_logical.unwrap_or(screen / 2.0);
    }
    if !moved && shown.tip == tip {
        return;
    }
    let icon = load_icon(&files, &mut images, &mut cache, &tip.icon);
    let border = load_icon(&files, &mut images, &mut cache, BORDER_IMAGE);
    let parts = popup_layout(&tip.lines, icon.as_ref().map_or(Vec2::ZERO, |_| icon_size(tip.cells)));
    let at = popup_position(shown.cursor, parts.size, screen);
    node.display = Display::Flex;
    node.left = Val::Px(at.x);
    node.top = Val::Px(at.y);
    node.width = Val::Px(parts.size.x);
    node.height = Val::Px(parts.size.y);
    let place = |r: Rect| Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.min.x),
        top: Val::Px(r.min.y),
        width: Val::Px(r.width()),
        height: Val::Px(r.height()),
        ..default()
    };
    commands.entity(entity).despawn_related::<Children>().with_children(|p| {
        if let Some(border) = border {
            for y in [0.0, parts.size.y - BORDER.y] {
                p.spawn((
                    place(Rect::new(0.0, y, parts.size.x, y + BORDER.y)),
                    ImageNode {
                        image: border.clone(),
                        color: tip.border,
                        image_mode: NodeImageMode::Tiled { tile_x: true, tile_y: false, stretch_value: 1.0 },
                        ..default()
                    },
                ));
            }
        }
        if let Some(icon) = icon {
            p.spawn((
                Node { border: UiRect::all(Val::Px(1.0)), ..place(parts.icon) },
                BorderColor::all(ICON_FRAME),
                BackgroundColor(ICON_BACK),
            ))
            .with_child((
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                ImageNode::new(icon),
            ));
        }
        for (i, l) in tip.lines.iter().enumerate() {
            let top = parts.text.min.y + i as f32 * LINE_H;
            p.spawn((
                place(Rect::new(parts.text.min.x, top, parts.text.max.x, top + FONT)),
                l.clone(),
            ));
        }
    });
    shown.target = Some(target);
    shown.tip = tip;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inv_ui::{HeldItem, HeldOrigin};

    fn item(line: &str) -> ClientItem {
        ClientItem::parse_fields(&line.split_whitespace().collect::<Vec<_>>()).expect("item line")
    }

    /// uid detail particular series level req_level sex quality active min max def price magic icon genre name
    fn sword(quality: u8, active: u8, dur: i32, magic: &str) -> ClientItem {
        item(&format!("7 0 1 0 3 20 1 {quality} {active} 5 10 0 80 {magic} a.spr g0:1:{dur}:25:1:3:0:0 Kiem"))
    }

    fn text(text: &str) -> BitmapText {
        BitmapText { text: text.into(), ..default() }
    }

    fn find<'a>(lines: &'a [TipLine], text: &str) -> &'a TipLine {
        lines.iter().find(|l| l.text.contains(text)).unwrap_or_else(|| panic!("no {text:?} in {lines:?}"))
    }

    #[test]
    fn the_popup_sits_above_or_below_the_cursor_and_stays_on_the_screen() {
        let (size, screen) = (Vec2::new(200.0, 100.0), Vec2::new(800.0, 600.0));
        let at = |x: f32, y: f32| popup_position(Vec2::new(x, y), size, screen);
        assert_eq!(at(400.0, 284.0), Vec2::new(300.0, 316.0), "upper half: 32 px under the cursor");
        assert_eq!(at(400.0, 285.0), Vec2::new(300.0, 185.0), "lower half: on top of the cursor");
        assert_eq!(at(0.0, 0.0), Vec2::new(0.0, 32.0));
        assert_eq!(at(799.0, 0.0), Vec2::new(600.0, 32.0));
        assert_eq!(at(0.0, 599.0), Vec2::new(0.0, 499.0));
        assert_eq!(at(799.0, 599.0), Vec2::new(600.0, 499.0));
        let tall = popup_position(Vec2::new(400.0, 500.0), Vec2::new(200.0, 700.0), screen);
        assert_eq!(tall, Vec2::new(300.0, 0.0), "a popup taller than the screen shows its top");
    }

    #[test]
    fn the_popup_has_room_for_26_characters_and_the_picture() {
        let one = popup_layout(&[text("Kiếm")], Vec2::ZERO);
        assert_eq!(one.size, Vec2::new(168.0, 13.0 + 18.0));
        assert_eq!(one.text, Rect::new(6.0, 9.0, 162.0, 22.0));
        // A tall picture makes room for itself and the text stays in the middle.
        let sword = popup_layout(&[text("Kiếm"), text("b")], Vec2::new(32.0, 100.0));
        assert_eq!(sword.size, Vec2::new(216.0, 102.0 + 18.0));
        assert_eq!(sword.icon, Rect::new(6.0, 9.0, 40.0, 111.0));
        assert_eq!((sword.text.min, sword.text.max.x), (Vec2::new(46.0, 47.0), 210.0));
        for n in 1..60 {
            let p = popup_layout(&[text(&"a".repeat(n))], Vec2::new(32.0, 32.0));
            assert_eq!(p.size.x % BORDER.x, 0.0);
            assert!(p.text.width() >= n as f32 * 6.0 && p.text.min.x > p.icon.max.x);
        }
    }

    #[test]
    fn a_long_story_wraps_and_keeps_its_colour() {
        let lines = wrap_lines(vec![line("Sắc nhọn khó bì, chém sắt đá cũng giống như chém vào bùn.", BLUE)]);
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| text_columns(&l.text) <= MAX_CHARS && l.color == BLUE));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn stories_come_from_the_tables_of_the_client() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let stories = ItemStories::load(&Files::scan_with_pak(&root, None));
        let iron = item("7 0 0 0 1 1 -1 0 0 5 10 0 80 none a.spr g0:1:25:25:1:3:0:0 Kiem");
        assert!(stories.of(&iron).unwrap().starts_with("Loại kiếm nhỏ bằng sắt"));
        // Same numbers, but a golden item has a story of its own.
        let golden = item("7 0 0 0 10 1 -1 2 0 5 10 0 80 none a.spr g0:1:25:25:1:3:0:0 Vô_Gian_ỷ_Thiên_Kiếm");
        assert_eq!(stories.of(&golden), Some("Trang bị Hoàng Kim"));
        let lines = item_lines(&iron, stories.of(&iron), None, &PlayerStats::default(), false);
        assert!(lines[1].text.starts_with("Ngũ hành") && lines[2].text.starts_with("Loại kiếm"));
    }

    #[test]
    fn a_story_loses_its_tags_but_keeps_skill_names() {
        assert_eq!(story_text("<color=yellow>Một<enter>hai<color>"), "Một\nhai");
        assert_eq!(story_text("luyện tập <Phi Long Tại Thiên>."), "luyện tập <Phi Long Tại Thiên>.");
        assert_eq!(story_text("a < b"), "a < b");
        assert_eq!(story_text("天山冰蚕"), "");
    }

    #[test]
    fn the_name_colour_tells_the_quality_and_broken_items() {
        let stats = PlayerStats::default();
        let name = |it: &ClientItem| item_lines(it, None, None, &stats, false)[0].color;
        assert_eq!(name(&sword(0, 0, 25, "none")), WHITE);
        assert_eq!(name(&sword(1, 0, 25, "85:10")), BLUE);
        assert_eq!(name(&sword(2, 0, 25, "85:10")), YELLOW);
        assert_eq!(name(&sword(3, 0, 25, "85:10")), PURPLE);
        for quality in 0..=3 {
            assert_eq!(name(&sword(quality, 0, 0, "85:10")), BROKEN);
        }
    }

    #[test]
    fn the_lines_follow_the_original_order_and_mark_what_the_player_lacks() {
        let mut stats = PlayerStats { level: 10, sex: 1, ..Default::default() };
        let it = sword(1, 0, 0, "85:10");
        let lines = item_lines(&it, None, None, &stats, true);
        let order: Vec<usize> = ["Giá:", "Ngũ hành", "Sát thương", "Độ bền", "Yêu cầu cấp", "Yêu cầu giới tính", "Sinh lực"]
            .iter()
            .map(|t| lines.iter().position(|l| l.text.contains(t)).unwrap_or_else(|| panic!("{t}")))
            .collect();
        assert!(order.is_sorted(), "{lines:?}");
        assert_eq!(find(&lines, "Độ bền").color, RED, "broken");
        assert_eq!(find(&lines, "Yêu cầu cấp").color, RED);
        assert_eq!(find(&lines, "Yêu cầu giới tính").color, WHITE);

        (stats.level, stats.sex) = (20, 0);
        let lines = item_lines(&it, None, None, &stats, false);
        assert!(!lines.iter().any(|l| l.text.contains("Giá:")), "no price outside a trade");
        assert_eq!(find(&lines, "Yêu cầu cấp").color, WHITE);
        assert_eq!(find(&lines, "Yêu cầu giới tính").color, RED);
    }

    #[test]
    fn a_golden_item_shows_its_accuracy_and_what_the_player_must_have() {
        let it = item("7 0 1 0 3 20 -1 2 0 5 10 0 80 139:2:53 a.spr g0:1:25:25:1:3:0:0:0:40:30:1:-15:0:0 Kiem");
        let mut stats = PlayerStats { strength: 40, dexterity: 29, faction: "shaolin".into(), ..Default::default() };
        let lines = item_lines(&it, None, None, &stats, false);
        assert_eq!(find(&lines, "Độ chính xác: -15%").color, WHITE);
        assert_eq!(find(&lines, "Yêu cầu sức mạnh: 40").color, WHITE);
        assert_eq!(find(&lines, "Yêu cầu thân pháp: 30").color, RED);
        assert_eq!(find(&lines, "Yêu cầu môn phái: Thiên Vương").color, RED);
        assert!(find(&lines, "Kỹ năng").text.ends_with("+2"));
        stats.faction = "tianwang".into();
        assert_eq!(find(&item_lines(&it, None, None, &stats, false), "môn phái").color, WHITE);
    }

    #[test]
    fn equipment_is_not_useable_while_one_requirement_is_missing() {
        let it = item("7 0 1 0 3 20 0 2 0 5 10 0 80 none a.spr g0:1:25:25:1:3:0:0:0:40:30:1:0:0:0 Kiem");
        let able = || PlayerStats {
            level: 20,
            strength: 40,
            dexterity: 30,
            sex: 0,
            faction: "tianwang".into(),
            ..Default::default()
        };
        assert!(!is_not_useable(&it, &able()));
        let lacks: [(&str, fn(&mut PlayerStats)); 5] = [
            ("level", |s| s.level = 19),
            ("strength", |s| s.strength = 39),
            ("dexterity", |s| s.dexterity = 29),
            ("sex", |s| s.sex = 1),
            ("faction", |s| s.faction = "shaolin".into()),
        ];
        for (name, lack) in lacks {
            let mut stats = able();
            lack(&mut stats);
            assert!(is_not_useable(&it, &stats), "{name}");
            assert!(!is_not_useable(&ClientItem { genre: 1, ..it.clone() }, &stats), "{name}: a medicine");
        }
    }

    #[test]
    fn hidden_magic_lights_up_only_on_a_worn_item_that_is_activated() {
        let stats = PlayerStats::default();
        let it = sword(1, 1, 25, "85:10,89:20,97:3,98:4");
        let colors = |worn| {
            let lines = item_lines(&it, None, worn, &stats, false);
            ["Sinh lực", "Nội lực", "Sức mạnh", "Thân pháp"].map(|t| find(&lines, t).color)
        };
        let asleep = magic_colors(1).1;
        assert_eq!(colors(Some(2)), [BLUE, BLUE, BLUE, asleep]);
        assert_eq!(colors(None), [BLUE, asleep, BLUE, asleep]);
    }

    #[test]
    fn a_horse_shows_all_five_attributes_without_hidden_lines() {
        let horse = item(
            "7 10 7 0 10 150 -1 2 0 0 0 0 250000 111:100,93:1000,85:500,150:500,114:10 a.spr g0:1:-1:0:2:3 Phiên_Vũ",
        );
        let lines = item_lines(&horse, None, None, &PlayerStats::default(), false);
        let attrs = ["Tốc độ di chuyển", "Thể lực tối đa", "Sinh lực tối đa", "Né tránh", "Kháng tất cả"];
        let found: Vec<_> = attrs.iter().map(|name| find(&lines, name)).collect();
        assert_eq!(found.len(), 5);
        assert!(found.iter().all(|line| line.color == found[0].color), "{found:?}");
        assert!(!lines.iter().any(|line| line.text.contains("Kích ẩn")));
    }

    #[test]
    fn a_purple_item_shows_its_lines_and_its_empty_slots() {
        let it = item("7 0 1 0 3 20 1 3 0 5 10 0 80 85:10,101:4 a.spr g0:1:25:25:1:3:0:0:0:0:0:-1:0:0:0:3:80:0:6 Kiem");
        assert_eq!(it.enchase_slots, 6);
        let lines = item_lines(&it, None, None, &PlayerStats::default(), false);
        assert_eq!(find(&lines, "Sinh lực").color, PURPLE);
        assert_eq!(find(&lines, "độc").color, Color::srgb_u8(170, 135, 184));
        let empty: Vec<_> = lines.iter().filter(|l| l.text == "Chưa khảm nạm").collect();
        assert_eq!(empty.len(), 4);
        assert!(empty.iter().all(|l| l.color == YELLOW));
        let gold = item_lines(&sword(2, 0, 25, "85:10,101:4"), None, None, &PlayerStats::default(), false);
        assert_eq!(find(&gold, "Sinh lực").color, YELLOW);
        assert_eq!(find(&gold, "độc").color, Color::srgb_u8(123, 125, 90));
        assert!(!gold.iter().any(|l| l.text == "Chưa khảm nạm"));
    }

    #[test]
    fn a_medicine_lists_its_effects_and_no_element() {
        let it = item("9 0 0 0 1 0 -1 0 0 0 0 0 40 153:10:100 p.spr g1:5 Kim_Sang");
        let lines = item_lines(&it, None, None, &PlayerStats::default(), false);
        assert_eq!(find(&lines, "Hồi sinh lực").color, BLUE);
        assert_eq!(find(&lines, "Số lượng: 5").color, WHITE);
        assert!(!lines.iter().any(|l| l.text.contains("Ngũ hành") || l.text.contains("Yêu cầu")));
    }

    #[test]
    fn an_item_is_put_down_around_the_cell_under_the_cursor() {
        let sized = |w: u8, h: u8| item(&format!("7 0 1 0 3 20 1 0 0 5 10 0 80 none a.spr g0:1:25:25:{w}:{h}:0:0 X"));
        assert_eq!(put_down_cell(&sized(1, 1), (3, 4)), (3, 4));
        assert_eq!(put_down_cell(&sized(1, 3), (3, 4)), (3, 3));
        assert_eq!(put_down_cell(&sized(2, 2), (3, 4)), (2, 3));
        assert_eq!(put_down_cell(&sized(2, 4), (0, 0)), (0, 0));
        assert_eq!(put_down_cell(&sized(2, 4), (5, 9)), (4, 6));
    }

    #[test]
    fn a_drop_is_golden_where_the_server_takes_it_and_red_elsewhere() {
        let potion = |uid: u32, x: u8| item(&format!("{uid} 0 0 0 1 0 -1 0 0 0 0 0 40 none p.spr g1:5:-1:0:1:1:{x}:0:0 P"));
        let blade = sword(0, 0, 25, "none");
        let items = [blade.clone(), potion(8, 2), potion(9, 3)];
        let drop = |it: &ClientItem, x, y| DropPreview::new(it, (&items, 1), 0, (x, y), None);
        assert!(drop(&blade, 4, 0).ok && drop(&blade, 0, 1).ok, "free cells and its own cells");
        assert!(drop(&blade, 2, 0).ok, "one potion makes room");
        let wide = ClientItem { width: 2, ..blade.clone() };
        assert!(!drop(&wide, 3, 0).ok, "two potions are in the way");
        assert!(drop(&blade, 4, 9).ok, "moved up to stay inside the grid");
        assert_eq!(drop(&blade, 4, 5).color_over(4, 4, 1, 1), Some(CELL_PUT_DOWN), "centred on the cursor");
        assert_eq!(drop(&blade, 4, 5).color_over(4, 7, 1, 1), None);
        assert!(drop(&items[1], 3, 0).ok, "the same potion takes the stack");
        assert!(drop(&items[1], 0, 2).ok, "the sword changes places with the potion");
        // From a grid that has no room for the sword.
        let full: Vec<ClientItem> = (0..60u8)
            .map(|i| ClientItem { uid: 100 + i as u32, grid_x: i % 6, grid_y: i / 6, ..potion(0, 0) })
            .collect();
        let held = &full[0];
        assert!(!DropPreview::new(held, (&items[..1], 3), 0, (0, 0), Some((&full, 1))).ok);
        assert!(DropPreview::new(held, (&items[..1], 3), 0, (0, 0), Some((&full, 2))).ok);
        let p = drop(&blade, 4, 0);
        assert_eq!(p.color_over(4, 2, 1, 1), Some(CELL_PUT_DOWN));
        assert_eq!(p.color_over(5, 0, 1, 1), None);
        assert_eq!(drop(&wide, 3, 0).color_over(2, 0, 1, 1), Some(CELL_REFUSED));
    }

    fn carrying(origin: HeldOrigin) -> (World, Schedule) {
        let mut world = World::new();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.insert_resource(Form { in_game: true, ..Default::default() });
        world.insert_resource(InGameUiState { inventory_open: true, status_open: true, ..Default::default() });
        world.insert_resource(DialogState::default());
        world.insert_resource(ShopState::default());
        world.insert_resource(PlayerStats::default());
        let it = sword(0, 0, 25, "none");
        world.insert_resource(P0State { box_open: true, box_items: vec![it.clone()], ..Default::default() });
        let mut equipped: [Option<ClientItem>; crate::inv_ui::EQUIP_SLOT_COUNT] = Default::default();
        equipped[2] = Some(it.clone());
        world.insert_resource(InventoryState {
            held: Some(HeldItem { origin, uid: it.uid }),
            equipped,
            bag: vec![it],
            ..Default::default()
        });
        let mut schedule = Schedule::default();
        schedule.add_systems(release_held_item);
        (world, schedule)
    }

    fn is_carrying(world: &World) -> bool {
        is_carrying_item(
            world.resource::<Form>(),
            world.resource::<InventoryState>(),
            world.resource::<P0State>(),
            world.resource::<PlayerStats>(),
        )
    }

    #[test]
    fn quick_slot_fallback_tooltip_and_carried_visual_cover_genres_1_5_6() {
        let mut potions = PotionCatalog::default();
        potions.0.insert(
            (0, 1),
            crate::hud_ui::ClientPotionDef {
                name: "Kim Sáng Dược (tiểu)".into(),
                price: 100,
                icon: r"\spr\item\medecine\obj-potion01.spr".into(),
                effects: vec![(153, 50, 100)],
            },
        );
        let mut magics = MagicItemCatalog::default();
        magics.0.insert(
            (1, 14),
            crate::hud_ui::ClientMagicItemDef {
                name: "Tiểu Hồng Bao".into(),
                icon: r"\spr\item\questkey\obj_item_burses.spr".into(),
                desc: "Vật phẩm không thể thiếu.".into(),
                width: 1,
                height: 1,
                quickbar_allowed: true,
                usable_script: true,
            },
        );
        let mut stories = ItemStories::default();
        stories.named.insert(("Thổ Địa Phù".into(), None), "Quay về thành.".into());

        let t1 = fallback_quick_slot_tip((1, 0, 0, 1), &potions, &magics, &stories).unwrap();
        assert_eq!(t1.icon, r"\spr\item\medecine\obj-potion01.spr");
        assert!(t1.lines.iter().any(|l| l.text.contains("Kim Sáng Dược")));
        assert!(t1.lines.iter().any(|l| l.text.contains("+50 HP")));

        let t5 = fallback_quick_slot_tip((5, 0, 0, 1), &potions, &magics, &stories).unwrap();
        assert_eq!(t5.icon, r"\spr\item\special\Obj_TownPortal.spr");
        assert!(t5.lines.iter().any(|l| l.text.contains("Quay về thành.")));

        let t6 = fallback_quick_slot_tip((6, 1, 14, 1), &potions, &magics, &stories).unwrap();
        assert_eq!(t6.icon, r"\spr\item\questkey\obj_item_burses.spr");
        assert!(t6.lines.iter().any(|l| l.text.contains("Tiểu Hồng Bao")));
        assert!(t6.lines.iter().any(|l| l.text.contains("Vật phẩm không thể thiếu.")));

        let f = Form { in_game: true, ..Default::default() };
        let mut stats = PlayerStats::default();
        stats.quick_potions[3] = Some((6, 1, 14, 1));
        let inv = InventoryState {
            held: Some(HeldItem { origin: HeldOrigin::QuickSlot(4), uid: 4 }),
            ..Default::default()
        };
        let p0 = P0State::default();
        let vis = carried_item_visual(&f, &inv, &p0, &stats, &potions, &magics);
        assert_eq!(vis, Some((r"\spr\item\questkey\obj_item_burses.spr", (1, 1))));
    }

    /// The cursor is hidden exactly while `carried_item` gives an item.
    #[test]
    fn every_way_out_lets_go_of_the_item_and_shows_the_cursor() {
        use HeldOrigin::{Bag, StoreBox, Worn};
        type Change = fn(&mut World);
        let cases: [(&str, HeldOrigin, Change); 11] = [
            ("right click", Bag, |w| {
                let mut m = w.resource_mut::<ButtonInput<MouseButton>>();
                m.press(MouseButton::Right);
                m.release(MouseButton::Right);
            }),
            ("bag closed", Bag, |w| w.resource_mut::<InGameUiState>().inventory_open = false),
            ("chest closed", StoreBox, |w| w.resource_mut::<P0State>().box_open = false),
            ("shop opened", Bag, |w| w.resource_mut::<ShopState>().open = true),
            ("dead", Bag, |w| w.resource_mut::<DialogState>().dead = true),
            ("npc dialog", StoreBox, |w| w.resource_mut::<DialogState>().open = true),
            ("item gone", Bag, |w| w.resource_mut::<InventoryState>().bag.clear()),
            ("right click on a worn item", Worn, |w| {
                let mut m = w.resource_mut::<ButtonInput<MouseButton>>();
                m.press(MouseButton::Right);
                m.release(MouseButton::Right);
            }),
            ("status window closed", Worn, |w| w.resource_mut::<InGameUiState>().status_open = false),
            ("worn item gone", Worn, |w| w.resource_mut::<InventoryState>().equipped[2] = None),
            ("back to login", Bag, |w| w.resource_mut::<Form>().in_game = false),
        ];
        for (name, origin, change) in cases {
            let (mut world, mut schedule) = carrying(origin);
            schedule.run(&mut world);
            assert!(is_carrying(&world), "{name}: carried before");
            change(&mut world);
            schedule.run(&mut world);
            assert!(!is_carrying(&world) && world.resource::<InventoryState>().held.is_none(), "{name}");
        }
    }

    #[test]
    fn the_border_is_yellow_only_for_gold_items() {
        let border = |color| Tip::of_item("", (1, 1), vec![line("Kiếm", color)]).border;
        assert_eq!((border(YELLOW), border(WHITE)), (YELLOW, WHITE));
        assert_eq!(Tip::of_skill(&[]).border, WHITE);
    }

    /// A character with three learned skills; `sync_item_hover` runs on every `frame`.
    struct SkillClient {
        world: World,
        schedule: Schedule,
    }

    impl SkillClient {
        fn new() -> Self {
            let mut world = World::new();
            let skill = |id| crate::hud_ui::SkillEntry { id, level: 1, max_level: 20, req_level: 1, skill_style: 0, is_aura: false };
            let stats = PlayerStats {
                skills: vec![skill(45), skill(46), skill(47)],
                left_skill: 45,
                right_skill: Some(46),
                ..Default::default()
            };
            world.insert_resource(stats);
            let mut catalog = SkillCatalog::default();
            for (id, name) in [(45, "Trái"), (46, "Phải"), (47, "Khác")] {
                let meta = crate::hud_ui::SkillMeta { id, name: name.into(), series: -1, eqt_limit: -2, ..Default::default() };
                catalog.0.insert(id, meta);
            }
            world.insert_resource(catalog);
            world.insert_resource(Form { in_game: true, ..Default::default() });
            world.insert_resource(Files::scan_with_pak(&std::env::temp_dir().join("jx-no-client-data"), None));
            world.init_resource::<InGameUiState>();
            world.init_resource::<InventoryState>();
            world.init_resource::<P0State>();
            world.init_resource::<ShopState>();
            world.init_resource::<ShopCatalog>();
            world.init_resource::<UiPointerState>();
            world.init_resource::<UiLayoutMetrics>();
            world.init_resource::<PotionCatalog>();
        world.init_resource::<MagicItemCatalog>();
            world.init_resource::<ItemStories>();
            world.init_resource::<DialogState>();
            world.init_resource::<SkillTexts>();
            world.init_resource::<SkillLevelCache>();
            world.init_resource::<Assets<Image>>();
            for side in [SkillSlotSide::Left, SkillSlotSide::Right] {
                world.spawn(HudBtn::new(crate::hud_ui::PanelKind::Always, HudBtnAction::OpenSkillPicker(side)));
            }
            let mut setup = Schedule::default();
            setup.add_systems(|mut c: Commands| spawn_item_hover(&mut c));
            setup.run(&mut world);
            let mut schedule = Schedule::default();
            schedule.add_systems(sync_item_hover);
            Self { world, schedule }
        }

        fn over_slot(&mut self, over: Option<SkillSlotSide>) {
            self.world.resource_mut::<UiPointerState>().top_surface = Some(UiSurfaceKind::BottomHud);
            for mut b in self.world.query::<&mut HudBtn>().iter_mut(&mut self.world) {
                b.was_hot = matches!(b.action, HudBtnAction::OpenSkillPicker(side) if Some(side) == over);
            }
        }

        /// The first line of the popup, if it shows.
        fn frame(&mut self) -> Option<String> {
            self.schedule.run(&mut self.world);
            let node = self.world.query_filtered::<&Node, With<ItemHoverPanel>>().single(&self.world).unwrap();
            if node.display == Display::None {
                return None;
            }
            self.world.query::<&BitmapText>().iter(&self.world).map(|t| t.text.clone()).find(|t| !t.is_empty())
        }
    }

    #[test]
    fn the_skill_popup_shows_over_both_slots() {
        let mut c = SkillClient::new();
        assert_eq!(c.frame(), None);
        c.over_slot(Some(SkillSlotSide::Left));
        assert_eq!(c.frame().as_deref(), Some("Trái"));
        c.over_slot(Some(SkillSlotSide::Right));
        assert_eq!(c.frame().as_deref(), Some("Phải"));
        assert_eq!(c.world.resource::<InGameUiState>().hovered_skill, None, "F2..F8 still cast");
        c.world.resource_mut::<PlayerStats>().right_skill = None;
        assert_eq!(c.frame(), None, "an empty slot");
        c.over_slot(None);
        assert_eq!(c.frame(), None);
    }

    #[test]
    fn the_skill_popup_shows_in_the_list_and_in_the_window() {
        let mut c = SkillClient::new();
        c.world.resource_mut::<InGameUiState>().hovered_skill = Some(47);
        for (surface, list) in [(UiSurfaceKind::SkillPicker, true), (UiSurfaceKind::SkillsPanel, false)] {
            c.world.resource_mut::<UiPointerState>().top_surface = Some(surface);
            let mut ui = c.world.resource_mut::<InGameUiState>();
            (ui.skill_picker, ui.skills_open) = (list.then_some(SkillSlotSide::Left), !list);
            assert_eq!(c.frame().as_deref(), Some("Khác"), "{surface:?}");
            c.world.resource_mut::<UiPointerState>().top_surface = Some(UiSurfaceKind::InventoryPanel);
            assert_eq!(c.frame(), None, "another window covers it");
        }
        c.world.resource_mut::<UiPointerState>().top_surface = Some(UiSurfaceKind::SkillsPanel);
        c.world.resource_mut::<InGameUiState>().hovered_skill = None;
        assert_eq!(c.frame(), None, "an empty cell");
    }

    #[test]
    fn a_dialog_and_death_hide_the_skill_popup() {
        let mut c = SkillClient::new();
        c.over_slot(Some(SkillSlotSide::Left));
        for (open, dead) in [(true, false), (false, true)] {
            assert!(c.frame().is_some());
            let mut dialog = c.world.resource_mut::<DialogState>();
            (dialog.open, dialog.dead) = (open, dead);
            assert_eq!(c.frame(), None);
            let mut dialog = c.world.resource_mut::<DialogState>();
            (dialog.open, dialog.dead) = (false, false);
        }
    }
}
