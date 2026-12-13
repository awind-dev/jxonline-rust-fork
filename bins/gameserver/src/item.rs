//! Equipment catalog, ground loot drops, and player equipment/bag items.

use jx_data::{DataRoot, TabFile};

pub const EQUIP_SLOT_COUNT: usize = 11;
pub const BAG_CAPACITY: usize = 30;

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
    [3, 9], // 10 Ngựa      <- Áo, Giày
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
}

pub fn equip_slots_for_detail(detail: u8) -> &'static [usize] {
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
pub struct ItemTemplate {
    pub name: String,
    pub detail: u8,
    pub particular: u8,
    pub level: i32,
    pub req_level: i32,
    /// `magic_requiresex` (38): `None` = unisex, `Some(0)` = Male, `Some(1)` = Female.
    pub req_sex: Option<u8>,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
}

#[derive(Clone, Debug)]
pub struct ItemInstance {
    pub uid: u32,
    pub name: String,
    pub detail: u8,
    pub particular: u8,
    pub series: u8, // 0 Kim, 1 Mộc, 2 Thủy, 3 Hỏa, 4 Thổ
    pub level: i32,
    pub req_level: i32,
    /// `magic_requiresex` (38): `None` = unisex, `Some(0)` = Male, `Some(1)` = Female.
    pub req_sex: Option<u8>,
    pub quality: u8, // 0 = normal (white), 1 = magic (blue)
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    /// Up to 6 magic attributes: even indices (0, 2, 4) = dòng hiện, odd indices (1, 3, 5) = dòng ẩn.
    pub magic: Vec<MagicLine>,
}

impl ItemInstance {
    pub fn protocol_fields(&self, active_count: u8) -> String {
        let magic_csv = if self.magic.is_empty() {
            "none".to_string()
        } else {
            self.magic
                .iter()
                .map(|m| format!("{}:{}", m.attr_id, m.val))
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
        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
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
            name
        )
    }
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
    pub drop_rates: [i32; 10],
}

#[derive(Clone, Default)]
pub struct ItemCatalog {
    pub templates: Vec<ItemTemplate>,
    pub magic_rows: Vec<MagicAttrRow>,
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
                let detail = tab.get_int(row, "具体类别", default_detail as i32).clamp(0, 9) as u8;
                let particular = tab.get_int(row, "详细类别", 0).clamp(0, 255) as u8;
                let level = tab.get_int(row, "等级", 1).clamp(1, 10);
                let price = tab.get_int(row, "价格", 100).max(1);
                let icon = tab.get(row, "动画文件名").unwrap_or("").trim().to_string();
                let obj_idx = tab.get_int(row, "对应物件索引", 22).max(1);

                let mut min_dmg = 0;
                let mut max_dmg = 0;
                let mut defense = 0;
                for i in 1..=3 {
                    let ty = tab.get_int(row, &format!("基础属性{i}类型"), 0);
                    let vmin = tab.get_int(row, &format!("基础属性{i}最小值"), 0);
                    let vmax = tab.get_int(row, &format!("基础属性{i}最大值"), vmin).max(vmin);
                    let avg = (vmin + vmax) / 2;
                    match ty {
                        28 => min_dmg += avg.max(0),
                        29 => max_dmg += avg.max(0),
                        30 => defense += avg.max(0),
                        _ => {}
                    }
                }
                if min_dmg > max_dmg {
                    max_dmg = min_dmg;
                }

                let mut req_level = None;
                let mut req_sex = None;
                for i in 1..=6 {
                    let ty = tab.get_int(row, &format!("需求属性{i}类型"), 0);
                    match ty {
                        36 => {
                            req_level = Some(tab.get_int(row, &format!("需求属性{i}数值"), 1).max(1));
                        }
                        38 => {
                            let v = tab.get_int(row, &format!("需求属性{i}数值"), -1);
                            if v == 0 || v == 1 {
                                req_sex = Some(v as u8);
                            }
                        }
                        _ => {}
                    }
                }
                let req_level = req_level.unwrap_or_else(|| if level <= 1 { 1 } else { (level - 1) * 7 });

