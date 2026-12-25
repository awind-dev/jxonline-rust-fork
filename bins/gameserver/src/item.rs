//! Equipment catalog, ground loot drops, and player equipment/bag items.

use jx_data::{DataRoot, IniFile, TabFile};

pub const EQUIP_SLOT_COUNT: usize = 11;
/// Authentic VLTK 1 `EQUIPMENT_ROOM_WIDTH` × `EQUIPMENT_ROOM_HEIGHT` (6×10 = 60 cells per tab).
pub const BAG_GRID_W: usize = 6;
pub const BAG_GRID_H: usize = 10;
pub const BAG_TABS: u8 = 5;
#[allow(dead_code)]
pub const BAG_CAPACITY: usize = BAG_GRID_W * BAG_GRID_H;
/// Authentic VLTK 1 `REPOSITORY_ROOM_WIDTH` × `REPOSITORY_ROOM_HEIGHT` (6×10 = 60 cells per tab).
pub const STORE_BOX_GRID_W: usize = 6;
pub const STORE_BOX_GRID_H: usize = 10;
pub const STORE_BOX_TABS: u8 = 3;
pub const ITEM_GENRE_EQUIP: u8 = 0;
pub const ITEM_GENRE_MEDICINE: u8 = 1;
pub const ITEM_GENRE_QUEST: u8 = 4;
pub const ITEM_GENRE_TOWNPORTAL: u8 = 5;
pub const ITEM_GENRE_MAGIC: u8 = 6;
/// Conversion rate from Kỳ Trân Các coin (`铜钱`) to silver (`lượng`). Set to 1 for early testing.
pub const KTC_COIN_TO_SILVER: i32 = 1;
/// Source `buysell.txt` shop IDs merged into Kỳ Trân Các (`shop_id = 0`).
pub const KTC_SOURCE_SHOPS: &[i32] = &[93, 142, 94];
pub const POTION_MAX_STACK: u16 = 99;
/// Mirrors `#define BUY_SELL_SCALE 4` (`KBuySell.h:4`): NPCs buy items back at 25% of base price (min 1).
pub const BUY_SELL_SCALE: i32 = 4;
/// Verified `jx_linux_y::KObj::SetItemBelong` (`0x080bbb50`): 600 frames (~33.3s at 18 FPS).
pub const OBJ_BELONG_TIME_TICKS: u64 = 600;
/// Fallback `ObjData.txt` `LifeTime` for equipment/money objects (2400 frames ≈ 133.3s at 18 FPS).
pub const DEFAULT_GROUND_LIFE_TICKS: u64 = 2400;

/// Authentic fallback `(width, height)` in grid cells from VLTK 1 `settings/item/*.txt` (`宽度`, `高度`).
pub fn default_item_dims(genre: u8, detail: u16, particular: u16) -> (u8, u8) {
    if genre != ITEM_GENRE_EQUIP {
        return (1, 1);
    }
    match detail {
        0 => match particular {
            0 | 1 => (1, 3), // Kiếm, Đao
            2 | 3 => (1, 4), // Côn, Thương
            4 | 5 => (2, 3), // Chùy, Song Đao
            _ => (1, 3),
        },
        1 => match particular {
            2 => (2, 2), // Tụ Tiễn (Nỏ)
            _ => (1, 1), // Phi Tiêu, Phi Đao
        },
        2 => (2, 3),  // Áo
        3 => (1, 1),  // Nhẫn
        4 => (2, 1),  // Dây chuyền
        5 => (2, 2),  // Giày
        6 => (2, 1),  // Đai lưng
        7 => (2, 2),  // Mũ
        8 => (1, 2),  // Bao tay
        9 => (1, 2),  // Ngọc bội
        10 => (2, 3), // Ngựa
        _ => (1, 1),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotionEffect {
    pub attr_id: u16, // 153 = life_potion_v, 154 = mana_potion_v, 95 = stamina_replenish_v, 109 = antidote
    pub rate: i32,    // restored per GAME_UPDATE_TIME (10 frames)
    pub frames: i32,  // total duration in frames (18 FPS)
}

#[derive(Clone, Debug)]
pub struct PotionTemplate {
    pub name: String,
    pub detail: u8, // 0=HP, 1=MP, 2=Yellow (HP+MP), 3=Stamina, 4=Antidote
    pub level: i32, // 1..=5
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    #[allow(dead_code)]
    pub desc: String,
    pub effects: Vec<PotionEffect>,
}

#[allow(dead_code)]
pub const EQUIP_SLOT_NAMES: [&str; EQUIP_SLOT_COUNT] = [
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

/// Exact VLTK (`KItemList::ms_ActivedEquip`) activator pairs for each equipment slot.
pub const ACTIVATED_BY: [[usize; 2]; EQUIP_SLOT_COUNT] = [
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
    [10, 10], // 10 Ngựa    <- `ms_ActivedEquip[10]` (`0x082b1080`); `GetEquipEnhance` (`0x08078f20`) trả 3 trực tiếp
];

/// Five-elements mutual generation (`KMath.cpp`: Kim 0 -> Thủy 2 -> Mộc 1 -> Hỏa 3 -> Thổ 4 -> Kim 0).
pub fn accrues(src: u8, dst: u8) -> bool {
    matches!((src, dst), (0, 2) | (2, 1) | (1, 3) | (3, 4) | (4, 0))
}

/// Which source element generates `dst`.
#[allow(dead_code)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MagicLine {
    pub attr_id: u16,
    pub val: i32,
    pub param3: i32,
}

pub fn equip_slots_for_detail(detail: u16) -> &'static [usize] {
    match detail {
        0 | 1 => &[2],    // melee / range weapon -> Vũ khí
        2 => &[3],        // armor -> Áo
        3 => &[6, 7],     // ring -> Nhẫn 1 / Nhẫn 2
        4 => &[1],        // amulet -> Dây chuyền
        5 => &[9],        // boot -> Giày
        6 => &[4],        // belt -> Đai lưng
        7 => &[0],        // helm -> Mũ
        8 => &[5],        // cuff -> Bao tay
        9 => &[8],        // pendant -> Ngọc bội
        10 => &[10],      // horse -> Ngựa
        _ => &[],
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ItemTemplate {
    pub name: String,
    pub detail: u8,
    pub particular: u8,
    pub level: i32,
    pub req_level: i32,
    /// `magic_requiresex` (38): `None` = unisex, `Some(0)` = Male, `Some(1)` = Female.
    pub req_sex: Option<u8>,
    /// `magic_requirestr` (32)
    pub req_str: i32,
    /// `magic_requiredex` (33)
    pub req_dex: i32,
    /// `magic_requirevit` (34)
    pub req_vit: i32,
    /// `magic_requireeng` (35)
    pub req_eng: i32,
    /// `magic_requireseries` (37): `Some(0..=4)` (0 = Kim is valid).
    pub req_series: Option<u8>,
    /// `magic_requiremenpai` (39): `Some(0..=9)` (0 = Thiếu Lâm is valid).
    pub req_faction: Option<u8>,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    pub attack_rating_pct: i32,
    pub min_dmg_range: (i32, i32),
    pub max_dmg_range: (i32, i32),
    pub defense_range: (i32, i32),
    pub max_durability_range: (i32, i32),
    pub attack_rating_pct_range: (i32, i32),
    /// Extra SHXT base attributes (e.g. horse `85, 88, 93, 111, 114, 150`) as `(attr_id, min, max)`.
    pub base_attribs: Vec<(u16, i32, i32)>,
    /// `Durability` column in `settings/item/*.txt` (`0` for rings/amulets/pendants/horses that don't wear).
    pub max_durability: i32,
    /// Grid footprint (`宽度` × `高度`) in 6×10 Bag & StoreBox.
    pub width: u8,
    pub height: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemInstance {
    pub uid: u32,
    pub name: String,
    pub genre: u8,
    pub count: u16,
    pub detail: u16,
    pub particular: u16,
    pub series: u8, // 0 Kim, 1 Mộc, 2 Thủy, 3 Hỏa, 4 Thổ
    pub level: i32,
    pub req_level: i32,
    /// `magic_requiresex` (38): `None` = unisex, `Some(0)` = Male, `Some(1)` = Female.
    pub req_sex: Option<u8>,
    /// `magic_requirestr` (32)
    pub req_str: i32,
    /// `magic_requiredex` (33)
    pub req_dex: i32,
    /// `magic_requirevit` (34)
    pub req_vit: i32,
    /// `magic_requireeng` (35)
    pub req_eng: i32,
    /// `magic_requireseries` (37): `Some(0..=4)` (0 = Kim is valid).
    pub req_series: Option<u8>,
    /// `magic_requiremenpai` (39): `Some(0..=9)` for sect-restricted Hoàng Kim gear.
    pub req_faction: Option<u8>,
    pub quality: u8, // 0 = normal (white), 1 = magic (blue), 2 = gold (Hoàng Kim), 3 = purple (enchasable)
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    /// `magic_attackratingenhance_p` (167) base weapon accuracy % modifier.
    pub attack_rating_pct: i32,
    /// Current durability (`-1` = indestructible / non-wearing; `0` = broken when `max_durability > 0`).
    pub durability: i32,
    /// Maximum durability from `settings/item/*.txt` (`0` = no durability system on this slot).
    pub max_durability: i32,
    /// Grid footprint (`1..=6` × `1..=10`) from `settings/item/*.txt` (`宽度` × `高度`).
    pub width: u8,
    pub height: u8,
    /// Top-left cell coordinate in 6×10 Bag or StoreBox (`u8::MAX` if unassigned / worn).
    pub grid_x: u8,
    pub grid_y: u8,
    /// Tab index within Bag (`0..BAG_TABS`) or StoreBox (`0..STORE_BOX_TABS`).
    pub grid_tab: u8,
    /// 1-based `004/goldequip.txt` ID (`0` for non-table items).
    pub gold_id: u16,
    /// `nGeneratorLevel[0..6]` of a purple item: `0` = no slot, `-1` = empty slot, otherwise the
    /// 1-based row of `004/magicattriblevel.txt`. Slots fill in order, so `magic[i]` is slot `i`.
    /// An ore with an attribute keeps the attribute ID in the first entry.
    pub ma_levels: [i16; 6],
    /// `所在套装` set ID from `004/goldequip.txt` (`0` if not part of a set).
    pub gold_set_id: u16,
    /// Total distinct pieces in `gold_set_id` required to unlock all hidden attributes on the set.
    pub gold_set_total: u8,
    /// Sum of rolled `nGeneratorLevel` across the item's magic attributes (`GetTotalMagicLevel`).
    pub magic_level_sum: i32,
    /// Original template price (`KItem::GetPrice`) for authentic `GetRepairPrice` calculation.
    pub base_price: i32,
    /// Up to 6 magic attributes: even indices (0, 2, 4) = dòng hiện, odd indices (1, 3, 5) = dòng ẩn.
    pub magic: Vec<MagicLine>,
    /// Parallel frame durations for medicine attributes; empty for equipment.
    pub magic_times: Vec<i32>,
}

/// `[Repair]` parameters loaded from `settings/item/ABradeRate.ini`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepairParams {
    pub price_scale: i32,
    pub magic_scale: i32,
}

impl Default for RepairParams {
    fn default() -> Self {
        Self {
            price_scale: 50,
            magic_scale: 16,
        }
    }
}

impl RepairParams {
    pub fn load(root: &DataRoot) -> Self {
        let mut out = Self::default();
        let Ok(bytes) = root.read(r"\settings\item\ABradeRate.ini") else {
            return out;
        };
        let text = String::from_utf8_lossy(&bytes);
        let mut in_repair = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_repair = line[1..line.len() - 1].eq_ignore_ascii_case("Repair");
                continue;
            }
            if in_repair {
                if let Some((k, v)) = line.split_once('=') {
                    let k = k.trim();
                    if let Ok(n) = v.trim().parse::<i32>() {
                        if k.eq_ignore_ascii_case("ItemPriceScale") {
                            out.price_scale = n;
                        } else if k.eq_ignore_ascii_case("MagicPriceScale") {
                            out.magic_scale = n;
                        }
                    }
                }
            }
        }
        out
    }
}

impl ItemInstance {
    /// Number of enchasing slots of a purple item, filled or empty.
    pub fn enchase_slots(&self) -> usize {
        self.ma_levels.iter().take_while(|&&lv| lv != 0).count()
    }

    pub fn is_stackable(&self) -> bool {
        matches!(
            self.genre,
            ITEM_GENRE_MEDICINE | ITEM_GENRE_TOWNPORTAL | ITEM_GENRE_MAGIC
        )
    }

    /// Mirrors `KItem::CanBeRepaired()` in `jx_linux_y` (`0x0806e9e0`):
    /// only equipment (`genre == 0`), excluding masks (`detail == 11`), with finite durability
    /// below `max_durability`.
    pub fn can_be_repaired(&self) -> bool {
        self.genre == ITEM_GENRE_EQUIP
            && self.detail != 11
            && self.durability != -1
            && self.max_durability > 0
            && self.durability < self.max_durability
    }

    /// Mirrors `KItem::GetRepairPrice()` in `jx_linux_y` (`0x0806f0a0`) with exact integer division order:
    /// `(((price * price_scale) / 100) * (max_dur - cur_dur) / max_dur) * (magic_scale + magic_level_sum) / magic_scale`.
    pub fn repair_price(&self, params: RepairParams) -> i32 {
        if params.magic_scale == 0 || !self.can_be_repaired() {
            return 0;
        }
        let price = if self.base_price > 0 {
            self.base_price
        } else {
            self.price
        } as i64;
        let base_part = (price * params.price_scale as i64) / 100;
        let missing = (self.max_durability - self.durability) as i64;
        let dur_part = (base_part * missing) / self.max_durability as i64;
        let scale_sum = (params.magic_scale + self.magic_level_sum) as i64;
        ((dur_part * scale_sum) / params.magic_scale as i64).max(0) as i32
    }

    /// Mirrors `KBuySell::Sell` (`KBuySell.cpp:217`): quest items (`genre == 4`) cannot be sold.
    pub fn is_sellable(&self) -> bool {
        self.genre != ITEM_GENRE_QUEST
    }

    /// Mirrors `KBuySell::Sell` (`0x081fbd50`): `KItem::GetPrice` (`price * count`) / 4, no min 1.
    pub fn sell_price(&self) -> i32 {
        self.sell_price_for_qty(self.count)
    }

    /// Compute sell price for `qty` units using the same rounding rule as `KBuySell::Sell` (`#353`, `#475`).
    pub fn sell_price_for_qty(&self, qty: u16) -> i32 {
        if !self.is_sellable() {
            return 0;
        }
        self.price.max(0).saturating_mul(qty.max(1) as i32) / BUY_SELL_SCALE
    }

    pub fn can_stack_with(&self, other: &ItemInstance) -> bool {
        self.is_stackable()
            && !self.is_ore()
            && self.genre == other.genre
            && self.detail == other.detail
            && self.particular == other.particular
            && self.level == other.level
    }

    /// Huyền Tinh and the ores of the enchasing system. `magicscript.txt` gives them no stacks
    /// (`是否叠放` = 0), because every stone has its own element and attribute.
    pub fn is_ore(&self) -> bool {
        self.genre == ITEM_GENRE_MAGIC && self.detail == 1 && matches!(self.particular, 147 | 149..=154 | 200..=205)
    }

    pub fn is_indestructible(&self) -> bool {
        self.magic.iter().any(|m| m.attr_id == 43) || (self.max_durability > 0 && self.durability < 0)
    }

    pub fn is_broken(&self) -> bool {
        self.genre == ITEM_GENRE_EQUIP && self.max_durability > 0 && self.durability == 0
    }

    pub fn dims(&self) -> (usize, usize) {
        (self.width.max(1) as usize, self.height.max(1) as usize)
    }

    pub fn protocol_fields(&self, active_count: u8) -> String {
        let magic_csv = if self.magic.is_empty() {
            "none".to_string()
        } else if self.genre == ITEM_GENRE_MEDICINE && self.magic_times.len() == self.magic.len() {
            self.magic
                .iter()
                .zip(self.magic_times.iter())
                .map(|(m, &t)| format!("{}:{}:{}", m.attr_id, m.val, t))
                .collect::<Vec<_>>()
                .join(",")
        } else {
            self.magic
                .iter()
                .map(|m| {
                    if m.param3 != 0 {
                        format!("{}:{}:{}", m.attr_id, m.val, m.param3)
                    } else {
                        format!("{}:{}", m.attr_id, m.val)
                    }
                })
                .collect::<Vec<_>>()
                .join(",")
        };
        let icon = if self.icon.is_empty() {
            "none".to_string()
        } else {
            self.icon.replace(' ', "_")
        };
        let name = self.name.replace(' ', "_");
        let req_sex = self.req_sex.map(|s| s as i32).unwrap_or(-1);
        let req_faction = self.req_faction.map(|f| f as i32).unwrap_or(-1);
        let w = self.width.max(1);
        let h = self.height.max(1);
        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} g{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{} {}",
            self.uid,
            self.detail,
            self.particular,
            self.series,
            self.level,
            self.req_level,
            req_sex,
            self.quality,
            active_count,
            self.min_dmg,
            self.max_dmg,
            self.defense,
            self.price,
            magic_csv,
            icon,
            self.genre,
            self.count,
            self.durability,
            self.max_durability,
            w,
            h,
            self.grid_x,
            self.grid_y,
            self.grid_tab,
            self.req_str,
            self.req_dex,
            req_faction,
            self.attack_rating_pct,
            self.gold_set_id,
            self.gold_set_total,
            self.magic_level_sum,
            self.base_price,
            self.gold_id,
            self.enchase_slots(),
            name
        )
    }
}

/// Check whether an item of size `(w, h)` can be placed at `(gx, gy)` inside tab `tab` of a `grid_w × grid_h` room
/// without going out of bounds or overlapping any existing item in that tab (optionally ignoring `ignore_uid`).
pub fn grid_can_place(
    items: &[ItemInstance],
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
    for it in items {
        if it.grid_tab != tab || ignore_uid == Some(it.uid) {
            continue;
        }
        if it.grid_x == u8::MAX || it.grid_y == u8::MAX {
            continue;
        }
        let ix = it.grid_x as usize;
        let iy = it.grid_y as usize;
        let (iw, ih) = it.dims();
        let overlap_x = gx < ix + iw && ix < gx + w;
        let overlap_y = gy < iy + ih && iy < gy + h;
        if overlap_x && overlap_y {
            return false;
        }
    }
    true
}

