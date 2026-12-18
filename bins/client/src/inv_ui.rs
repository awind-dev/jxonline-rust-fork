//! Client equipment (10 worn slots) and personal bag (30 slots) window (`F4`).

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    load_icon, txt_nowrap, InGameUiState, PlayerStats, UiBlocker, BG_BTN, BG_BTN_HOVER, BG_CARD,
    BG_CLOSE, BG_HEADER, BORDER_DIM, BORDER_GOLD, BORDER_GOLD_HI, TEXT_GOLD, TEXT_MAIN,
    TEXT_MUTED,
};
use crate::p0_ui::P0State;
use crate::ui_manager::{
    place_tooltip_near_cursor, UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind,
};
use crate::Form;

pub const EQUIP_SLOT_COUNT: usize = 11;
pub const BAG_GRID_W: usize = 6;
pub const BAG_GRID_H: usize = 10;
pub const BAG_TABS: u8 = 5;
pub const BAG_CAPACITY: usize = BAG_GRID_W * BAG_GRID_H;

const BAG_CELL_PX: f32 = 25.0;
const BAG_GAP_PX: f32 = 2.0;
const BAG_PAD_PX: f32 = 3.0;
const BAG_GRID_INNER_W: f32 = BAG_GRID_W as f32 * BAG_CELL_PX + (BAG_GRID_W - 1) as f32 * BAG_GAP_PX;
const BAG_GRID_INNER_H: f32 = BAG_GRID_H as f32 * BAG_CELL_PX + (BAG_GRID_H - 1) as f32 * BAG_GAP_PX;

const BORDER_WHITE: Color = Color::srgb_u8(216, 216, 222);
const BORDER_BLUE: Color = Color::srgb_u8(90, 180, 255);
const BORDER_HOANG_KIM: Color = Color::srgb_u8(255, 212, 48);
const BORDER_BROKEN: Color = Color::srgb_u8(235, 72, 72);
const BG_WHITE: Color = Color::srgba(0.18, 0.18, 0.20, 0.94);
const BG_WHITE_EQ: Color = Color::srgba(0.20, 0.20, 0.22, 0.56);
const BG_MAGIC: Color = Color::srgba(0.11, 0.16, 0.25, 0.96);
const BG_HOANG_KIM: Color = Color::srgba(0.30, 0.21, 0.03, 0.94);
const BG_HOANG_KIM_EQ: Color = Color::srgba(0.38, 0.27, 0.04, 0.62);
const BG_SELECTED_GREEN: Color = Color::srgba(0.14, 0.55, 0.24, 0.28);
const BG_TOOLTIP: Color = Color::srgba(0.05, 0.04, 0.04, 0.96);
const TEXT_BLUE: Color = Color::srgb_u8(116, 199, 255);
const TEXT_HOANG_KIM: Color = Color::srgb_u8(255, 220, 68);
const TEXT_HIDDEN_OFF: Color = Color::srgb_u8(105, 120, 145);
const TEXT_RED: Color = Color::srgb_u8(245, 92, 92);
const TEXT_JADE: Color = Color::srgb_u8(140, 224, 165);

pub const EQUIP_SLOT_LABELS: [&str; EQUIP_SLOT_COUNT] = [
    "Mũ",
    "Dây chuyền",
    "Vũ khí",
    "Áo",
    "Đai lưng",
    "Bao tay",
    "Nhẫn 1",
    "Nhẫn 2",
    "Ngọc bội",
    "Giày",
    "Ngựa",
];

const ACTIVATED_BY: [[usize; 2]; EQUIP_SLOT_COUNT] = [
    [3, 1], // 0 Mũ         <- Áo, Dây chuyền
    [4, 7], // 1 Dây chuyền <- Đai lưng, Nhẫn 2
    [1, 3], // 2 Vũ khí     <- Dây chuyền, Áo
    [7, 4], // 3 Áo         <- Nhẫn 2, Đai lưng
    [8, 5], // 4 Đai lưng   <- Ngọc bội, Bao tay
    [9, 6], // 5 Bao tay    <- Giày, Nhẫn 1
    [2, 0], // 6 Nhẫn 1     <- Vũ khí, Mũ
    [5, 8], // 7 Nhẫn 2     <- Bao tay, Ngọc bội
    [9, 6], // 8 Ngọc bội   <- Giày, Nhẫn 1
    [2, 0], // 9 Giày       <- Vũ khí, Mũ
    [3, 9], // 10 Ngựa      <- Áo, Giày
];

pub fn series_name(s: u8) -> &'static str {
    match s {
        0 => "Kim",
        1 => "Mộc",
        2 => "Thủy",
        3 => "Hỏa",
        _ => "Thổ",
    }
}

pub fn series_color(s: u8) -> Color {
    match s {
        0 => Color::srgb_u8(255, 226, 118), // Kim
        1 => Color::srgb_u8(118, 232, 134), // Mộc
        2 => Color::srgb_u8(102, 198, 255), // Thủy
        3 => Color::srgb_u8(255, 122, 92),  // Hỏa
        _ => Color::srgb_u8(216, 180, 118), // Thổ
    }
}

pub fn accrued_by(dst: u8) -> u8 {
    match dst {
        0 => 4,
        1 => 2,
        2 => 0,
        3 => 1,
        4 => 3,
        _ => 0,
    }
}

pub fn equip_slot_for_detail(detail: u8) -> usize {
    match detail {
        0 | 1 => 2,
        2 => 3,
        3 => 6,
        4 => 1,
        5 => 9,
        6 => 4,
        7 => 0,
        8 => 5,
        9 => 8,
        _ => 0,
    }
}

pub fn format_magic_line(attr_id: u16, val: i32) -> String {
    match attr_id {
        42 => format!("Giảm yêu cầu trang bị -{val}%"),
        43 => "Không thể phá hủy".into(),
        58 => format!("Bỏ qua né tránh đối phương {val}%"),
        85 => format!("Sinh lực tối đa +{val}"),
        88 => format!("Phục hồi sinh lực +{val}"),
        89 => format!("Nội lực tối đa +{val}"),
        92 => format!("Phục hồi nội lực +{val}"),
        93 => format!("Thể lực tối đa +{val}"),
        96 => format!("Phục hồi thể lực +{val}"),
        97 => format!("Sức mạnh +{val}"),
        98 => format!("Thân pháp +{val}"),
        99 => format!("Sinh khí +{val}"),
        100 => format!("Nội công +{val}"),
        101 => format!("Kháng độc +{val}%"),
        102 => format!("Kháng hỏa +{val}%"),
        103 => format!("Kháng lôi +{val}%"),
        104 => format!("Phòng thủ vật lý +{val}%"),
        105 => format!("Kháng băng +{val}%"),
        106 => format!("Thời gian làm chậm -{val}%"),
        108 => format!("Thời gian trúng độc -{val}%"),
        110 => format!("Thời gian choáng -{val}%"),
        111 => format!("Tốc độ di chuyển +{val}%"),
        112 => format!("Tầm nhìn ban đêm +{val}"),
        113 => format!("Thời gian phục hồi +{val}%"),
        114 => format!("Kháng tất cả +{val}%"),
        115 => format!("Tốc độ xuất chiêu +{val}%"),
        117 => format!("Phản đòn cận chiến +{val}"),
        121 => format!("Sát thương vật lý +{val}"),
        122 => format!("Hỏa sát ngoại công +{val}"),
        123 => format!("Băng sát ngoại công +{val}"),
        124 => format!("Lôi sát ngoại công +{val}"),
        125 => format!("Độc sát ngoại công +{val}"),
        126 => format!("Sát thương vật lý +{val}%"),
        134 => format!("Chuyển hóa sát thương thành nội lực +{val}%"),
        135 => format!("May mắn +{val}%"),
        136 => format!("Hút sinh lực {val}%"),
        137 => format!("Hút nội lực {val}%"),
        139 => format!("Kỹ năng vốn có +{val}"),
        140 => format!("Kỹ năng hệ Kim +{val}"),
        141 => format!("Kỹ năng hệ Mộc +{val}"),
        142 => format!("Kỹ năng hệ Thủy +{val}"),
        143 => format!("Kỹ năng hệ Hỏa +{val}"),
        144 => format!("Kỹ năng hệ Thổ +{val}"),
        150 => format!("Né tránh +{val}%"),
        166 => format!("Độ chính xác +{val}"),
        _ => format!("Thuộc tính ({attr_id}) +{val}"),
    }
}

#[derive(Clone, Debug)]
pub struct ClientItem {
    pub uid: u32,
    pub genre: u8,
    pub count: u16,
    pub price: i32,
    pub detail: u8,
    pub particular: u8,
    pub series: u8,
    pub level: i32,
    pub req_level: i32,
    pub req_sex: Option<u8>,
    pub quality: u8,
    pub active_count: u8,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    pub durability: i32,
    pub max_durability: i32,
    pub width: u8,
    pub height: u8,
    pub grid_x: u8,
    pub grid_y: u8,
    pub grid_tab: u8,
    pub magic: Vec<(u16, i32)>,
    pub magic_times: Vec<i32>,
    pub icon: String,
    pub name: String,
}

impl ClientItem {
    pub fn dims(&self) -> (usize, usize) {
        (self.width.max(1) as usize, self.height.max(1) as usize)
    }

    pub fn is_broken(&self) -> bool {
        self.genre == 0 && self.max_durability > 0 && self.durability == 0
    }

    pub fn is_indestructible(&self) -> bool {
        self.magic.iter().any(|&(a, _)| a == 43) || (self.max_durability > 0 && self.durability < 0)
    }