                templates.push(ItemTemplate {
                    name,
                    detail,
                    particular,
                    level,
                    req_level,
                    req_sex,
                    price,
                    icon,
                    obj_idx,
                    min_dmg,
                    max_dmg,
                    defense,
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
                    drop_rates,
                });
            }
        }

        Self {
            templates,
            magic_rows,
        }
    }

    pub fn make_horse(uid: u32, name: &str, level: i32, icon: &str) -> ItemInstance {
        ItemInstance {
            uid,
            name: name.to_string(),
            detail: 10,
            particular: 0,
            series: 0,
            level,
            req_level: 1,
            req_sex: None,
            quality: 2,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            price: 50000,
            obj_idx: 40,
            icon: icon.to_string(),
            magic: vec![
                MagicLine { attr_id: 111, val: 60 }, // Tốc độ di chuyển +60%
                MagicLine { attr_id: 85, val: 500 }, // Sinh lực +500
            ],
        }
    }

    pub fn roll_money_drop(npc_level: i16, seed: u64) -> i32 {
        let lv = (npc_level as i32).clamp(1, 100);
        let r = splitmix(seed ^ 0x4D4F_4E45);
        15 + (lv - 1) * 8 + (r % 26) as i32
    }

    pub fn roll_equip_drop(&self, npc_level: i16, uid: u32, seed: u64) -> Option<ItemInstance> {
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
            .filter(|t| t.level <= max_lv)
            .collect();
        let cand = if pool.is_empty() {
            self.templates.iter().collect()
        } else {
            pool
        };
        let r1 = splitmix(seed ^ 0x5049_434B);
        let tpl = cand[(r1 as usize) % cand.len()];
        let series = (splitmix(seed ^ 0x5345_5249) % 5) as u8;
        let detail_idx = (tpl.detail as usize).min(9);

        let mut magic: Vec<MagicLine> = Vec::new();
        if !self.magic_rows.is_empty() {
            let base_ma_lv = tpl.level.clamp(1, 10);
            for slot in 0..6u64 {
                // Mirrors MagicRate=3 from npcdroprate.ini / KNpc::DropItem
                if splitmix(seed ^ 0x4D41_4749 ^ (slot.wrapping_add(1).wrapping_mul(0x9E37_79B9))) % 3 == 0 {
                    break;
                }
                let want_prefix = (slot & 1) == 0;
                let mut picked: Option<&MagicAttrRow> = None;
                for cap in [base_ma_lv, (base_ma_lv + 1).max(2), (base_ma_lv + 2).max(3)] {
                    let rows: Vec<&MagicAttrRow> = self
                        .magic_rows
                        .iter()
                        .filter(|m| {
                            m.is_prefix == want_prefix
                                && m.drop_rates[detail_idx] > 0
                                && m.req_level <= cap
                                && (m.series_req.is_none() || m.series_req == Some(series))
                                && !magic.iter().any(|existing| existing.attr_id == m.attr_id)
                        })
                        .collect();
                    if rows.is_empty() {
                        continue;
                    }
                    let total_w: i64 = rows.iter().map(|m| m.drop_rates[detail_idx] as i64).sum();
                    if total_w <= 0 {
                        continue;
                    }
                    let mut roll = (splitmix(seed ^ 0x5745_4947 ^ slot.wrapping_mul(0x517C_C1B7)) as i64)
                        .rem_euclid(total_w);
                    for m in rows {
                        let w = m.drop_rates[detail_idx] as i64;
                        if roll < w {
                            picked = Some(m);
                            break;
                        }
                        roll -= w;
                    }
                    if picked.is_some() {
                        break;
                    }
                }
                let Some(row) = picked else { break };
                let span = (row.max_val - row.min_val + 1).max(1) as u64;
                let val = row.min_val
                    + (splitmix(seed ^ 0x5641_4C55 ^ slot.wrapping_mul(0x94D0_49BB)) % span) as i32;
                magic.push(MagicLine {
                    attr_id: row.attr_id,
                    val,
                });
            }
        }

        let mut req_level = tpl.req_level;
        for (idx, line) in magic.iter().enumerate() {
            if idx % 2 == 0 && line.attr_id == 42 {
                req_level = (req_level * (100 - line.val).max(10) / 100).max(1);
            }
        }
        let quality = if magic.is_empty() { 0 } else { 1 };
        let price = tpl.price.saturating_mul(1 + (magic.len() as i32 + 1) / 2);

        Some(ItemInstance {
            uid,
            name: tpl.name.clone(),
            detail: tpl.detail,
            particular: tpl.particular,
            series,
            level: tpl.level,
            req_level,
            req_sex: tpl.req_sex,
            quality,
            price,
            icon: tpl.icon.clone(),
            obj_idx: tpl.obj_idx,
            min_dmg: tpl.min_dmg,
            max_dmg: tpl.max_dmg,
            defense: tpl.defense,
            magic,
        })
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
            assert!(!equip_slots_for_detail(d).is_empty());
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
    fn rolls_money_and_equippable_lv1_drops() {
        let Some(root) = server_data() else { return };
        let cat = ItemCatalog::load(&root);
        let mut saw_item = false;
        let mut saw_lv1_wearable = false;
        let mut saw_visible_and_hidden = false;
        for seed in 1..=80u64 {
            let cash = ItemCatalog::roll_money_drop(1, seed);
            assert!((15..=40).contains(&cash), "unexpected cash drop {cash}");
            if let Some(it) = cat.roll_equip_drop(1, seed as u32, seed) {
                saw_item = true;
                assert!(it.series < 5);
                assert_eq!(it.level, 1);
                assert!(it.req_level <= 5, "Grade-1 item had unexpected req_level {:?}", it);
                if it.req_level <= 1 {
                    saw_lv1_wearable = true;
                }
                if it.magic.len() >= 2 {
                    saw_visible_and_hidden = true;
                }
            }
        }
        assert!(
            saw_item && saw_lv1_wearable && saw_visible_and_hidden,
            "expected Grade-1 Lv1-wearable drops with visible & hidden magic lines"
        );
    }
}
