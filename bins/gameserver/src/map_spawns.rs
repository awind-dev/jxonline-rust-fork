//! Authentic `autoexec_npc.lua` Hoàng Kim (`task/newtask`) NPCs & bosses and
//! fallback safe-zone radii for towns/cities without `Region_S.dat` trap gates.

use crate::region::{LoadedMap, NpcSpawn};

/// Safe zone radius for towns/cities populated dynamically (no `Region_S.dat` trap gates).
pub fn dynamic_town_safe_zone(world_id: i32) -> Option<(i32, i32, i32)> {
    Some(match world_id {
        // 5 Đại Thành Thị
        1 => (51104, 102592, 3600),   // Phượng Tường
        11 => (100608, 162336, 3600), // Thành Đô
        37 => (55232, 99200, 4000),   // Biện Kinh
        162 => (50528, 100320, 3400), // Đại Lý
        176 => (44640, 106176, 4000), // Lâm An
        // 2 Trấn lớn
        121 => (64000, 143200, 2600), // Long Môn Trấn
        153 => (52256, 103520, 2600), // Thạch Cổ Trấn
        // Côn Lôn Phái
        131 => (50624, 101600, 2200),
        _ => return None,
    })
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
    // Chuỗi Sơ nhập Long Ngũ thành thị (Uworld1000 = 340..420) tại Biện Kinh & Lâm An (Phượng Tường đã có sẵn trong Region_S)
    AutoExecNpc { world: 37, template: 308, level: 80, kind: 3, cell_x: 1754, cell_y: 3042, name: "Truyền Nhân Võ Lâm Minh", script: r"\script\global\路人_武林盟传人.lua" },
    AutoExecNpc { world: 37, template: 199, level: 80, kind: 3, cell_x: 1713, cell_y: 3103, name: "Thợ Rèn", script: r"\script\中原北区\汴京\汴京\npc\汴京_铁匠1对话.lua" },
    AutoExecNpc { world: 176, template: 308, level: 80, kind: 3, cell_x: 1535, cell_y: 3012, name: "Truyền Nhân Võ Lâm Minh", script: r"\script\global\路人_武林盟传人.lua" },
    AutoExecNpc { world: 176, template: 391, level: 80, kind: 3, cell_x: 1444, cell_y: 3063, name: "Chủ Tiền Trang", script: r"\script\江南区\临安\临安\npc\职能_钱庄老板.lua" },
    AutoExecNpc { world: 176, template: 199, level: 80, kind: 3, cell_x: 1683, cell_y: 3222, name: "Thợ Rèn", script: r"\script\江南区\临安\临安\npc\职能_铁匠.lua" },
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