    pub fn durability_line(&self) -> Option<(String, Color)> {
        if self.genre != 0 || self.max_durability <= 0 {
            return None;
        }
        if self.is_indestructible() {
            Some(("Độ bền: Không thể phá hủy".to_string(), TEXT_HOANG_KIM))
        } else if self.durability <= 0 {
            Some((
                format!("Độ bền: 0 / {} (Đã hỏng)", self.max_durability),
                TEXT_RED,
            ))
        } else if self.durability <= 3 {
            Some((
                format!("Độ bền: {} / {}", self.durability, self.max_durability),
                TEXT_RED,
            ))
        } else {
            Some((
                format!("Độ bền: {} / {}", self.durability, self.max_durability),
                Color::WHITE,
            ))
        }
    }

    /// Mirrors `KBuySell::Sell` (`KBuySell.cpp:217`): quest items (`genre == 4`) cannot be sold.
    pub fn is_sellable(&self) -> bool {
        self.genre != 4
    }

    /// Mirrors `KBuySell::Sell` (`KBuySell.cpp:225-228`, `BUY_SELL_SCALE = 4`): `(price / 4).max(1)` per unit.
    pub fn sell_price(&self) -> i32 {
        if !self.is_sellable() {
            return 0;
        }
        let unit = (self.price / 4).max(1);
        unit.saturating_mul(self.count.max(1) as i32)
    }

    pub fn parse_fields(p: &[&str]) -> Option<Self> {
        if p.len() < 16 {
            return None;
        }
        let n = |i: usize| p[i].parse::<i32>().ok();
        let uid = p[0].parse::<u32>().ok()?;
        let detail = n(1)?.clamp(0, 10) as u8;
        let particular = n(2)?.clamp(0, 255) as u8;
        let series = n(3)?.clamp(0, 4) as u8;
        let req_sex = match n(6)? {
            0 => Some(0),
            1 => Some(1),
            _ => None,
        };
        let price = n(12)?;
        let mut magic = Vec::new();
        let mut magic_times = Vec::new();
        if p[13] != "none" {
            for tok in p[13].split(',') {
                let mut parts = tok.split(':');
                let Some(a) = parts.next().and_then(|s| s.parse::<u16>().ok()) else {
                    continue;
                };
                let Some(v) = parts.next().and_then(|s| s.parse::<i32>().ok()) else {
                    continue;
                };
                let t = parts.next().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                magic.push((a, v));
                magic_times.push(t);
            }
        }
        let icon_raw = p[14];
        let icon = if icon_raw == "none" {
            String::new()
        } else {
            icon_raw.to_string()
        };
        let (genre, count, durability, max_durability, width, height, grid_x, grid_y, grid_tab, name_start) =
            if let Some(rest) = p[15].strip_prefix('g') {
                let segs: Vec<&str> = rest.split(':').collect();
                if segs.len() >= 2 {
                    if let (Ok(g), Ok(c)) = (segs[0].parse::<u8>(), segs[1].parse::<u16>()) {
                        let dur = segs.get(2).and_then(|s| s.parse::<i32>().ok()).unwrap_or(-1);
                        let max_dur = segs.get(3).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                        let w = segs
                            .get(4)
                            .and_then(|s| s.parse::<u8>().ok())
                            .unwrap_or(1)
                            .clamp(1, BAG_GRID_W as u8);
                        let h = segs
                            .get(5)
                            .and_then(|s| s.parse::<u8>().ok())
                            .unwrap_or(1)
                            .clamp(1, BAG_GRID_H as u8);
                        let gx = segs.get(6).and_then(|s| s.parse::<u8>().ok()).unwrap_or(u8::MAX);
                        let gy = segs.get(7).and_then(|s| s.parse::<u8>().ok()).unwrap_or(u8::MAX);
                        let gtab = segs.get(8).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
                        (g, c.max(1), dur, max_dur, w, h, gx, gy, gtab, 16usize)
                    } else {
                        (0u8, 1u16, -1i32, 0i32, 1u8, 1u8, u8::MAX, u8::MAX, 0u8, 15usize)
                    }
                } else {
                    (0u8, 1u16, -1i32, 0i32, 1u8, 1u8, u8::MAX, u8::MAX, 0u8, 15usize)
                }
            } else {
                (0u8, 1u16, -1i32, 0i32, 1u8, 1u8, u8::MAX, u8::MAX, 0u8, 15usize)
            };
        let name = if name_start < p.len() {
            crate::vi::item_name(&p[name_start..].join(" ").replace('_', " "))
        } else {
            "Vật phẩm".to_string()
        };
        Some(Self {
            uid,
            genre,
            count,
            price,
            detail,
            particular,
            series,
            level: n(4)?,
            req_level: n(5)?,
            req_sex,
            quality: n(7)?.clamp(0, 3) as u8,
            active_count: n(8)?.clamp(0, 3) as u8,
            min_dmg: n(9)?,
            max_dmg: n(10)?,
            defense: n(11)?,
            durability,
            max_durability,
            width,
            height,
            grid_x,
            grid_y,
            grid_tab,
            magic,
            magic_times,
            icon,
            name,
        })
    }

    pub fn format_medicine_effect(&self, idx: usize) -> Option<String> {
        let &(attr_id, rate) = self.magic.get(idx)?;
        let frames = self.magic_times.get(idx).copied().unwrap_or(0).max(1);
        let secs = frames as f32 / 18.0;
        let ticks = (frames / 10).max(1);
        let total = rate * ticks;
        Some(match attr_id {
            153 => format!("Hồi sinh lực +{rate}/0.56s trong {secs:.1}s (Tổng +{total})"),
            154 => format!("Hồi nội lực +{rate}/0.56s trong {secs:.1}s (Tổng +{total})"),
            95 => format!("Hồi thể lực +{rate}/0.56s trong {secs:.1}s (Tổng +{total})"),
            109 => format!("Giải độc (hiệu lực {rate})"),
            _ => format_magic_line(attr_id, rate),
        })
    }

    pub fn req_sex_label(&self) -> Option<&'static str> {
        match self.req_sex {
            Some(0) => Some("Nam"),
            Some(1) => Some("Nữ"),
            _ => None,
        }
    }

    pub fn base_stats_line(&self) -> String {
        let mut s = Vec::new();
        if self.max_dmg > 0 {
            s.push(format!("Sát thương {}-{}", self.min_dmg, self.max_dmg));
        }
        if self.defense > 0 {
            s.push(format!("Né tránh +{}", self.defense));
        }
        s.join(" · ")
    }

    pub fn stats_summary(&self) -> String {
        if self.genre == 1 {
            return format!(
                "Dược phẩm x{} · Giá {}l · Click trái: Uống",
                self.count, self.price
            );
        }
        let mut s = Vec::new();
        if self.max_dmg > 0 {
            s.push(format!("ST {}-{}", self.min_dmg, self.max_dmg));
        }
        if self.defense > 0 {
            s.push(format!("Né +{}", self.defense));
        }
        if self.max_durability > 0 {
            if self.is_indestructible() {
                s.push("Bền: ∞".to_string());
            } else {
                s.push(format!("Bền {}/{}", self.durability.max(0), self.max_durability));
            }
        }
        if !self.magic.is_empty() {
            let vis = (self.magic.len() + 1) / 2;
            let hid = self.magic.len() / 2;
            s.push(format!("{vis} hiện/{hid} ẩn"));
        }
        s.push(format!("Hệ {}", series_name(self.series)));
        s.push(format!("Cần Lv.{}", self.req_level));
        if let Some(sex_lbl) = self.req_sex_label() {
            s.push(sex_lbl.to_string());
        }
        s.join(" · ")
    }
}

/// The equipment slots are in the status window (spec R6), and the bag code drives them,
/// so that code runs while the bag or the status window is open.
pub fn equip_slots_live(inventory_open: bool, status_open: bool) -> bool {
    inventory_open || status_open
}

pub fn grid_used_cells(items: &[ClientItem]) -> usize {
    items
        .iter()
        .map(|it| {
            let (w, h) = it.dims();
            w * h
        })
        .sum()
}

pub fn grid_can_place_items(
    items: &[ClientItem],
    tab: u8,
    grid_w: usize,
    grid_h: usize,
    gx: usize,
    gy: usize,
    w: usize,
    h: usize,
    ignore_uid: Option<u32>,
) -> bool {
    if w == 0 || h == 0 || gx + w > grid_w || gy + h > grid_h {
        return false;
    }
    for (idx, it) in items.iter().enumerate() {
        if it.grid_tab != tab || ignore_uid == Some(it.uid) {
            continue;
        }
        let (ix, iy) = item_grid_pos(it, idx, grid_w, grid_h);
        let (iw, ih) = it.dims();
        let ox = gx < ix + iw && ix < gx + w;
        let oy = gy < iy + ih && iy < gy + h;
        if ox && oy {
            return false;
        }
    }
    true
}

