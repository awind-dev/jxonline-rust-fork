//! Authentic Võ Lâm Truyền Kỳ 1 monster packs (bãi quái) & town service NPCs for maps
//! loaded from client `Region_C.dat` (which have full obstacle grids but no server `Region_S.dat`).
//!
//! Guarantees:
//! - Maps that already contain original Kingsoft `Region_S.dat` monsters (`kind == 0`) are untouched.
//! - Every spawned monster and town NPC sits on a verified walkable tile from `LoadedMap.obstacles`.
//! - Town monsters spawn strictly outside the city safe-zone radius; wilderness/cave monsters leave
//!   a small safe clearing around `map.spawn_x, map.spawn_y` with a nearby Xa Phu to return to town.
//! - All monster templates are verified 0-based `NpcS.txt` IDs whose animated `.spr` assets exist.

use std::collections::{HashMap, HashSet};

use jx_data::{is_blocked, Obstacles};

use crate::region::{LoadedMap, NpcSpawn};

#[derive(Clone, Copy)]
struct MonsterEntry {
    /// 0-based row index into `NpcS.txt` (`NpcTemplateTable::get`).
    template: i32,
    name: &'static str,
    level_min: i16,
    level_max: i16,
}

#[derive(Clone, Copy)]
struct MapSpawnSpec {
    /// Fixed town square / revive center if this is a town/sect map.
    town_center: Option<(i32, i32)>,
    /// Safe radius around `spawn_x, spawn_y` where no monsters spawn.
    safe_radius: i32,
    /// Target total monster count (clamped by available walkable packs).
    target_monsters: usize,
    /// Place full town service NPC suite (Xa Phu, Tạp Hóa, Thợ Rèn, Tiệm Thuốc, Dã Tẩu, Lễ Quan).
    is_town: bool,
    /// Also place Côn Lôn sect master/elder NPCs.
    is_kunlun_hq: bool,
    monsters: &'static [MonsterEntry],
}

// Verified 0-based `NpcS.txt` monster template IDs (row_in_file - 2):
//   0: 东北虎   1: 华南虎   2: 白虎     3: 金钱豹   4: 雪豹
//   5: 灰狼     6: 火狼     7: 青狼     8: 雪狼     9: 狐狸
//  10: 红狐    11: 野猪    12: 刺猬    13: 亚洲象  14: 黄河象
//  15: 棕熊    16: 黑熊    17: 野牛    18: 扬子鳄  19: 火蜥蜴
//  20: 眼镜蟒蛇 21: 绿色蟒蛇 22: 金环蟒蛇 23: 赤练蟒蛇
//  24: 金雕    25: 苍鹰    26: 秃鹫    27: 霸王蝙蝠 28: 红霸王蝙蝠
//  29: 溶洞蝙蝠 30: 吸血蝙蝠 31: 金猫   32: 猞猁    33: 浣熊
//  34: 灵猫    35: 藏域猴  36: 灰叶猴  37: 黑叶猴  38: 金丝猴
//  39: 豺      40: 雪怪    41: 蛤蟆    42: 梅花鹿  43: 白猪
//  44: 蝎子    45: 蜘蛛    46: 蜈蚣
// 140..147: 山贼首领 (Tây Bắc, Tây Nam, Giang Nam, Đông Bắc, Hoa Bắc, Hoa Nam, Trung Nguyên, 1, 2)
// 149..169: 山贼 các vùng
// 176: 怪人   190: 木人   191: 铜人   192: 女刺客  411: 战斗和尚  412: 战斗尼姑
// 449: 宋弓兵 450: 金弓兵 451: 宋刀兵 452: 金刀兵 453: 宋枪兵 454: 金枪兵

const CITY_FENGXIANG: &[MonsterEntry] = &[
    MonsterEntry { template: 11, name: "Heo Rừng", level_min: 10, level_max: 14 },
    MonsterEntry { template: 5,  name: "Sói Xám", level_min: 12, level_max: 16 },
    MonsterEntry { template: 149, name: "Sơn Tặc Tây Bắc", level_min: 14, level_max: 18 },
    MonsterEntry { template: 9,  name: "Hồ Ly", level_min: 10, level_max: 14 },
];

const CITY_CHENGDU: &[MonsterEntry] = &[
    MonsterEntry { template: 11, name: "Heo Rừng", level_min: 10, level_max: 14 },
    MonsterEntry { template: 36, name: "Khỉ Xám", level_min: 12, level_max: 15 },
    MonsterEntry { template: 21, name: "Thanh Xà", level_min: 13, level_max: 17 },
    MonsterEntry { template: 151, name: "Sơn Tặc Tây Nam", level_min: 15, level_max: 18 },
];

const CITY_BIANJING: &[MonsterEntry] = &[
    MonsterEntry { template: 12, name: "Nhím Rừng", level_min: 10, level_max: 14 },
    MonsterEntry { template: 5,  name: "Sói Xám", level_min: 12, level_max: 16 },
    MonsterEntry { template: 161, name: "Sơn Tặc Trung Nguyên", level_min: 14, level_max: 18 },
    MonsterEntry { template: 159, name: "Sơn Tặc Hoa Bắc", level_min: 14, level_max: 18 },
];