/// Find the first top-left `(x, y)` in a single tab `tab` (scanning row-by-row, left-to-right,
/// matching `KItemRoom::FindRoom`) that fits an item of size `(w, h)` in `grid_w × grid_h`.
pub fn grid_find_first_fit_in_tab(
    items: &[ItemInstance],
    tab: u8,
    grid_w: usize,
    grid_h: usize,
    w: usize,
    h: usize,
    ignore_uid: Option<u32>,
) -> Option<(u8, u8)> {
    if w == 0 || h == 0 || w > grid_w || h > grid_h {
        return None;
    }
    for gy in 0..=(grid_h - h) {
        for gx in 0..=(grid_w - w) {
            if grid_can_place(items, tab, grid_w, grid_h, gx, gy, w, h, ignore_uid) {
                return Some((gx as u8, gy as u8));
            }
        }
    }
    None
}

/// Find the first fit `(tab, gx, gy)` across `0..num_tabs`, trying `pref_tab` first if provided.
#[allow(clippy::too_many_arguments)]
pub fn grid_find_first_fit(
    items: &[ItemInstance],
    num_tabs: u8,
    pref_tab: Option<u8>,
    grid_w: usize,
    grid_h: usize,
    w: usize,
    h: usize,
    ignore_uid: Option<u32>,
) -> Option<(u8, u8, u8)> {
    if let Some(pt) = pref_tab.filter(|&t| t < num_tabs) {
        if let Some((gx, gy)) = grid_find_first_fit_in_tab(items, pt, grid_w, grid_h, w, h, ignore_uid) {
            return Some((pt, gx, gy));
        }
    }
    for tab in 0..num_tabs {
        if pref_tab == Some(tab) {
            continue;
        }
        if let Some((gx, gy)) = grid_find_first_fit_in_tab(items, tab, grid_w, grid_h, w, h, ignore_uid) {
            return Some((tab, gx, gy));
        }
    }
    None
}

/// `KItemList::ExchangeItem`: an item put on exactly one other item takes its place. The original
/// then holds the other item on the hand; here it goes to the old place of the first item, or to
/// the first free place of that room, so that it is always in a room.
///
/// `target` is `None` when both places are in the same room. Returns the other item and its new place.
pub fn plan_exchange(
    source: &[ItemInstance],
    source_tabs: u8,
    target: Option<&[ItemInstance]>,
    uid: u32,
    (tab, gx, gy): (u8, u8, u8),
    grid_w: usize,
    grid_h: usize,
) -> Option<(u32, (u8, u8, u8))> {
    let held = source.iter().find(|i| i.uid == uid)?;
    let (w, h) = held.dims();
    let (x, y) = (gx as usize, gy as usize);
    if x + w > grid_w || y + h > grid_h {
        return None;
    }
    let mut in_the_way = target.unwrap_or(source).iter().filter(|i| {
        i.uid != uid && !grid_can_place(std::slice::from_ref(*i), tab, grid_w, grid_h, x, y, w, h, None)
    });
    let other = in_the_way.next()?;
    if in_the_way.next().is_some() {
        return None;
    }
    let mut after: Vec<ItemInstance> = source.iter().filter(|i| i.uid != uid && i.uid != other.uid).cloned().collect();
    if target.is_none() {
        after.push(ItemInstance { grid_tab: tab, grid_x: gx, grid_y: gy, ..held.clone() });
    }
    let (ow, oh) = other.dims();
    let old = (held.grid_tab, held.grid_x, held.grid_y);
    let fits_old = grid_can_place(&after, old.0, grid_w, grid_h, old.1 as usize, old.2 as usize, ow, oh, None);
    let place = if fits_old {
        old
    } else {
        grid_find_first_fit(&after, source_tabs, Some(old.0), grid_w, grid_h, ow, oh, None)?
    };
    Some((other.uid, place))
}

/// Ensure every item in `items` has a valid non-overlapping `(grid_tab, grid_x, grid_y)` inside `num_tabs` × `grid_w × grid_h`.
/// Preserves existing valid coordinates and assigns first-fit slots for legacy/unplaced items.
pub fn grid_ensure_all_placed(items: &mut [ItemInstance], num_tabs: u8, grid_w: usize, grid_h: usize) {
    let tabs = (num_tabs.max(1)) as usize;
    let mut occ = vec![vec![false; grid_w * grid_h]; tabs];
    let mut need_place = Vec::new();
    for (idx, it) in items.iter_mut().enumerate() {
        let (w, h) = it.dims();
        let tab = (it.grid_tab as usize).min(tabs - 1);
        it.grid_tab = tab as u8;
        let gx = it.grid_x as usize;
        let gy = it.grid_y as usize;
        let mut ok = it.grid_x != u8::MAX && it.grid_y != u8::MAX && gx + w <= grid_w && gy + h <= grid_h;
        if ok {
            'chk: for dy in 0..h {
                for dx in 0..w {
                    if occ[tab][(gy + dy) * grid_w + (gx + dx)] {
                        ok = false;
                        break 'chk;
                    }
                }
            }
        }
        if ok {
            for dy in 0..h {
                for dx in 0..w {
                    occ[tab][(gy + dy) * grid_w + (gx + dx)] = true;
                }
            }
        } else {
            it.grid_x = u8::MAX;
            it.grid_y = u8::MAX;
            need_place.push(idx);
        }
    }
    for idx in need_place {
        let (w, h) = items[idx].dims();
        let pref = (items[idx].grid_tab as usize).min(tabs - 1);
        let mut placed = false;
        let tab_order = std::iter::once(pref).chain((0..tabs).filter(|&t| t != pref));
        'search: for t in tab_order {
            for gy in 0..=grid_h.saturating_sub(h) {
                for gx in 0..=grid_w.saturating_sub(w) {
                    let mut fits = true;
                    'chk2: for dy in 0..h {
                        for dx in 0..w {
                            if occ[t][(gy + dy) * grid_w + (gx + dx)] {
                                fits = false;
                                break 'chk2;
                            }
                        }
                    }
                    if fits {
                        for dy in 0..h {
                            for dx in 0..w {
                                occ[t][(gy + dy) * grid_w + (gx + dx)] = true;
                            }
                        }
                        items[idx].grid_tab = t as u8;
                        items[idx].grid_x = gx as u8;
                        items[idx].grid_y = gy as u8;
                        placed = true;
                        break 'search;
                    }
                }
            }
        }
        if !placed {
            items[idx].grid_tab = 0;
            items[idx].grid_x = 0;
            items[idx].grid_y = 0;
        }
    }
}

/// Count how many 1×1 cells are still free across `num_tabs` tabs of `grid_w × grid_h`.
pub fn grid_free_cells(items: &[ItemInstance], num_tabs: u8, grid_w: usize, grid_h: usize) -> usize {
    let tabs = (num_tabs.max(1)) as usize;
    let mut occ = vec![vec![false; grid_w * grid_h]; tabs];
    for it in items {
        if it.grid_x == u8::MAX || it.grid_y == u8::MAX {
            continue;
        }
        let tab = (it.grid_tab as usize).min(tabs - 1);
        let gx = it.grid_x as usize;
        let gy = it.grid_y as usize;
        let (w, h) = it.dims();
        for dy in 0..h {
            for dx in 0..w {
                if gx + dx < grid_w && gy + dy < grid_h {
                    occ[tab][(gy + dy) * grid_w + (gx + dx)] = true;
                }
            }
        }
    }
    occ.into_iter().flatten().filter(|&used| !used).count()
}

#[derive(Clone, Debug)]
pub enum GroundKind {
    Money(i32),
    Item(ItemInstance),
}

#[derive(Clone, Debug)]
pub struct GroundItem {
    pub id: u32,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub spawned_tick: u64,
    /// Account name that owns this drop during the protection window (`m_nBelong`).
    pub owner: Option<String>,
    /// Tick when ownership protection expires (`spawned_tick + OBJ_BELONG_TIME_TICKS`).
    pub belong_until: u64,
    /// Lifetime in ticks from `ObjData.txt` `LifeTime` (fallback `DEFAULT_GROUND_LIFE_TICKS`).
    pub life_ticks: u64,
    pub kind: GroundKind,
}

impl GroundItem {
    pub fn obj_idx(&self) -> i32 {
        match &self.kind {
            GroundKind::Money(amt) => {
                if *amt <= 200 {
                    267
                } else if *amt <= 1000 {
                    268
                } else if *amt <= 5000 {
                    269
                } else if *amt <= 10000 {
                    270
                } else {
                    271
                }
            }
            GroundKind::Item(item) => item.obj_idx,
        }
    }