pub fn item_grid_pos(it: &ClientItem, fallback_idx: usize, grid_w: usize, grid_h: usize) -> (usize, usize) {
    let (w, h) = it.dims();
    if it.grid_x != u8::MAX && it.grid_y != u8::MAX {
        let gx = (it.grid_x as usize).min(grid_w.saturating_sub(w));
        let gy = (it.grid_y as usize).min(grid_h.saturating_sub(h));
        (gx, gy)
    } else {
        let gx = (fallback_idx % grid_w).min(grid_w.saturating_sub(w));
        let gy = (fallback_idx / grid_w).min(grid_h.saturating_sub(h));
        (gx, gy)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeldOrigin {
    Bag,
    StoreBox,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HeldItem {
    pub origin: HeldOrigin,
    pub uid: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvSlotRef {
    Equip(usize),
    Bag(usize),
}

#[derive(Resource, Default)]
pub struct InventoryState {
    pub equipped: [Option<ClientItem>; EQUIP_SLOT_COUNT],
    pub bag: Vec<ClientItem>,
    pub active_tab: u8,
    pub incoming_eq: [Option<ClientItem>; EQUIP_SLOT_COUNT],
    pub incoming_bag: Vec<ClientItem>,
    pub hovered: Option<InvSlotRef>,
    pub hovered_bag_cell: Option<(u8, u8)>,
    pub selected_bag_uid: Option<u32>,
    pub held: Option<HeldItem>,
    pub click_consumed: bool,
    pub pending_equip: Option<(u32, Option<usize>)>,
    pub pending_box_equip: Option<(u32, Option<usize>)>,
    pub pending_unequip: Option<usize>,
    pub pending_drop: Option<u32>,
    pub pending_sell: Option<u32>,
    pub pending_use_item: Option<u32>,
    pub pending_bag_move: Option<(u32, u8, u8, u8)>,
    pub pending_box_put: Option<(u32, Option<(u8, u8, u8)>)>,
    pub pending_box_take: Option<(u32, Option<(u8, u8, u8)>)>,
    pub pending_bind_potion: Option<(u8, u8, u8, i32)>,
}

impl InventoryState {
    pub fn find_held_item<'a>(&'a self, box_items: &'a [ClientItem]) -> Option<&'a ClientItem> {
        let held = self.held?;
        match held.origin {
            HeldOrigin::Bag => self.bag.iter().find(|i| i.uid == held.uid),
            HeldOrigin::StoreBox => box_items.iter().find(|i| i.uid == held.uid),
        }
    }

    pub fn hovered_is_medicine(&self) -> bool {
        matches!(self.hovered, Some(InvSlotRef::Bag(idx)) if self.bag.get(idx).is_some_and(|i| i.genre == 1))
    }

    /// Kingsoft `EqtLimit` weapon code for the currently equipped weapon (slot 2):
    /// `-1` if unarmed, otherwise `detail * 100 + particular`
    /// (`0`=Kiếm, `1`=Đao, `2`=Côn, `3`=Thương, `4`=Chùy, `5`=Song Đao, `100`=Phi Tiêu, `101`=Phi Đao, `102`=Tụ Tiễn/Nỏ).
    pub fn equipped_weapon_code(&self) -> i32 {
        match &self.equipped[2] {
            Some(it) if it.detail <= 1 => (it.detail as i32) * 100 + (it.particular as i32),
            _ => -1,
        }
    }
}

#[derive(Component)]
pub struct InventoryPanel;

#[derive(Component)]
pub struct InvCloseBtn;

#[derive(Component)]
pub struct InvDropBtn;

#[derive(Component)]
pub struct InvEquipSilhouette {
    pub male: Option<Handle<Image>>,
    pub female: Option<Handle<Image>>,
    pub last_sex: i32,
}

#[derive(Component)]
pub struct InvEquipSlotBtn(pub usize);

#[derive(Component)]
pub struct InvBagTabBtn(pub u8);

#[derive(Component)]
pub struct InvBagCell(pub u8, pub u8);

#[derive(Component)]
pub struct InvBagSlotBtn(pub usize);

#[derive(Component)]
pub struct InvEquipIcon(pub usize);

#[derive(Component)]
pub struct InvBagIcon(pub usize);

#[derive(Component)]
pub struct InvEquipLabel(pub usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvTextKind {
    BagHeader,
    BagCount(usize),
    TipTitle,
    TipStats,
}

#[derive(Component)]
pub struct InvTextTag(pub InvTextKind);

#[derive(Component)]
pub struct InvTooltipPanel;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvTipLineKind {
    Title,
    Series,
    Base,
    Durability,
    Req,
    Magic(usize),
    ActiveHint,
}

#[derive(Component)]
pub struct InvTipLine(pub InvTipLineKind);

pub fn spawn_inventory_panel(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    font: Handle<Font>,
    open: bool,
) {
    let top_scroll = crate::ui::load_spr_crop(files, images, r"\Spr\Ui3\状态与装备\装备和属性-男.spr", 0, 0, 0, 428, 22);
    let equip_bg_male = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\vltk_vi\equip_male.spr", 0);
    let equip_bg_female = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\vltk_vi\equip_female.spr", 0);

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(6.0),
            top: Val::Px(54.0),
            width: Val::Px(478.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(5.0),
            padding: UiRect::all(Val::Px(6.0)),
            border: UiRect::all(Val::Px(2.0)),
            display: if open { Display::Flex } else { Display::None },
            ..default()
        },
        BackgroundColor(Color::srgba(0.11, 0.11, 0.10, 0.96)),
        BorderColor::all(Color::srgb(0.42, 0.36, 0.24)),
        GlobalZIndex(UiLayer::DOCK_RIGHT),
        UiBlocker,
        UiSurface::new(UiSurfaceKind::InventoryPanel, UiLayer::DOCK_RIGHT),
        InventoryPanel,
    ))
    .with_children(|panel| {
            if let Some(h) = top_scroll {
                panel.spawn((
                    ImageNode::new(h),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(18.0),
                        ..default()
                    },
                ));
            }
            // Header
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_HEADER),
                    BorderColor::all(BORDER_DIM),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("Trang bị & Hành trang [I]"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(14.5), ..default() },
                        TextColor(TEXT_GOLD),
                    ));
                    hdr.spawn((
                        Node {
                            width: Val::Px(26.0),
                            height: Val::Px(22.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CLOSE),
                        BorderColor::all(BORDER_GOLD),
                        InvCloseBtn,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("×"),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0), ..default() },
                            TextColor(Color::WHITE),
                        ));
                    });
                });

            // Main dual-column body: Left = Authentic VLTK 1 Silhouette (294x394), Right = Bag + Potions
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .with_children(|body| {
                    // LEFT: Authentic VLTK 1 Character Equipment Silhouette (scaled 0.85x -> 250x335 so F3+F4 never overlap)
                    let s = 250.0_f32 / 294.0_f32;
                    let mut eq_panel = body.spawn((
                        Node {
                            width: Val::Px(250.0),
                            height: Val::Px(335.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(if equip_bg_male.is_some() { Color::NONE } else { BG_CARD }),
                        BorderColor::all(BORDER_DIM),
                        InvEquipSilhouette {
                            male: equip_bg_male.clone(),
                            female: equip_bg_female,
                            last_sex: 0,
                        },
                    ));
                    if let Some(h) = equip_bg_male {
                        eq_panel.insert(ImageNode::new(h));
                    }
                    eq_panel.with_children(|eq| {
                        // Exact pixel rects matching `equip_male.spr` (294x394) scaled by `s`:
                        let slot_rects: [(usize, f32, f32, f32, f32, f32, f32); 11] = [
                            (0, 108.0, 55.0, 58.0, 56.0, 44.0, 44.0),   // Mũ
                            (1, 45.0, 55.0, 30.0, 30.0, 24.0, 24.0),    // Dây chuyền
                            (2, 193.0, 124.0, 58.0, 108.0, 50.0, 88.0), // Vũ khí
                            (3, 108.0, 118.0, 58.0, 84.0, 48.0, 70.0),  // Áo
                            (4, 108.0, 208.0, 58.0, 30.0, 48.0, 24.0),  // Đai lưng
                            (5, 45.0, 92.0, 30.0, 58.0, 24.0, 48.0),    // Bao tay
                            (6, 45.0, 156.0, 30.0, 30.0, 24.0, 24.0),   // Nhẫn 1
                            (7, 45.0, 194.0, 30.0, 30.0, 24.0, 24.0),   // Nhẫn 2
                            (8, 45.0, 232.0, 30.0, 56.0, 24.0, 46.0),   // Ngọc bội
                            (9, 108.0, 245.0, 58.0, 84.0, 46.0, 66.0),  // Giày
                            (10, 193.0, 239.0, 58.0, 58.0, 50.0, 50.0), // Ngựa
                        ];
                        for (slot, x, y, w, h, iw, ih) in slot_rects {
                            eq.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(x * s),
                                    top: Val::Px(y * s),
                                    width: Val::Px(w * s),
                                    height: Val::Px(h * s),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.14)),
                                BorderColor::all(Color::srgba(0.45, 0.42, 0.35, 0.45)),
                                InvEquipSlotBtn(slot),
                            ))
                            .with_children(|cell| {
                                cell.spawn((
                                    ImageNode::default(),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(iw * s),
                                        height: Val::Px(ih * s),
                                        ..default()
                                    },
                                    Visibility::Hidden,
                                    InvEquipIcon(slot),
                                ));
                                cell.spawn((
                                    Text::new(EQUIP_SLOT_LABELS[slot]),
                                    txt_nowrap(),
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(8.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgba(0.72, 0.70, 0.62, 0.65)),
                                    InvEquipLabel(slot),
                                ));
                            });
                        }
                    });

                    // RIGHT: Authentic VLTK 1 Bag Grid (6x10 = 60 multi-cell) + 3 Quick Potions + Silver
                    body.spawn(Node {
                        width: Val::Px(204.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        row_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|right| {
                        let xu_img = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\vltk_vi\xu_icon.spr", 0);
                        right
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|hdr| {
                                if let Some(xh) = xu_img {
                                    hdr.spawn((
                                        ImageNode::new(xh),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(13.0),
                                            ..default()
                                        },
                                    ));
                                }
                                hdr.spawn((
                                    Text::new(format!("Hành trang (0/{} ô) · 0 lượng", BAG_CAPACITY * BAG_TABS as usize)),
                                    txt_nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                                    TextColor(TEXT_GOLD),
                                    InvTextTag(InvTextKind::BagHeader),
                                ));
                            });

                        // Bag tabs: Trang 1 to Trang BAG_TABS
                        right
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|trow| {
                                for t_idx in 0..BAG_TABS {
                                    let t_lbl = format!("Trang {}", t_idx + 1);
                                    trow.spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            height: Val::Px(20.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(if t_idx == 0 { BG_BTN_HOVER } else { BG_BTN }),
                                        BorderColor::all(if t_idx == 0 { BORDER_GOLD_HI } else { BORDER_DIM }),
                                        InvBagTabBtn(t_idx),
                                    ))
                                    .with_children(|tb| {
                                        tb.spawn((
                                            Text::new(t_lbl),
                                            txt_nowrap(),
                                            TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                                            TextColor(if t_idx == 0 { TEXT_GOLD } else { TEXT_MAIN }),
                                        ));
                                    });
                                }
                            });

                        // 60 bag cells: 10 rows x 6 cols with multi-cell item overlay layer
                        right
                            .spawn((
                                Node {
                                    width: Val::Px(BAG_GRID_INNER_W + BAG_PAD_PX * 2.0 + 2.0),
                                    height: Val::Px(BAG_GRID_INNER_H + BAG_PAD_PX * 2.0 + 2.0),
                                    position_type: PositionType::Relative,
                                    align_self: AlignSelf::Center,
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.06, 0.06, 0.05, 0.92)),
                                BorderColor::all(BORDER_DIM),
                            ))
                            .with_children(|bag_grid| {
                                // Background 6x10 grid cells
                                for gy in 0..BAG_GRID_H {
                                    for gx in 0..BAG_GRID_W {
                                        let left = BAG_PAD_PX + gx as f32 * (BAG_CELL_PX + BAG_GAP_PX);
                                        let top = BAG_PAD_PX + gy as f32 * (BAG_CELL_PX + BAG_GAP_PX);
                                        bag_grid.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(left),
                                                top: Val::Px(top),
                                                width: Val::Px(BAG_CELL_PX),
                                                height: Val::Px(BAG_CELL_PX),
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.14, 0.14, 0.13, 0.90)),
                                            BorderColor::all(BORDER_DIM),
                                            InvBagCell(gx as u8, gy as u8),
                                        ));
                                    }
                                }
                                // Dynamic pool of up to 60 multi-cell item tiles positioned by (grid_x, grid_y, w, h)
                                for idx in 0..BAG_CAPACITY {
                                    bag_grid
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(BAG_PAD_PX),
                                                top: Val::Px(BAG_PAD_PX),
                                                width: Val::Px(BAG_CELL_PX),
                                                height: Val::Px(BAG_CELL_PX),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.5)),
                                                overflow: Overflow::clip(),
                                                display: Display::None,
                                                ..default()
                                            },
                                            BackgroundColor(BG_CARD),
                                            BorderColor::all(BORDER_DIM),
                                            InvBagSlotBtn(idx),
                                        ))
                                        .with_children(|cell| {
                                            cell.spawn((
                                                ImageNode::default(),
                                                Node {
                                                    width: Val::Px(BAG_CELL_PX - 4.0),
                                                    height: Val::Px(BAG_CELL_PX - 4.0),
                                                    ..default()
                                                },
                                                Visibility::Hidden,
                                                InvBagIcon(idx),
                                            ));
                                            cell.spawn((
                                                Text::new(""),
                                                txt_nowrap(),
                                                TextFont {
                                                    font: font.clone().into(),
                                                    font_size: FontSize::Px(9.0),
                                                    ..default()
                                                },
                                                TextColor(Color::WHITE),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(1.0),
                                                    bottom: Val::Px(0.0),
                                                    ..default()
                                                },
                                                InvTextTag(InvTextKind::BagCount(idx)),
                                            ));
                                        });
                                }
                            });

                        // 3 Dược phẩm row (1 / 2 / 3) synced from PlayerStats + PotionCatalog
                        right
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(3.0),
                                ..default()
                            })
                            .with_children(|pwrap| {
                                pwrap.spawn((
                                    Text::new("Dược phẩm phím tắt (1 / 2 / 3)"),
                                    txt_nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                                    TextColor(TEXT_GOLD),
                                ));
                                pwrap
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        ..default()
                                    })
                                    .with_children(|prow| {
                                        for (slot_num, spr_path, short_name) in [
                                            (1u8, r"\spr\item\medecine\obj-potion01.spr", "K.Sáng T"),
                                            (2u8, r"\spr\item\medecine\obj-potion06.spr", "N.Thần T"),
                                            (3u8, r"\spr\item\medecine\obj-potion11.spr", "T.Tiên T"),
                                        ] {
                                            let pot_icon = crate::ui::load_spr_frame(files, images, spr_path, 0);
                                            prow.spawn((
                                                Node {
                                                    width: Val::Px(65.0),
                                                    height: Val::Px(36.0),
                                                    padding: UiRect::axes(Val::Px(2.0), Val::Px(2.0)),
                                                    flex_direction: FlexDirection::Row,
                                                    column_gap: Val::Px(2.0),
                                                    align_items: AlignItems::Center,
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(BG_CARD),
                                                BorderColor::all(BORDER_DIM),
                                            ))
                                            .with_children(|pcell| {
                                                let mut icon_ent = pcell.spawn((
                                                    ImageNode::default(),
                                                    Node {
                                                        width: Val::Px(18.0),
                                                        height: Val::Px(18.0),
                                                        ..default()
                                                    },
                                                    crate::hud_ui::QuickPotionIcon(slot_num),
                                                ));
                                                if let Some(h) = pot_icon {
                                                    icon_ent.insert(ImageNode::new(h));
                                                } else {
                                                    icon_ent.insert(Visibility::Hidden);
                                                }
                                                pcell
                                                    .spawn(Node {
                                                        flex_direction: FlexDirection::Column,
                                                        overflow: Overflow::clip(),
                                                        ..default()
                                                    })
                                                    .with_children(|col| {
                                                        col.spawn((
                                                            Text::new(short_name),
                                                            txt_nowrap(),
                                                            TextFont {
                                                                font: font.clone().into(),
                                                                font_size: FontSize::Px(8.0),
                                                                ..default()
                                                            },
                                                            TextColor(TEXT_MAIN),
                                                            crate::hud_ui::HudTextTag(
                                                                crate::hud_ui::HudTextKind::PotionName(slot_num),
                                                            ),
                                                        ));
                                                        col.spawn((
                                                            Text::new("0"),
                                                            txt_nowrap(),
                                                            TextFont {
                                                                font: font.clone().into(),
                                                                font_size: FontSize::Px(9.5),
                                                                ..default()
                                                            },
                                                            TextColor(TEXT_JADE),
                                                            crate::hud_ui::HudTextTag(
                                                                crate::hud_ui::HudTextKind::PotionCount(slot_num),
                                                            ),
                                                        ));
                                                    });
                                            });
                                        }
                                    });
                            });

                        // Compact hint block
                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.06, 0.06, 0.05, 0.88)),
                                BorderColor::all(BORDER_DIM),
                            ))
                            .with_children(|h| {
                                h.spawn((
                                    Text::new("Trái: Nhấc/Đặt ô · Phải: Mặc/Uống · Esc: Hủy"),
                                    txt_nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(9.0), ..default() },
                                    TextColor(TEXT_MUTED),
                                ));
                            });
                    });
                });

            // Footer item inspection & drop button
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(46.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(7.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(BORDER_DIM),
                ))
                .with_children(|foot| {
                    foot.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|txt_col| {
                        txt_col.spawn((
                            Text::new("Di chuột vào trang bị để xem chỉ số"),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                            TextColor(TEXT_MAIN),
                            InvTextTag(InvTextKind::TipTitle),
                        ));
                        txt_col.spawn((
                            Text::new("Click trái: Mặc/Tháo · Click phải: Vứt"),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                            TextColor(TEXT_MUTED),
                            InvTextTag(InvTextKind::TipStats),
                        ));
                    });

                    foot.spawn((
                        Node {
                            width: Val::Px(58.0),
                            height: Val::Px(30.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CLOSE),
                        BorderColor::all(BORDER_GOLD),
                        Visibility::Hidden,
                        InvDropBtn,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("Vứt bỏ"),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });

    // Floating VLTK visible/hidden magic attribute tooltip card (left of InventoryPanel / StoreBox)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(490.0),
                top: Val::Px(120.0),
                width: Val::Px(268.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BG_TOOLTIP),
            BorderColor::all(BORDER_GOLD),
            GlobalZIndex(UiLayer::TOOLTIP),
            InvTooltipPanel,
        ))
        .with_children(|tip| {
            let wrap = TextLayout {
                linebreak: LineBreak::WordBoundary,
                ..default()
            };
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(14.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTipLine(InvTipLineKind::Title),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(TEXT_GOLD),
                InvTipLine(InvTipLineKind::Series),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTipLine(InvTipLineKind::Base),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(Color::WHITE),
                InvTipLine(InvTipLineKind::Durability),
            ));
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                TextColor(TEXT_MAIN),
                InvTipLine(InvTipLineKind::Req),
            ));
            for idx in 0..6 {
                tip.spawn((
                    Text::new(""),
                    wrap,
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                    TextColor(TEXT_BLUE),
                    InvTipLine(InvTipLineKind::Magic(idx)),
                ));
            }
            tip.spawn((
                Text::new(""),
                wrap,
                TextFont { font: font.into(), font_size: FontSize::Px(11.0), ..default() },
                TextColor(TEXT_GOLD),
                InvTipLine(InvTipLineKind::ActiveHint),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn update_inventory_ui(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    f: Res<Form>,
    audio: Res<Audio>,
    dialog: Res<DialogState>,
    shop: Res<crate::jx_features::ShopState>,
    mut p0: ResMut<P0State>,
    mut ui_state: ResMut<InGameUiState>,
    mut inv: ResMut<InventoryState>,
    mut ui_pointer: ResMut<UiPointerState>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), (With<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>, Without<InvBagCell>, Without<InvBagTabBtn>, Without<InvDropBtn>)>,
    drop_btn_q: Query<(&ComputedNode, &UiGlobalTransform), (With<InvDropBtn>, Without<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>, Without<InvBagCell>, Without<InvBagTabBtn>)>,
    tab_q: Query<(&InvBagTabBtn, &ComputedNode, &UiGlobalTransform), (Without<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>, Without<InvBagCell>, Without<InvDropBtn>)>,
    eq_q: Query<(&InvEquipSlotBtn, &ComputedNode, &UiGlobalTransform), (Without<InvCloseBtn>, Without<InvBagSlotBtn>, Without<InvBagCell>, Without<InvBagTabBtn>, Without<InvDropBtn>)>,
    bag_q: Query<(&InvBagSlotBtn, &ComputedNode, &UiGlobalTransform), (Without<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagCell>, Without<InvBagTabBtn>, Without<InvDropBtn>)>,
    bag_cell_q: Query<(&InvBagCell, &ComputedNode, &UiGlobalTransform), (Without<InvCloseBtn>, Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>, Without<InvBagTabBtn>, Without<InvDropBtn>)>,
) {
    inv.click_consumed = false;

    if let Some(held) = inv.held {
        let valid = match held.origin {
            HeldOrigin::Bag => ui_state.inventory_open && inv.bag.iter().any(|it| it.uid == held.uid),
            HeldOrigin::StoreBox => p0.box_open && p0.box_items.iter().any(|it| it.uid == held.uid),
        };
        if !valid {
            inv.held = None;
        }
    }

    if !f.in_game || !equip_slots_live(ui_state.inventory_open, ui_state.status_open) || dialog.open || dialog.dead {
        inv.hovered = None;
        inv.hovered_bag_cell = None;
        if !p0.box_open {
            inv.held = None;
        }
        return;
    }

    // The pointer may be on the bag or on the status window (equipment slots).
    let allow_ptr = ui_pointer.allows(UiSurfaceKind::InventoryPanel) || ui_pointer.allows(UiSurfaceKind::StatusPanel);
    let phys_cursor = if allow_ptr { ui_pointer.cursor_phys } else { None };
    let hovered_tab = if allow_ptr {
        tab_q
            .iter()
            .find(|(_, cn, tf)| cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(**tf, pt)))
            .map(|(t, _, _)| t.0)
    } else {
        None
    };
    let mut new_hover = None;
    if allow_ptr {
        for (slot, cn, tf) in &eq_q {
            if cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)) {
                new_hover = Some(InvSlotRef::Equip(slot.0));
                break;
            }
        }
        if new_hover.is_none() {
            for (slot, cn, tf) in &bag_q {
                if let Some(it) = inv.bag.get(slot.0) {
                    if it.grid_tab == inv.active_tab
                        && cn.size.x > 0.0
                        && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt))
                    {
                        new_hover = Some(InvSlotRef::Bag(slot.0));
                        break;
                    }
                }
            }
        }
    }
    inv.hovered = new_hover;

    let mut hovered_cell = None;
    if allow_ptr {
        for (cell, cn, tf) in &bag_cell_q {
            if cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)) {
                hovered_cell = Some((cell.0, cell.1));
                break;
            }
        }
    }
    inv.hovered_bag_cell = hovered_cell;

    let left_click = mouse.just_released(MouseButton::Left)
        && (ui_pointer.allows_left(UiSurfaceKind::InventoryPanel) || ui_pointer.allows_left(UiSurfaceKind::StatusPanel));
    let right_click = mouse.just_released(MouseButton::Right)
        && (ui_pointer.allows_right(UiSurfaceKind::InventoryPanel) || ui_pointer.allows_right(UiSurfaceKind::StatusPanel));

    if left_click {
        if close_q
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)))
        {
            ui_state.inventory_open = false;
            if inv.held.is_some_and(|h| h.origin == HeldOrigin::Bag) {
                inv.held = None;
            }
            inv.click_consumed = true;
            ui_pointer.consume_left();
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
        if let Some(t_idx) = hovered_tab {
            inv.active_tab = t_idx.min(BAG_TABS - 1);
            inv.click_consumed = true;
            ui_pointer.consume_left();
            audio.play_ui(UiSound::PickPutItem);
            return;
        }
        if let Some(uid) = inv.selected_bag_uid {
            if drop_btn_q
                .iter()
                .any(|(cn, tf)| cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt)))
            {
                inv.pending_drop = Some(uid);
                inv.selected_bag_uid = None;
                inv.held = None;
                inv.click_consumed = true;
                ui_pointer.consume_left();
                audio.play_ui(UiSound::PickPutItem);
                return;
            }
        }
        if let Some(held) = inv.held {
            if let Some(InvSlotRef::Equip(slot)) = inv.hovered {
                match held.origin {
                    HeldOrigin::Bag => {
                        inv.pending_equip = Some((held.uid, Some(slot)));
                    }
                    HeldOrigin::StoreBox => {
                        inv.pending_box_equip = Some((held.uid, Some(slot)));
                    }
                }
                inv.held = None;
                inv.click_consumed = true;
                ui_pointer.consume_left();
                p0.ui_dirty = true;
                audio.play_ui(UiSound::PickPutItem);
            } else if let Some((gx, gy)) = inv.hovered_bag_cell {
                let dst_tab = inv.active_tab;
                match held.origin {
                    HeldOrigin::Bag => {
                        let same_pos = inv
                            .bag
                            .iter()
                            .find(|i| i.uid == held.uid)
                            .is_some_and(|i| i.grid_tab == dst_tab && i.grid_x == gx && i.grid_y == gy);
                        if !same_pos {
                            inv.pending_bag_move = Some((held.uid, dst_tab, gx, gy));
                        }
                    }
                    HeldOrigin::StoreBox => {
                        inv.pending_box_take = Some((held.uid, Some((dst_tab, gx, gy))));
                    }
                }
                inv.held = None;
                inv.click_consumed = true;
                ui_pointer.consume_left();
                p0.ui_dirty = true;
                audio.play_ui(UiSound::PickPutItem);
            } else if !p0.box_open {
                inv.held = None;
                inv.click_consumed = true;
                ui_pointer.consume_left();
            }
        } else {
            match inv.hovered {
                Some(InvSlotRef::Equip(slot)) if inv.equipped.get(slot).and_then(Option::as_ref).is_some() => {
                    inv.pending_unequip = Some(slot);
                    inv.click_consumed = true;
                    ui_pointer.consume_left();
                    audio.play_ui(UiSound::PickPutItem);
                }
                Some(InvSlotRef::Bag(idx)) => {
                    if let Some((uid, genre, count, item_name)) = inv
                        .bag
                        .get(idx)
                        .map(|item| (item.uid, item.genre, item.count, item.name.clone()))
                    {
                        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
                        if shift && (genre == 1 || genre == 5) && count > 1 {
                            let max_qty = count - 1;
                            p0.split = Some(crate::p0_ui::SplitPrompt {
                                origin: HeldOrigin::Bag,
                                uid,
                                name: item_name,
                                max_qty,
                                input: (count / 2).clamp(1, max_qty).to_string(),
                            });
                            inv.selected_bag_uid = Some(uid);
                            inv.click_consumed = true;
                            ui_pointer.consume_left();
                            p0.ui_dirty = true;
                            audio.play_ui(UiSound::WndOpenClose);
                        } else {
                            inv.selected_bag_uid = Some(uid);
                            inv.held = Some(HeldItem {
                                origin: HeldOrigin::Bag,
                                uid,
                            });
                            inv.click_consumed = true;
                            ui_pointer.consume_left();
                            p0.ui_dirty = true;
                            audio.play_ui(UiSound::PickPutItem);
                        }
                    }
                }
                _ => {}
            }
        }
    } else if right_click {
        if inv.held.is_some() {
            inv.held = None;
            inv.click_consumed = true;
            ui_pointer.consume_right();
            p0.ui_dirty = true;
            audio.play_ui(UiSound::PickPutItem);
        } else {
            match inv.hovered {
                Some(InvSlotRef::Bag(idx)) => {
                    if let Some((uid, genre, quality, sellable)) = inv
                        .bag
                        .get(idx)
                        .map(|item| (item.uid, item.genre, item.quality, item.is_sellable()))
                    {
                        inv.selected_bag_uid = Some(uid);
                        inv.click_consumed = true;
                        ui_pointer.consume_right();
                        if p0.box_open {
                            inv.pending_box_put = Some((uid, None));
                            audio.play_ui(UiSound::PickPutItem);
                        } else if shop.open {
                            if sellable && quality < 2 {
                                inv.pending_sell = Some(uid);
                                audio.play_ui(UiSound::PickPutItem);
                            }
                        } else if genre == 1 || genre == 5 {
                            inv.pending_use_item = Some(uid);
                        } else {
                            inv.pending_equip = Some((uid, None));
                            audio.play_ui(UiSound::PickPutItem);
                        }
                    }
                }
                Some(InvSlotRef::Equip(slot))
                    if !p0.box_open && inv.equipped.get(slot).and_then(Option::as_ref).is_some() =>
                {
                    inv.pending_unequip = Some(slot);
                    inv.click_consumed = true;
                    ui_pointer.consume_right();
                    audio.play_ui(UiSound::PickPutItem);
                }
                _ => {}
            }
        }
    }

    if !p0.blocks_keyboard() && allow_ptr {
        if let Some(InvSlotRef::Bag(idx)) = inv.hovered {
            if let Some((genre, detail, level)) = inv
                .bag
                .get(idx)
                .filter(|i| i.genre == 1 || i.genre == 5)
                .map(|i| (i.genre, i.detail, i.level))
            {
                for (key, slot_num) in [
                    (KeyCode::Digit1, 1u8),
                    (KeyCode::Digit2, 2u8),
                    (KeyCode::Digit3, 3u8),
                ] {
                    if keys.just_pressed(key) {
                        inv.pending_bind_potion = Some((slot_num, genre, detail, level));
                        audio.play_ui(UiSound::PickPutItem);
                    }
                }
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct InvSyncRes<'w> {
    f: Res<'w, Form>,
    ui_state: Res<'w, InGameUiState>,
    stats: Res<'w, PlayerStats>,
    inv: Res<'w, InventoryState>,
    p0: Res<'w, P0State>,
    shop: Res<'w, crate::jx_features::ShopState>,
    files: Res<'w, Files>,
}

#[allow(clippy::too_many_arguments)]
pub fn sync_inventory_ui(
    res: InvSyncRes,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut panel_q: Query<&mut Node, (With<InventoryPanel>, Without<InvBagSlotBtn>, Without<InvBagIcon>)>,
    mut tab_btns: Query<(&InvBagTabBtn, &mut BackgroundColor, &mut BorderColor), (Without<InvBagSlotBtn>, Without<InvBagCell>, Without<InvEquipSlotBtn>, Without<InvDropBtn>, Without<InventoryPanel>)>,
    mut eq_btns: Query<(&InvEquipSlotBtn, &mut BackgroundColor, &mut BorderColor), (Without<InvBagSlotBtn>, Without<InvBagCell>, Without<InvBagTabBtn>, Without<InvDropBtn>, Without<InventoryPanel>)>,
    mut bag_cells: Query<(&InvBagCell, &mut BackgroundColor, &mut BorderColor), (Without<InvEquipSlotBtn>, Without<InvBagSlotBtn>, Without<InvBagTabBtn>, Without<InvDropBtn>, Without<InventoryPanel>)>,
    mut bag_btns: Query<(&InvBagSlotBtn, &mut Node, &mut BackgroundColor, &mut BorderColor), (Without<InvEquipSlotBtn>, Without<InvBagCell>, Without<InvBagTabBtn>, Without<InvDropBtn>, Without<InventoryPanel>, Without<InvBagIcon>)>,
    mut eq_icons: Query<(&InvEquipIcon, &mut ImageNode, &mut Visibility), (Without<InvBagIcon>, Without<InvTextTag>)>,
    mut bag_icons: Query<(&InvBagIcon, &mut Node, &mut ImageNode, &mut Visibility), (Without<InvEquipIcon>, Without<InvTextTag>, Without<InventoryPanel>, Without<InvBagSlotBtn>)>,
    mut eq_labels: Query<(&InvEquipLabel, &mut Text, &mut TextColor), (Without<InvTextTag>, Without<InvEquipIcon>, Without<InvBagIcon>)>,
    mut texts: Query<(&InvTextTag, &mut Text, &mut TextColor), (Without<InvEquipLabel>, Without<InvEquipIcon>, Without<InvBagIcon>)>,
    mut drop_btn_vis: Query<&mut Visibility, (With<InvDropBtn>, Without<InvEquipIcon>, Without<InvBagIcon>)>,
) {
    let f = &res.f;
    let ui_state = &res.ui_state;
    let stats = &res.stats;
    let inv = &res.inv;
    let p0 = &res.p0;
    let files = &res.files;
    if !f.in_game {
        return;
    }
    let want_disp = if ui_state.inventory_open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if !equip_slots_live(ui_state.inventory_open, ui_state.status_open) {
        return;
    }

    for (tbtn, mut bg, mut border) in &mut tab_btns {
        let active = tbtn.0 == inv.active_tab;
        bg.0 = if active { BG_BTN_HOVER } else { BG_BTN };
        *border = BorderColor::all(if active { BORDER_GOLD_HI } else { BORDER_DIM });
    }

    for (btn, mut bg, mut border) in &mut eq_btns {
        let hot = inv.hovered == Some(InvSlotRef::Equip(btn.0));
        let item = inv.equipped.get(btn.0).and_then(Option::as_ref);
        bg.0 = if let Some(it) = item {
            if hot {
                Color::srgba(0.42, 0.34, 0.12, 0.68)
            } else if it.is_broken() {
                Color::srgba(0.32, 0.07, 0.07, 0.85)
            } else if it.quality >= 2 {
                BG_HOANG_KIM_EQ
            } else if it.quality > 0 {
                Color::srgba(0.10, 0.22, 0.45, 0.52)
            } else {
                BG_WHITE_EQ
            }
        } else if hot {
            Color::srgba(0.28, 0.24, 0.12, 0.42)
        } else {
            Color::srgba(0.0, 0.0, 0.0, 0.14)
        };
        *border = BorderColor::all(if hot {
            BORDER_GOLD_HI
        } else if let Some(it) = item {
            if it.is_broken() {
                BORDER_BROKEN
            } else if it.quality >= 2 {
                BORDER_HOANG_KIM
            } else if it.quality > 0 {
                BORDER_BLUE
            } else {
                BORDER_WHITE
            }
        } else {
            Color::srgba(0.45, 0.42, 0.35, 0.45)
        });
    }

    // Highlight target placement footprint on 6x10 background cells while holding an item (from Bag or StoreBox)
    let held_preview = inv.held.and_then(|held| {
        let it = inv.find_held_item(&p0.box_items)?;
        let (hx, hy) = inv.hovered_bag_cell?;
        let (w, h) = it.dims();
        let ignore = if held.origin == HeldOrigin::Bag {
            Some(held.uid)
        } else {
            None
        };
        let ok = grid_can_place_items(
            &inv.bag,
            inv.active_tab,
            BAG_GRID_W,
            BAG_GRID_H,
            hx as usize,
            hy as usize,
            w,
            h,
            ignore,
        );
        Some((hx as usize, hy as usize, w, h, ok))
    });
    for (cell, mut bg, mut border) in &mut bag_cells {
        let cx = cell.0 as usize;
        let cy = cell.1 as usize;
        if let Some((hx, hy, w, h, ok)) = held_preview {
            if cx >= hx && cx < hx + w && cy >= hy && cy < hy + h {
                bg.0 = if ok {
                    Color::srgba(0.14, 0.44, 0.20, 0.92)
                } else {
                    Color::srgba(0.48, 0.12, 0.12, 0.92)
                };
                *border = BorderColor::all(if ok { TEXT_JADE } else { BORDER_BROKEN });
                continue;
            }
        }
        bg.0 = Color::srgba(0.14, 0.14, 0.13, 0.90);
        *border = BorderColor::all(BORDER_DIM);
    }

    for (btn, mut node, mut bg, mut border) in &mut bag_btns {
        let Some(it) = inv.bag.get(btn.0) else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        if it.grid_tab != inv.active_tab {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        }
        let (gx, gy) = item_grid_pos(it, btn.0, BAG_GRID_W, BAG_GRID_H);
        let (w, h) = it.dims();
        let px_w = w as f32 * BAG_CELL_PX + (w.saturating_sub(1)) as f32 * BAG_GAP_PX;
        let px_h = h as f32 * BAG_CELL_PX + (h.saturating_sub(1)) as f32 * BAG_GAP_PX;
        node.display = Display::Flex;
        node.left = Val::Px(BAG_PAD_PX + gx as f32 * (BAG_CELL_PX + BAG_GAP_PX));
        node.top = Val::Px(BAG_PAD_PX + gy as f32 * (BAG_CELL_PX + BAG_GAP_PX));
        node.width = Val::Px(px_w);
        node.height = Val::Px(px_h);

        let hot = inv.hovered == Some(InvSlotRef::Bag(btn.0));
        let selected = Some(it.uid) == inv.selected_bag_uid;
        let held = inv.held
            == Some(HeldItem {
                origin: HeldOrigin::Bag,
                uid: it.uid,
            });
        bg.0 = if selected {
            BG_SELECTED_GREEN
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if it.is_broken() {
            BORDER_BROKEN
        } else if it.quality >= 2 {
            BORDER_HOANG_KIM
        } else if it.quality > 0 {
            BORDER_BLUE
        } else {
            BORDER_WHITE
        });
    }

    for (icon, mut img, mut vis) in &mut eq_icons {
        let item = inv.equipped.get(icon.0).and_then(Option::as_ref);
        if let Some(h) = item.and_then(|it| load_icon(&files, &mut images, &mut icon_cache, &it.icon)) {
            if img.image != h {
                img.image = h;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for (icon, mut node, mut img, mut vis) in &mut bag_icons {
        let item = inv.bag.get(icon.0).filter(|it| it.grid_tab == inv.active_tab);
        if let Some(it) = item {
            let (w, h) = it.dims();
            let px_w = (w as f32 * BAG_CELL_PX + (w.saturating_sub(1)) as f32 * BAG_GAP_PX - 4.0).max(16.0);
            let px_h = (h as f32 * BAG_CELL_PX + (h.saturating_sub(1)) as f32 * BAG_GAP_PX - 4.0).max(16.0);
            node.width = Val::Px(px_w);
            node.height = Val::Px(px_h);
            if let Some(handle) = load_icon(&files, &mut images, &mut icon_cache, &it.icon) {
                if img.image != handle {
                    img.image = handle;
                }
                *vis = Visibility::Inherited;
                continue;
            }
        }
        *vis = Visibility::Hidden;
    }

    for (lbl, mut text, mut color) in &mut eq_labels {
        let item = inv.equipped.get(lbl.0).and_then(Option::as_ref);
        if let Some(it) = item {
            if !it.icon.is_empty() && icon_cache.contains_key(&it.icon) {
                text.0.clear();
            } else {
                text.0 = it.name.clone();
                color.0 = if it.is_broken() {
                    TEXT_RED
                } else if it.quality >= 2 {
                    TEXT_HOANG_KIM
                } else if it.quality > 0 {
                    TEXT_BLUE
                } else {
                    Color::WHITE
                };
            }
        } else {
            text.0 = EQUIP_SLOT_LABELS[lbl.0].to_string();
            color.0 = TEXT_MUTED;
        }
    }

    let inspected = match inv.hovered {
        Some(InvSlotRef::Equip(s)) => inv.equipped.get(s).and_then(Option::as_ref),
        Some(InvSlotRef::Bag(i)) => inv.bag.get(i),
        None => p0
            .hovered_box_uid
            .filter(|_| p0.box_open)
            .and_then(|uid| p0.box_items.iter().find(|i| i.uid == uid))
            .or_else(|| inv.find_held_item(&p0.box_items))
            .or_else(|| {
                inv.selected_bag_uid
                    .and_then(|uid| inv.bag.iter().find(|i| i.uid == uid))
            }),
    };
    let used_cells = grid_used_cells(&inv.bag);
    let total_cells = BAG_CAPACITY * BAG_TABS as usize;

    for (tag, mut t, mut color) in &mut texts {
        match tag.0 {
            InvTextKind::BagHeader => {
                t.0 = format!(
                    "Hành trang T{} ({used_cells}/{total_cells} ô) · {} lượng",
                    inv.active_tab + 1,
                    stats.cash
                );
                color.0 = TEXT_GOLD;
            }
            InvTextKind::BagCount(idx) => {
                if let Some(it) = inv.bag.get(idx).filter(|i| i.grid_tab == inv.active_tab) {
                    if it.genre == 1 || it.genre == 5 || it.count > 1 {
                        t.0 = format!("x{}", it.count);
                        color.0 = Color::WHITE;
                    } else {
                        t.0.clear();
                    }
                } else {
                    t.0.clear();
                }
            }
            InvTextKind::TipTitle => {
                if let Some(it) = inspected {
                    if it.genre == 1 {
                        t.0 = format!("{} (Cấp {}) x{}", it.name, it.level, it.count);
                        color.0 = TEXT_JADE;
                    } else {
                        let prefix = if inv.held.is_some_and(|h| h.uid == it.uid) {
                            "[Đang cầm] "
                        } else if inv.equipped.iter().flatten().any(|e| e.uid == it.uid) {
                            "[Đang mặc] "
                        } else {
                            ""
                        };
                        let q_tag = if it.quality >= 2 { "[Hoàng Kim] " } else { "" };
                        let broken_tag = if it.is_broken() { " [Đã hỏng]" } else { "" };
                        t.0 = format!("{prefix}{q_tag}{} (Cấp {}){broken_tag}", it.name, it.level);
                        color.0 = if it.is_broken() {
                            TEXT_RED
                        } else if it.quality >= 2 {
                            TEXT_HOANG_KIM
                        } else if it.quality > 0 {
                            TEXT_BLUE
                        } else {
                            Color::WHITE
                        };
                    }
                } else {
                    t.0 = "Di chuột vào vật phẩm để xem chỉ số".to_string();
                    color.0 = TEXT_MAIN;
                }
            }
            InvTextKind::TipStats => {
                if inv.held.is_some() {
                    t.0 = if p0.box_open {
                        "Click trái vào ô trống (Hành trang hoặc Rương) để đặt · Chuột phải/Esc hủy".to_string()
                    } else {
                        "Click trái vào ô trống để đặt · Click khung mặc để trang bị · Chuột phải/Esc hủy".to_string()
                    };
                    color.0 = TEXT_JADE;
                } else if let Some(it) = inspected {
                    let is_bag_item = inv.bag.iter().any(|b| b.uid == it.uid);
                    if res.shop.open && is_bag_item {
                        if !it.is_sellable() {
                            t.0 = format!("{} · Không thể bán", it.stats_summary());
                            color.0 = TEXT_MUTED;
                        } else if it.quality >= 2 {
                            t.0 = format!(
                                "Giá bán: +{}l (Bán tại tab Bán đồ) · {}",
                                it.sell_price(),
                                it.stats_summary()
                            );
                            color.0 = TEXT_HOANG_KIM;
                        } else {
                            t.0 = format!(
                                "Giá bán: +{}l (Chuột phải bán ngay) · {}",
                                it.sell_price(),
                                it.stats_summary()
                            );
                            color.0 = TEXT_JADE;
                        }
                    } else {
                        t.0 = it.stats_summary();
                        color.0 = TEXT_GOLD;
                    }
                } else if res.shop.open {
                    t.0 = "Cửa hàng đang mở · Chuột phải vào vật phẩm trong túi để bán nhanh!".to_string();
                    color.0 = TEXT_JADE;
                } else if p0.box_open {
                    t.0 = "Trái: Nhấc/Đặt ô (Hành trang ↔ Rương) · Phải: Cất/Lấy nhanh".to_string();
                    color.0 = TEXT_MUTED;
                } else {
                    t.0 = "Trái: Nhấc/Đặt ô · Phải: Mặc/Đổi đồ · Uống thuốc".to_string();
                    color.0 = TEXT_MUTED;
                }
            }
        }
    }

    let can_drop = inv
        .selected_bag_uid
        .is_some_and(|uid| inv.bag.iter().any(|i| i.uid == uid));
    for mut vis in &mut drop_btn_vis {
        *vis = if can_drop {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_equip_silhouette(
    stats: Res<PlayerStats>,
    mut q: Query<(&mut InvEquipSilhouette, &mut ImageNode)>,
) {
    for (mut sil, mut img) in &mut q {
        if sil.last_sex == stats.sex {
            continue;
        }
        sil.last_sex = stats.sex;
        let target = if stats.sex != 0 { &sil.female } else { &sil.male };
        if let Some(h) = target {
            img.image = h.clone();
        }
    }
}

pub fn sync_inventory_tooltip(
    f: Res<Form>,
    ui_state: Res<InGameUiState>,
    stats: Res<PlayerStats>,
    inv: Res<InventoryState>,
    p0: Res<P0State>,
    ui_pointer: Res<UiPointerState>,
    layout: Res<UiLayoutMetrics>,
    mut tip_panel_q: Query<&mut Node, With<InvTooltipPanel>>,
    mut lines_q: Query<(&InvTipLine, &mut Node, &mut Text, &mut TextColor), Without<InvTooltipPanel>>,
) {
    let show_tip_env = std::env::var_os("JX_SHOW_TIP").is_some();
    let hovered_item: Option<(&ClientItem, Option<usize>)> = if f.in_game
        && (equip_slots_live(ui_state.inventory_open, ui_state.status_open) || p0.box_open)
    {
        let by_inv = if (ui_state.inventory_open && ui_pointer.allows(UiSurfaceKind::InventoryPanel))
            || (ui_state.status_open && ui_pointer.allows(UiSurfaceKind::StatusPanel))
        {
            match inv.hovered {
                Some(InvSlotRef::Equip(s)) => inv.equipped.get(s).and_then(Option::as_ref).map(|it| (it, Some(s))),
                Some(InvSlotRef::Bag(i)) => inv.bag.get(i).map(|it| (it, None)),
                None => None,
            }
        } else {
            None
        };
        let by_box = if by_inv.is_none() && p0.box_open && ui_pointer.allows(UiSurfaceKind::StoreBoxPanel) {
            p0.hovered_box_uid
                .and_then(|uid| p0.box_items.iter().find(|it| it.uid == uid))
                .map(|it| (it, None))
        } else {
            None
        };
        by_inv.or(by_box).or_else(|| {
            if !show_tip_env {
                return None;
            }
            inv.equipped
                .iter()
                .enumerate()
                .find_map(|(s, o)| o.as_ref().map(|it| (it, Some(s))))
                .or_else(|| inv.bag.first().map(|it| (it, None)))
        })
    } else {
        None
    };

    let want_disp = if hovered_item.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut tip_panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
        if let Some(cur) = ui_pointer.cursor_logical {
            let pos = place_tooltip_near_cursor(
                cur,
                Vec2::new(268.0, 220.0),
                Vec2::new(layout.win_w, layout.win_h),
            );
            node.left = Val::Px(pos.x);
            node.top = Val::Px(pos.y);
            node.right = Val::Auto;
        } else if p0.box_open {
            node.left = Val::Px(8.0);
            node.right = Val::Auto;
        } else {
            node.left = Val::Auto;
            node.right = Val::Px(layout.right_dock_right + 486.0);
        }
    }

    let Some((item, worn_slot)) = hovered_item else {
        return;
    };

    let total_hidden = item.magic.len() / 2;
    let shown_hidden = if worn_slot.is_some() {
        (item.active_count as usize).min(total_hidden)
    } else {
        0
    };
    let need_series = accrued_by(item.series);
    let slot_idx = worn_slot.unwrap_or_else(|| equip_slot_for_detail(item.detail));
    let [act_a, act_b] = ACTIVATED_BY[slot_idx];
    let base_line = item.base_stats_line();

    for (tag, mut node, mut text, mut color) in &mut lines_q {
        if item.genre == 1 {
            match tag.0 {
                InvTipLineKind::Title => {
                    node.display = Display::Flex;
                    text.0 = format!("{} (Cấp {})", item.name, item.level);
                    color.0 = TEXT_JADE;
                }
                InvTipLineKind::Series => {
                    node.display = Display::Flex;
                    text.0 = format!("Loại: Dược phẩm · Số lượng: x{}", item.count);
                    color.0 = TEXT_GOLD;
                }
                InvTipLineKind::Base => {
                    node.display = Display::Flex;
                    text.0 = format!("Giá gốc: {} lượng / bình", item.price);
                    color.0 = TEXT_MAIN;
                }
                InvTipLineKind::Durability => {
                    node.display = Display::None;
                }
                InvTipLineKind::Req => {
                    node.display = Display::Flex;
                    text.0 = "Click trái: Uống · Phím 1/2/3: Gắn ô nhanh · Click phải: Vứt".into();
                    color.0 = TEXT_MUTED;
                }
                InvTipLineKind::Magic(idx) => {
                    if let Some(line) = item.format_medicine_effect(idx) {
                        node.display = Display::Flex;
                        text.0 = line;
                        color.0 = TEXT_BLUE;
                    } else {
                        node.display = Display::None;
                    }
                }
                InvTipLineKind::ActiveHint => {
                    node.display = Display::None;
                }
            }
            continue;
        }
        match tag.0 {
            InvTipLineKind::Title => {
                node.display = Display::Flex;
                let prefix = if worn_slot.is_some() { "[Đang mặc] " } else { "" };
                let q_tag = if item.quality >= 2 { "[Hoàng Kim] " } else { "" };
                text.0 = format!("{prefix}{q_tag}{} (Cấp {})", item.name, item.level);
                color.0 = if item.is_broken() {
                    TEXT_RED
                } else if item.quality >= 2 {
                    TEXT_HOANG_KIM
                } else if item.quality > 0 {
                    TEXT_BLUE
                } else {
                    Color::WHITE
                };
            }
            InvTipLineKind::Series => {
                node.display = Display::Flex;
                text.0 = format!("Ngũ hành: {}", series_name(item.series));
                color.0 = series_color(item.series);
            }
            InvTipLineKind::Base => {
                if base_line.is_empty() {
                    node.display = Display::None;
                } else {
                    node.display = Display::Flex;
                    text.0 = base_line.clone();
                    color.0 = TEXT_MAIN;
                }
            }
            InvTipLineKind::Durability => {
                if let Some((dur_txt, dur_col)) = item.durability_line() {
                    node.display = Display::Flex;
                    text.0 = dur_txt;
                    color.0 = dur_col;
                } else {
                    node.display = Display::None;
                }
            }
            InvTipLineKind::Req => {
                node.display = Display::Flex;
                let sex_mismatch = item.req_sex.is_some_and(|rs| stats.sex != rs as i32);
                text.0 = match item.req_sex_label() {
                    Some(sex_lbl) => format!("Yêu cầu cấp {} · Giới tính: {sex_lbl}", item.req_level),
                    None => format!("Yêu cầu cấp {}", item.req_level),
                };
                color.0 = if stats.level < item.req_level || sex_mismatch {
                    TEXT_RED
                } else {
                    TEXT_MAIN
                };
            }
            InvTipLineKind::Magic(idx) => {
                if let Some(&(attr_id, val)) = item.magic.get(idx) {
                    node.display = Display::Flex;
                    let is_hidden = (idx & 1) == 1;
                    let active = !is_hidden || (worn_slot.is_some() && (idx >> 1) < item.active_count as usize);
                    let line = format_magic_line(attr_id, val);
                    if active {
                        text.0 = line;
                        color.0 = TEXT_BLUE;
                    } else {
                        text.0 = format!("{line} (Ẩn)");
                        color.0 = TEXT_HIDDEN_OFF;
                    }
                } else {
                    node.display = Display::None;
                }
            }
            InvTipLineKind::ActiveHint => {
                if total_hidden == 0 {
                    node.display = Display::None;
                } else {
                    node.display = Display::Flex;
                    let self_match = if need_series == stats.series {
                        " / nhân vật"
                    } else {
                        ""
                    };
                    text.0 = format!(
                        "Kích ẩn ({shown_hidden}/{total_hidden}): Hệ {} ({}, {}{self_match})",
                        series_name(need_series),
                        EQUIP_SLOT_LABELS[act_a],
                        EQUIP_SLOT_LABELS[act_b],
                    );
                    color.0 = if shown_hidden >= total_hidden {
                        TEXT_JADE
                    } else {
                        TEXT_GOLD
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_protocol_item_and_formats_evasion_and_hidden_lines() {
        let line = "42 2 3 0 1 1 0 1 1 0 0 36 100 85:20,101:15,150:25 \\spr\\item\\equip\\armor\\obj-ma-cloth01-1.spr 锁子甲";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let item = ClientItem::parse_fields(&fields).expect("parse item");
        assert_eq!(item.uid, 42);
        assert_eq!(item.detail, 2);
        assert_eq!(item.particular, 3);
        assert_eq!(item.series, 0);
        assert_eq!(item.req_sex, Some(0));
        assert_eq!(item.req_sex_label(), Some("Nam"));
        assert_eq!(item.active_count, 1);
        assert_eq!(item.defense, 36);
        assert_eq!(item.magic, vec![(85, 20), (101, 15), (150, 25)]);
        assert_eq!(item.base_stats_line(), "Né tránh +36");
        assert_eq!(format_magic_line(150, 25), "Né tránh +25%");
        assert_eq!(series_name(accrued_by(0)), "Thổ");

        let med_line = "500 2 0 0 5 1 -1 0 0 0 0 0 3000 153:500:100,154:500:100 \\spr\\item\\medecine\\obj-potion13.spr g1:5 五花玉露丸";
        let med_fields: Vec<&str> = med_line.split_whitespace().collect();
        let med = ClientItem::parse_fields(&med_fields).expect("parse medicine");
        assert_eq!(med.genre, 1);
        assert_eq!(med.count, 5);
        assert_eq!(med.price, 3000);
        assert_eq!(med.magic, vec![(153, 500), (154, 500)]);
        assert_eq!(med.magic_times, vec![100, 100]);
        assert!(med.format_medicine_effect(0).unwrap().contains("+500"));
        assert!(med.format_medicine_effect(1).unwrap().contains("+5000"));

        let dur_line = "77 0 1 0 1 1 -1 0 0 5 10 0 80 none \\spr\\item\\equip\\closeweapon\\obj-sword01.spr g0:1:18:25:1:3:2:4 铁剑";
        let dur_fields: Vec<&str> = dur_line.split_whitespace().collect();
        let sword = ClientItem::parse_fields(&dur_fields).expect("parse sword with durability");
        assert_eq!(sword.durability, 18);
        assert_eq!(sword.max_durability, 25);
        assert_eq!((sword.width, sword.height, sword.grid_x, sword.grid_y), (1, 3, 2, 4));
        assert_eq!(sword.durability_line().unwrap().0, "Độ bền: 18 / 25");
        assert!(!sword.is_broken());
        assert_eq!(grid_used_cells(&[sword.clone()]), 3);
        assert!(!grid_can_place_items(&[sword.clone()], 0, BAG_GRID_W, BAG_GRID_H, 2, 5, 1, 1, None));
        assert!(grid_can_place_items(&[sword.clone()], 0, BAG_GRID_W, BAG_GRID_H, 3, 4, 2, 2, None));
        let mut sword_t1 = sword;
        sword_t1.grid_tab = 1;
        assert!(!grid_can_place_items(&[sword_t1.clone()], 1, BAG_GRID_W, BAG_GRID_H, 2, 5, 1, 1, None));
        assert!(grid_can_place_items(&[sword_t1], 0, BAG_GRID_W, BAG_GRID_H, 2, 5, 1, 1, None));
    }

    /// Spec `vlo-bag-status-window-spec.md`, "Where the art goes": every VLOFFLINE
    /// sprite of the bag and status windows loads with its canvas size and frame count.
    #[test]
    fn vloffline_bag_and_status_art_is_in_the_client_data() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = crate::files::Files::scan(&root);
        let want: [(&str, u16, u16, usize); 15] = [
            (r"\spr\ui3\道具\daojumianban.spr", 214, 474, 1),
            (r"\Spr\Ui3\道具\name.spr", 202, 30, 1),
            (r"\spr\ui3\道具\yingliangtubiao.spr", 18, 18, 1),
            (r"\spr\item\tongqian.spr", 24, 24, 1),
            (r"\Spr\Ui3\vltk_vi\bag_getmoney.spr", 64, 28, 3),
            (r"\Spr\Ui3\vltk_vi\bag_equip.spr", 72, 28, 3),
            (r"\Spr\Ui3\vltk_vi\bag_close.spr", 65, 28, 3),
            (r"\spr\Ui3\道具\道具－摆摊广告.spr", 64, 20, 3),
            (r"\spr\Ui3\道具\道具－摆摊标价.spr", 64, 20, 3),
            (r"\spr\Ui3\道具\道具－摆摊开关.spr", 64, 20, 2),
            (r"\Spr\thuoctinh\f3nam.spr", 428, 430, 1),
            (r"\Spr\thuoctinh\f3nu.spr", 428, 430, 1),
            (r"\Spr\Ui3\vltk_vi\status_item.spr", 207, 29, 3),
            (r"\spr\Ui3\状态与装备\装备和属性－关闭.spr", 207, 29, 3),
            (r"\Spr\Ui3\状态与装备\状态加点按钮改.spr", 14, 14, 3),
        ];
        for (path, w, h, frames) in want {
            let spr = files.spr(path).unwrap_or_else(|| panic!("{path} is missing"));
            assert_eq!((spr.width, spr.height, spr.frames.len()), (w, h, frames), "{path}");
        }
    }

    /// Spec R7: 5 bag pages of 6x10 cells.
    #[test]
    fn bag_has_five_pages_of_sixty_cells() {
        assert_eq!(BAG_CAPACITY * BAG_TABS as usize, 300);
    }

    /// Spec R6: the equipment slots live in the status window, so they work while the bag
    /// or the status window is open.
    #[test]
    fn equipment_slots_work_while_the_bag_or_the_status_window_is_open() {
        assert!(equip_slots_live(true, false));
        assert!(equip_slots_live(false, true));
        assert!(equip_slots_live(true, true));
        assert!(!equip_slots_live(false, false));
    }
}