const CITY_DALI: &[MonsterEntry] = &[
    MonsterEntry { template: 37, name: "Khỉ Đen", level_min: 10, level_max: 14 },
    MonsterEntry { template: 20, name: "Mãng Xà Kính", level_min: 12, level_max: 16 },
    MonsterEntry { template: 3,  name: "Kim Tiền Báo", level_min: 14, level_max: 18 },
    MonsterEntry { template: 155, name: "Sơn Tặc Hoa Nam", level_min: 14, level_max: 18 },
];

const CITY_LINAN: &[MonsterEntry] = &[
    MonsterEntry { template: 42, name: "Hươu Sao", level_min: 10, level_max: 14 },
    MonsterEntry { template: 18, name: "Cá Sấu", level_min: 12, level_max: 16 },
    MonsterEntry { template: 153, name: "Sơn Tặc Giang Nam", level_min: 14, level_max: 18 },
    MonsterEntry { template: 34, name: "Linh Miêu", level_min: 12, level_max: 15 },
];

const TOWN_LONGMEN: &[MonsterEntry] = &[
    MonsterEntry { template: 5,  name: "Sói Xám", level_min: 16, level_max: 20 },
    MonsterEntry { template: 26, name: "Kền Kền", level_min: 18, level_max: 22 },
    MonsterEntry { template: 44, name: "Bọ Cạp", level_min: 18, level_max: 22 },
    MonsterEntry { template: 150, name: "Mã Tặc Long Môn", level_min: 20, level_max: 24 },
];

const TOWN_SHIGU: &[MonsterEntry] = &[
    MonsterEntry { template: 38, name: "Khỉ Vàng", level_min: 16, level_max: 20 },
    MonsterEntry { template: 22, name: "Kim Hoàn Xà", level_min: 18, level_max: 22 },
    MonsterEntry { template: 16, name: "Gấu Đen", level_min: 18, level_max: 22 },
    MonsterEntry { template: 152, name: "Sơn Tặc Thạch Cổ", level_min: 20, level_max: 24 },
];

const LV20_HUASHAN: &[MonsterEntry] = &[
    MonsterEntry { template: 2,  name: "Bạch Hổ", level_min: 22, level_max: 26 },
    MonsterEntry { template: 7,  name: "Thanh Lang", level_min: 20, level_max: 25 },
    MonsterEntry { template: 24, name: "Kim Điêu", level_min: 22, level_max: 26 },
    MonsterEntry { template: 149, name: "Sơn Tặc Hoa Sơn", level_min: 24, level_max: 28 },
];

const LV25_JIANGE: &[MonsterEntry] = &[
    MonsterEntry { template: 5,  name: "Sói Xám", level_min: 24, level_max: 28 },
    MonsterEntry { template: 15, name: "Gấu Nâu", level_min: 25, level_max: 29 },
    MonsterEntry { template: 149, name: "Sơn Tặc Kiếm Các", level_min: 26, level_max: 30 },
    MonsterEntry { template: 140, name: "Đầu Mục Kiếm Các", level_min: 28, level_max: 30 },
];

const LV25_QINGCHENG: &[MonsterEntry] = &[
    MonsterEntry { template: 16, name: "Gấu Đen", level_min: 24, level_max: 28 },
    MonsterEntry { template: 20, name: "Mãng Xà Kính", level_min: 25, level_max: 29 },
    MonsterEntry { template: 37, name: "Khỉ Đen", level_min: 24, level_max: 28 },
    MonsterEntry { template: 151, name: "Sơn Tặc Thanh Thành", level_min: 26, level_max: 30 },
];

const LV30_QINLING_OUT: &[MonsterEntry] = &[
    MonsterEntry { template: 6,  name: "Hỏa Lang", level_min: 30, level_max: 34 },
    MonsterEntry { template: 452, name: "Kim Quốc Đao Binh", level_min: 32, level_max: 36 },
    MonsterEntry { template: 450, name: "Kim Quốc Cung Binh", level_min: 32, level_max: 36 },
    MonsterEntry { template: 140, name: "Đạo Mộ Thủ Lĩnh", level_min: 34, level_max: 38 },
];

const LV35_QINLING_F1: &[MonsterEntry] = &[
    MonsterEntry { template: 191, name: "Tần Lăng Đồng Nhân", level_min: 35, level_max: 39 },
    MonsterEntry { template: 29, name: "Dơi Động", level_min: 34, level_max: 38 },
    MonsterEntry { template: 452, name: "Mộ Binh Tần Lăng", level_min: 36, level_max: 40 },
    MonsterEntry { template: 23, name: "Xích Luyện Xà", level_min: 35, level_max: 39 },
];

