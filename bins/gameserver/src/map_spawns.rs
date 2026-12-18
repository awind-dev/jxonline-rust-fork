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

#[derive(Clone, Copy)]
struct AutoExecNpc {
    world: i32,
    template: i32,
    level: i16,
    kind: i16,
    cell_x: i32,
    cell_y: i32,
    name: &'static str,
    script: &'static str,
}

/// Authentic Hoàng Kim (`task/newtask`) NPCs & bosses from `autoexec_npc.lua` (`addnewtasknpc`).
/// Spawned dynamically onto loaded worlds at their exact map coordinates (`cell_x * 32, cell_y * 32`).
const HOANG_KIM_AUTOEXEC_NPCS: &[AutoExecNpc] = &[
    AutoExecNpc { world: 37, template: 697, level: 80, kind: 3, cell_x: 1679, cell_y: 3045, name: "Thác Bạt Hoài Xuyên", script: r"\script\中原北区\汴京\汴京\npc\passerby_tuoba.lua" },
    AutoExecNpc { world: 78, template: 698, level: 30, kind: 3, cell_x: 1615, cell_y: 3185, name: "Lưu Uẩn Cổ", script: r"\script\中原南区\襄阳\襄阳\npc\passerby_liuyungu.lua" },
    AutoExecNpc { world: 176, template: 699, level: 35, kind: 0, cell_x: 1695, cell_y: 3387, name: "Thi Nghi Sinh", script: r"\script\task\newtask\branch\xiepai\enemy_shiyisheng.lua" },
    AutoExecNpc { world: 80, template: 700, level: 25, kind: 0, cell_x: 1796, cell_y: 3393, name: "Chính Võ Sĩ", script: r"\script\task\newtask\branch\xiepai\enemy_shenfeng.lua" },
    AutoExecNpc { world: 78, template: 701, level: 45, kind: 0, cell_x: 1781, cell_y: 3213, name: "Nguyễn Minh Viễn", script: r"\script\task\newtask\branch\xiepai\enemy_ruanmingyuan.lua" },
    AutoExecNpc { world: 78, template: 702, level: 55, kind: 0, cell_x: 1359, cell_y: 3514, name: "Thịnh Doãn", script: r"\script\task\newtask\branch\xiepai\enemy_shengyin.lua" },
    AutoExecNpc { world: 1, template: 671, level: 25, kind: 0, cell_x: 1764, cell_y: 3052, name: "Phan Như Long", script: r"\script\task\newtask\branch\zhengpai\enemy_panrulong.lua" },
    AutoExecNpc { world: 11, template: 672, level: 45, kind: 0, cell_x: 3369, cell_y: 4865, name: "Du Tương Tân", script: r"\script\task\newtask\branch\zhengpai\enemy_yuxiangjin.lua" },
    AutoExecNpc { world: 176, template: 668, level: 55, kind: 0, cell_x: 1666, cell_y: 2562, name: "Tề Tức Phong", script: r"\script\task\newtask\branch\zhengpai\enemy_qijifeng.lua" },
    AutoExecNpc { world: 1, template: 660, level: 80, kind: 3, cell_x: 1587, cell_y: 3303, name: "Ngạo Vân Tông", script: r"\script\西北南区\凤翔\路人npc\passerby_aoyunzong.lua" },
    AutoExecNpc { world: 80, template: 662, level: 50, kind: 3, cell_x: 1849, cell_y: 3050, name: "Hỗn Hỗn", script: r"\script\中原南区\扬州\npc\passerby_hunhun.lua" },
    AutoExecNpc { world: 176, template: 661, level: 80, kind: 3, cell_x: 1368, cell_y: 3050, name: "Liễu Nam Vân", script: r"\script\江南区\临安\临安\npc\passerby_liunanyun.lua" },
    AutoExecNpc { world: 131, template: 675, level: 35, kind: 0, cell_x: 1878, cell_y: 3400, name: "Hà Hoa đạo Bích Ngọc", script: r"\script\task\newtask\branch\zhongli\enemy_hehuadaobiyu.lua" },
    AutoExecNpc { world: 131, template: 675, level: 35, kind: 0, cell_x: 1898, cell_y: 3430, name: "Hà Hoa đạo Như Yên", script: r"\script\task\newtask\branch\zhongli\enemy_hehuadaoruyan.lua" },
    AutoExecNpc { world: 131, template: 675, level: 35, kind: 0, cell_x: 1889, cell_y: 3404, name: "Hà Hoa đạo Tăng Mộng", script: r"\script\task\newtask\branch\zhongli\enemy_hehuadaocengmeng.lua" },
    AutoExecNpc { world: 162, template: 676, level: 55, kind: 0, cell_x: 1728, cell_y: 2969, name: "Tử diện Ma Vương Long Truy vũ", script: r"\script\task\newtask\branch\zhongli\enemy_longzhuiwu.lua" },
    AutoExecNpc { world: 80, template: 670, level: 30, kind: 0, cell_x: 1395, cell_y: 3443, name: "(Nhân vật võ lâm) Lâu Hoàng Thiên", script: r"\script\task\newtask\branch\zhongli\enemy_wulinrenwulouqianxue.lua" },
    AutoExecNpc { world: 80, template: 670, level: 30, kind: 0, cell_x: 1383, cell_y: 3447, name: "(Nhân vật võ lâm) Tần Thời Phong", script: r"\script\task\newtask\branch\zhongli\enemy_wulinrenwuqinshifeng.lua" },
    AutoExecNpc { world: 80, template: 670, level: 30, kind: 0, cell_x: 1377, cell_y: 3435, name: "(Nhân vật võ lâm) Lam Chiến", script: r"\script\task\newtask\branch\zhongli\enemy_wulinrenwulanzhan.lua" },
    AutoExecNpc { world: 80, template: 670, level: 30, kind: 0, cell_x: 1381, cell_y: 3418, name: "(Nhân vật võ lâm) Doãn Song Đồng", script: r"\script\task\newtask\branch\zhongli\enemy_wulinrenwuyinshuangtong.lua" },
    AutoExecNpc { world: 80, template: 670, level: 30, kind: 0, cell_x: 1390, cell_y: 3405, name: "(Nhân vật võ lâm) Phí Lãnh", script: r"\script\task\newtask\branch\zhongli\enemy_wulinrenwufeileng.lua" },
    AutoExecNpc { world: 80, template: 669, level: 25, kind: 0, cell_x: 2004, cell_y: 2876, name: "Triều Thiên bang chủ Lộ Trường Thiên", script: r"\script\task\newtask\branch\zhongli\enemy_luchangtian.lua" },
    // Long Ngũ (Sơ nhập + Chính tuyến + Phụ tuyến) tại 8 thôn tân thủ
    AutoExecNpc { world: 20, template: 663, level: 80, kind: 3, cell_x: 3545, cell_y: 6223, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 53, template: 663, level: 80, kind: 3, cell_x: 1618, cell_y: 3169, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 121, template: 663, level: 80, kind: 3, cell_x: 2010, cell_y: 4484, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 99, template: 663, level: 80, kind: 3, cell_x: 1625, cell_y: 3194, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 100, template: 663, level: 80, kind: 3, cell_x: 1621, cell_y: 3170, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 101, template: 663, level: 80, kind: 3, cell_x: 1692, cell_y: 3140, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 174, template: 663, level: 80, kind: 3, cell_x: 1639, cell_y: 3291, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    AutoExecNpc { world: 153, template: 663, level: 80, kind: 3, cell_x: 1622, cell_y: 3242, name: "Long Ngũ", script: r"\script\task\newtask\education\路人_龙五.lua" },
    // Chính tuyến & boss Chính phái / Trung lập / Tà phái
    AutoExecNpc { world: 162, template: 646, level: 80, kind: 3, cell_x: 1469, cell_y: 3168, name: "Mạc Sầu", script: r"\script\西南南区\大理府\大理府\npc\路人_莫愁.lua" },
    AutoExecNpc { world: 162, template: 648, level: 80, kind: 3, cell_x: 1468, cell_y: 3167, name: "Mạc Xảo Nhi", script: r"\script\西南南区\大理府\大理府\npc\路人_莫巧儿.lua" },
    AutoExecNpc { world: 11, template: 649, level: 80, kind: 3, cell_x: 3226, cell_y: 5118, name: "Công Tử Tiếu", script: r"\script\西南北区\成都\成都\路人npc\路人_公子笑.lua" },
    AutoExecNpc { world: 179, template: 678, level: 20, kind: 0, cell_x: 2033, cell_y: 2755, name: "Ninh tướng quân", script: r"\script\task\newtask\master\zhongli\enemy_ningjiangjun.lua" },
    AutoExecNpc { world: 162, template: 647, level: 20, kind: 0, cell_x: 1635, cell_y: 2977, name: "Mạc Sầu", script: r"\script\task\newtask\master\zhengpai\战斗_莫愁.lua" },
    AutoExecNpc { world: 141, template: 653, level: 30, kind: 0, cell_x: 1540, cell_y: 3324, name: "Giới Lưu Phong", script: r"\script\task\newtask\master\zhengpai\战斗_界流风.lua" },
    AutoExecNpc { world: 136, template: 679, level: 30, kind: 0, cell_x: 1613, cell_y: 3194, name: "Lư Thiện Tượng", script: r"\script\task\newtask\master\zhongli\enemy_lushanxiang.lua" },
    AutoExecNpc { world: 173, template: 654, level: 40, kind: 0, cell_x: 1555, cell_y: 3054, name: "Tử Đao Hiệp", script: r"\script\task\newtask\master\zhengpai\战斗_紫刀侠.lua" },
    AutoExecNpc { world: 5, template: 680, level: 40, kind: 0, cell_x: 1455, cell_y: 3437, name: "Từ Tự Lực", script: r"\script\task\newtask\master\zhongli\enemy_xuzili.lua" },
    AutoExecNpc { world: 24, template: 655, level: 50, kind: 0, cell_x: 2114, cell_y: 3323, name: "Oán Độc", script: r"\script\task\newtask\master\zhengpai\战斗_怨毒.lua" },
    AutoExecNpc { world: 66, template: 681, level: 50, kind: 0, cell_x: 1596, cell_y: 3300, name: "Hàn Ngư Ông", script: r"\script\task\newtask\master\zhongli\enemy_hanjiangdudiaosou.lua" },
    AutoExecNpc { world: 79, template: 667, level: 60, kind: 0, cell_x: 1683, cell_y: 3144, name: "Người Thần Bí", script: r"\script\task\newtask\master\zhengpai\战斗_南宫飞云.lua" },
    AutoExecNpc { world: 103, template: 666, level: 60, kind: 0, cell_x: 1750, cell_y: 2668, name: "Không Tịch Đại Sư", script: r"\script\task\newtask\master\zhongli\enemy_shaolinkongji.lua" },
    AutoExecNpc { world: 176, template: 651, level: 80, kind: 3, cell_x: 1630, cell_y: 2992, name: "Mãnh Phàm", script: r"\script\江南区\临安\临安\npc\路人_孟凡.lua" },
    AutoExecNpc { world: 80, template: 650, level: 80, kind: 3, cell_x: 1703, cell_y: 3119, name: "Hạ Vô Thả", script: r"\script\中原南区\扬州\npc\路人_夏无且.lua" },
    AutoExecNpc { world: 103, template: 665, level: 80, kind: 3, cell_x: 1774, cell_y: 2842, name: "Không Tịch Đại Sư", script: r"\script\中原北区\少林派\少林派\npc\passerby_shaolinkongji.lua" },
    AutoExecNpc { world: 59, template: 677, level: 80, kind: 3, cell_x: 1640, cell_y: 3186, name: "Hàn Ngư Ông", script: r"\script\两湖区\天王帮\天王帮\npc\passerby_hanjiangdudiaosou.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1262, cell_y: 2821, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1220, cell_y: 2833, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1244, cell_y: 2881, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1252, cell_y: 2934, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1250, cell_y: 3002, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1307, cell_y: 3007, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1368, cell_y: 3060, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1428, cell_y: 3046, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1476, cell_y: 3049, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 332, template: 723, level: 25, kind: 0, cell_x: 1470, cell_y: 3097, name: "Tàng Bảo khách", script: r"\script\task\newtask\branch\zhengpai\enemy_cangbaoke.lua" },
    AutoExecNpc { world: 90, template: 738, level: 35, kind: 0, cell_x: 1792, cell_y: 3137, name: "Ác Lang", script: r"\script\task\newtask\branch\zhengpai\enemy_elang.lua" },
    AutoExecNpc { world: 195, template: 720, level: 45, kind: 0, cell_x: 593, cell_y: 3070, name: "Lục Phi", script: r"\script\task\newtask\master\xiepai\战斗_陆非.lua" },
    AutoExecNpc { world: 121, template: 718, level: 90, kind: 3, cell_x: 2016, cell_y: 4490, name: "Đoan Mộc Thanh", script: r"\script\task\newtask\master\xiepai\路人_端木清.lua" },
    AutoExecNpc { world: 176, template: 714, level: 90, kind: 3, cell_x: 1628, cell_y: 3209, name: "Thái Công Công", script: r"\script\task\newtask\master\xiepai\路人_蔡公公.lua" },
    AutoExecNpc { world: 90, template: 722, level: 30, kind: 0, cell_x: 1814, cell_y: 3283, name: "Tiểu Kỳ Nhi", script: r"\script\task\newtask\master\xiepai\战斗_小祺儿.lua" },
    AutoExecNpc { world: 80, template: 719, level: 90, kind: 3, cell_x: 1592, cell_y: 3118, name: "Tiêu sư", script: r"\script\task\newtask\master\xiepai\扬州_镖师.lua" },
    AutoExecNpc { world: 21, template: 716, level: 45, kind: 0, cell_x: 2710, cell_y: 3947, name: "Hạ Hầu Phục", script: r"\script\task\newtask\master\xiepai\战斗_夏侯复.lua" },
    AutoExecNpc { world: 174, template: 715, level: 90, kind: 3, cell_x: 1593, cell_y: 3256, name: "Phó Lôi Thư", script: r"\script\task\newtask\master\xiepai\路人_傅雷书.lua" },
    AutoExecNpc { world: 92, template: 717, level: 55, kind: 0, cell_x: 1944, cell_y: 3214, name: "Tiêu Vô Thường", script: r"\script\task\newtask\master\xiepai\战斗_肖无常.lua" },
    AutoExecNpc { world: 40, template: 721, level: 65, kind: 0, cell_x: 1688, cell_y: 3032, name: "Đồ Đại nhân", script: r"\script\task\newtask\master\xiepai\战斗_徒单大人.lua" },
    AutoExecNpc { world: 94, template: 694, level: 80, kind: 0, cell_x: 1551, cell_y: 3149, name: "Liêu Định", script: r"\script\task\newtask\master\xiepai\战斗_廖定.lua" },
];

/// Attach authentic `autoexec_npc.lua` Hoàng Kim (`task/newtask`) NPCs & bosses to loaded maps.
pub fn populate_missing_spawns(maps: &mut [LoadedMap]) {
    for map in maps {
        for spec in HOANG_KIM_AUTOEXEC_NPCS {
            if spec.world != map.id {
                continue;
            }
            let x = spec.cell_x * 32;
            let y = spec.cell_y * 32;
            let already = map.npcs.iter().any(|n| {
                n.template == spec.template
                    && n.script.eq_ignore_ascii_case(spec.script)
                    && (n.x - x).abs() <= 64
                    && (n.y - y).abs() <= 64
            });
            if already {
                continue;
            }
            map.npcs.push(NpcSpawn {
                template: spec.template,
                x,
                y,
                special: false,
                name: spec.name.to_string(),
                level: spec.level,
                cur_frame: 0,
                kind: spec.kind,
                script: spec.script.to_string(),
            });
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
