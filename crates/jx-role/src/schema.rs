//! Persistent account and character data structures matching JX Online Goddess (`TRoleData`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MAX_ROLES_PER_ACCOUNT: usize = 3;
pub const EQUIP_SLOTS: usize = 10;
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
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ItemData {
    pub uid: u32,
    pub name: String,
    pub detail: u8,
    #[serde(default)]
    pub particular: u8,
    pub series: u8,
    pub level: i32,
    pub req_level: i32,
    #[serde(default)]
    pub req_sex: Option<u8>,
    pub quality: u8,
    pub price: i32,
    pub icon: String,
    pub obj_idx: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub defense: i32,
    pub magic: Vec<MagicLineData>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillData {
    pub id: u16,
    pub level: i32,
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
    pub camp: i32,
    pub cur_camp: i32,
    pub rank: i32,
    pub cash: i32,
    pub fight_state: i32,
    pub skills: Vec<SkillData>,
    pub tasks: BTreeMap<i32, i32>,
    pub task_temps: BTreeMap<i32, i32>,
    pub event_items: BTreeMap<String, i32>,
    pub equipped: [Option<ItemData>; EQUIP_SLOTS],
    pub bag: Vec<ItemData>,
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
            .map(|i| i.uid)
            .max()
            .unwrap_or(0)
    }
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

/// Deterministic CRC32 over canonical compact JSON encoding of `RoleData`.
pub fn role_crc32(role: &RoleData) -> u32 {
    serde_json::to_vec(role)
        .map(|bytes| crc32(&bytes))
        .unwrap_or(0)
}