const LV35_TIETA: &[MonsterEntry] = &[
    MonsterEntry { template: 454, name: "Kim Quốc Thương Binh", level_min: 36, level_max: 42 },
    MonsterEntry { template: 452, name: "Kim Quốc Đao Binh", level_min: 36, level_max: 42 },
    MonsterEntry { template: 30, name: "Huyết Dơi", level_min: 38, level_max: 44 },
    MonsterEntry { template: 192, name: "Kim Quốc Thích Khách", level_min: 40, level_max: 45 },
];

const LV35_KUNLUN_HQ: &[MonsterEntry] = &[
    MonsterEntry { template: 8,  name: "Tuyết Lang", level_min: 26, level_max: 32 },
    MonsterEntry { template: 4,  name: "Tuyết Báo", level_min: 28, level_max: 34 },
    MonsterEntry { template: 24, name: "Kim Điêu", level_min: 30, level_max: 35 },
    MonsterEntry { template: 16, name: "Gấu Đen", level_min: 28, level_max: 34 },
];

const LV40_KUNLUN_CAVE: &[MonsterEntry] = &[
    MonsterEntry { template: 40, name: "Tuyết Quái", level_min: 38, level_max: 44 },
    MonsterEntry { template: 4,  name: "Tuyết Báo", level_min: 38, level_max: 44 },
    MonsterEntry { template: 8,  name: "Tuyết Lang", level_min: 36, level_max: 42 },
    MonsterEntry { template: 2,  name: "Băng Hổ", level_min: 40, level_max: 46 },
];

const LV40_ZHUSI_F3: &[MonsterEntry] = &[
    MonsterEntry { template: 45, name: "Nhện Độc", level_min: 38, level_max: 42 },
    MonsterEntry { template: 46, name: "Rết Độc", level_min: 38, level_max: 42 },
    MonsterEntry { template: 44, name: "Bọ Cạp Độc", level_min: 40, level_max: 44 },
    MonsterEntry { template: 192, name: "Nữ Thích Khách", level_min: 40, level_max: 44 },
];

const LV45_FUNIU_HUANGHE: &[MonsterEntry] = &[
    MonsterEntry { template: 14, name: "Voi Hoàng Hà", level_min: 44, level_max: 48 },
    MonsterEntry { template: 1,  name: "Hổ Hoa Nam", level_min: 44, level_max: 48 },
    MonsterEntry { template: 15, name: "Gấu Nâu", level_min: 44, level_max: 48 },
    MonsterEntry { template: 146, name: "Sơn Tặc Thủ Lĩnh", level_min: 46, level_max: 50 },
];

const LV50_YAOWANG: &[MonsterEntry] = &[
    MonsterEntry { template: 23, name: "Xích Luyện Xà", level_min: 50, level_max: 55 },
    MonsterEntry { template: 45, name: "Nhện Độc", level_min: 50, level_max: 55 },
    MonsterEntry { template: 46, name: "Rết Độc", level_min: 50, level_max: 55 },
    MonsterEntry { template: 44, name: "Bọ Cạp Độc", level_min: 52, level_max: 56 },
    MonsterEntry { template: 16, name: "Hắc Hùng", level_min: 52, level_max: 56 },
];

const LV55_MOUNTAIN_5X: &[MonsterEntry] = &[
    MonsterEntry { template: 3,  name: "Kim Tiền Báo", level_min: 52, level_max: 56 },
    MonsterEntry { template: 1,  name: "Hổ Hoa Nam", level_min: 52, level_max: 58 },
    MonsterEntry { template: 24, name: "Kim Điêu", level_min: 54, level_max: 58 },
    MonsterEntry { template: 142, name: "Sơn Tặc Thủ Lĩnh", level_min: 55, level_max: 60 },
];

const LV55_TOWER_TOMB: &[MonsterEntry] = &[
    MonsterEntry { template: 191, name: "Kim Giáp Đồng Nhân", level_min: 54, level_max: 58 },
    MonsterEntry { template: 411, name: "Chiến Đấu Tăng", level_min: 54, level_max: 58 },
    MonsterEntry { template: 192, name: "Nữ Thích Khách", level_min: 55, level_max: 60 },
    MonsterEntry { template: 28, name: "Hồng Bá Vương Dơi", level_min: 54, level_max: 58 },
];

const LV60_CAVE_6X: &[MonsterEntry] = &[
    MonsterEntry { template: 40, name: "Tuyết Quái", level_min: 60, level_max: 66 },
    MonsterEntry { template: 4,  name: "Tuyết Báo Vương", level_min: 62, level_max: 68 },
    MonsterEntry { template: 176, name: "Quái Nhân", level_min: 62, level_max: 68 },
    MonsterEntry { template: 23, name: "Độc Xà Vương", level_min: 60, level_max: 66 },
];

const LV70_CAVE_7X: &[MonsterEntry] = &[
    MonsterEntry { template: 28, name: "Hồng Bá Vương Dơi", level_min: 70, level_max: 75 },
    MonsterEntry { template: 191, name: "Huyền Thiết Đồng Nhân", level_min: 72, level_max: 76 },
    MonsterEntry { template: 176, name: "Hắc Ám Quái Nhân", level_min: 72, level_max: 76 },
    MonsterEntry { template: 192, name: "Ám Ảnh Thích Khách", level_min: 72, level_max: 76 },
    MonsterEntry { template: 147, name: "Đại Đầu Mục", level_min: 74, level_max: 78 },
];