    pub fn protocol_line(&self) -> String {
        let obj = self.obj_idx();
        match &self.kind {
            GroundKind::Money(amt) => {
                format!(
                    "drop {} {} {} money {} 0 {} {}_lượng\n",
                    self.id, self.x, self.y, obj, amt, amt
                )
            }
            GroundKind::Item(item) => {
                format!(
                    "drop {} {} {} item {} {} {} {}\n",
                    self.id,
                    self.x,
                    self.y,
                    obj,
                    item.quality,
                    item.level,
                    item.name.replace(' ', "_")
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct MagicAttrRow {
    pub is_prefix: bool,
    pub series_req: Option<u8>,
    pub req_level: i32,
    pub attr_id: u16,
    pub min_val: i32,
    pub max_val: i32,
    pub min_val2: i32,
    pub max_val2: i32,
    pub min_val3: i32,
    pub max_val3: i32,
    pub drop_rates: [i32; 10],
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct SimpleItemTemplate {
    pub name: String,
    pub genre: u8,
    pub detail: u16,
    pub particular: u16,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub width: u8,
    pub height: u8,
    pub desc: String,
    pub stackable: bool,
    pub script: String,
    pub quickbar_allowed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
#[allow(dead_code)]
pub struct ShopGoodSpec {
    pub goods_id: usize,
    pub genre: u8,
    pub detail: u16,
    pub particular: u16,
    pub series: u8,
    pub level: i32,
    pub silver_price: i32,
    pub coin_price: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct DropItemParam {
    pub genre: u8,
    pub detail: u16,
    pub particular: u16,
    pub rate: i32,
}

#[derive(Clone, Debug)]
pub struct DropRateTable {
    pub rand_range: i32,
    pub magic_rate: i32,
    pub money_rate: i32,
    pub money_scale: i32,
    pub min_item_level: i32,
    pub max_item_level: i32,
    pub min_item_level_scale: i32,
    pub max_item_level_scale: i32,
    pub items: Vec<DropItemParam>,
}

impl DropRateTable {
    pub fn parse(txt: &str) -> Option<Self> {
        let ini = IniFile::parse(txt);
        let count = ini.get_int("Main", "Count", 0);
        if count <= 0 {
            return None;
        }
        let rand_range = ini.get_int("Main", "RandRange", 0).max(1);
        let magic_rate = ini.get_int("Main", "MagicRate", 3).max(1);
        let money_rate = ini.get_int("Main", "MoneyRate", 20).max(0);
        let money_scale = ini.get_int("Main", "MoneyScale", 50).max(1);
        let min_item_level = ini.get_int("Main", "MinItemLevel", 1).max(1);
        let max_item_level = ini.get_int("Main", "MaxItemLevel", 10).max(min_item_level);
        let min_item_level_scale = ini.get_int("Main", "MinItemLevelScale", 20).max(1);
        let max_item_level_scale = ini.get_int("Main", "MaxItemLevelScale", 10).max(1);

        let mut items = Vec::with_capacity(count as usize);
        for i in 1..=count {
            let sec = i.to_string();
            let rate = ini.get_int(&sec, "RandRate", 0);
            if rate <= 0 {
                continue;
            }
            let genre = ini.get_int(&sec, "Genre", 0).clamp(0, 255) as u8;
            let detail = ini.get_int(&sec, "Detail", 0).clamp(0, u16::MAX as i32) as u16;
            let particular = ini.get_int(&sec, "Particular", 0).clamp(0, u16::MAX as i32) as u16;
            items.push(DropItemParam {
                genre,
                detail,
                particular,
                rate,
            });
        }
        if items.is_empty() {
            return None;
        }
        Some(Self {
            rand_range,
            magic_rate,
            money_rate,
            money_scale,
            min_item_level,
            max_item_level,
            min_item_level_scale,
            max_item_level_scale,
            items,
        })
    }
}

pub const QUALITY_PURPLE: u8 = 3;

/// One row of `settings/item/004/magicattriblevel.txt`: one level of one enchasable attribute.
#[derive(Clone, Copy, Debug)]
pub struct EnchaseRow {
    pub attr_id: u16,
    /// Visible attributes go in slots 0, 2, 4 and hidden ones in slots 1, 3, 5.
    pub is_prefix: bool,
    pub level: i32,
    pub p1: (i32, i32),
    p3: (i32, i32),
    /// `SWORD`..`PENDANT`: the value on each equipment kind, `0` = does not fit.
    equip_value: [i64; 19],
    /// `METAL`..`EARTH`: the value in percent on each element, `0` = does not fit.
    series_value: [i32; 5],
}

impl EnchaseRow {
    fn parse(line: &str) -> Option<Self> {
        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        let num = |i: usize| cols.get(i).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
        Some(Self {
            attr_id: cols.get(4)?.parse().ok()?,
            is_prefix: num(1) == 1,
            level: num(3) as i32,
            p1: (num(5) as i32, num(6) as i32),
            p3: (num(9) as i32, num(10) as i32),
            equip_value: std::array::from_fn(|i| num(12 + i)),
            series_value: std::array::from_fn(|i| num(31 + i) as i32),
        })
    }

    /// `isMagicMatchEquip` + `isMagicMatchSeries` of `equip_enchase.lua`.
    pub fn fits(&self, detail: u16, particular: u16, series: u8) -> bool {
        // `EQUIP_COLUMNS`: first column and number of columns of each `detail`. A `particular`
        // that is out of range uses the first column.
        const COLUMNS: [(usize, usize); 10] =
            [(0, 6), (6, 3), (9, 1), (10, 1), (11, 2), (13, 1), (14, 1), (15, 1), (16, 1), (17, 2)];
        let Some(&(first, count)) = COLUMNS.get(detail as usize) else {
            return false;
        };
        let particular = particular as usize;
        let column = first + if particular < count { particular } else { 0 };
        self.equip_value[column] > 0 && self.series_value.get(series as usize).is_some_and(|&v| v > 0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GoldMagicRow {
    pub attr_id: u16,
    pub p1_min: i32,
    pub p1_max: i32,
    pub p3_min: i32,
    pub p3_max: i32,
}

#[derive(Clone, Debug)]
pub struct GoldEquipTemplate {
    pub gold_id: u16,
    pub name: String,
    pub genre: u8,
    pub detail: u16,
    pub particular: u16,
    pub icon: String,
    pub obj_idx: i32,
    pub width: u8,
    pub height: u8,
    pub series: u8,
    pub price: i32,
    pub level: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    pub max_durability: i32,
    pub attack_rating_pct: i32,
    pub req_level: i32,
    pub req_sex: Option<u8>,
    pub req_str: i32,
    pub req_dex: i32,
    pub req_vit: i32,
    pub req_eng: i32,
    pub req_series: Option<u8>,
    pub req_faction: Option<u8>,
    pub magic_indices: [i32; 6],
    pub set_id: u16,
    pub set_total: u8,
}

#[derive(Clone, Default)]
pub struct ItemCatalog {
    pub templates: Vec<ItemTemplate>,
    pub magic_rows: Vec<MagicAttrRow>,
    /// 1-based rows from `settings/item/004/magicattrib_ge.txt` (index `id - 1`).
    pub gold_magic_rows: Vec<GoldMagicRow>,
    /// `004/magicattriblevel.txt`, indexed by `ma_levels - 1`.
    pub enchase_rows: Vec<EnchaseRow>,
    /// 1-based rows from `settings/item/004/goldequip.txt` (index `gold_id - 1`).
    pub gold_equips: Vec<GoldEquipTemplate>,
    pub potions: Vec<PotionTemplate>,
    pub simple_items: Vec<SimpleItemTemplate>,
    /// 1-based index into `settings/goods.txt` (index 0 is a dummy placeholder).
    pub goods: Vec<ShopGoodSpec>,
    /// 1-based `shop_id` from `settings/buysell.txt` -> list of `goods_id` entries.
    pub shops: std::collections::HashMap<i32, Vec<usize>>,
    /// Normalized virtual path (e.g. `settings/item/npcdroprate.ini`) -> parsed `DropRateTable`.
    pub drop_rates: std::collections::HashMap<String, DropRateTable>,
    /// `world_id` -> normalized `NormalDropRate` virtual path from `settings/MapList.ini`.
    pub map_normal_drop_rates: std::collections::HashMap<i32, String>,
    /// `ObjData.txt` row `DataID` -> `LifeTime` in frames (18 FPS).
    pub obj_lifetimes: std::collections::HashMap<i32, u64>,
}

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl ItemCatalog {
    pub fn load(root: &DataRoot) -> Self {
        const FILES: &[(&str, u8)] = &[
            (r"\settings\item\meleeweapon.txt", 0),
            (r"\settings\item\rangeweapon.txt", 1),
            (r"\settings\item\armor.txt", 2),
            (r"\settings\item\ring.txt", 3),
            (r"\settings\item\amulet.txt", 4),
            (r"\settings\item\boot.txt", 5),
            (r"\settings\item\belt.txt", 6),
            (r"\settings\item\helm.txt", 7),
            (r"\settings\item\cuff.txt", 8),
            (r"\settings\item\pendant.txt", 9),
            (r"\settings\item\horse.txt", 10),
        ];

        let mut templates = Vec::new();
        for &(vpath, default_detail) in FILES {
            let Ok(txt) = root.read_text(vpath) else { continue };
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let detail = tab.get_int(row, "具体类别", default_detail as i32).clamp(0, 10) as u8;
                let particular = tab.get_int(row, "详细类别", 0).clamp(0, 255) as u8;
                let level = tab.get_int(row, "等级", 1).clamp(1, 10);
                let price = tab.get_int(row, "价格", 100).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 22).max(1);

                let mut min_dmg_range = (0i32, 0i32);
                let mut max_dmg_range = (0i32, 0i32);
                let mut defense_range = (0i32, 0i32);
                let mut max_durability_range = (0i32, 0i32);
                let mut attack_rating_pct_range = (0i32, 0i32);
                let mut base_attribs = Vec::new();
                let parse_attr_val = |col: &str, default: i32| -> i32 {
                    tab.get(row, col)
                        .map(|s| s.trim().trim_end_matches('%').trim())
                        .and_then(|s| s.parse::<i32>().ok())
                        .unwrap_or(default)
                };
                for i in 1..=7 {
                    let ty = tab.get_int(row, &format!("基础属性{i}类型"), 0);
                    let vmin = parse_attr_val(&format!("基础属性{i}最小值"), 0);
                    let vmax = parse_attr_val(&format!("基础属性{i}最大值"), vmin).max(vmin);
                    match ty {
                        28 => {
                            min_dmg_range.0 += vmin.max(0);
                            min_dmg_range.1 += vmax.max(0);
                        }
                        29 => {
                            max_dmg_range.0 += vmin.max(0);
                            max_dmg_range.1 += vmax.max(0);
                        }
                        30 => {
                            defense_range.0 += vmin.max(0);
                            defense_range.1 += vmax.max(0);
                        }
                        31 => {
                            max_durability_range.0 += vmin.max(0);
                            max_durability_range.1 += vmax.max(0);
                        }
                        167 => {
                            attack_rating_pct_range.0 += vmin;
                            attack_rating_pct_range.1 += vmax;
                        }
                        // SHXT horse / equip base attributes (skip post-SHXT 233/241/243).
                        85 | 88 | 93 | 111 | 114 | 150 => {
                            if vmin != 0 || vmax != 0 {
                                base_attribs.push((ty as u16, vmin, vmax));
                            }
                        }
                        _ => {}
                    }
                }
                let min_dmg = (min_dmg_range.0 + min_dmg_range.1) / 2;
                let mut max_dmg = (max_dmg_range.0 + max_dmg_range.1) / 2;
                let defense = (defense_range.0 + defense_range.1) / 2;
                let max_durability = (max_durability_range.0 + max_durability_range.1) / 2;
                let attack_rating_pct = (attack_rating_pct_range.0 + attack_rating_pct_range.1) / 2;
                if min_dmg > max_dmg {
                    max_dmg = min_dmg;
                }

                let mut req_level = None;
                let mut req_sex = None;
                let mut req_str = 0;
                let mut req_dex = 0;
                let mut req_vit = 0;
                let mut req_eng = 0;
                let mut req_series = None;
                let mut req_faction = None;
                for i in 1..=6 {
                    let ty = tab.get_int(row, &format!("需求属性{i}类型"), 0);
                    let v = tab.get_int(row, &format!("需求属性{i}数值"), -1);
                    match ty {
                        32 => req_str = v.max(0),
                        33 => req_dex = v.max(0),
                        34 => req_vit = v.max(0),
                        35 => req_eng = v.max(0),
                        36 => {
                            req_level = Some(v.max(1));
                        }
                        37 if (0..=4).contains(&v) => {
                            req_series = Some(v as u8);
                        }
                        38 if v == 0 || v == 1 => {
                            req_sex = Some(v as u8);
                        }
                        39 if (0..=9).contains(&v) => {
                            req_faction = Some(v as u8);
                        }
                        _ => {}
                    }
                }
                let req_level = req_level.unwrap_or_else(|| if level <= 1 { 1 } else { (level - 1) * 7 });
                let (def_w, def_h) = default_item_dims(ITEM_GENRE_EQUIP, detail as u16, particular as u16);
                let width = tab.get_int(row, "宽度", def_w as i32).clamp(1, BAG_GRID_W as i32) as u8;
                let height = tab.get_int(row, "高度", def_h as i32).clamp(1, BAG_GRID_H as i32) as u8;

                templates.push(ItemTemplate {
                    name,
                    detail,
                    particular,
                    level,
                    req_level,
                    req_sex,
                    req_str,
                    req_dex,
                    req_vit,
                    req_eng,
                    req_series,
                    req_faction,
                    price,
                    icon,
                    obj_idx,
                    min_dmg,
                    max_dmg,
                    defense,
                    attack_rating_pct,
                    min_dmg_range,
                    max_dmg_range,
                    defense_range,
                    max_durability_range,
                    attack_rating_pct_range,
                    base_attribs,
                    max_durability,
                    width,
                    height,
                });
            }
        }

        const RATE_COLS: [&str; 10] = [
            "近程武器",
            "暗器",
            "盔甲",
            "戒指",
            "项链",
            "靴子",
            "腰带",
            "头盔",
            "护腕",
            "腰坠",
        ];
        let mut magic_rows = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\magicattrib.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let attr_id = tab.get_int(row, "属性调整类别", 0);
                if attr_id <= 0 {
                    continue;
                }
                let is_prefix = tab.get_int(row, "是否前缀", 0) == 1;
                let series_req = tab
                    .get(row, "五行属性要求")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|&s| s < 5);
                let req_level = tab.get_int(row, "等级要求", 1).max(1);
                let min_val = tab.get_int(row, "参数1最小值", 0);
                let max_val = tab.get_int(row, "参数1最大值", min_val).max(min_val);
                let min_val2 = tab.get_int(row, "参数2最小值", 0);
                let max_val2 = tab.get_int(row, "参数2最大值", min_val2).max(min_val2);
                let min_val3 = tab.get_int(row, "参数3最小值", 0);
                let max_val3 = tab.get_int(row, "参数3最大值", min_val3).max(min_val3);
                let mut drop_rates = [0i32; 10];
                for (i, col) in RATE_COLS.iter().enumerate() {
                    drop_rates[i] = tab.get_int(row, col, 0).max(0);
                }
                if drop_rates.iter().all(|&r| r == 0) {
                    continue;
                }
                magic_rows.push(MagicAttrRow {
                    is_prefix,
                    series_req,
                    req_level,
                    attr_id: attr_id as u16,
                    min_val,
                    max_val,
                    min_val2,
                    max_val2,
                    min_val3,
                    max_val3,
                    drop_rates,
                });
            }
        }

        let mut potions = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\potion.txt") {
            let mut lines = txt.lines();
            if let Some(hdr_line) = lines.next() {
                let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
                let col_eq = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
                let col_prefix = |prefix: &str| hdr.iter().position(|h| h.starts_with(prefix));
                let c_name = col_eq("名称");
                let c_detail = col_eq("具体类别");
                let c_level = col_eq("等级");
                let c_price = col_eq("价格");
                let c_icon = col_eq("动画文件名");
                let c_obj = col_eq("对应物件索引");
                let c_desc = col_eq("说明文字");
                let eff_cols: Vec<(Option<usize>, Option<usize>, Option<usize>)> = (1..=5)
                    .map(|i| {
                        (
                            col_eq(&format!("药品属性{i}")),
                            col_eq(&format!("属性{i}数值")),
                            col_prefix(&format!("属性{i}时间")),
                        )
                    })
                    .collect();

                let cell_str = |cells: &[&str], idx: Option<usize>| -> String {
                    idx.and_then(|i| cells.get(i))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default()
                };
                let cell_i32 = |cells: &[&str], idx: Option<usize>| -> i32 {
                    idx.and_then(|i| cells.get(i))
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(0)
                };

                for line in lines {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let cells: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                    let name = cell_str(&cells, c_name);
                    if name.is_empty() {
                        continue;
                    }
                    let detail = cell_i32(&cells, c_detail).clamp(0, 10) as u8;
                    let level = cell_i32(&cells, c_level).max(1);
                    let price = cell_i32(&cells, c_price).max(1);
                    let icon = cell_str(&cells, c_icon);
                    let obj_idx = cell_i32(&cells, c_obj).max(1);
                    let desc = cell_str(&cells, c_desc);
                    let mut effects = Vec::new();
                    for &(ca, cv, ct) in &eff_cols {
                        let attr_id = cell_i32(&cells, ca);
                        let rate = cell_i32(&cells, cv);
                        let frames = cell_i32(&cells, ct);
                        if attr_id > 0 && rate > 0 {
                            effects.push(PotionEffect {
                                attr_id: attr_id as u16,
                                rate,
                                frames: frames.max(1),
                            });
                        }
                    }
                    potions.push(PotionTemplate {
                        name,
                        detail,
                        level,
                        price,
                        icon,
                        obj_idx,
                        desc,
                        effects,
                    });
                }
            }
        }

        let mut simple_items = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\TownPortal.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let genre = tab.get_int(row, "道具种类", ITEM_GENRE_TOWNPORTAL as i32).clamp(0, 255) as u8;
                let price = tab.get_int(row, "价格", 500).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 38).max(1);
                let width = tab.get_int(row, "宽度", 1).clamp(1, BAG_GRID_W as i32) as u8;
                let height = tab.get_int(row, "高度", 1).clamp(1, BAG_GRID_H as i32) as u8;
                let desc = tab.get(row, "说明文字").unwrap_or("").trim().to_string();
                simple_items.push(SimpleItemTemplate {
                    name,
                    genre,
                    detail: 0,
                    particular: 0,
                    price,
                    icon,
                    obj_idx,
                    width,
                    height,
                    desc,
                    stackable: true,
                    script: String::new(),
                    quickbar_allowed: width < 2 && height < 2,
                });
            }
        }
        if let Ok(txt) = root.read_text(r"\settings\item\questkey.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let genre = tab.get_int(row, "道具种类", ITEM_GENRE_QUEST as i32).clamp(0, 255) as u8;
                let detail = tab.get_int(row, "具体类别", 0).clamp(0, u16::MAX as i32) as u16;
                let particular = tab.get_int(row, "详细类别", 0).clamp(0, u16::MAX as i32) as u16;
                let price = tab.get_int(row, "价格", 0).max(0);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 41).max(1);
                let width = tab.get_int(row, "宽度", 1).clamp(1, BAG_GRID_W as i32) as u8;
                let height = tab.get_int(row, "高度", 1).clamp(1, BAG_GRID_H as i32) as u8;
                let desc = tab.get(row, "说明文字").unwrap_or("").trim().to_string();
                simple_items.push(SimpleItemTemplate {
                    name,
                    genre,
                    detail,
                    particular,
                    price,
                    icon,
                    obj_idx,
                    width,
                    height,
                    desc,
                    stackable: false,
                    script: String::new(),
                    quickbar_allowed: false,
                });
            }
        }
        if let Ok(txt) = root
            .read_text(r"\settings\item\004\magicscript.txt")
            .or_else(|_| root.read_text(r"\settings\item\magicscript.txt"))
        {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let name = tab.get(row, "名称").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let genre = tab
                    .get_int(row, "ItemGenre", ITEM_GENRE_MAGIC as i32)
                    .clamp(0, 255) as u8;
                let detail = tab.get_int(row, "DetailType", 0).clamp(0, u16::MAX as i32) as u16;
                let particular = tab
                    .get_int(row, "ParticularType", 0)
                    .clamp(0, u16::MAX as i32) as u16;
                let price = tab.get_int(row, "价格", 100).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 41).max(1);
                let width = tab.get_int(row, "宽度", 1).clamp(1, BAG_GRID_W as i32) as u8;
                let height = tab.get_int(row, "高度", 1).clamp(1, BAG_GRID_H as i32) as u8;
                let desc = tab.get(row, "说明文字").unwrap_or("").trim().to_string();
                let stackable = tab.get_int(row, "是否叠放", 0) > 0;
                let script = tab
                    .get(row, "脚本名(参数1)")
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let quickbar_allowed = tab.get_int(row, "参数5(是否可放快捷栏)", 0) != 0;
                simple_items.push(SimpleItemTemplate {
                    name,
                    genre,
                    detail,
                    particular,
                    price,
                    icon,
                    obj_idx,
                    width,
                    height,
                    desc,
                    stackable,
                    script,
                    quickbar_allowed,
                });
            }
        }

        let mut goods = vec![ShopGoodSpec::default()];
        if let Ok(txt) = root.read_text(r"\settings\goods.txt") {
            for raw in txt.lines().skip(1) {
                let line = raw.trim_end_matches('\r');
                if line.trim().is_empty() {
                    continue;
                }
                let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
                let goods_id = goods.len();
                let genre = cols.first().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
                let detail = cols.get(1).and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
                let particular = cols.get(2).and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
                let series = cols.get(3).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
                let level = cols.get(4).and_then(|s| s.parse::<i32>().ok()).unwrap_or(1);
                let silver_price = cols.get(5).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0).max(0);
                let coin_price = cols.get(7).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0).max(0);
                goods.push(ShopGoodSpec {
                    goods_id,
                    genre,
                    detail,
                    particular,
                    series,
                    level,
                    silver_price,
                    coin_price,
                });
            }
        }

        let mut shops = std::collections::HashMap::new();
        if let Ok(txt) = root.read_text(r"\settings\buysell.txt") {
            let mut shop_id: i32 = 0;
            for raw in txt.lines().skip(1) {
                let line = raw.trim_end_matches('\r');
                if line.trim().is_empty() {
                    continue;
                }
                shop_id += 1;
                let ids: Vec<usize> = line
                    .split('\t')
                    .filter_map(|c| c.trim().parse::<usize>().ok())
                    .filter(|&id| id > 0 && id < goods.len())
                    .collect();
                if !ids.is_empty() {
                    shops.insert(shop_id, ids);
                }
            }
        }
        // Kỳ Trân Các (`shop_id = 0`): merge classic KTC shops (93, 142, 94) deduplicated, payable in silver.
        let mut ktc_ids = Vec::new();
        let mut ktc_seen = std::collections::HashSet::new();
        for &src_shop in KTC_SOURCE_SHOPS {
            if let Some(ids) = shops.get(&src_shop) {
                for &id in ids {
                    if ktc_seen.insert(id) {
                        ktc_ids.push(id);
                    }
                }
            }
        }
        if !ktc_ids.is_empty() {
            shops.insert(0, ktc_ids);
        }

        let mut drop_rates = std::collections::HashMap::new();
        let mut map_normal_drop_rates = std::collections::HashMap::new();
        let mut drop_paths = vec![
            r"\settings\item\npcdroprate.ini".to_string(),
            r"\settings\item\armydroprate.ini".to_string(),
        ];
        if let Ok(maplist_txt) = root.read_text(r"\settings\MapList.ini") {
            for raw in maplist_txt.lines() {
                let line = raw.trim();
                if let Some((k, v)) = line.split_once('=') {
                    let k_trim = k.trim();
                    let v_trim = v.trim();
                    if v_trim.is_empty() {
                        continue;
                    }
                    if let Some(prefix) = k_trim
                        .strip_suffix("_NormalDropRate")
                        .or_else(|| k_trim.strip_suffix("_normaldroprate"))
                    {
                        if let Ok(world_id) = prefix.trim().parse::<i32>() {
                            let norm = jx_data::normalize(v_trim);
                            map_normal_drop_rates.insert(world_id, norm);
                            drop_paths.push(v_trim.to_string());
                        }
                    }
                }
            }
        }
        if let Ok(npc_txt) = root.read_text(r"\settings\NpcS.txt") {
            let tab = TabFile::parse(&npc_txt);
            for row in 2..=tab.height() {
                let df = tab.get(row, "DropRateFile").unwrap_or("").trim();
                if !df.is_empty() {
                    drop_paths.push(df.to_string());
                }
            }
        }
        let mut missing_drops = Vec::new();
        let mut empty_drops = Vec::new();
        for vpath in drop_paths {
            let key = jx_data::normalize(&vpath);
            if drop_rates.contains_key(&key) {
                continue;
            }
            match root.read_text(&vpath) {
                Ok(ini_txt) => match DropRateTable::parse(&ini_txt) {
                    Some(table) => {
                        drop_rates.insert(key, table);
                    }
                    None => {
                        empty_drops.push(vpath);
                    }
                },
                Err(_) => {
                    missing_drops.push(vpath);
                }
            }
        }
        if !missing_drops.is_empty() {
            missing_drops.sort();
            missing_drops.dedup();
            eprintln!(
                "[WARN] missing droprate files ({}):",
                missing_drops.len()
            );
            for p in &missing_drops {
                eprintln!("  missing droprate: {p}");
            }
        }
        if !empty_drops.is_empty() {
            empty_drops.sort();
            empty_drops.dedup();
            eprintln!(
                "[WARN] empty/invalid droprate files ({}):",
                empty_drops.len()
            );
            for p in &empty_drops {
                eprintln!("  empty/invalid droprate: {p}");
            }
        }

        let mut gold_magic_rows = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\004\magicattrib_ge.txt") {
            for raw in txt.lines().skip(1) {
                let line = raw.trim_end_matches('\r');
                if line.trim().is_empty() {
                    continue;
                }
                let cols: Vec<&str> = line.split('\t').collect();
                let attr_id = cols
                    .get(4)
                    .and_then(|s| s.trim().parse::<u16>().ok())
                    .unwrap_or(0);
                let p1_min = cols
                    .get(5)
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(0);
                let p1_max = cols
                    .get(6)
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(p1_min);
                let p3_min = cols
                    .get(9)
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(0);
                let p3_max = cols
                    .get(10)
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(p3_min);
                gold_magic_rows.push(GoldMagicRow {
                    attr_id,
                    p1_min,
                    p1_max,
                    p3_min,
                    p3_max,
                });
            }
        }

        // `ma_levels` is a row number, so a bad row makes the whole table unusable.
        let enchase_rows: Vec<EnchaseRow> = root
            .read_text(r"\settings\item\004\magicattriblevel.txt")
            .ok()
            .and_then(|txt| {
                txt.lines().skip(1).filter(|l| !l.trim().is_empty()).map(EnchaseRow::parse).collect()
            })
            .unwrap_or_default();

        let mut gold_equips = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\item\004\goldequip.txt") {
            for raw in txt.lines().skip(1) {
                let line = raw.trim_end_matches('\r');
                if line.trim().is_empty() {
                    continue;
                }
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() < 53 {
                    continue;
                }
                let name = cols[0].trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let col_i32 = |i: usize, def: i32| -> i32 {
                    cols.get(i)
                        .and_then(|s| s.trim().parse::<i32>().ok())
                        .unwrap_or(def)
                };
                let genre = col_i32(1, ITEM_GENRE_EQUIP as i32).clamp(0, 255) as u8;
                let detail = col_i32(2, 0).clamp(0, u16::MAX as i32) as u16;
                let particular = col_i32(3, 0).clamp(0, u16::MAX as i32) as u16;
                let icon = cols[4].trim().to_string();
                let obj_idx = col_i32(5, 22).max(1);
                let width = col_i32(6, 1).clamp(1, BAG_GRID_W as i32) as u8;
                let height = col_i32(7, 1).clamp(1, BAG_GRID_H as i32) as u8;
                let series = col_i32(9, 0).clamp(0, 4) as u8;
                let price = col_i32(10, 99999).max(1);
                let level = col_i32(11, 1).clamp(1, 10);

                let mut min_dmg = 0;
                let mut max_dmg = 0;
                let mut defense = 0;
                let mut max_durability = 0;
                let mut attack_rating_pct = 0;
                for s in 0..7 {
                    let ty = col_i32(13 + s * 3, 0);
                    if ty == 0 {
                        continue;
                    }
                    let vmin = col_i32(14 + s * 3, 0);
                    let vmax = col_i32(15 + s * 3, vmin);
                    let avg = (vmin + vmax) / 2;
                    match ty {
                        28 => min_dmg += avg.max(0),
                        29 => max_dmg += avg.max(0),
                        30 => defense += avg.max(0),
                        31 => max_durability += avg.max(0),
                        167 => attack_rating_pct += avg,
                        _ => {}
                    }
                }

                let mut req_level = 1;
                let mut req_sex = None;
                let mut req_str = 0;
                let mut req_dex = 0;
                let mut req_vit = 0;
                let mut req_eng = 0;
                let mut req_series = None;
                let mut req_faction = None;
                for s in 0..6 {
                    let ty = col_i32(34 + s * 2, 0);
                    if ty == 0 {
                        continue;
                    }
                    let val = col_i32(35 + s * 2, 0);
                    match ty {
                        32 => req_str = val.max(0),
                        33 => req_dex = val.max(0),
                        34 => req_vit = val.max(0),
                        35 => req_eng = val.max(0),
                        36 => req_level = val.max(1),
                        37 if (0..=4).contains(&val) => req_series = Some(val as u8),
                        38 if val == 0 || val == 1 => req_sex = Some(val as u8),
                        39 if (0..=9).contains(&val) => req_faction = Some(val as u8),
                        _ => {}
                    }
                }

                let mut magic_indices = [0i32; 6];
                for s in 0..6 {
                    magic_indices[s] = col_i32(46 + s, 0);
                }
                let set_id = col_i32(52, 0).clamp(0, u16::MAX as i32) as u16;
                let gold_id = (gold_equips.len() + 1) as u16;
                gold_equips.push(GoldEquipTemplate {
                    gold_id,
                    name,
                    genre,
                    detail,
                    particular,
                    icon,
                    obj_idx,
                    width,
                    height,
                    series,
                    price,
                    level,
                    min_dmg,
                    max_dmg,
                    defense,
                    max_durability,
                    attack_rating_pct,
                    req_level,
                    req_sex,
                    req_str,
                    req_dex,
                    req_vit,
                    req_eng,
                    req_series,
                    req_faction,
                    magic_indices,
                    set_id,
                    set_total: 0,
                });
            }
            let mut set_counts: std::collections::HashMap<u16, u8> = std::collections::HashMap::new();
            for ge in &gold_equips {
                if ge.set_id > 0 {
                    let entry = set_counts.entry(ge.set_id).or_insert(0);
                    *entry = entry.saturating_add(1);
                }
            }
            for ge in &mut gold_equips {
                if ge.set_id > 0 {
                    ge.set_total = *set_counts.get(&ge.set_id).unwrap_or(&0);
                }
            }
        }

        let mut obj_lifetimes = std::collections::HashMap::new();
        if let Ok(txt) = root.read_text(r"\settings\obj\ObjData.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let data_id = tab.get_int(row, "DataID", -1);
                let life = tab.get_int(row, "LifeTime", 0);
                if data_id >= 0 && life > 0 {
                    obj_lifetimes.insert(data_id, life as u64);
                }
            }
        }

        Self {
            templates,
            magic_rows,
            gold_magic_rows,
            enchase_rows,
            gold_equips,
            potions,
            simple_items,
            goods,
            shops,
            drop_rates,
            map_normal_drop_rates,
            obj_lifetimes,
        }
    }

    /// Returns `ObjData.txt` `LifeTime` (in 18 FPS ticks) for the given `obj_idx`,
    /// falling back to `DEFAULT_GROUND_LIFE_TICKS` (2400).
    pub fn obj_lifetime(&self, obj_idx: i32) -> u64 {
        self.obj_lifetimes
            .get(&obj_idx)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or(DEFAULT_GROUND_LIFE_TICKS)
    }

    pub fn shop_contains(&self, shop_id: i32, goods_id: usize) -> bool {
        self.shops
            .get(&shop_id)
            .is_some_and(|list| list.contains(&goods_id))
    }

    pub fn good_spec(&self, goods_id: usize) -> Option<&ShopGoodSpec> {
        if goods_id == 0 {
            return None;
        }
        self.goods.get(goods_id)
    }

    pub fn find_equip_template(&self, detail: u16, particular: u16, level: i32) -> Option<&ItemTemplate> {
        let Ok(detail) = u8::try_from(detail) else {
            return None;
        };
        let Ok(particular) = u8::try_from(particular) else {
            return None;
        };
        self.templates
            .iter()
            .find(|t| t.detail == detail && t.particular == particular && t.level == level)
            .or_else(|| {
                self.templates
                    .iter()
                    .find(|t| t.detail == detail && t.particular == particular)
            })
    }

    pub fn find_simple_item(&self, genre: u8, detail: u16, particular: u16) -> Option<&SimpleItemTemplate> {
        if genre == ITEM_GENRE_MAGIC {
            return self
                .simple_items
                .iter()
                .find(|s| s.genre == genre && s.detail == detail && s.particular == particular);
        }
        if genre == ITEM_GENRE_QUEST {
            return self
                .simple_items
                .iter()
                .find(|s| s.genre == genre && s.detail == detail);
        }
        self.simple_items
            .iter()
            .find(|s| s.genre == genre && s.detail == detail)
            .or_else(|| self.simple_items.iter().find(|s| s.genre == genre))
    }

    /// Returns the Lua script path (e.g. `\script\item\collectmeat.lua`) for a magicscript/simple item.
    pub fn item_script(&self, genre: u8, detail: u16, particular: u16) -> Option<&str> {
        self.find_simple_item(genre, detail, particular)
            .map(|s| s.script.as_str())
            .filter(|s| !s.is_empty() && (s.starts_with('\\') || s.starts_with('/')))
    }

    /// Validates whether `(genre, detail, particular, level)` may be placed in the 1–9 quickbar,
    /// mirroring `KItemList::_CheckIsImmediaItemSkill` (`0x08075cb0`), and returns its display name.
    pub fn validate_quickbar_item(
        &self,
        genre: u8,
        detail: u16,
        particular: u16,
        level: i32,
    ) -> Result<String, &'static str> {
        match genre {
            ITEM_GENRE_MEDICINE => {
                let d = u8::try_from(detail).map_err(|_| "no_potion")?;
                let tpl = self.potion(d, level).ok_or("no_potion")?;
                Ok(tpl.name.clone())
            }
            ITEM_GENRE_TOWNPORTAL => {
                if let Some(tpl) = self.find_simple_item(ITEM_GENRE_TOWNPORTAL, detail, particular) {
                    if tpl.width >= 2 || tpl.height >= 2 {
                        return Err("quickbar_size");
                    }
                    Ok(tpl.name.clone())
                } else {
                    Ok("Thổ Địa Phù".to_string())
                }
            }
            ITEM_GENRE_MAGIC => {
                let tpl = self
                    .find_simple_item(ITEM_GENRE_MAGIC, detail, particular)
                    .ok_or("not_consumable")?;
                if tpl.width >= 2 || tpl.height >= 2 {
                    return Err("quickbar_size");
                }
                if !tpl.quickbar_allowed {
                    return Err("not_quickbar");
                }
                if self.item_script(ITEM_GENRE_MAGIC, detail, particular).is_none() {
                    return Err("not_consumable");
                }
                Ok(tpl.name.clone())
            }
            _ => Err("not_consumable"),
        }
    }

    pub fn resolve_good_price(spec: &ShopGoodSpec, base_price: i32) -> i32 {
        if spec.coin_price > 0 {
            spec.coin_price.saturating_mul(KTC_COIN_TO_SILVER).max(1)
        } else if spec.silver_price > 0 {
            spec.silver_price
        } else {
            base_price.max(1)
        }
    }

    /// Build a non-medicine item instance (equipment, TownPortal, questkey, magicscript) directly from `goods_id`.
    /// Returns `(ItemInstance, unit_price)`.
    pub fn make_good_instance(&self, goods_id: usize, uid: u32) -> Option<(ItemInstance, i32)> {
        let spec = *self.good_spec(goods_id)?;
        match spec.genre {
            ITEM_GENRE_EQUIP => {
                let tpl = self.find_equip_template(spec.detail, spec.particular, spec.level)?;
                let unit_price = Self::resolve_good_price(&spec, tpl.price);
                let durability = if tpl.max_durability > 0 {
                    tpl.max_durability
                } else {
                    -1
                };
                Some((
                    ItemInstance {
                        uid,
                        name: tpl.name.clone(),
                        genre: ITEM_GENRE_EQUIP,
                        count: 1,
                        detail: tpl.detail as u16,
                        particular: tpl.particular as u16,
                        series: spec.series.min(4),
                        level: tpl.level,
                        req_level: tpl.req_level,
                        req_sex: tpl.req_sex,
                        req_str: tpl.req_str,
                        req_dex: tpl.req_dex,
                        req_vit: tpl.req_vit,
                        req_eng: tpl.req_eng,
                        req_series: tpl.req_series,
                        req_faction: tpl.req_faction,
                        quality: 0,
                        price: tpl.price,
                        icon: tpl.icon.clone(),
                        obj_idx: tpl.obj_idx,
                        min_dmg: tpl.min_dmg,
                        max_dmg: tpl.max_dmg,
                        defense: tpl.defense,
                        attack_rating_pct: 0,
                        durability,
                        max_durability: tpl.max_durability,
                        width: tpl.width,
                        height: tpl.height,
                        grid_x: u8::MAX,
                        grid_y: u8::MAX,
                        grid_tab: 0,
                        gold_id: 0,
                        ma_levels: [0; 6],
                        gold_set_id: 0,
                        gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                        magic: Vec::new(),
                        magic_times: Vec::new(),
                    },
                    unit_price,
                ))
            }
            ITEM_GENRE_QUEST | ITEM_GENRE_TOWNPORTAL | ITEM_GENRE_MAGIC => {
                let tpl = self.find_simple_item(spec.genre, spec.detail, spec.particular)?;
                let unit_price = Self::resolve_good_price(&spec, tpl.price);
                Some((
                    ItemInstance {
                        uid,
                        name: tpl.name.clone(),
                        genre: tpl.genre,
                        count: 1,
                        detail: tpl.detail,
                        particular: tpl.particular,
                        series: 0,
                        level: spec.level.max(1),
                        req_level: 1,
                        req_sex: None,
                        req_str: 0,
                        req_dex: 0,
                        req_vit: 0,
                        req_eng: 0,
                        req_series: None,
                        req_faction: None,
                        quality: 0,
                        price: tpl.price,
                        icon: tpl.icon.clone(),
                        obj_idx: tpl.obj_idx,
                        min_dmg: 0,
                        max_dmg: 0,
                        defense: 0,
                        attack_rating_pct: 0,
                        durability: -1,
                        max_durability: 0,
                        width: tpl.width,
                        height: tpl.height,
                        grid_x: u8::MAX,
                        grid_y: u8::MAX,
                        grid_tab: 0,
                        gold_id: 0,
                        ma_levels: [0; 6],
                        gold_set_id: 0,
                        gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                        magic: Vec::new(),
                        magic_times: Vec::new(),
                    },
                    unit_price,
                ))
            }
            _ => None,
        }
    }

    pub fn potion(&self, detail: u8, level: i32) -> Option<&PotionTemplate> {
        self.potions
            .iter()
            .find(|p| p.detail == detail && p.level == level)
    }

    /// Rolls 0..=6 magic attributes for an equipment template from `magicattrib.txt`.
    ///
    /// SHXT 2006 drop-rate tables specify `MagicRate=1` as a 1x base multiplier rather than
    /// the legacy `g_Random(1)` divisor, so `magic_rate == 1` maps to the classic 3-way (2/3)
    /// continuation chance per slot. When `luck > 0` (e.g. Lua `AddItem(..., luck)`), at least
    /// `min_lines` attributes are rolled so quest rewards receive genuine blue affixes.
    fn roll_equip_magic(
        &self,
        tpl: &ItemTemplate,
        series: u8,
        magic_rate: u64,
        luck: i32,
        seed: u64,
    ) -> Vec<MagicLine> {
        self.roll_equip_magic_with_levels(tpl, series, magic_rate, luck, None, seed)
    }

    fn roll_equip_magic_with_levels(
        &self,
        tpl: &ItemTemplate,
        series: u8,
        magic_rate: u64,
        luck: i32,
        magic_levels: Option<[i32; 6]>,
        seed: u64,
    ) -> Vec<MagicLine> {
        let mut magic: Vec<MagicLine> = Vec::new();
        // `magicattrib.txt` only defines drop rates for details 0..=9 (not horses detail=10).
        if self.magic_rows.is_empty() || (tpl.detail as usize) >= 10 {
            return magic;
        }
        let detail_idx = tpl.detail as usize;

        let roll_range = |seed: u64, tag: u64, slot: u64, vmin: i32, vmax: i32| -> i32 {
            let hi = vmax.max(vmin);
            let span = (hi as i64 - vmin as i64 + 1).max(1) as u64;
            vmin + (splitmix(seed ^ tag ^ slot.wrapping_mul(0x94D0_49BB)) % span) as i32
        };

        // Mirrors `KItemGenerator::Gen_MagicAttrib` (`jx_linux_y` `0x08072a10`, SHXT `nGameVersion < 2`):
        // - slot even = prefix (`1`), slot odd = postfix (`0`)
        // - `nDecide = g_Random(100) / (nLucky / 5 + 1)`
        // - filter `m_DropRate[nType] > nDecide`, `req_level <= ma_lv`, matching series, not duplicate
        // - uniform pick from filtered candidates; stop if none match
        // - roll all 3 params independently in `[min, max]`
        let pick_slot = |slot: u64, ma_lv: i32, existing: &[MagicLine]| -> Option<MagicLine> {
            let want_prefix = (slot & 1) == 0;
            let luck_div = (luck.max(0) / 5 + 1) as u64;
            let n_decide = ((splitmix(seed ^ 0x4445_4349 ^ slot.wrapping_mul(0x517C_C1B7)) % 100)
                / luck_div) as i32;
            let rows: Vec<&MagicAttrRow> = self
                .magic_rows
                .iter()
                .filter(|m| {
                    m.is_prefix == want_prefix
                        && m.drop_rates[detail_idx] > n_decide
                        && m.req_level <= ma_lv
                        && (m.series_req.is_none() || m.series_req == Some(series))
                        && !existing.iter().any(|e| e.attr_id == m.attr_id)
                })
                .collect();
            if rows.is_empty() {
                return None;
            }
            let idx = (splitmix(seed ^ 0x5745_4947 ^ slot.wrapping_mul(0x517C_C1B7)) as usize)
                % rows.len();
            let row = rows[idx];
            let val = roll_range(seed, 0x5641_4C55, slot, row.min_val, row.max_val);
            let _val2 = roll_range(seed, 0x5641_4C32, slot, row.min_val2, row.max_val2);
            let param3 = roll_range(seed, 0x5641_4C33, slot, row.min_val3, row.max_val3);
            Some(MagicLine {
                attr_id: row.attr_id,
                val,
                param3,
            })
        };

        if let Some(levels) = magic_levels {
            for (slot_idx, &raw_lv) in levels.iter().enumerate() {
                if raw_lv <= 0 {
                    break;
                }
                let ma_lv = raw_lv.clamp(1, 10);
                let Some(line) = pick_slot(slot_idx as u64, ma_lv, &magic) else {
                    break;
                };
                magic.push(line);
            }
            return magic;
        }

        // Intentional deviation documented in #65: all drop tables have `MagicRate=1`,
        // which would never roll magic items under raw `g_Random(1)`. Treat `1` as 2/3 continue.
        let eff_rate: u64 = if magic_rate == 1 { 3 } else { magic_rate };
        if eff_rate <= 1 {
            return magic;
        }

        let base_ma_lv = tpl.level.clamp(1, 10);
        for slot in 0..6u64 {
            if splitmix(
                seed ^ 0x4D41_4749 ^ (slot.wrapping_add(1).wrapping_mul(0x9E37_79B9)),
            ) % eff_rate
                == 0
            {
                break;
            }
            let Some(line) = pick_slot(slot, base_ma_lv, &magic) else {
                break;
            };
            magic.push(line);
        }
        magic
    }

    /// Required level after the visible lines that lower it.
    fn reduced_req_level(base: i32, magic: &[MagicLine]) -> i32 {
        magic
            .iter()
            .step_by(2)
            .filter(|line| line.attr_id == 42)
            .fold(base, |req, line| (req * (100 - line.val).max(10) / 100).max(1))
    }

    fn build_equip_instance(
        tpl: &ItemTemplate,
        series: u8,
        mut magic: Vec<MagicLine>,
        uid: u32,
    ) -> ItemInstance {
        let seed = splitmix(u64::from(uid) ^ 0x4241_5345_524F_4C4C);
        let roll_base = |tag: u64, (vmin, vmax): (i32, i32)| -> i32 {
            let hi = vmax.max(vmin);
            let span = (hi as i64 - vmin as i64 + 1).max(1) as u64;
            vmin + (splitmix(seed ^ tag) % span) as i32
        };
        let min_dmg = roll_base(1, tpl.min_dmg_range);
        let max_dmg = roll_base(2, tpl.max_dmg_range).max(min_dmg);
        let defense = roll_base(3, tpl.defense_range);
        let max_durability = roll_base(4, tpl.max_durability_range);
        let attack_rating_pct = roll_base(5, tpl.attack_rating_pct_range);
        // Horses (`detail == 10`) never roll magic lines; store their SHXT base attributes in `magic`.
        if tpl.detail == 10 && magic.is_empty() && !tpl.base_attribs.is_empty() {
            for (i, &(attr_id, vmin, vmax)) in tpl.base_attribs.iter().enumerate() {
                let val = roll_base(0x100 + i as u64, (vmin, vmax));
                magic.push(MagicLine { attr_id, val, param3: 0 });
            }
        }
        let req_level = Self::reduced_req_level(tpl.req_level, &magic);
        let quality = if tpl.detail == 10 || magic.is_empty() { 0 } else { 1 };
        // Mirrors `KItemGenerator::Gen_Equipment` (`jx_linux_y` `0x08072df0`): keep template base price.
        let price = tpl.price;
        let indestructible = magic.iter().any(|m| m.attr_id == 43);
        let durability = if max_durability > 0 && !indestructible {
            max_durability
        } else {
            -1
        };

        let magic_level_sum: i32 = if tpl.detail == 10 {
            0
        } else {
            magic.iter().map(|_| tpl.level.clamp(1, 10)).sum()
        };
        ItemInstance {
            uid,
            name: tpl.name.clone(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: tpl.detail as u16,
            particular: tpl.particular as u16,
            series: series.min(4),
            level: tpl.level,
            req_level,
            req_sex: tpl.req_sex,
            req_str: tpl.req_str,
            req_dex: tpl.req_dex,
            req_vit: tpl.req_vit,
            req_eng: tpl.req_eng,
            req_series: tpl.req_series,
            req_faction: tpl.req_faction,
            quality,
            price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg,
            max_dmg,
            defense,
            attack_rating_pct,
            durability,
            max_durability,
            width: tpl.width,
            height: tpl.height,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum,
            base_price: tpl.price,
            magic,
            magic_times: Vec::new(),
        }
    }

    pub(crate) fn make_card_blue(&self, detail: u8, series: u8, uid: u32) -> Option<ItemInstance> {
        let templates: Vec<_> = self.templates.iter()
            .filter(|tpl| tpl.detail == detail && tpl.level == 10)
            .collect();
        let seed = splitmix(u64::from(uid));
        let tpl = templates.get((seed as usize).checked_rem(templates.len())?)?;
        let series = series.min(4);
        let magic = self.roll_equip_magic_with_levels(tpl, series, 0, 0, Some([10; 6]), seed);
        (!magic.is_empty()).then(|| Self::build_equip_instance(tpl, series, magic, uid))
    }

    /// The line of one row of `magicattriblevel.txt`, and the level of that row.
    fn roll_enchase_line(&self, lv: i16, slot: usize, seed: u64) -> Option<(MagicLine, i32)> {
        let row = self.enchase_rows.get(usize::try_from(lv).ok()?.checked_sub(1)?)?;
        let roll = |tag: u64, (min, max): (i32, i32)| {
            let span = (i64::from(max) - i64::from(min)).max(0) as u64 + 1;
            min + (splitmix(seed ^ tag ^ (slot as u64 + 1).wrapping_mul(0x94D0_49BB)) % span) as i32
        };
        let line =
            MagicLine { attr_id: row.attr_id, val: roll(0x5641_4C55, row.p1), param3: roll(0x5641_4C33, row.p3) };
        Some((line, row.level))
    }

    /// Huyền Tinh or an ore of the enchasing system; `attr` is the attribute ID that it carries.
    pub(crate) fn make_ore(&self, detail: u16, particular: u16, level: i32, series: u8, attr: i16, uid: u32) -> Option<ItemInstance> {
        let mut item = self.make_lua_item(ITEM_GENRE_MAGIC, detail, particular, level, 0, uid)?;
        item.series = series.min(4);
        item.ma_levels[0] = attr;
        Some(item)
    }

    /// The purple item that `src` becomes with `levels`. The original makes it again from the
    /// random seed of `src`, so the base values and the lines that were there stay the same.
    pub(crate) fn enchase_from(&self, src: &ItemInstance, levels: [i16; 6], uid: u32) -> Option<ItemInstance> {
        let tpl = self.find_equip_template(src.detail, src.particular, src.level)?;
        let mut item = self.build_purple(tpl, src.series, levels, splitmix(u64::from(uid) ^ 0x454E_4348), uid)?;
        item.min_dmg = src.min_dmg;
        item.max_dmg = src.max_dmg;
        item.defense = src.defense;
        item.attack_rating_pct = src.attack_rating_pct;
        item.max_durability = src.max_durability;
        if item.durability >= 0 {
            item.durability = item.max_durability;
        }
        if src.quality == QUALITY_PURPLE {
            for (slot, line) in item.magic.iter_mut().enumerate() {
                if let Some(old) = src.magic.get(slot).filter(|_| src.ma_levels[slot] == levels[slot]) {
                    *line = *old;
                }
            }
            item.req_level = Self::reduced_req_level(tpl.req_level, &item.magic);
        }
        Some(item)
    }

    /// `KItemGenerator::Gen_EnchasableEquipment` (`jx_linux_y` `0x08073120`): a plain item whose
    /// lines are the rows named by `levels`. The first empty slot ends the lines.
    fn build_purple(
        &self,
        tpl: &ItemTemplate,
        series: u8,
        levels: [i16; 6],
        seed: u64,
        uid: u32,
    ) -> Option<ItemInstance> {
        if tpl.detail >= 10 {
            return None;
        }
        let mut magic = Vec::new();
        let mut level_sum = 0;
        for (slot, &lv) in levels.iter().enumerate().take_while(|(_, lv)| **lv > 0) {
            let (line, level) = self.roll_enchase_line(lv, slot, seed)?;
            magic.push(line);
            level_sum += level;
        }
        let mut item = Self::build_equip_instance(tpl, series, magic, uid);
        item.quality = QUALITY_PURPLE;
        item.ma_levels = levels;
        item.magic_level_sum = level_sum;
        Some(item)
    }

    /// Different rows for the six slots, visible and hidden in turn, each of a random level.
    /// Fewer than six when no row is left for a slot.
    fn pick_enchase_rows(&self, seed: u64, fits: impl Fn(&EnchaseRow) -> bool) -> Vec<(i16, u16)> {
        let mut picked: Vec<(i16, u16)> = Vec::new();
        for slot in 0..6 {
            let rows: Vec<(i16, u16)> = (1..)
                .zip(&self.enchase_rows)
                .filter(|(_, r)| {
                    r.is_prefix == (slot % 2 == 0) && picked.iter().all(|(_, used)| *used != r.attr_id) && fits(r)
                })
                .map(|(row, r)| (row, r.attr_id))
                .collect();
            let pick = splitmix(seed ^ (slot as u64 + 1).wrapping_mul(0x517C_C1B7)) as usize;
            // Every attribute has the same number of rows, so this is fair between attributes.
            let Some(n) = pick.checked_rem(rows.len()) else {
                break;
            };
            picked.push(rows[n]);
        }
        picked
    }

    fn random_enchase_levels(&self, tpl: &ItemTemplate, series: u8, seed: u64) -> Option<[i16; 6]> {
        let rows = self.pick_enchase_rows(seed, |r| r.fits(tpl.detail.into(), tpl.particular.into(), series));
        let levels: Vec<i16> = rows.into_iter().map(|(row, _)| row).collect();
        levels.try_into().ok()
    }

    /// Level-10 ores for the slots of any item of one kind, first slot first.
    pub(crate) fn make_card_ores(&self, detail: u8, series: u8, mut next_uid: impl FnMut() -> u32) -> Vec<ItemInstance> {
        let kinds: std::collections::BTreeSet<u8> =
            self.templates.iter().filter(|t| t.detail == detail).map(|t| t.particular).collect();
        let seed = splitmix(u64::from(next_uid()) ^ 0x4F52_4553);
        let rows = self.pick_enchase_rows(seed, |r| kinds.iter().all(|p| r.fits(detail.into(), (*p).into(), series)));
        (200..).zip(rows).filter_map(|(kind, (_, attr))| self.make_ore(1, kind, 10, series, attr as i16, next_uid())).collect()
    }

    /// A random level-10 purple item of one kind: six lines, or six empty slots.
    /// Kim and Mộc armour have only two hidden lines, so a full item takes the asked
    /// element when it can and another one when it cannot.
    pub(crate) fn make_card_purple(&self, detail: u8, series: u8, filled: bool, uid: u32) -> Option<ItemInstance> {
        let templates: Vec<_> =
            self.templates.iter().filter(|tpl| tpl.detail == detail && tpl.level == 10).collect();
        let seed = splitmix(u64::from(uid) ^ 0x5055_5250);
        let tpl = templates.get((seed as usize).checked_rem(templates.len())?)?;
        let series = series.min(4);
        if !filled {
            return self.build_purple(tpl, series, [-1; 6], seed, uid);
        }
        let turn = (splitmix(seed) % 5) as u8;
        std::iter::once(series).chain((0..5).map(|i| (turn + i) % 5)).find_map(|series| {
            let levels = self.random_enchase_levels(tpl, series, seed)?;
            self.build_purple(tpl, series, levels, seed, uid)
        })
    }

    /// Builds an `ItemInstance` from Lua `AddItem(genre, detail, particular, level, series, luck)` parameters.
    pub fn make_lua_item(
        &self,
        genre: u8,
        detail: u16,
        particular: u16,
        level: i32,
        series: u8,
        uid: u32,
    ) -> Option<ItemInstance> {
        self.make_lua_item_with_luck(genre, detail, particular, level, series, 0, uid)
    }

    /// Builds an `ItemInstance` from Lua `AddItem(genre, detail, particular, level, series, luck)`,
    /// rolling blue magic attributes when `genre == ITEM_GENRE_EQUIP` and `luck > 0`.
    pub fn make_lua_item_with_luck(
        &self,
        genre: u8,
        detail: u16,
        particular: u16,
        level: i32,
        series: u8,
        luck: i32,
        uid: u32,
    ) -> Option<ItemInstance> {
        self.make_lua_item_with_levels(genre, detail, particular, level, series, luck, None, uid)
    }

    /// Builds an `ItemInstance` from Lua `AddItem(genre, detail, particular, level, series, luck, ma0..ma5)`,
    /// honoring explicit magic-attribute levels (`nItemLevel[0..6]`) per JX1 `KItemGenerator::Gen_MagicAttrib`.
    pub fn make_lua_item_with_levels(
        &self,
        genre: u8,
        detail: u16,
        particular: u16,
        level: i32,
        series: u8,
        luck: i32,
        magic_levels: Option<[i32; 6]>,
        uid: u32,
    ) -> Option<ItemInstance> {
        match genre {
            ITEM_GENRE_EQUIP => {
                let tpl = self.find_equip_template(detail, particular, level.max(1))?;
                let seed = (uid as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ ((detail as u64) << 16)
                    ^ ((particular as u64) << 8)
                    ^ (luck as u64);
                let has_explicit_ma = magic_levels.is_some_and(|lv| lv[0] > 0);
                // Mirrors `jx_linux_y::_lua_NewItem` (`0x0812d650`): 6-arg `AddItem` passes
                // `nMagicLevel = [0; 6]`, so luck alone never creates magic lines without `ma0..ma5`.
                let magic = if has_explicit_ma {
                    self.roll_equip_magic_with_levels(tpl, series.min(4), 0, luck, magic_levels, seed)
                } else {
                    Vec::new()
                };
                Some(Self::build_equip_instance(tpl, series.min(4), magic, uid))
            }
            ITEM_GENRE_MEDICINE => {
                self.make_potion(uid, detail.min(255) as u8, level.max(1), 1)
            }
            ITEM_GENRE_QUEST | ITEM_GENRE_TOWNPORTAL | ITEM_GENRE_MAGIC => {
                let tpl = self.find_simple_item(genre, detail, particular)?;
                Some(ItemInstance {
                    uid,
                    name: tpl.name.clone(),
                    genre: tpl.genre,
                    count: 1,
                    detail: tpl.detail,
                    particular: tpl.particular,
                    series: 0,
                    level: level.max(1),
                    req_level: 1,
                    req_sex: None,
                    req_str: 0,
                    req_dex: 0,
                    req_vit: 0,
                    req_eng: 0,
                    req_series: None,
                    req_faction: None,
                    quality: 0,
                    price: tpl.price,
                    icon: tpl.icon.clone(),
                    obj_idx: tpl.obj_idx,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    attack_rating_pct: 0,
                    durability: -1,
                    max_durability: 0,
                    width: tpl.width,
                    height: tpl.height,
                    grid_x: u8::MAX,
                    grid_y: u8::MAX,
                    grid_tab: 0,
                    gold_id: 0,
                    ma_levels: [0; 6],
                    gold_set_id: 0,
                    gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                    magic: Vec::new(),
                    magic_times: Vec::new(),
                })
            }
            _ => None,
        }
    }

    pub fn make_potion(&self, uid: u32, detail: u8, level: i32, count: u16) -> Option<ItemInstance> {
        let tpl = self.potion(detail, level)?;
        Some(ItemInstance {
            uid,
            name: tpl.name.clone(),
            genre: ITEM_GENRE_MEDICINE,
            count: count.clamp(1, POTION_MAX_STACK),
            detail: tpl.detail as u16,
            particular: 0,
            series: 0,
            level: tpl.level,
            req_level: 1,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 0,
            price: tpl.price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 1,
            height: 1,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: tpl
                .effects
                .iter()
                .map(|e| MagicLine {
                    attr_id: e.attr_id,
                    val: e.rate,
                    param3: 0,
                })
                .collect(),
            magic_times: tpl.effects.iter().map(|e| e.frames).collect(),
        })
    }

    /// Build a Hoàng Kim equipment instance from `settings/item/004/goldequip.txt` +
    /// `settings/item/004/magicattrib_ge.txt` (`gold_id` is 1-based, matching `AddGoldItem(0, gold_id)`).
    /// Rolls each magic line uniformly in `[p1_min, p1_max]` using `(seed, slot)`.
    pub fn make_gold_equip_by_id(&self, gold_id: i32, uid: u32, seed: u64) -> Option<ItemInstance> {
        if gold_id <= 0 {
            return None;
        }
        let tpl = self.gold_equips.get((gold_id - 1) as usize)?;
        let mut magic = Vec::with_capacity(6);
        for (slot, &idx) in tpl.magic_indices.iter().enumerate() {
            if idx <= 0 {
                continue;
            }
            let Some(row) = self.gold_magic_rows.get((idx - 1) as usize) else {
                continue;
            };
            if row.attr_id == 0 {
                continue;
            }
            let roll_range = |lo_raw: i32, hi_raw: i32, salt: u64| -> i32 {
                let lo = lo_raw.min(hi_raw);
                let hi = lo_raw.max(hi_raw);
                if lo == hi {
                    lo
                } else {
                    let span = (hi as i64 - lo as i64) as u64 + 1;
                    lo + (splitmix(seed ^ salt) % span) as i32
                }
            };
            let val = roll_range(
                row.p1_min,
                row.p1_max,
                ((slot as u64) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            );
            let param3 = roll_range(
                row.p3_min,
                row.p3_max,
                ((slot as u64) + 17).wrapping_mul(0xBF58_476D_1CE4_E5B9),
            );
            magic.push(MagicLine {
                attr_id: row.attr_id,
                val,
                param3,
            });
        }
        let durability = if tpl.max_durability > 0 {
            tpl.max_durability
        } else {
            -1
        };
        Some(ItemInstance {
            uid,
            name: tpl.name.clone(),
            genre: tpl.genre,
            count: 1,
            detail: tpl.detail,
            particular: tpl.particular,
            series: tpl.series,
            level: tpl.level,
            req_level: tpl.req_level,
            req_sex: tpl.req_sex,
            req_str: tpl.req_str,
            req_dex: tpl.req_dex,
            req_vit: tpl.req_vit,
            req_eng: tpl.req_eng,
            req_series: tpl.req_series,
            req_faction: tpl.req_faction,
            quality: 2,
            price: tpl.price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: tpl.min_dmg,
            max_dmg: tpl.max_dmg,
            defense: tpl.defense,
            attack_rating_pct: tpl.attack_rating_pct,
            durability,
            max_durability: tpl.max_durability,
            width: tpl.width.max(1),
            height: tpl.height.max(1),
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: tpl.gold_id,
            ma_levels: [0; 6],
            gold_set_id: tpl.set_id,
            gold_set_total: tpl.set_total,
            magic_level_sum: 0,
            base_price: tpl.price,
            magic,
            magic_times: Vec::new(),
        })
    }

    pub fn hydrate_item(&self, it: &mut ItemInstance) {
        if it.genre == ITEM_GENRE_MEDICINE {
            it.width = 1;
            it.height = 1;
            self.hydrate_medicine(it);
            return;
        }
        // Older saved horses can have no magic lines. Restore only an exact
        // template match and never overwrite persisted attributes.
        if it.genre == ITEM_GENRE_EQUIP && it.detail == 10 && it.magic.is_empty() {
            if let Some(tpl) = self.templates.iter().find(|tpl| {
                tpl.detail == 10 && tpl.particular == it.particular as u8 && tpl.level == it.level
            }) {
                it.magic = tpl
                    .base_attribs
                    .iter()
                    .map(|&(attr_id, min, max)| MagicLine { attr_id, val: (min + max) / 2, param3: 0 })
                    .collect();
            }
        }
        if it.genre == ITEM_GENRE_EQUIP && it.gold_id > 0 {
            if let Some(ge) = self.gold_equips.get((it.gold_id - 1) as usize) {
                it.gold_set_id = ge.set_id;
                it.gold_set_total = ge.set_total;
                if it.attack_rating_pct == 0 {
                    it.attack_rating_pct = ge.attack_rating_pct;
                }
                if it.req_str == 0 {
                    it.req_str = ge.req_str;
                }
                if it.req_dex == 0 {
                    it.req_dex = ge.req_dex;
                }
                if it.req_vit == 0 {
                    it.req_vit = ge.req_vit;
                }
                if it.req_eng == 0 {
                    it.req_eng = ge.req_eng;
                }
                if it.req_series.is_none() {
                    it.req_series = ge.req_series;
                }
                if it.req_faction.is_none() {
                    it.req_faction = ge.req_faction;
                }
                if it.icon.is_empty() && !ge.icon.is_empty() {
                    it.icon = ge.icon.clone();
                }
                it.width = ge.width.max(1);
                it.height = ge.height.max(1);
                if it.max_durability == 0 && ge.max_durability > 0 {
                    it.max_durability = ge.max_durability;
                    if it.durability < 0 {
                        it.durability = ge.max_durability;
                    }
                }
                return;
            }
        }
        if it.genre == ITEM_GENRE_EQUIP {
            let tpl = if it.detail < 10 {
                let d8 = it.detail as u8;
                let p8 = it.particular.min(255) as u8;
                self.templates
                    .iter()
                    .find(|t| t.detail == d8 && t.name == it.name)
                    .or_else(|| {
                        self.templates.iter().find(|t| {
                            t.detail == d8 && t.particular == p8 && t.level == it.level
                        })
                    })
                    .or_else(|| {
                        self.templates
                            .iter()
                            .find(|t| t.detail == d8 && t.level == it.level)
                    })
            } else {
                None
            };
            if let Some(tpl) = tpl {
                // Keep Gold item (quality == 2) names intact; sync legacy/stale names from catalog.
                if it.quality != 2 && !tpl.name.is_empty() && it.name != tpl.name {
                    it.name = tpl.name.clone();
                }
                if it.max_durability == 0 && tpl.max_durability > 0 {
                    it.max_durability = tpl.max_durability;
                    if it.durability < 0 {
                        it.durability = if it.is_indestructible() {
                            -1
                        } else {
                            tpl.max_durability
                        };
                    } else {
                        it.durability = it.durability.min(it.max_durability);
                    }
                }
                if it.width <= 1 && it.height <= 1 && (tpl.width > 1 || tpl.height > 1) {
                    it.width = tpl.width;
                    it.height = tpl.height;
                }
            }
            if it.width <= 1 && it.height <= 1 {
                let (dw, dh) = default_item_dims(it.genre, it.detail, it.particular);
                it.width = dw;
                it.height = dh;
            }
            it.width = it.width.clamp(1, BAG_GRID_W as u8);
            it.height = it.height.clamp(1, BAG_GRID_H as u8);
        }
    }

    pub fn hydrate_medicine(&self, it: &mut ItemInstance) {
        if it.genre != ITEM_GENRE_MEDICINE {
            return;
        }
        if let Some(tpl) = self.potion(it.detail as u8, it.level) {
            it.magic = tpl
                .effects
                .iter()
                .map(|e| MagicLine {
                    attr_id: e.attr_id,
                    val: e.rate,
                    param3: 0,
                })
                .collect();
            it.magic_times = tpl.effects.iter().map(|e| e.frames).collect();
            if it.icon.is_empty() {
                it.icon = tpl.icon.clone();
            }
            if it.price <= 0 {
                it.price = tpl.price;
            }
        }
    }

    pub fn make_horse(uid: u32, name: &str, level: i32, icon: &str) -> ItemInstance {
        ItemInstance {
            uid,
            name: name.to_string(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 10,
            particular: 0,
            series: 0,
            level,
            req_level: 1,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 2,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 2,
            height: 3,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            price: 50000,
            obj_idx: 40,
            icon: icon.to_string(),
            magic: vec![
                MagicLine { attr_id: 111, val: 60, param3: 0 }, // Tốc độ di chuyển +60%
                MagicLine { attr_id: 85, val: 500, param3: 0 }, // Sinh lực +500
            ],
            magic_times: Vec::new(),
        }
    }

    /// Build the iconic VLTK 1 Hoàng Kim set (Định Quốc + An Bang + Hoàng Kim Vũ Khí).
    pub fn make_gold_set(sex: u8, alloc_uid: &mut impl FnMut() -> u32) -> Vec<ItemInstance> {
        let is_female = sex == 1;
        let cap_icon = if is_female {
            r"\spr\item\equip\cap\obj-fm-cap20-3.spr"
        } else {
            r"\spr\item\equip\cap\obj-ma-cap20-3.spr"
        };
        let armor_icon = if is_female {
            r"\spr\item\equip\armor\obj-fm-cloth20-3.spr"
        } else {
            r"\spr\item\equip\armor\obj-ma-cloth20-3.spr"
        };
        vec![
            ItemInstance {
                uid: alloc_uid(),
                name: "Định Quốc Ô Sa Phát Quán".to_string(),
                genre: ITEM_GENRE_EQUIP,
                count: 1,
                detail: 7,
                particular: 0,
                series: 0,
                level: 10,
                req_level: 1,
                req_sex: Some(sex),
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 500_000,
                icon: cap_icon.to_string(),
                obj_idx: 18,
                min_dmg: 0,
                max_dmg: 0,
                defense: 120,
                attack_rating_pct: 0,
                durability: -1, // Có dòng 43: Không thể phá hủy
                max_durability: 25,
                width: 2,
                height: 2,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 85, val: 200, param3: 0 },  // Sinh lực tối đa +200
                    MagicLine { attr_id: 114, val: 15, param3: 0 },  // Kháng tất cả +15%
                    MagicLine { attr_id: 139, val: 1, param3: 0 },   // Kỹ năng vốn có +1
                    MagicLine { attr_id: 43, val: 1, param3: 0 },    // Không thể phá hủy
                ],
                magic_times: Vec::new(),
            },
            ItemInstance {
                uid: alloc_uid(),
                name: "Định Quốc Thanh Sa Trường Sam".to_string(),
                genre: ITEM_GENRE_EQUIP,
                count: 1,
                detail: 2,
                particular: 0,
                series: 2,
                level: 10,
                req_level: 1,
                req_sex: Some(sex),
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 800_000,
                icon: armor_icon.to_string(),
                obj_idx: 22,
                min_dmg: 0,
                max_dmg: 0,
                defense: 260,
                attack_rating_pct: 0,
                durability: 60,
                max_durability: 60,
                width: 2,
                height: 3,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 85, val: 260, param3: 0 },  // Sinh lực tối đa +260
                    MagicLine { attr_id: 114, val: 20, param3: 0 },  // Kháng tất cả +20%
                    MagicLine { attr_id: 104, val: 25, param3: 0 },  // Phòng thủ vật lý +25%
                    MagicLine { attr_id: 113, val: 40, param3: 0 },  // Thời gian phục hồi +40%
                ],
                magic_times: Vec::new(),
            },
            ItemInstance {
                uid: alloc_uid(),
                name: "Thiên Quang Băng Hàn Kiếm".to_string(),
                genre: ITEM_GENRE_EQUIP,
                count: 1,
                detail: 0,
                particular: 0,
                series: 2,
                level: 10,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 1_200_000,
                icon: r"\spr\item\equip\closeweapon\obj-sword24.spr".to_string(),
                obj_idx: 4,
                min_dmg: 85,
                max_dmg: 145,
                defense: 0,
                attack_rating_pct: 0,
                durability: 80,
                max_durability: 80,
                width: 1,
                height: 3,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 115, val: 30, param3: 0 },  // Tốc độ xuất chiêu +30%
                    MagicLine { attr_id: 126, val: 120, param3: 0 }, // Sát thương vật lý +120%
                    MagicLine { attr_id: 123, val: 65, param3: 0 },  // Băng sát ngoại công +65
                    MagicLine { attr_id: 136, val: 8, param3: 0 },   // Hút sinh lực 8%
                    MagicLine { attr_id: 137, val: 6, param3: 0 },   // Hút nội lực 6%
                    MagicLine { attr_id: 139, val: 2, param3: 0 },   // Kỹ năng vốn có +2
                ],
                magic_times: Vec::new(),
            },
            ItemInstance {
                uid: alloc_uid(),
                name: "An Bang Băng Tinh Thạch Hạng Liên".to_string(),
                genre: ITEM_GENRE_EQUIP,
                count: 1,
                detail: 4,
                particular: 0,
                series: 2,
                level: 10,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 900_000,
                icon: r"\spr\item\equip\nick\obj-neck15.spr".to_string(),
                obj_idx: 26,
                min_dmg: 0,
                max_dmg: 0,
                defense: 0,
                attack_rating_pct: 0,
                durability: -1,
                max_durability: 0,
                width: 2,
                height: 1,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 114, val: 25, param3: 0 },  // Kháng tất cả +25%
                    MagicLine { attr_id: 85, val: 180, param3: 0 },  // Sinh lực tối đa +180
                    MagicLine { attr_id: 89, val: 180, param3: 0 },  // Nội lực tối đa +180
                    MagicLine { attr_id: 139, val: 1, param3: 0 },   // Kỹ năng vốn có +1
                ],
                magic_times: Vec::new(),
            },
            ItemInstance {
                uid: alloc_uid(),
                name: "An Bang Kê Huyết Thạch Giới Chỉ".to_string(),
                genre: ITEM_GENRE_EQUIP,
                count: 1,
                detail: 3,
                particular: 0,
                series: 3,
                level: 10,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 650_000,
                icon: r"\spr\item\equip\ring\obj-ring10.spr".to_string(),
                obj_idx: 25,
                min_dmg: 0,
                max_dmg: 0,
                defense: 0,
                attack_rating_pct: 0,
                durability: -1,
                max_durability: 0,
                width: 1,
                height: 1,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 85, val: 150, param3: 0 },  // Sinh lực tối đa +150
                    MagicLine { attr_id: 102, val: 30, param3: 0 },  // Kháng hỏa +30%
                    MagicLine { attr_id: 110, val: 40, param3: 0 },  // Thời gian choáng -40%
                    MagicLine { attr_id: 134, val: 12, param3: 0 },  // Chuyển hóa sát thương thành nội lực +12%
                ],
                magic_times: Vec::new(),
            },
            ItemInstance {
                uid: alloc_uid(),
                name: "Định Quốc Xích Quyên Nhuyễn Hài".to_string(),
                genre: ITEM_GENRE_EQUIP,
                count: 1,
                detail: 5,
                particular: 0,
                series: 4,
                level: 10,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 700_000,
                icon: r"\spr\item\equip\boots\obj-shoes20.spr".to_string(),
                obj_idx: 28,
                min_dmg: 0,
                max_dmg: 0,
                defense: 95,
                attack_rating_pct: 0,
                durability: 50,
                max_durability: 50,
                width: 2,
                height: 2,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 111, val: 40, param3: 0 },  // Tốc độ di chuyển +40%
                    MagicLine { attr_id: 150, val: 25, param3: 0 },  // Né tránh +25%
                    MagicLine { attr_id: 106, val: 40, param3: 0 },  // Thời gian làm chậm -40%
                    MagicLine { attr_id: 85, val: 160, param3: 0 },  // Sinh lực tối đa +160
                ],
                magic_times: Vec::new(),
            },
        ]
    }

    /// Build sect-specific Hoàng Kim weapons matching authentic VLTK 1 `EqtLimit` requirements.
    pub fn make_sect_gold_weapons(faction: &str, alloc_uid: &mut impl FnMut() -> u32) -> Vec<ItemInstance> {
        let mk = |uid: u32, name: &str, detail: u8, particular: u8, series: u8, icon: &str| {
            let (width, height) = default_item_dims(0, detail as u16, particular as u16);
            ItemInstance {
                uid,
                genre: 0,
                count: 1,
                name: name.to_string(),
                detail: detail as u16,
                particular: particular as u16,
                series,
                level: 10,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 2,
                price: 1_200_000,
                icon: icon.to_string(),
                obj_idx: 4,
                min_dmg: 85,
                max_dmg: 145,
                defense: 0,
                attack_rating_pct: 0,
                durability: 80,
                max_durability: 80,
                width,
                height,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![
                    MagicLine { attr_id: 115, val: 30, param3: 0 },
                    MagicLine { attr_id: 126, val: 120, param3: 0 },
                    MagicLine { attr_id: 123, val: 65, param3: 0 },
                    MagicLine { attr_id: 136, val: 8, param3: 0 },
                    MagicLine { attr_id: 137, val: 6, param3: 0 },
                    MagicLine { attr_id: 139, val: 2, param3: 0 },
                ],
                magic_times: Vec::new(),
            }
        };
        match faction {
            "唐门" => vec![
                mk(alloc_uid(), "Thiên Quang Đơn Chỉ Phi Đao", 1, 1, 1, r"\spr\item\equip\rangeweapon\obj-adart12.spr"),
                mk(alloc_uid(), "Thiên Quang Hoa Vũ Mạn Thiên (Nỏ)", 1, 2, 1, r"\spr\item\equip\rangeweapon\obj-adart26.spr"),
                mk(alloc_uid(), "Băng Hàn Phi Tinh Tiêu", 1, 0, 1, r"\spr\item\equip\rangeweapon\obj-adart04.spr"),
            ],
            "五毒教" => vec![
                mk(alloc_uid(), "U Minh Huyết Sát Đao", 0, 1, 1, r"\spr\item\equip\closeweapon\obj-blade24.spr"),
            ],
            "少林派" => vec![
                mk(alloc_uid(), "Mộng Long Huyền Thiết Đao", 0, 1, 0, r"\spr\item\equip\closeweapon\obj-blade24.spr"),
                mk(alloc_uid(), "Phục Ma Kim Cang Côn", 0, 2, 0, r"\spr\item\equip\closeweapon\obj-staff13.spr"),
            ],
            "天王帮" => vec![
                mk(alloc_uid(), "Kế Nghiệp Hỏa Long Thương", 0, 3, 0, r"\spr\item\equip\closeweapon\obj-spear23.spr"),
                mk(alloc_uid(), "Hám Thiên Phá Quân Đao", 0, 1, 0, r"\spr\item\equip\closeweapon\obj-blade24.spr"),
                mk(alloc_uid(), "Ngự Long Lôi Chùy", 0, 4, 0, r"\spr\item\equip\closeweapon\obj-staff04.spr"),
            ],
            "翠烟门" => vec![
                mk(alloc_uid(), "Tê Hoàng Phụng Nghi Đao", 0, 1, 2, r"\spr\item\equip\closeweapon\obj-blade24.spr"),
                mk(alloc_uid(), "Bích Hải Song Đao", 0, 5, 2, r"\spr\item\equip\closeweapon\obj-blade24.spr"),
            ],
            "丐帮" => vec![
                mk(alloc_uid(), "Địch Khái Đả Cẩu Bổng", 0, 2, 3, r"\spr\item\equip\closeweapon\obj-staff13.spr"),
            ],
            "天忍教" => vec![
                mk(alloc_uid(), "Ma Sát Huyết Long Thương", 0, 3, 3, r"\spr\item\equip\closeweapon\obj-spear23.spr"),
            ],
            "昆仑派" => vec![
                mk(alloc_uid(), "Sương Tinh Huyền Thiết Đao", 0, 1, 4, r"\spr\item\equip\closeweapon\obj-blade24.spr"),
                mk(alloc_uid(), "Lôi Khung Thái Ất Kiếm", 0, 0, 4, r"\spr\item\equip\closeweapon\obj-sword24.spr"),
            ],
            _ => vec![
                mk(alloc_uid(), "Thiên Quang Băng Hàn Kiếm", 0, 0, 2, r"\spr\item\equip\closeweapon\obj-sword24.spr"),
            ],
        }
    }


    #[allow(dead_code)]
    pub fn roll_money_drop(npc_level: i16, seed: u64) -> i32 {
        let lv = (npc_level as i32).clamp(1, 100);
        let r = splitmix(seed ^ 0x4D4F_4E45);
        if (r % 100) >= 20 {
            return 0;
        }
        15 + (lv - 1) * 8 + ((r >> 8) % 26) as i32
    }

    /// Rolls ground money according to `[Main] MoneyRate` and `MoneyScale` from the NPC's
    /// drop-rate INI (`npcdroprate.ini` / `armydroprate.ini`), returning `0` when no money drops.
    /// Resolves the active `DropRateTable`: boss/special `DropRateFile` (outside `settings/item/`)
    /// takes priority; otherwise `MapList.ini`'s `<world_id>_NormalDropRate` applies, falling back
    /// to `drop_file` and finally `settings/item/npcdroprate.ini`.
    pub fn resolve_drop_table(
        &self,
        world_id: Option<i32>,
        drop_file: Option<&str>,
    ) -> Option<&DropRateTable> {
        let default_key = jx_data::normalize(r"\settings\item\npcdroprate.ini");
        let norm_df = drop_file
            .filter(|s| !s.trim().is_empty())
            .map(jx_data::normalize);
        if let Some(ref k) = norm_df {
            if !k.starts_with("settings/item/") {
                if let Some(t) = self.drop_rates.get(k) {
                    return Some(t);
                }
            }
        }
        if let Some(wid) = world_id {
            if let Some(map_key) = self.map_normal_drop_rates.get(&wid) {
                if let Some(t) = self.drop_rates.get(map_key) {
                    return Some(t);
                }
            }
        }
        norm_df
            .and_then(|k| self.drop_rates.get(&k))
            .or_else(|| self.drop_rates.get(&default_key))
    }

    /// Returns `(money_rate, money_scale)` from the resolved drop table.
    pub fn money_drop_params_for_world(&self, world_id: i32, drop_file: Option<&str>) -> (i32, i32) {
        self.resolve_drop_table(Some(world_id), drop_file)
            .map(|t| (t.money_rate.clamp(0, 100), t.money_scale.max(0)))
            .unwrap_or((20, 50))
    }

    /// Exact match to `jx_linux_y::KNpc::LoseMoney` (`0x08097780`):
    /// `nMoney = (pDropRate->nMoneyScale * m_CurrentExperience) / 100` (at default 100% global money rate).
    pub fn roll_money_amount_for_world(
        &self,
        world_id: i32,
        drop_file: Option<&str>,
        npc_exp: i32,
    ) -> i32 {
        let (_, money_scale) = self.money_drop_params_for_world(world_id, drop_file);
        if npc_exp <= 0 || money_scale <= 0 {
            return 0;
        }
        ((money_scale as i64 * npc_exp as i64) / 100).max(0) as i32
    }

    pub fn roll_money_drop_from_file(
        &self,
        drop_file: Option<&str>,
        npc_level: i16,
        seed: u64,
    ) -> i32 {
        self.roll_money_drop_inner(None, drop_file, npc_level, seed)
    }

    #[allow(dead_code)]
    pub fn roll_money_drop_for_world(
        &self,
        world_id: i32,
        drop_file: Option<&str>,
        npc_level: i16,
        seed: u64,
    ) -> i32 {
        self.roll_money_drop_inner(Some(world_id), drop_file, npc_level, seed)
    }

    fn roll_money_drop_inner(
        &self,
        world_id: Option<i32>,
        drop_file: Option<&str>,
        npc_level: i16,
        seed: u64,
    ) -> i32 {
        let table = self.resolve_drop_table(world_id, drop_file);
        let (money_rate, money_scale) = table
            .map(|t| (t.money_rate.clamp(0, 100), t.money_scale.max(1)))
            .unwrap_or((20, 50));
        if money_rate <= 0 {
            return 0;
        }
        let roll_pct = (splitmix(seed ^ 0x4D4F_4E45) % 100) as i32;
        if roll_pct >= money_rate {
            return 0;
        }
        let lv = (npc_level as i32).clamp(1, 100);
        let span = ((lv * money_scale) / 50).max(1) as u64;
        let base = ((lv * money_scale) / 10).max(1);
        let jitter = (splitmix(seed ^ 0x5343_414C) % span) as i32;
        (base + jitter).max(1)
    }

    pub fn roll_equip_drop(&self, npc_level: i16, uid: u32, seed: u64) -> Option<ItemInstance> {
        self.roll_equip_drop_from_file(None, npc_level, uid, seed)
    }

    /// Mirrors `KNpc::LoseSingleItem` (`KNpc.cpp:4920`) + `KItemGenerator::Gen_Equipment`.
    /// Reads `[Main]` and `[1..Count]` from the NPC's `DropRateFile` (defaulting to `npcdroprate.ini`).
    pub fn roll_equip_drop_from_file(
        &self,
        drop_file: Option<&str>,
        npc_level: i16,
        uid: u32,
        seed: u64,
    ) -> Option<ItemInstance> {
        self.roll_equip_drop_inner(None, drop_file, npc_level, None, 0, uid, seed)
    }

    pub fn roll_equip_drop_for_world(
        &self,
        world_id: i32,
        drop_file: Option<&str>,
        npc_level: i16,
        uid: u32,
        seed: u64,
    ) -> Option<ItemInstance> {
        self.roll_equip_drop_inner(Some(world_id), drop_file, npc_level, None, 0, uid, seed)
    }

    pub fn roll_equip_drop_for_world_with_luck_and_series(
        &self,
        world_id: i32,
        drop_file: Option<&str>,
        npc_level: i16,
        npc_series: u8,
        luck: i32,
        uid: u32,
        seed: u64,
    ) -> Option<ItemInstance> {
        self.roll_equip_drop_inner(
            Some(world_id),
            drop_file,
            npc_level,
            Some(npc_series),
            luck.max(0),
            uid,
            seed,
        )
    }

    #[allow(dead_code)]
    pub fn roll_equip_drop_for_world_with_luck(
        &self,
        world_id: i32,
        drop_file: Option<&str>,
        npc_level: i16,
        luck: i32,
        uid: u32,
        seed: u64,
    ) -> Option<ItemInstance> {
        self.roll_equip_drop_inner(Some(world_id), drop_file, npc_level, None, luck.max(0), uid, seed)
    }

    fn roll_equip_drop_inner(
        &self,
        world_id: Option<i32>,
        drop_file: Option<&str>,
        npc_level: i16,
        npc_series: Option<u8>,
        luck: i32,
        uid: u32,
        seed: u64,
    ) -> Option<ItemInstance> {
        let table = self.resolve_drop_table(world_id, drop_file);

        let (tpl, magic_rate) = if let Some(table) = table {
            let n_rand = (splitmix(seed ^ 0x4954_454D) % (table.rand_range as u64)) as i32;
            let mut acc = 0i32;
            let mut chosen: Option<DropItemParam> = None;
            for &entry in &table.items {
                if n_rand >= acc && n_rand < acc + entry.rate {
                    chosen = Some(entry);
                    break;
                }
                acc = acc.saturating_add(entry.rate);
            }
            let entry = chosen?;

            // Mirror `KNpc::LoseSingleItem` level calculation, clamped >= 1 so Lv1 mobs drop Grade-1 gear
            let mut max_lv = (npc_level as i32 / table.max_item_level_scale)
                .clamp(table.min_item_level, table.max_item_level);
            let mut min_lv = (npc_level as i32 / table.min_item_level_scale)
                .clamp(table.min_item_level, table.max_item_level);
            if max_lv < min_lv {
                std::mem::swap(&mut min_lv, &mut max_lv);
            }
            let span = (max_lv - min_lv + 1).max(1) as u64;
            let item_level = min_lv + (splitmix(seed ^ 0x4C45_564C) % span) as i32;

            if entry.genre == ITEM_GENRE_MEDICINE {
                let med_lv = item_level.clamp(1, 5);
                return self.make_potion(uid, entry.detail.min(255) as u8, med_lv, 1);
            }
            if entry.genre == ITEM_GENRE_QUEST
                || entry.genre == ITEM_GENRE_TOWNPORTAL
                || entry.genre == ITEM_GENRE_MAGIC
            {
                let simple = self.find_simple_item(entry.genre, entry.detail, entry.particular)?;
                return Some(ItemInstance {
                    uid,
                    name: simple.name.clone(),
                    genre: simple.genre,
                    count: 1,
                    detail: simple.detail,
                    particular: simple.particular,
                    series: 0,
                    level: item_level.max(1),
                    req_level: 1,
                    req_sex: None,
                    req_str: 0,
                    req_dex: 0,
                    req_vit: 0,
                    req_eng: 0,
                    req_series: None,
                    req_faction: None,
                    quality: 0,
                    price: simple.price,
                    icon: simple.icon.clone(),
                    obj_idx: simple.obj_idx,
                    min_dmg: 0,
                    max_dmg: 0,
                    defense: 0,
                    attack_rating_pct: 0,
                    durability: -1,
                    max_durability: 0,
                    width: simple.width,
                    height: simple.height,
                    grid_x: u8::MAX,
                    grid_y: u8::MAX,
                    grid_tab: 0,
                    gold_id: 0,
                    ma_levels: [0; 6],
                    gold_set_id: 0,
                    gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
                    magic: Vec::new(),
                    magic_times: Vec::new(),
                });
            }
            if entry.genre != ITEM_GENRE_EQUIP {
                return None;
            }
            let tpl = self.find_equip_template(entry.detail, entry.particular, item_level)?;
            (tpl, table.magic_rate.max(1) as u64)
        } else {
            if self.templates.is_empty() {
                return None;
            }
            let r0 = splitmix(seed ^ 0x4954_454D);
            if (r0 % 100) >= 65 {
                return None;
            }
            let max_lv = ((npc_level as i32 + 9) / 10).clamp(1, 5);
            let pool: Vec<&ItemTemplate> = self
                .templates
                .iter()
                .filter(|t| t.detail < 10 && t.level <= max_lv)
                .collect();
            let cand = if pool.is_empty() {
                self.templates.iter().filter(|t| t.detail < 10).collect()
            } else {
                pool
            };
            if cand.is_empty() {
                return None;
            }
            let r1 = splitmix(seed ^ 0x5049_434B);
            (cand[(r1 as usize) % cand.len()], 3u64)
        };

        // Verified against `jx_linux_y::gGenRandomItem` (`0x08094c40`):
        // inherit NPC `m_Series` when in 0..=4, else fall back to random 0..5.
        let series = npc_series
            .filter(|&s| s <= 4)
            .unwrap_or_else(|| (splitmix(seed ^ 0x5345_5249) % 5) as u8);
        let magic = self.roll_equip_magic(tpl, series, magic_rate, luck, seed);
        Some(Self::build_equip_instance(tpl, series, magic, uid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn server_data() -> Option<DataRoot> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn loads_real_jx_equipment_tables_covering_all_slots() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        assert!(cat.templates.len() >= 300, "loaded only {} templates", cat.templates.len());
        assert!(cat.magic_rows.len() >= 150, "loaded only {} magic rows", cat.magic_rows.len());
        for d in 0..=9u8 {
            assert!(
                cat.templates.iter().any(|t| t.detail == d),
                "missing detail type {d}"
            );
            assert!(!equip_slots_for_detail(d as u16).is_empty());
        }
        assert!(cat.templates.iter().any(|t| t.req_sex == Some(0)), "expected male-only items");
        assert!(cat.templates.iter().any(|t| t.req_sex == Some(1)), "expected female-only items");
        // Verify closed five-element generation cycle: Kim(0)->Thủy(2)->Mộc(1)->Hỏa(3)->Thổ(4)->Kim(0)
        for s in 0..5u8 {
            let src = accrued_by(s);
            assert!(accrues(src, s));
            for other in 0..5u8 {
                assert_eq!(accrues(other, s), other == src);
            }
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn rolls_money_and_equippable_lv1_drops() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let mut saw_item = false;
        let mut saw_lv1_wearable = false;
        let mut saw_money = false;
        for seed in 1..=2000u64 {
            let cash = cat.roll_money_drop_from_file(None, 1, seed);
            if cash > 0 {
                saw_money = true;
            }
            if let Some(it) = cat.roll_equip_drop(1, seed as u32, seed) {
                saw_item = true;
                assert!(it.series < 5);
                assert!(it.req_level <= 10, "unexpected req_level {:?}", it);
                if it.req_level <= 5 {
                    saw_lv1_wearable = true;
                }
            }
        }
        assert!(
            saw_item && saw_lv1_wearable && saw_money,
            "expected money and equipment drops from SHXT 2006 npcdroprate.ini"
        );
    }


    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn money_drop_respects_money_rate_and_money_scale_from_ini() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let mut zero_count = 0usize;
        let mut positive_count = 0usize;
        for seed in 1..=500u64 {
            let amt = cat.roll_money_drop_from_file(None, 25, seed);
            if amt == 0 {
                zero_count += 1;
            } else {
                positive_count += 1;
                assert!(amt >= 1, "positive money drop should be >= 1, got {amt}");
            }
        }
        assert!(zero_count > 0 && positive_count > 0, "expected mixed money drops per MoneyRate, got zero={zero_count} pos={positive_count}");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn loads_potions_from_potion_txt() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        assert!(cat.potions.len() >= 25, "expected at least 25 rows in potion.txt, got {}", cat.potions.len());
        assert!(cat.potions.iter().all(|p| p.price > 0 && !p.icon.is_empty()));

        let hp1 = cat.potion(0, 1).expect("Kim Sáng Tiểu");
        assert!(hp1.price > 0);
        assert!(!hp1.icon.is_empty());

        let y1 = cat.potion(2, 1).expect("Thừa Tiên Mật Tiểu");
        assert!(y1.price > 0);
        assert!(!y1.effects.is_empty());

        let y5 = cat.potion(2, 5).expect("Ngũ Hoa Ngọc Lộ Hoàn");
        assert!(y5.price > 0);
        assert!(!y5.icon.is_empty());
        assert!(!y5.effects.is_empty());
        let stack = cat.make_potion(500, 2, 5, 5).expect("make_potion");
        assert!(!stack.protocol_fields(0).is_empty());

        // Verify base attribute type 31 (durability) loads for melee/range/armor/helm/belt/boot/cuff
        for d in [0u8, 1, 2, 5, 6, 7, 8] {
            assert!(
                cat.templates.iter().any(|t| t.detail == d && t.max_durability > 0),
                "expected positive max_durability for detail {d}"
            );
        }

        // Verify data-driven buysell.txt + goods.txt resolution (SHXT 2006)
        assert!(cat.shop_contains(21, 2)); // 金创药（中）
        assert!(cat.shop_contains(23, 136)); // 蓑衣 (armor)
        assert!(cat.shop_contains(64, 226)); // 木簪 (helm)
        assert!(cat.shop_contains(23, 446)); // 土地符 (TownPortal)
        let (armor_it, armor_price) = cat.make_good_instance(136, 901).expect("make armor good 136");
        assert_eq!(armor_it.genre, ITEM_GENRE_EQUIP);
        assert_eq!(armor_it.detail, 2);
        assert_eq!(armor_price, 100);
        let (tp_it, tp_price) = cat.make_good_instance(446, 902).expect("make townportal good 446");
        assert_eq!(tp_it.genre, ITEM_GENRE_TOWNPORTAL);
        assert_eq!(tp_price, 500);
        assert_eq!(armor_it.sell_price(), 25); // 100 / 4
        assert_eq!(tp_it.sell_price(), 125); // 500 / 4
        let mut tp_stack = tp_it.clone();
        tp_stack.count = 4;
        assert_eq!(tp_stack.sell_price(), 500);
    }

    #[test]
    fn sell_price_rounds_on_full_stack_353() {
        let mut it = ItemCatalog::make_horse(1, "test", 1, "a.spr");
        it.genre = 1; // sellable potion/misc
        it.price = 0;
        it.count = 1;
        assert_eq!(it.sell_price(), 0);
        it.price = 3;
        it.count = 1;
        assert_eq!(it.sell_price(), 0);
        it.count = 10;
        assert_eq!(it.sell_price(), 7);
    }

    #[test]
    fn sell_price_for_qty_rounds_low_price_items_475() {
        let mut it = ItemCatalog::make_horse(1, "test", 1, "a.spr");
        it.genre = 1; // sellable potion/misc
        it.count = 10;
        it.price = 1;
        assert_eq!(it.sell_price(), 2); // 10 / 4
        assert_eq!(it.sell_price_for_qty(1), 0);
        assert_eq!(it.sell_price_for_qty(3), 0);
        assert_eq!(it.sell_price_for_qty(4), 1);
        assert_eq!(it.sell_price_for_qty(7), 1);
        it.price = 3;
        assert_eq!(it.sell_price(), 7); // 30 / 4
        assert_eq!(it.sell_price_for_qty(1), 0);
        assert_eq!(it.sell_price_for_qty(2), 1);
        assert_eq!(it.sell_price_for_qty(3), 2);
        assert_eq!(it.sell_price_for_qty(10), 7);
        it.genre = ITEM_GENRE_QUEST;
        assert_eq!(it.sell_price_for_qty(10), 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn ktc_shop_zero_loads_magicscript_questkey_and_resolves_coin_as_silver() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let ktc = cat.shops.get(&0).expect("shop 0 (Kỳ Trân Các) should exist");
        assert!(ktc.len() >= 50, "expected >=50 KTC items, got {}", ktc.len());
        // Every item in KTC must instantiate cleanly with positive silver price
        for (i, &gid) in ktc.iter().enumerate() {
            let (it, price) = cat
                .make_good_instance(gid, 1000 + i as u32)
                .unwrap_or_else(|| panic!("KTC good {gid} failed to instantiate"));
            assert!(!it.name.is_empty(), "empty name for KTC good {gid}");
            assert!(price > 0, "non-positive price for KTC good {gid}");
        }
        // Spot-check coin->silver (1 xu = 1 lượng) on Hồi thành phù (lớn) (gid=1457, 60 xu, particular=1083)
        // and Tinh Hồng Bảo Thạch (gid=557, 15 xu, detail=353)
        let (htp, htp_price) = cat.make_good_instance(1457, 2001).expect("gid 1457");
        assert_eq!(htp.genre, ITEM_GENRE_MAGIC);
        assert_eq!(htp.particular, 1083);
        assert_eq!(htp_price, 60 * KTC_COIN_TO_SILVER);

        let (thbt, thbt_price) = cat.make_good_instance(557, 2002).expect("gid 557");
        assert_eq!(thbt.genre, ITEM_GENRE_QUEST);
        assert_eq!(thbt.detail, 353);
        assert_eq!(thbt_price, 15 * KTC_COIN_TO_SILVER);
    }


    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn map_normal_drop_rate_drops_fresh_meat_on_baling_world_53() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let cat = ItemCatalog::load(&root);
        assert!(
            cat.map_normal_drop_rates.contains_key(&53),
            "MapList.ini should register 53_NormalDropRate"
        );
        assert_eq!(
            cat.item_script(ITEM_GENRE_MAGIC, 1, 392),
            Some(r"\script\item\collectmeat.lua")
        );
        assert!(
            cat.find_simple_item(ITEM_GENRE_QUEST, 951, 1).is_none(),
            "missing questkey Detail=951 must not fall back to Thúy Vũ Trâm"
        );
        let mut meat_drops = 0usize;
        for seed in 1u64..=400 {
            if let Some(it) = cat.roll_equip_drop_for_world(
                53,
                Some(r"\settings\item\npcdroprate.ini"),
                1,
                seed as u32,
                seed.wrapping_mul(0x9E37_79B9),
            ) {
                assert_ne!(
                    it.name, "Thúy Vũ Trâm",
                    "Tet event drops (951..955) must not drop or fall back to Thúy Vũ Trâm"
                );
                if it.genre == ITEM_GENRE_MAGIC && it.detail == 1 && it.particular == 392 {
                    meat_drops += 1;
                    assert_eq!(it.name, "Thịt tươi");
                }
            }
        }
        assert!(
            meat_drops > 20,
            "expected Thịt tươi (6,1,392) to drop regularly on world 53 via npcdroprate10.ini, got {meat_drops}/400"
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn magic_rate_one_rolls_blue_gear_on_world_53_and_lua_luck_works() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let cat = ItemCatalog::load(&root);
        let mut white_eq = 0usize;
        let mut blue_eq = 0usize;
        let mut max_lines = 0usize;
        for seed in 1u64..=1200 {
            if let Some(it) = cat.roll_equip_drop_for_world(
                53,
                Some(r"\settings\item\npcdroprate.ini"),
                5,
                seed as u32,
                seed.wrapping_mul(0x517C_C1B7_2722_0A95),
            ) {
                if it.genre == ITEM_GENRE_EQUIP {
                    if it.magic.is_empty() {
                        assert_eq!(it.quality, 0);
                        white_eq += 1;
                    } else {
                        assert_eq!(it.quality, 1);
                        assert!(it.magic.len() <= 6);
                        blue_eq += 1;
                        max_lines = max_lines.max(it.magic.len());
                    }
                }
            }
        }
        assert!(
            blue_eq > 0 && white_eq > 0,
            "expected both blue and white gear on world 53 with MagicRate=1, got blue={blue_eq}, white={white_eq}"
        );
        assert!(
            max_lines >= 2,
            "expected multi-line blue gear on world 53, got max_lines={max_lines}"
        );

        // Lua AddItem(..., luck)
        let white_boot = cat
            .make_lua_item_with_luck(ITEM_GENRE_EQUIP, 5, 1, 1, 1, 0, 9001)
            .expect("white boot");
        assert_eq!(white_boot.quality, 0);
        assert!(white_boot.magic.is_empty());

        // Mirrors `jx_linux_y::_lua_NewItem` (`0x0812d650`): 6-arg `AddItem(..., luck)` passes
        // `nMagicLevel = [0; 6]`, so luck alone never creates magic lines or blue quality.
        let zboss_boot = cat
            .make_lua_item_with_luck(ITEM_GENRE_EQUIP, 5, 1, 1, 1, 20, 9002)
            .expect("zboss boot luck=20");
        assert_eq!(zboss_boot.quality, 0);
        assert!(zboss_boot.magic.is_empty());

        let amulet_60 = cat
            .make_lua_item_with_luck(ITEM_GENRE_EQUIP, 4, 1, 1, 1, 60, 9003)
            .expect("amulet luck=60");
        assert_eq!(amulet_60.quality, 0);
        assert!(amulet_60.magic.is_empty());

        let armor_255 = cat
            .make_lua_item_with_luck(ITEM_GENRE_EQUIP, 2, 0, 1, 2, 255, 9004)
            .expect("armor luck=255");
        assert_eq!(armor_255.quality, 0);
        assert!(armor_255.magic.is_empty());

        // Authentic JX1 AddItem(0, 2, 0, 1, 3, 255, 7) from Uworld1000_repair:
        // per `jx_linux_y::KItemGenerator::Gen_MagicAttrib`, `req_level <= 7` (no luck tier narrowing).
        let repair_armor = cat
            .make_lua_item_with_levels(ITEM_GENRE_EQUIP, 2, 0, 1, 3, 255, Some([7; 6]), 382)
            .expect("Uworld1000_repair armor");
        assert_eq!(repair_armor.quality, 1);
        assert_eq!(repair_armor.magic.len(), 6);
        assert_eq!(repair_armor.price, repair_armor.base_price);
        for &slot in &[0usize, 2, 4] {
            let m = &repair_armor.magic[slot];
            assert!(
                m.attr_id > 0 && m.val > 0,
                "expected valid prefix line at slot {slot}, got {m:?}"
            );
        }

        // Explicit 12-param stopping rule: [7, 7, 0, 0, 0, 0] stops after 2 lines
        let two_line = cat
            .make_lua_item_with_levels(ITEM_GENRE_EQUIP, 2, 0, 1, 3, 255, Some([7, 7, 0, 0, 0, 0]), 9005)
            .expect("2-line explicit levels");
        assert_eq!(two_line.magic.len(), 2);
        assert!(two_line.magic[0].attr_id > 0 && two_line.magic[0].val > 0);

        // Explicit [0; 6] produces a white item with 0 magic lines
        let zero_line = cat
            .make_lua_item_with_levels(ITEM_GENRE_EQUIP, 2, 0, 1, 3, 255, Some([0; 6]), 9006)
            .expect("0-line explicit levels");
        assert_eq!(zero_line.quality, 0);
        assert!(zero_line.magic.is_empty());
    }

    /// A 6x10 armour piece that fills one whole bag page.
    fn page_item(uid: u32, tab: u8) -> ItemInstance {
        ItemInstance {
            uid,
            name: "page".into(),
            genre: 0,
            count: 1,
            detail: 2,
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 0,
            price: 1,
            icon: String::new(),
            obj_idx: 0,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: BAG_GRID_W as u8,
            height: BAG_GRID_H as u8,
            grid_x: 0,
            grid_y: 0,
            grid_tab: tab,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![],
            magic_times: Vec::new(),
        }
    }

    /// Spec R7: the bag has 5 pages (VLOFFLINE `[BagTab]`).
    #[test]
    fn bag_has_five_pages() {
        assert_eq!(BAG_TABS, 5);
    }

    #[test]
    fn new_item_goes_to_page_three_when_pages_one_and_two_are_full() {
        let bag = vec![page_item(1, 0), page_item(2, 1)];
        assert_eq!(grid_find_first_fit(&bag, BAG_TABS, None, BAG_GRID_W, BAG_GRID_H, 1, 1, None), Some((2, 0, 0)));
    }

    #[test]
    fn new_item_does_not_fit_when_all_five_pages_are_full() {
        let bag: Vec<_> = (0..5).map(|t| page_item(t as u32 + 1, t)).collect();
        assert_eq!(grid_find_first_fit(&bag, BAG_TABS, None, BAG_GRID_W, BAG_GRID_H, 1, 1, None), None);
    }

    /// An old save holds items on pages 0 and 1 only; they keep their places.
    #[test]
    fn old_save_items_keep_their_pages_and_cells() {
        let mut a = page_item(1, 1);
        a.width = 1;
        a.height = 1;
        a.grid_x = 4;
        a.grid_y = 7;
        let mut bag = vec![page_item(2, 0), a];
        grid_ensure_all_placed(&mut bag, BAG_TABS, BAG_GRID_W, BAG_GRID_H);
        assert_eq!((bag[0].grid_tab, bag[0].grid_x, bag[0].grid_y), (0, 0, 0));
        assert_eq!((bag[1].grid_tab, bag[1].grid_x, bag[1].grid_y), (1, 4, 7));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn gold_equip_004_loads_all_207_items_and_rolls_id_184_and_sect_weapon() {
        let root = DataRoot::open(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/server"),
        )
        .unwrap();
        let cat = ItemCatalog::load(&root);
        assert_eq!(cat.gold_equips.len(), 207);
        assert_eq!(cat.gold_magic_rows.len(), 415);

        // Verify 0 out-of-bounds magic indices across all 207 gold items
        for ge in &cat.gold_equips {
            for &idx in &ge.magic_indices {
                if idx > 0 {
                    assert!(
                        (idx as usize) <= cat.gold_magic_rows.len(),
                        "gold_id {} has OOB magic index {}",
                        ge.gold_id,
                        idx
                    );
                }
            }
        }

        // ID 184: Kim Phong Thiên Lý Thảo Thượng Phi (Vân Nhi reward)
        let boots = cat
            .make_gold_equip_by_id(184, 500, 12345)
            .expect("gold_id 184");
        assert_eq!(boots.name, "Kim Phong Thiên Lý Thảo Thượng Phi");
        assert_eq!(boots.quality, 2);
        assert_eq!(boots.detail, 5);
        assert_eq!(boots.series, 4);
        assert_eq!(boots.req_level, 30);
        assert_eq!(boots.defense, 140);
        assert_eq!(boots.max_durability, 75);
        assert_eq!(boots.durability, 75);
        assert_eq!(boots.gold_id, 184);
        assert_eq!(boots.gold_set_id, 36);
        assert_eq!(boots.gold_set_total, 9);
        assert_eq!(boots.magic.len(), 3);
        assert_eq!(boots.magic[0].attr_id, 85);
        assert!((120..=200).contains(&boots.magic[0].val));
        assert_eq!(boots.magic[1].attr_id, 105);
        assert!((5..=15).contains(&boots.magic[1].val));
        assert_eq!(boots.magic[2].attr_id, 111);
        assert!((20..=30).contains(&boots.magic[2].val));

        // ID 6: Phục Ma Tử Kim Côn (Shaolin weapon with base 167, req 32/39, magic 139 + param3)
        let staff = cat
            .make_gold_equip_by_id(6, 501, 67890)
            .expect("gold_id 6");
        assert_eq!(staff.quality, 2);
        assert_eq!(staff.detail, 0);
        assert_eq!(staff.attack_rating_pct, -10);
        assert_eq!(staff.req_faction, Some(0)); // Shaolin
        assert!(staff.req_str > 0);
        assert_eq!(staff.gold_set_id, 2);
        let fields = staff.protocol_fields(0);
        let own = fields.split(' ').nth(15).unwrap();
        assert_eq!(own.split(':').nth(17), Some("6"), "the client gets the gold id");
        assert_eq!(staff.gold_set_total, 5);
        assert!(
            staff.magic.iter().any(|m| m.attr_id == 139 && m.param3 > 0),
            "expected specific skill bonus (139 with param3 > 0) on gold_id 6: {:?}",
            staff.magic
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn purple_items_have_six_different_lines_that_fit() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        assert_eq!(cat.enchase_rows.len(), 480);
        for detail in [0u8, 1, 2, 5, 6, 7, 8] {
            for series in 0..5u8 {
                for uid in 1..40u32 {
                    let it = cat.make_card_purple(detail, series, true, uid).unwrap();
                    assert_eq!((it.quality, it.magic.len(), it.enchase_slots()), (QUALITY_PURPLE, 6, 6));
                    let attrs: std::collections::HashSet<u16> = it.magic.iter().map(|m| m.attr_id).collect();
                    assert_eq!(attrs.len(), 6, "{:?}", it.magic);
                    for (slot, (line, &lv)) in it.magic.iter().zip(&it.ma_levels).enumerate() {
                        let row = &cat.enchase_rows[lv as usize - 1];
                        assert_eq!(line.attr_id, row.attr_id);
                        assert_eq!(row.is_prefix, slot % 2 == 0);
                        assert!(row.fits(it.detail, it.particular, it.series));
                        assert!((row.p1.0..=row.p1.1).contains(&line.val), "{line:?} {row:?}");
                    }
                    // Only Kim and Mộc armour have fewer than three hidden lines.
                    if detail < 2 || series >= 2 {
                        assert_eq!(it.series, series);
                    } else {
                        assert!(it.series >= 2);
                    }
                }
                let empty = cat.make_card_purple(detail, series, false, 7).unwrap();
                assert_eq!((empty.quality, empty.series, empty.ma_levels), (QUALITY_PURPLE, series, [-1; 6]));
                assert!(empty.magic.is_empty());
                let fields = empty.protocol_fields(0);
                assert_eq!(fields.split(' ').nth(15).unwrap().split(':').nth(18), Some("6"));
            }
        }
        // Rings, necklaces, pendants and horses have no lines.
        for detail in [3u8, 4, 9, 10] {
            assert!(cat.make_card_purple(detail, 2, true, 1).is_none());
        }
        assert!(cat.make_card_purple(10, 2, false, 1).is_none());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn the_first_empty_slot_ends_the_lines_of_a_purple_item() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let tpl = cat.templates.iter().find(|t| t.detail == 2).unwrap();
        let it = cat.build_purple(tpl, 2, [150, -1, 141, -1, 0, 0], 9, 1).unwrap();
        assert_eq!((it.magic.len(), it.enchase_slots()), (1, 4));
        assert_eq!(it.magic[0].attr_id, 85);
        assert!((180..=200).contains(&it.magic[0].val));
        assert!(cat.build_purple(tpl, 2, [481, 0, 0, 0, 0, 0], 9, 1).is_none(), "no such row");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn drop_ownership_money_series_medicine_and_lifetime_match_jx_linux_y() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);

        // ObjData.txt fallback and loaded values
        assert_eq!(cat.obj_lifetime(999_999), DEFAULT_GROUND_LIFE_TICKS);
        assert_eq!(OBJ_BELONG_TIME_TICKS, 600);

        // Money formula: (money_scale * npc_exp) / 100
        let (_, scale) = cat.money_drop_params_for_world(53, None);
        assert!(scale > 0);
        let amt = cat.roll_money_amount_for_world(53, None, 1000);
        assert_eq!(amt, (scale * 1000) / 100);
        assert_eq!(cat.roll_money_amount_for_world(53, None, 0), 0);

        // Equipment series inherits NPC series (0..=4)
        for s in 0..=4u8 {
            let mut found = false;
            for seed in 1..200u64 {
                if let Some(it) = cat.roll_equip_drop_for_world_with_luck_and_series(
                    53, None, 30, s, 0, seed as u32, seed * 31,
                ) {
                    if it.genre == ITEM_GENRE_EQUIP {
                        assert_eq!(it.series, s, "dropped equip should inherit NPC series {s}");
                        found = true;
                        break;
                    }
                }
            }
            assert!(found, "expected at least one equip drop for series {s}");
        }

        // Medicine drop (Genre=1) produces ITEM_GENRE_MEDICINE instead of None
        let med_file = Some(r"\settings\droprate\npcdroprate_boatthief.ini");
        let mut saw_med = false;
        for seed in 1..500u64 {
            if let Some(it) = cat.roll_equip_drop_for_world_with_luck_and_series(
                9999, med_file, 50, 2, 0, seed as u32, seed * 17,
            ) {
                if it.genre == ITEM_GENRE_MEDICINE {
                    saw_med = true;
                    break;
                }
            }
        }
        assert!(saw_med, "expected Genre=1 medicine drop from npcdroprate_boatthief.ini");
    }

    #[test]
    fn repair_rules_and_price_match_jx_linux_y() {
        let root_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("server");
        let params = if root_dir.exists() {
            let root = DataRoot::open(&root_dir).expect("open data/server");
            RepairParams::load(&root)
        } else {
            RepairParams::default()
        };
        assert_eq!(params.price_scale, 50);
        assert_eq!(params.magic_scale, 16);

        let mut it = ItemInstance {
            uid: 1,
            name: "Kiếm".into(),
            genre: ITEM_GENRE_EQUIP,
            count: 1,
            detail: 0,
            particular: 0,
            series: 0,
            level: 5,
            req_level: 1,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 1,
            price: 600,
            icon: String::new(),
            obj_idx: 0,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: 30,
            max_durability: 60,
            width: 1,
            height: 2,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 8,
            base_price: 200,
            magic: Vec::new(),
            magic_times: Vec::new(),
        };
        // (((200 * 50) / 100) * (60 - 30) / 60) * (16 + 8) / 16 = (100 * 30 / 60) * 24 / 16 = 50 * 24 / 16 = 75
        assert!(it.can_be_repaired());
        assert_eq!(it.repair_price(params), 75);

        // Full durability -> cannot repair
        it.durability = 60;
        assert!(!it.can_be_repaired());
        assert_eq!(it.repair_price(params), 0);

        // Indestructible (-1) -> cannot repair
        it.durability = -1;
        assert!(!it.can_be_repaired());

        // Mask (detail == 11) -> cannot repair per `jx_linux_y` `0x0806e9e0`
        it.durability = 10;
        it.detail = 11;
        assert!(!it.can_be_repaired());

        // Non-equipment -> cannot repair
        it.detail = 0;
        it.genre = ITEM_GENRE_MEDICINE;
        assert!(!it.can_be_repaired());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn issue_65_base_attribs_param3_prices_and_horse() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let cat = ItemCatalog::load(&root);
        // 1. Weapon attack_rating_pct (attr 167) loaded from meleeweapon.txt
        let has_weapon_ar = cat
            .templates
            .iter()
            .any(|t| t.detail == 0 && t.attack_rating_pct_range != (0, 0));
        assert!(has_weapon_ar, "expected melee weapon with non-zero attack_rating_pct (167)");

        // 2. Horse base attributes loaded into ItemInstance::magic
        let horse_tpl = cat
            .templates
            .iter()
            .find(|t| t.detail == 10 && t.base_attribs.iter().any(|&(id, _, _)| id == 111))
            .expect("expected horse template with speed_pct (111)");
        let horse_item = ItemCatalog::build_equip_instance(horse_tpl, 0, Vec::new(), 1234);
        assert!(!horse_item.magic.is_empty(), "horse must carry its base attributes in magic");
        assert!(
            horse_item.magic.iter().any(|m| m.attr_id == 111),
            "horse should carry speed_pct (111)"
        );

        // 3. magicattrib.txt attr 126 loads param3 == 6 (WEAPON_ALL)
        let row_126 = cat
            .magic_rows
            .iter()
            .find(|m| m.attr_id == 126)
            .expect("expected attr 126 in magicattrib.txt");
        assert_eq!(row_126.min_val3, 6);
        assert_eq!(row_126.max_val3, 6);

        // 4. Quest key items default to price 0 (not 100)
        assert!(
            cat.simple_items
                .iter()
                .any(|s| s.genre == ITEM_GENRE_QUEST && s.price == 0),
            "expected at least one questkey item with price 0"
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn hydrate_empty_phien_vu_restores_only_the_exact_horse_template() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let tpl = cat
            .templates
            .iter()
            .find(|t| t.detail == 10 && t.particular == 7 && t.level == 10)
            .expect("Phiên Vũ template");
        assert_eq!(tpl.req_level, 150);
        assert_eq!(tpl.base_attribs.iter().map(|a| a.0).collect::<Vec<_>>(), vec![111, 93, 85, 150, 114]);
        let mut saved = ItemCatalog::build_equip_instance(tpl, 0, Vec::new(), 7);
        saved.magic.clear();
        cat.hydrate_item(&mut saved);
        assert_eq!(
            saved.magic.iter().map(|m| (m.attr_id, m.val)).collect::<Vec<_>>(),
            vec![(111, 100), (93, 1000), (85, 500), (150, 500), (114, 10)]
        );
        let existing = saved.magic.clone();
        cat.hydrate_item(&mut saved);
        assert_eq!(saved.magic, existing, "hydration must not overwrite persisted attributes");
    }
}
