//! Persistent account and character data structures matching JX Online Goddess (`TRoleData`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MAX_ROLES_PER_ACCOUNT: usize = 3;
pub const EQUIP_SLOTS: usize = 11;
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccountRecord {
    pub account: String,
    pub password: String,
    pub roles: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoleSummary {
    pub name: String,
    pub account: String,
    pub series: u8,
    pub sex: i32,
    pub level: i32,
    pub faction: String,
    pub world: i32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MagicLineData {
    pub attr_id: u16,
    pub val: i32,
    #[serde(default)]
    pub param3: i32,
}

fn default_item_count() -> u16 {
    1
}

fn default_durability() -> i32 {
    -1
}

fn default_item_dim() -> u8 {
    1
}

fn default_grid_unplaced() -> u8 {
    u8::MAX
}

fn default_quick_genre() -> u8 {
    1
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickPotionRef {
    #[serde(default = "default_quick_genre")]
    pub genre: u8,
    pub detail: u16,
    #[serde(default)]
    pub particular: u16,
    pub level: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ItemData {
    pub uid: u32,
    pub name: String,
    #[serde(default)]
    pub genre: u8,
    #[serde(default = "default_item_count")]
    pub count: u16,
    pub detail: u16,
    #[serde(default)]
    pub particular: u16,
    pub series: u8,
    pub level: i32,
    pub req_level: i32,
    #[serde(default)]
    pub req_sex: Option<u8>,
    #[serde(default)]
    pub req_str: i32,
    #[serde(default)]
    pub req_dex: i32,
    #[serde(default)]
    pub req_vit: i32,
    #[serde(default)]
    pub req_eng: i32,
    #[serde(default)]
    pub req_series: Option<u8>,
    #[serde(default)]
    pub req_faction: Option<u8>,
    pub quality: u8,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    #[serde(default)]
    pub attack_rating_pct: i32,
    #[serde(default = "default_durability")]
    pub durability: i32,
    #[serde(default)]
    pub max_durability: i32,
    #[serde(default = "default_item_dim")]
    pub width: u8,
    #[serde(default = "default_item_dim")]
    pub height: u8,
    #[serde(default = "default_grid_unplaced")]
    pub grid_x: u8,
    #[serde(default = "default_grid_unplaced")]
    pub grid_y: u8,
    #[serde(default)]
    pub grid_tab: u8,
    #[serde(default)]
    pub gold_id: u16,
    /// `nGeneratorLevel[0..6]` of a purple item (`0` = no slot, `-1` = empty slot).
    #[serde(default)]
    pub ma_levels: [i16; 6],
    #[serde(default)]
    pub gold_set_id: u16,
    #[serde(default)]
    pub gold_set_total: u8,
    /// Sum of rolled `nGeneratorLevel` across the item's magic attributes (`GetTotalMagicLevel`).
    #[serde(default)]
    pub magic_level_sum: i32,
    /// Original template base price used by `KItem::GetRepairPrice`.
    #[serde(default)]
    pub base_price: i32,
    pub magic: Vec<MagicLineData>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillData {
    pub id: u16,
    pub level: i32,
    #[serde(default)]
    pub exp: i64,
}

/// Leadership level of a new role (`KPlayer::m_dwLeadLevel` starts at 1).
fn default_lead_level() -> i32 {
    1
}

fn default_portals() -> i32 {
    0
}

/// Map normalized or Chinese faction name to `magic_requiremenpai` (39) ID (`0..=9`).
pub fn faction_id_from_str(faction: &str) -> Option<u8> {
    match faction {
        "少林派" | "shaolin" | "thieulam" => Some(0),
        "天王帮" | "tianwang" | "thienvuong" => Some(1),
        "唐门" | "tangmen" | "duongmon" => Some(2),
        "五毒教" | "wudu" | "ngudoc" => Some(3),
        "峨嵋派" | "emei" | "ngami" => Some(4),
        "翠烟门" | "cuiyan" | "thuyyen" => Some(5),
        "丐帮" | "gaibang" | "caibang" => Some(6),
        "天忍教" | "tianren" | "thiennhan" => Some(7),
        "武当派" | "wudang" | "vodang" => Some(8),
        "昆仑派" | "kunlun" | "conlon" => Some(9),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillStateData {
    pub skill_id: u16,
    pub level: i32,
    pub remaining_frames: i32,
}

fn default_last_faction() -> i32 {
    -1
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoleData {
    pub version: u32,
    pub name: String,
    pub account: String,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub rev_pos: (i32, i32),
    pub series: u8,
    pub sex: i32,
    pub level: i32,
    pub exp: i32,
    pub next_exp: i32,
    /// Current HP (clamped on load against restored equip-buffed max).
    pub life: i32,
    /// Base `life_max` excluding active equipment bonuses.
    pub life_max: i32,
    pub mana: i32,
    /// Base `mana_max` excluding active equipment bonuses.
    pub mana_max: i32,
    pub stamina: i32,
    /// Base `stamina_max` excluding active equipment bonuses.
    pub stamina_max: i32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_points: i32,
    pub skill_points: i32,
    pub faction: String,
    /// Last joined faction id (`KPlayerFaction::m_nLastAddFaction` / `nLastSect`), `-1` if never joined.
    #[serde(default = "default_last_faction")]
    pub last_faction: i32,
    pub camp: i32,
    pub cur_camp: i32,
    pub rank: i32,
    pub cash: i32,
    pub fight_state: i32,
    #[serde(default)]
    pub pk_mode: u8,
    /// PK value (`KPlayerPK::m_nPKValue`), 0 to 10.
    #[serde(default)]
    pub pk_value: i32,
    #[serde(default)]
    pub horse: bool,
    pub skills: Vec<SkillData>,
    pub tasks: BTreeMap<i32, i32>,
    pub event_items: BTreeMap<String, i32>,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(deserialize_with = "read_slots")]
    pub equipped: [Option<ItemData>; EQUIP_SLOTS],
    pub bag: Vec<ItemData>,
    #[serde(default)]
    pub store_box: Vec<ItemData>,
    #[serde(default)]
    pub store_cash: i32,
    #[serde(default = "default_portals")]
    pub portals: i32,
    #[serde(default, deserialize_with = "read_slots")]
    pub quick_potions: QuickPotions,
    /// Leadership (统率) level; sets how many party members the role can lead.
    #[serde(default = "default_lead_level")]
    pub lead_level: i32,
    /// Cumulative leadership EXP (`KPlayer::m_dwLeadExp`).
    #[serde(default)]
    pub lead_exp: i64,
    /// Persistent timed skill states (`AddSkillState`, e.g. 440 Tiên Thảo Lộ, 441 Thiên Sơn Bảo Lộ, 442 Bách Quả Lộ).
    #[serde(default)]
    pub skill_states: Vec<SkillStateData>,
    /// Visited coach stations (`AddStation` / `GetStation`).
    #[serde(default)]
    pub stations: Vec<i32>,
    /// Visited cave waypoints (`AddTermini` / `GetWayPoint`).
    #[serde(default)]
    pub waypoints: Vec<i32>,
    /// Active player `KTimerTaskFun` id (0 = none).
    #[serde(default)]
    pub timer_task_id: u32,
    /// Remaining frames (18 FPS) for the active player timer task.
    #[serde(default)]
    pub timer_rest_frames: u64,
    /// Place in the level ranking of all characters (`BaseInfo.nWorldStat`), 0 when not ranked.
    /// Goddess sets it when it starts.
    #[serde(default)]
    pub world_stat: i32,
    pub saved_at_unix: u64,
}

impl RoleData {
    pub fn summary(&self) -> RoleSummary {
        RoleSummary {
            name: self.name.clone(),
            account: self.account.clone(),
            series: self.series,
            sex: self.sex,
            level: self.level,
            faction: self.faction.clone(),
            world: self.world,
        }
    }

    pub fn max_item_uid(&self) -> u32 {
        self.equipped
            .iter()
            .flatten()
            .chain(self.bag.iter())
            .chain(self.store_box.iter())
            .map(|i| i.uid)
            .max()
            .unwrap_or(0)
    }
}

/// Quick-use item slots on the bottom bar. The bar art has nine; the 2003 source had three.
pub const QUICK_SLOTS: usize = 9;

pub type QuickPotions = [Option<QuickPotionRef>; QUICK_SLOTS];

/// Level-1 life, mana and mixed potions in slots 1 to 3; the rest are empty.
pub fn starter_quick_potions() -> QuickPotions {
    std::array::from_fn(|i| {
        (i < 3).then_some(QuickPotionRef {
            genre: 1,
            detail: i as u16,
            particular: 0,
            level: 1,
        })
    })
}

/// Reads a fixed list of slots. Records saved when the list was shorter lack the last slots,
/// and those are empty. Without this, such a record is refused and the character is lost.
fn read_slots<'de, D, T, const N: usize>(d: D) -> Result<[Option<T>; N], D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    let saved = Vec::<Option<T>>::deserialize(d)?;
    if saved.len() > N {
        return Err(serde::de::Error::invalid_length(saved.len(), &format!("at most {N} slots").as_str()));
    }
    let mut saved = saved.into_iter();
    Ok(std::array::from_fn(|_| saved.next().flatten()))
}

/// Standard IEEE 802.3 CRC32 (matches Goddess `TRoleData` corruption guard).
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Normalize Five Elements (`0..=4`) and gender (`0=Nam`, `1=Nữ`) per original `UiNewPlayer.cpp`:
/// - `0` (Kim): Nam only (`0`)
/// - `2` (Thủy): Nữ only (`1`)
/// - `1, 3, 4` (Mộc, Hỏa, Thổ): either Nam (`0`) or Nữ (`1`)
pub fn normalize_series_sex(series: u8, sex: i32) -> (u8, i32) {
    let series = series.min(4);
    let sex = match series {
        0 => 0,
        2 => 1,
        _ => if sex != 0 { 1 } else { 0 },
    };
    (series, sex)
}

/// Starter attributes `(strength, dexterity, vitality, energy, life_max, mana_max)` by Five Elements (`0..=4`).
pub fn series_starter_stats(series: u8) -> (i32, i32, i32, i32, i32, i32) {
    match series {
        0 => (35, 25, 25, 15, 53, 22), // Kim
        1 => (20, 35, 20, 25, 41, 38), // Mộc
        2 => (25, 25, 25, 25, 48, 40), // Thủy
        3 => (30, 20, 30, 20, 56, 32), // Hỏa
        4 => (20, 15, 25, 40, 36, 58), // Thổ
        _ => (20, 35, 20, 25, 41, 38),
    }
}

/// Build a level-1 starter `RoleData` record ready to be created in Goddess.
pub fn starter_role_data(account: &str, name: &str, series: u8, sex: i32, world: i32) -> RoleData {
    let (series, sex) = normalize_series_sex(series, sex);
    let world = if world > 0 { world } else { 53 };
    let (strength, dexterity, vitality, energy, life_max, mana_max) = series_starter_stats(series);
    RoleData {
        version: SCHEMA_VERSION,
        name: name.trim().to_string(),
        account: account.trim().to_ascii_lowercase(),
        world,
        x: 0,
        y: 0,
        rev_pos: (world, 0),
        series,
        sex,
        level: 1,
        exp: 0,
        next_exp: 0,
        life: life_max,
        life_max,
        mana: mana_max,
        mana_max,
        stamina: 100,
        stamina_max: 100,
        strength,
        dexterity,
        vitality,
        energy,
        attr_points: 0,
        skill_points: 0,
        faction: String::new(),
        last_faction: -1,
        camp: 0,
        cur_camp: 0,
        rank: 0,
        cash: 0,
        fight_state: 0,
        pk_mode: 0,
        pk_value: 0,
        horse: false,
        skills: vec![
            SkillData { id: 53, level: 1, exp: 0 },
            SkillData { id: 1, level: 1, exp: 0 },
            SkillData { id: 2, level: 1, exp: 0 },
        ],
        tasks: BTreeMap::new(),
        event_items: BTreeMap::new(),
        notes: Vec::new(),
        equipped: [const { None }; EQUIP_SLOTS],
        bag: Vec::new(),
        store_box: Vec::new(),
        store_cash: 0,
        portals: 0,
        quick_potions: starter_quick_potions(),
        lead_level: 1,
        lead_exp: 0,
        skill_states: Vec::new(),
        stations: Vec::new(),
        waypoints: Vec::new(),
        timer_task_id: 0,
        timer_rest_frames: 0,
        world_stat: 0,
        saved_at_unix: 0,
    }
}

/// Deterministic CRC32 over canonical compact JSON encoding of `RoleData`.
pub fn role_crc32(role: &RoleData) -> u32 {
    serde_json::to_vec(role)
        .map(|bytes| crc32(&bytes))
        .unwrap_or(0)
}