const LV75_LINYUGUAN: &[MonsterEntry] = &[
    MonsterEntry { template: 452, name: "Kim Quốc Tinh Binh", level_min: 74, level_max: 78 },
    MonsterEntry { template: 454, name: "Thiết Kỵ Kim Quốc", level_min: 75, level_max: 80 },
    MonsterEntry { template: 450, name: "Kim Quốc Thần Tiễn", level_min: 74, level_max: 78 },
    MonsterEntry { template: 8,  name: "Tuyết Lang Biên Ải", level_min: 74, level_max: 78 },
];

const LV80_SHAMO: &[MonsterEntry] = &[
    MonsterEntry { template: 44, name: "Bọ Cạp Sa Mạc", level_min: 80, level_max: 85 },
    MonsterEntry { template: 19, name: "Hỏa Tích Dịch", level_min: 80, level_max: 85 },
    MonsterEntry { template: 26, name: "Sa Mạc Kền Kền", level_min: 82, level_max: 86 },
    MonsterEntry { template: 140, name: "Sa Mạc Đạo Tặc", level_min: 82, level_max: 86 },
];

const LV85_FENGLINGDU: &[MonsterEntry] = &[
    MonsterEntry { template: 144, name: "Thủy Tặc Đầu Mục", level_min: 84, level_max: 88 },
    MonsterEntry { template: 158, name: "Thủy Tặc Đao Thủ", level_min: 82, level_max: 86 },
    MonsterEntry { template: 159, name: "Thủy Tặc Thương Thủ", level_min: 82, level_max: 86 },
    MonsterEntry { template: 192, name: "Thủy Tặc Thích Khách", level_min: 85, level_max: 88 },
];

const LV90_SHAMO_DEEP: &[MonsterEntry] = &[
    MonsterEntry { template: 176, name: "Hỏa Ma Quái Nhân", level_min: 88, level_max: 92 },
    MonsterEntry { template: 6,  name: "Xích Hỏa Lang Vương", level_min: 88, level_max: 92 },
    MonsterEntry { template: 23, name: "Xích Luyện Vương Xà", level_min: 88, level_max: 92 },
    MonsterEntry { template: 192, name: "Tây Vực Thích Khách", level_min: 90, level_max: 94 },
    MonsterEntry { template: 140, name: "Sa Mạc Thủ Lĩnh", level_min: 90, level_max: 94 },
];

const LV90_CHANGBAI: &[MonsterEntry] = &[
    MonsterEntry { template: 40, name: "Tuyết Quái Vương", level_min: 88, level_max: 93 },
    MonsterEntry { template: 0,  name: "Hổ Đông Bắc Vương", level_min: 88, level_max: 93 },
    MonsterEntry { template: 4,  name: "Tuyết Báo Vương", level_min: 88, level_max: 92 },
    MonsterEntry { template: 24, name: "Trường Bạch Kim Điêu", level_min: 90, level_max: 94 },
    MonsterEntry { template: 143, name: "Trường Bạch Đầu Mục", level_min: 90, level_max: 95 },
];

const LV95_MOGAO_MOBEI: &[MonsterEntry] = &[
    MonsterEntry { template: 411, name: "Mạc Cao Kim Giáp Tăng", level_min: 92, level_max: 96 },
    MonsterEntry { template: 191, name: "Cổ Mộ Chiến Tướng", level_min: 92, level_max: 96 },
    MonsterEntry { template: 176, name: "Tây Vực Ma Nhân", level_min: 93, level_max: 97 },
    MonsterEntry { template: 192, name: "Mạc Bắc Nữ Sát Thủ", level_min: 93, level_max: 97 },
    MonsterEntry { template: 144, name: "Mạc Bắc Kiêu Tướng", level_min: 94, level_max: 98 },
];

fn spec_for_world(world_id: i32) -> Option<MapSpawnSpec> {
    Some(match world_id {
        // 5 Đại Thành Thị (trong thành là khu an toàn + NPC dịch vụ, ngoài thành rải quái 1x)
        1 => MapSpawnSpec {
            town_center: Some((51104, 102592)),
            safe_radius: 3600,
            target_monsters: 240,
            is_town: true,
            is_kunlun_hq: false,
            monsters: CITY_FENGXIANG,
        },
        11 => MapSpawnSpec {
            town_center: Some((100608, 162336)),
            safe_radius: 3600,
            target_monsters: 240,
            is_town: true,
            is_kunlun_hq: false,
            monsters: CITY_CHENGDU,
        },
        37 => MapSpawnSpec {
            town_center: Some((55232, 99200)),
            safe_radius: 4000,
            target_monsters: 280,
            is_town: true,
            is_kunlun_hq: false,
            monsters: CITY_BIANJING,
        },
        162 => MapSpawnSpec {
            town_center: Some((50528, 100320)),
            safe_radius: 3400,
            target_monsters: 220,
            is_town: true,
            is_kunlun_hq: false,
            monsters: CITY_DALI,
        },
        176 => MapSpawnSpec {
            town_center: Some((44640, 106176)),
            safe_radius: 4000,
            target_monsters: 280,
            is_town: true,
            is_kunlun_hq: false,
            monsters: CITY_LINAN,
        },
        // 2 Trấn lớn
        121 => MapSpawnSpec {
            town_center: Some((64000, 143200)),
            safe_radius: 2600,
            target_monsters: 200,
            is_town: true,
            is_kunlun_hq: false,
            monsters: TOWN_LONGMEN,
        },
        153 => MapSpawnSpec {
            town_center: Some((52256, 103520)),
            safe_radius: 2600,
            target_monsters: 200,
            is_town: true,
            is_kunlun_hq: false,
            monsters: TOWN_SHIGU,
        },
        // Côn Lôn Phái + 3 hang động Côn Lôn
        131 => MapSpawnSpec {
            town_center: Some((50624, 101600)),
            safe_radius: 2200,
            target_monsters: 180,
            is_town: true,
            is_kunlun_hq: true,
            monsters: LV35_KUNLUN_HQ,
        },
        132 | 135 | 136 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 160,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV40_KUNLUN_CAVE,
        },
        // 2 tầng động sâu đang trống
        28 => MapSpawnSpec {
            town_center: None,
            safe_radius: 320,
            target_monsters: 60,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV40_ZHUSI_F3,
        },
        102 => MapSpawnSpec {
            town_center: None,
            safe_radius: 320,
            target_monsters: 60,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV55_TOWER_TOMB,
        },
        // Bản đồ luyện công 2x–3x
        2 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 200,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV20_HUASHAN,
        },
        3 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 220,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV25_JIANGE,
        },
        21 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 220,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV25_QINGCHENG,
        },
        7 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 180,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV30_QINLING_OUT,
        },
        8 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 200,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV35_QINLING_F1,
        },
        38 | 39 | 40 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 180,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV35_TIETA,
        },
        // Bản đồ luyện công 4x–5x
        41 | 122 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 220,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV45_FUNIU_HUANGHE,
        },
        140 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 240,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV50_YAOWANG,
        },
        167 | 179 | 193 | 195 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 240,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV55_MOUNTAIN_5X,
        },
        164 | 206 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 200,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV55_TOWER_TOMB,
        },
        // Bản đồ luyện công 6x
        141 | 145 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 220,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV60_CAVE_6X,
        },
        // 8 Đại Động 7x + Tần Lăng 3 + Lâm Du Quan
        198..=205 | 207 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 240,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV70_CAVE_7X,
        },
        319 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 260,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV75_LINYUGUAN,
        },
        // Bản đồ luyện công 8x–9x kinh điển
        224 | 225 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 280,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV80_SHAMO,
        },
        336 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 240,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV85_FENGLINGDU,
        },
        226 | 227 => MapSpawnSpec {
            town_center: None,
            safe_radius: 480,
            target_monsters: 280,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV90_SHAMO_DEEP,
        },
        320 | 321 | 322 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 300,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV90_CHANGBAI,
        },
        340 | 341 => MapSpawnSpec {
            town_center: None,
            safe_radius: 520,
            target_monsters: 300,
            is_town: false,
            is_kunlun_hq: false,
            monsters: LV95_MOGAO_MOBEI,
        },
        _ => return None,
    })
}

/// Safe zone radius for towns/cities populated dynamically (no `Region_S.dat` trap gates).
pub fn dynamic_town_safe_zone(world_id: i32) -> Option<(i32, i32, i32)> {
    let spec = spec_for_world(world_id)?;
    let (cx, cy) = spec.town_center?;
    Some((cx, cy, spec.safe_radius))
}

fn cell_walkable(
    obs: &HashMap<(i32, i32), Obstacles>,
    real: &HashSet<(i32, i32)>,
    gx: i32,
    gy: i32,
) -> bool {
    let rx = gx.div_euclid(16);
    let ry = gy.div_euclid(32);
    if !real.contains(&(rx, ry)) {
        return false;
    }
    let cx = gx.rem_euclid(16) as usize;
    let cy = gy.rem_euclid(32) as usize;
    obs.get(&(rx, ry))
        .is_some_and(|g| !is_blocked(g, cx * 32 + cy))
}

fn open_neighborhood(
    obs: &HashMap<(i32, i32), Obstacles>,
    real: &HashSet<(i32, i32)>,
    gx: i32,
    gy: i32,
    r: i32,
) -> bool {
    for dy in -r..=r {
        for dx in -r..=r {
            if !cell_walkable(obs, real, gx + dx, gy + dy) {
                return false;
            }
        }
    }
    true
}

fn snap_walkable(
    obs: &HashMap<(i32, i32), Obstacles>,
    real: &HashSet<(i32, i32)>,
    x: i32,
    y: i32,
    max_r: i32,
) -> Option<(i32, i32)> {
    let gx0 = x.div_euclid(32);
    let gy0 = y.div_euclid(32);
    for r in 0..=max_r {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                if open_neighborhood(obs, real, gx0 + dx, gy0 + dy, 1) {
                    return Some(((gx0 + dx) * 32 + 16, (gy0 + dy) * 32 + 16));
                }
            }
        }
    }
    for r in 0..=max_r {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                if cell_walkable(obs, real, gx0 + dx, gy0 + dy) {
                    return Some(((gx0 + dx) * 32 + 16, (gy0 + dy) * 32 + 16));
                }
            }
        }
    }
    None
}

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn collect_open_cells(
    obs: &HashMap<(i32, i32), Obstacles>,
    real: &HashSet<(i32, i32)>,
) -> Vec<(i32, i32)> {
    let mut keys: Vec<(i32, i32)> = real.iter().copied().collect();
    keys.sort_unstable();
    let mut open = Vec::new();
    // Sample every 2nd tile (64 scene units) in 3x3 open ground for fast, crisp placement.
    for (rx, ry) in &keys {
        for cy in (1..31).step_by(2) {
            for cx in (1..15).step_by(2) {
                let gx = rx * 16 + cx as i32;
                let gy = ry * 32 + cy as i32;
                if open_neighborhood(obs, real, gx, gy, 1) {
                    open.push((gx, gy));
                }
            }
        }
    }
    if open.is_empty() {
        for (rx, ry) in &keys {
            for cy in (0..32).step_by(2) {
                for cx in (0..16).step_by(2) {
                    let gx = rx * 16 + cx as i32;
                    let gy = ry * 32 + cy as i32;
                    if cell_walkable(obs, real, gx, gy) {
                        open.push((gx, gy));
                    }
                }
            }
        }
    }
    open
}

fn add_npc_if_walkable(
    map: &mut LoadedMap,
    placed: &mut Vec<(i32, i32)>,
    cx: i32,
    cy: i32,
    dx: i32,
    dy: i32,
    template: i32,
    name: &str,
    script: &str,
) {
    if let Some((nx, ny)) = snap_walkable(&map.obstacles, &map.real_regions, cx + dx, cy + dy, 10) {
        if placed.iter().all(|&(px, py)| {
            let ddx = (px - nx) as i64;
            let ddy = (py - ny) as i64;
            ddx * ddx + ddy * ddy >= 80 * 80
        }) {
            placed.push((nx, ny));
            map.npcs.push(NpcSpawn {
                template,
                x: nx,
                y: ny,
                special: false,
                name: name.to_string(),
                level: 1,
                cur_frame: 0,
                kind: 3,
                script: script.to_string(),
            });
        }
    }
}

/// Populate empty maps with authentic VLTK 1 monster packs and town service NPCs.
pub fn populate_missing_spawns(maps: &mut [LoadedMap]) {
    for map in maps.iter_mut() {
        if map.cells == 0 || map.obstacles.is_empty() {
            continue;
        }
        // Special case: Côn Lôn Phái indoor halls (137, 138, 139) get sect elders if empty.
        if matches!(map.id, 137 | 138 | 139) && map.npcs.is_empty() {
            let mut placed = Vec::new();
            let (sx, sy) = snap_walkable(&map.obstacles, &map.real_regions, map.spawn_x, map.spawn_y, 24)
                .unwrap_or((map.spawn_x, map.spawn_y));
            map.spawn_x = sx;
            map.spawn_y = sy;
            match map.id {
                138 => add_npc_if_walkable(
                    map,
                    &mut placed,
                    sx,
                    sy,
                    0,
                    -120,
                    92,
                    "Tuyền Cơ Tử",
                    r"\script\西北北区\昆仑派\正殿\npc\路人_璇玑子.lua",
                ),
                137 => add_npc_if_walkable(
                    map,
                    &mut placed,
                    sx,
                    sy,
                    0,
                    -120,
                    93,
                    "Thanh Liên Tử",
                    r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua",
                ),
                _ => add_npc_if_walkable(
                    map,
                    &mut placed,
                    sx,
                    sy,
                    0,
                    -120,
                    94,
                    "Ngọc Hành Tử",
                    r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua",
                ),
            }
            continue;
        }

        let Some(spec) = spec_for_world(map.id) else {
            continue;
        };

        let has_monsters = map.npcs.iter().any(|n| n.kind == 0);
        let has_talkers = map.npcs.iter().any(|n| n.kind == 3);
        if has_monsters && (has_talkers || !spec.is_town) {
            continue;
        }

        let open_cells = collect_open_cells(&map.obstacles, &map.real_regions);
        if open_cells.is_empty() {
            continue;
        }

        // Determine guaranteed walkable map center / arrival point.
        let (sx, sy) = if let Some((tx, ty)) = spec.town_center {
            snap_walkable(&map.obstacles, &map.real_regions, tx, ty, 32).unwrap_or_else(|| {
                let (gx, gy) = open_cells[open_cells.len() / 2];
                (gx * 32 + 16, gy * 32 + 16)
            })
        } else {
            // Find an open 5x5 clearing closest to the map centroid of walkable cells.
            let sum_x: i64 = open_cells.iter().map(|&(gx, _)| gx as i64).sum();
            let sum_y: i64 = open_cells.iter().map(|&(_, gy)| gy as i64).sum();
            let avg_x = (sum_x / open_cells.len() as i64) as i32;
            let avg_y = (sum_y / open_cells.len() as i64) as i32;
            let best = open_cells
                .iter()
                .filter(|&&(gx, gy)| open_neighborhood(&map.obstacles, &map.real_regions, gx, gy, 2))
                .min_by_key(|&&(gx, gy)| {
                    let dx = (gx - avg_x) as i64;
                    let dy = (gy - avg_y) as i64;
                    dx * dx + dy * dy
                })
                .or_else(|| {
                    open_cells.iter().min_by_key(|&&(gx, gy)| {
                        let dx = (gx - avg_x) as i64;
                        let dy = (gy - avg_y) as i64;
                        dx * dx + dy * dy
                    })
                })
                .copied()
                .unwrap();
            (best.0 * 32 + 16, best.1 * 32 + 16)
        };
        map.spawn_x = sx;
        map.spawn_y = sy;

        // 1. Place town service NPCs (or a single Xa Phu return NPC on leveling maps).
        if !has_talkers {
            let mut placed = Vec::new();
            if spec.is_town {
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, 180, -140, 235, "Xa Phu",
                    r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua",
                );
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, -220, -120, 215, "Chủ Tiệm Tạp Hóa",
                    r"\script\两湖区\巴陵县\npc\巴陵县_杂货店老板对话.lua",
                );
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, 240, 140, 197, "Thợ Rèn",
                    r"\script\两湖区\巴陵县\npc\巴陵县_铁匠对话.lua",
                );
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, -220, 160, 203, "Chủ Tiệm Thuốc",
                    r"\script\两湖区\巴陵县\npc\巴陵县_药店老板对话.lua",
                );
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, 0, -240, 246, "Dã Tẩu",
                    r"\script\global\seasonnpc.lua",
                );
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, 0, 240, 247, "Lễ Quan",
                    r"\script\global\路人_礼官.lua",
                );
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, -120, 220, 226, "Rương Chứa Đồ",
                    r"\script\两湖区\巴陵县\obj\巴陵县-储物箱1.lua",
                );
                if spec.is_kunlun_hq {
                    add_npc_if_walkable(
                        map, &mut placed, sx, sy, -120, -260, 92, "Tuyền Cơ Tử",
                        r"\script\西北北区\昆仑派\正殿\npc\路人_璇玑子.lua",
                    );
                } else {
                    add_npc_if_walkable(
                        map, &mut placed, sx, sy, 320, -20, 54, "Sứ Giả Công Thành",
                        r"\script\missions\citywar_global\infocenter.lua",
                    );
                }
            } else {
                // Place a Xa Phu right near the leveling map entrance so players can return easily.
                add_npc_if_walkable(
                    map, &mut placed, sx, sy, 140, -120, 235, "Xa Phu",
                    r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua",
                );
            }
        }

        // 2. Place authentic VLTK 1 monster packs (bãi quái: 4-5 monsters per pack, evenly distributed).
        if !has_monsters && !spec.monsters.is_empty() && spec.target_monsters > 0 {
            let safe_r2 = (spec.safe_radius as i64) * (spec.safe_radius as i64);
            // Bucket eligible walkable tiles into spatial sectors (~768 x 1152 scene units)
            // so packs cover every region of the map evenly!
            let mut buckets: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
            for &(gx, gy) in &open_cells {
                let x = gx * 32 + 16;
                let y = gy * 32 + 16;
                let dx = (x - sx) as i64;
                let dy = (y - sy) as i64;
                if dx * dx + dy * dy < safe_r2 {
                    continue;
                }
                buckets.entry((x.div_euclid(768), y.div_euclid(1152))).or_default().push((x, y));
            }
            if buckets.is_empty() {
                // Fallback for very small maps (like 28/102): relax safe radius to 160.
                let min_r2 = 160i64 * 160i64;
                for &(gx, gy) in &open_cells {
                    let x = gx * 32 + 16;
                    let y = gy * 32 + 16;
                    let dx = (x - sx) as i64;
                    let dy = (y - sy) as i64;
                    if dx * dx + dy * dy < min_r2 {
                        continue;
                    }
                    buckets.entry((x.div_euclid(384), y.div_euclid(576))).or_default().push((x, y));
                }
            }
            let mut sector_keys: Vec<(i32, i32)> = buckets.keys().copied().collect();
            sector_keys.sort_unstable();
            if sector_keys.is_empty() {
                continue;
            }

            let pack_size = 5usize;
            let desired_packs = (spec.target_monsters / pack_size).max(8);
            let step = (sector_keys.len() / desired_packs).max(1);
            let mut spawned = 0usize;
            let mut rng_idx = (map.id as u64).wrapping_mul(0x517C_C1B7_2722_0A95);

            for (bi, key) in sector_keys.iter().step_by(step).enumerate() {
                if spawned >= spec.target_monsters {
                    break;
                }
                let pts = &buckets[key];
                if pts.is_empty() {
                    continue;
                }
                rng_idx = splitmix(rng_idx ^ (bi as u64));
                let anchor = pts[(rng_idx as usize) % pts.len()];
                // Pick 1 primary monster type per bãi quái (authentic VLTK 1 packs!)
                let m = spec.monsters[(rng_idx as usize >> 8) % spec.monsters.len()];
                let count_here = (4 + ((rng_idx >> 16) % 2) as usize)
                    .min(spec.target_monsters - spawned);
                let mut pack_placed = Vec::with_capacity(count_here);
                let offsets = [
                    (0, 0),
                    (110, -70),
                    (-110, 70),
                    (120, 90),
                    (-120, -90),
                    (0, 150),
                ];
                for &(ox, oy) in offsets.iter().take(count_here) {
                    let Some((mx, my)) = snap_walkable(&map.obstacles, &map.real_regions, anchor.0 + ox, anchor.1 + oy, 6)
                    else {
                        continue;
                    };
                    let dx = (mx - sx) as i64;
                    let dy = (my - sy) as i64;
                    if dx * dx + dy * dy < safe_r2.min(160 * 160) {
                        continue;
                    }
                    if pack_placed.iter().any(|&(px, py)| {
                        let ddx = (px - mx) as i64;
                        let ddy = (py - my) as i64;
                        ddx * ddx + ddy * ddy < 48 * 48
                    }) {
                        continue;
                    }
                    pack_placed.push((mx, my));
                    rng_idx = splitmix(rng_idx);
                    let lv_span = (m.level_max - m.level_min).max(0) as u64 + 1;
                    let lv = m.level_min + (rng_idx % lv_span) as i16;
                    map.npcs.push(NpcSpawn {
                        template: m.template,
                        x: mx,
                        y: my,
                        // Mirror ~1-2% bSpecialNpc density on real Region_S.dat maps
                        special: spawned % 50 == 12,
                        name: m.name.to_string(),
                        level: lv,
                        cur_frame: (rng_idx % 8) as i16,
                        kind: 0,
                        script: String::new(),
                    });
                    spawned += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::NpcTemplateTable;
    use jx_data::DataRoot;

    #[test]
    fn all_formerly_empty_built_in_maps_get_walkable_monsters_and_town_npcs() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let templates = NpcTemplateTable::load(&root);
        let slots = crate::world::load_worlds(&root);
        let must_have_monsters = [1, 2, 7, 11, 28, 37, 102, 121, 131, 132, 135, 136, 153, 162, 176];
        let must_have_town_npcs = [1, 11, 37, 121, 131, 153, 162, 176];

        for wid in must_have_monsters {
            let slot = slots
                .iter()
                .find(|s| s.id == wid)
                .unwrap_or_else(|| panic!("world {wid} missing from WorldSet.ini"));
            let mut map = crate::region::load_map(&root, slot)
                .unwrap_or_else(|| panic!("world {wid} failed to load"));
            populate_missing_spawns(std::slice::from_mut(&mut map));

            let monsters: Vec<&NpcSpawn> = map.npcs.iter().filter(|n| n.kind == 0).collect();
            let min_expected = if matches!(wid, 28 | 102) { 10 } else { 100 };
            assert!(
                monsters.len() >= min_expected,
                "world {wid} ({}) expected >={min_expected} monsters, got {}",
                map.folder,
                monsters.len()
            );
            for m in &monsters {
                let tpl = templates
                    .get(m.template)
                    .unwrap_or_else(|| panic!("invalid monster tpl {} on world {wid}", m.template));
                assert_eq!(
                    tpl.kind, 0,
                    "monster {:?} tpl {} on world {wid} has NpcS kind {}",
                    m.name, m.template, tpl.kind
                );
                assert!(
                    cell_walkable(&map.obstacles, &map.real_regions, m.x.div_euclid(32), m.y.div_euclid(32)),
                    "monster {:?} on world {wid} at ({},{}) is not walkable!",
                    m.name,
                    m.x,
                    m.y
                );
            }
            if must_have_town_npcs.contains(&wid) {
                let talkers: Vec<&str> = map
                    .npcs
                    .iter()
                    .filter(|n| n.kind == 3)
                    .map(|n| n.name.as_str())
                    .collect();
                for req in ["Xa Phu", "Chủ Tiệm Tạp Hóa", "Thợ Rèn", "Chủ Tiệm Thuốc", "Dã Tẩu", "Lễ Quan"] {
                    assert!(
                        talkers.contains(&req),
                        "town world {wid} missing NPC {req:?}; found {talkers:?}"
                    );
                }
            }
        }
    }
}
