//! Dynamic Quest Guide & Task Journal (`F12`) backed by live map NPCs, doorway traps, and `AddNote`.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};

use jx_data::DataRoot;

use crate::combat::NpcInstance;
use crate::player::CharacterStats;
use crate::region::LoadedMap;

#[derive(Clone, Debug)]
struct NpcLoc {
    world: i32,
    x: i32,
    y: i32,
    name: String,
}

#[derive(Clone, Debug)]
pub struct QuestEntry {
    /// `"active"` (đang làm), `"ready"` (có thể nhận), `"locked"` (chưa đủ cấp), `"done"` (hoàn thành)
    pub status: &'static str,
    pub title: String,
    pub location: String,
    pub desc: String,
}

pub struct QuestGuideIndex {
    /// Lowercase normalized script path -> first matching dialog NPC location
    by_script: HashMap<String, NpcLoc>,
    /// Lowercase normalized script path -> all live spawn locations (both dialog NPCs and combat quest monsters)
    all_by_script: HashMap<String, Vec<NpcLoc>>,
    /// `(world, lowercase script suffix)` -> NPC location (for village-specific NPCs like Võ Sư / Sứ giả)
    by_world_suffix: Vec<(i32, String, NpcLoc)>,
    /// World IDs marked `IsInDoor=1` in `.wor`
    indoor_worlds: HashSet<i32>,
    /// `(src_world, dst_world)` -> doorway `(x, y)` in `src_world` (only when `src_world != dst_world` and `dst_world` is indoor)
    door_edges: HashMap<(i32, i32), (i32, i32)>,
    /// `dst_world` -> deterministic list of `(src_world, door_x, door_y, src_is_outdoor, walkable_count)`
    incoming_doors: HashMap<i32, Vec<(i32, i32, i32, bool, usize)>>,
    /// `world_id` -> display name
    world_names: HashMap<i32, String>,
}

/// Convert raw MPS world coordinates `(x, y)` into authentic VLTK 1 display coordinates `(x / 256, y / 512)`.
#[inline]
pub fn vl1_coord(x: i32, y: i32) -> (i32, i32) {
    (x / 256, y / 512)
}

fn is_completion_note(note: &str) -> bool {
    let low = note.to_lowercase();
    low.contains("được phong")
        || low.contains("hoàn thành nhiệm vụ")
        || low.contains("đã hoàn thành")
        || low.contains("xuất sư")
}

const MAX_ACTIVE_NOTES: usize = 10;

fn active_notes<'a>(entries: &[QuestEntry], notes: &'a [String]) -> Vec<&'a str> {
    if !entries.iter().any(|e| e.status == "active") {
        return Vec::new();
    }
    let start = notes
        .iter()
        .rposition(|n| is_completion_note(n))
        .map_or(0, |idx| idx + 1);
    notes[start..]
        .iter()
        .rev()
        .take(MAX_ACTIVE_NOTES)
        .map(String::as_str)
        .collect()
}

fn norm_script(s: &str) -> String {
    s.trim().replace('/', "\\").to_ascii_lowercase()
}

pub(crate) fn parse_newworld_target(txt: &str) -> Option<i32> {
    for line in txt.lines() {
        let code = line.split("--").next().unwrap_or("");
        if let Some(idx) = code.find("NewWorld") {
            let rest = &code[idx + "NewWorld".len()..];
            if let Some(open) = rest.find('(') {
                let inner = &rest[open + 1..];
                if let Some(comma) = inner.find(',') {
                    if let Ok(wid) = inner[..comma].trim().parse::<i32>() {
                        return Some(wid);
                    }
                }
            }
        }
    }
    None
}

fn load_maplist_names(root: &DataRoot) -> HashMap<i32, String> {
    let mut out = HashMap::new();
    let Ok(txt) = root.read_text(r"\settings\MapList.ini") else {
        return out;
    };
    for raw in txt.lines() {
        let line = raw.trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let Some(id_str) = k.strip_suffix("_name") else {
            continue;
        };
        let Ok(wid) = id_str.parse::<i32>() else {
            continue;
        };
        let name = v.trim();
        if !name.is_empty() {
            out.insert(wid, name.to_string());
        }
    }
    out
}

fn curated_vietnamese_world_name(world_id: i32) -> Option<&'static str> {
    Some(match world_id {
        20 => "Giang Tân Thôn",
        53 => "Ba Lăng Huyện",
        99 => "Vĩnh Lạc Trấn",
        100 => "Chu Tiên Trấn",
        101 => "Đạo Hương Thôn",
        174 => "Long Tuyền Thôn",
        179 => "La Tiêu Sơn",
        193 => "Vũ Di Sơn",
        195 => "Nhạn Đãng Sơn",
        21 => "Thanh Thành Sơn",
        242..=248 => "Tẩy Tủy Đảo",
        13 => "Nga Mi Sơn",
        14 => "Mãnh Hổ Động Huyệt",
        15 => "Giảng Kinh Đường",
        16 => "Tiền Điện (Nga Mi)",
        17 => "Chính Điện (Nga Mi)",
        18 => "Tả Thiên Điện (Nga Mi)",
        25 => "Đường Môn",
        29 => "Ám Khí Phòng",
        30 => "Hỏa Khí Phòng",
        31 => "Võ Công Phòng",
        32 => "Y Dược Phòng",
        33 => "Hội Khách Đại Sảnh",
        34 => "Nghị Sự Đại Sảnh",
        35 => "Chính Phòng (Đường Môn)",
        36 => "Tế Tổ Sảnh",
        45 => "Thiên Nhẫn Giáo (Ngoài)",
        46 => "Thiên Nhẫn Giáo (Tầng 1)",
        47 => "Thiên Nhẫn Giáo (Tầng 2 Trái)",
        48 => "Thiên Nhẫn Giáo (Tầng 2 Phải)",
        49 => "Thiên Nhẫn Giáo (Tầng 3)",
        50 => "Thất Sát Động Mê Cung",
        51 => "Thiên Nhẫn Thánh Động 1",
        52 => "Thiên Nhẫn Thánh Động 2",
        59 => "Thiên Vương Đảo",
        60 => "Tiền Điện (Thiên Vương)",
        61 => "Thiên Vương Đại Điện",
        62 => "Tẩm Cung (Thiên Vương)",
        81 => "Võ Đang Sơn",
        84 => "Tử Tiêu Đại Điện",
        85 => "Thập Phương Điện",
        86 => "Phụ Mẫu Điện",
        87 => "Long Hổ Điện",
        103 => "Thiếu Lâm Tự",
        104 => "Tàng Kinh Các",
        105 => "Đạt Ma Đường",
        106 => "Đại Hùng Bảo Điện",
        109 => "Phương Trượng Thiền Thất",
        110 => "La Hán Đường",
        111 => "Mộc Nhân Hạng",
        112 => "Thiên Phật Điện",
        114 => "La Hán Trận",
        115 => "Cái Bang",
        131 => "Côn Lôn Sơn",
        137 => "Thiên Vi Điện",
        138 => "Chính Điện (Côn Lôn)",
        139 => "Tử Vi Điện",
        154 => "Thúy Yên Môn",
        155 => "Bách Hoa Sảnh",
        156 => "Đệ Tử Phòng 1 (Thúy Yên)",
        157 => "Đệ Tử Phòng 2 (Thúy Yên)",
        183 => "Ngũ Độc Giáo",
        184 => "Xích Yết Trại (Ngũ Độc)",
        185 => "Kim Xà Trại (Ngũ Độc)",
        186 => "Mặc Thù Trại (Ngũ Độc)",
        187 => "Thanh Ngô Trại (Ngũ Độc)",
        188 => "Ngân Thiềm Trại (Ngũ Độc)",
        189 => "Tổng Trại (Ngũ Độc)",
        190 => "Nhập Môn Mê Cung (Ngũ Độc)",
        _ => return None,
    })
}

fn vietnamese_world_name(world_id: i32, folder: &str, maplist_names: &HashMap<i32, String>) -> String {
    if let Some(name) = curated_vietnamese_world_name(world_id) {
        return name.to_string();
    }
    if let Some(name) = maplist_names.get(&world_id) {
        return name.clone();
    }
    folder
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(folder)
        .to_string()
}

struct SectQuestTier {
    level: i32,
    script: &'static str,
    npc_vn: &'static str,
    hint: &'static str,
}

struct SectQuestLine {
    id: &'static str,
    name_vn: &'static str,
    task_id: i32,
    hq_world: i32,
    tiers: &'static [SectQuestTier],
}

const SECT_LINES: &[SectQuestLine] = &[
    SectQuestLine {
        id: "shaolin",
        name_vn: "Thiếu Lâm",
        task_id: 7,
        hq_world: 103,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua", npc_vn: "Phương Trượng Huyền Nhân", hint: "Gặp Phương Trượng Huyền Nhân nhận nhiệm vụ môn phái cấp 10." },
            SectQuestTier { level: 20, script: r"\script\中原北区\少林派\达摩堂\npc\路人_玄悲.lua", npc_vn: "Huyền Bi Đại Sư", hint: "Gặp Huyền Bi Đại Sư tại Đạt Ma Đường nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\中原北区\少林派\少林派\npc\路人_玄觉.lua", npc_vn: "Huyền Giác Đại Sư", hint: "Gặp Huyền Giác Đại Sư tại Thiếu Lâm nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua", npc_vn: "Phương Trượng Huyền Nhân", hint: "Gặp Phương Trượng Huyền Nhân nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\中原北区\少林派\藏经阁\npc\路人_玄慈.lua", npc_vn: "Huyền Từ Đại Sư", hint: "Gặp Huyền Từ tại Tàng Kinh Các nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\中原北区\少林派\罗汉堂\npc\路人_玄难.lua", npc_vn: "Huyền Nan Đại Sư", hint: "Gặp Huyền Nan tại La Hán Đường nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "tianwang",
        name_vn: "Thiên Vương Bang",
        task_id: 3,
        hq_world: 59,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\两湖区\天王帮\前殿\npc\twnpc02\twnpc02.lua", npc_vn: "Thiên Vương Tả Sứ", hint: "Gặp Thiên Vương Tả Sứ tại Tiền Điện nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\两湖区\天王帮\天王帮\npc\twnpc03\twnpc03.lua", npc_vn: "Hữu Sứ Dương Hồ", hint: "Gặp Hữu Sứ Dương Hồ tại Thiên Vương Đảo nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\两湖区\天王帮\天王帮\npc\twnpc04\twnpc04.lua", npc_vn: "Đường Chủ Thiên Vương", hint: "Gặp Đường Chủ tại Thiên Vương Đảo nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\两湖区\天王帮\天王大殿\npc\twnpc05\twnpc05.lua", npc_vn: "Thiên Vương Đại Điện", hint: "Vào Thiên Vương Đại Điện nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\两湖区\天王帮\天王帮\npc\twnpc09\twnpc09.lua", npc_vn: "Cổ Bách", hint: "Gặp Cổ Bách tại Thiên Vương Đảo nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\两湖区\天王帮\寝宫\npc\twnpc10\twnpc10.lua", npc_vn: "Bang Chủ Dương Anh", hint: "Vào Tẩm Cung gặp Bang Chủ Dương Anh nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "tangmen",
        name_vn: "Đường Môn",
        task_id: 2,
        hq_world: 25,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\西南北区\唐门\武功房\npc\tmnpc05\tmnpc05.lua", npc_vn: "Đường Dã (Võ Công Phòng)", hint: "Vào Võ Công Phòng gặp Đường Dã nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\西南北区\唐门\议事大厅\npc\tmnpc06\tmnpc06.lua", npc_vn: "Đường Nhất Trần (Nghị Sự Sảnh)", hint: "Vào Nghị Sự Sảnh gặp Đường Nhất Trần nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\西南北区\唐门\祭祖厅\npc\tmnpc08\tmnpc08.lua", npc_vn: "Đường Bất Nhiễm (Tế Tổ Sảnh)", hint: "Vào Tế Tổ Sảnh gặp Đường Bất Nhiễm nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\西南北区\唐门\医药房\npc\tmnpc10\tmnpc10.lua", npc_vn: "Y Dược Phòng", hint: "Vào Y Dược Phòng nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\西南北区\唐门\暗器房\npc\tmnpc12\tmnpc12.lua", npc_vn: "Ám Khí Phòng", hint: "Vào Ám Khí Phòng nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\西南北区\唐门\会客大厅\npc\tmnpc07\tmnpc07.lua", npc_vn: "Môn Chủ Đường Cừu", hint: "Vào Hội Khách Đại Sảnh gặp Môn Chủ Đường Cừu nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "wudu",
        name_vn: "Ngũ Độc Giáo",
        task_id: 10,
        hq_world: 183,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua", npc_vn: "Tang Châu (Mặc Thù Trại)", hint: "Vào Mặc Thù Trại gặp Tang Châu nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\江南区\五毒教\银蟾寨\npc\路人_白莹莹.lua", npc_vn: "Bạch Doanh Doanh (Ngân Thiềm Trại)", hint: "Vào Ngân Thiềm Trại gặp Bạch Doanh Doanh nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\江南区\五毒教\赤蝎寨\npc\路人_屠异.lua", npc_vn: "Đồ Dị (Xích Yết Trại)", hint: "Vào Xích Yết Trại gặp Đồ Dị nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\江南区\五毒教\金蛇寨\npc\路人_云不邪.lua", npc_vn: "Vân Bất Tà (Kim Xà Trại)", hint: "Vào Kim Xà Trại gặp Vân Bất Tà nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\江南区\五毒教\青蜈寨\npc\路人_汤弼.lua", npc_vn: "Thang Bật (Thanh Ngô Trại)", hint: "Vào Thanh Ngô Trại gặp Thang Bật nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\江南区\五毒教\总寨\npc\路人_教主黑面郎君.lua", npc_vn: "Giáo Chủ Hắc Diện Lang Quân", hint: "Vào cửa phải Tổng Trại gặp Giáo Chủ nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "emei",
        name_vn: "Nga Mi",
        task_id: 1,
        hq_world: 13,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\西南北区\峨嵋派\前殿\npc\emnpc07\emnpc07.lua", npc_vn: "Diệu Như (Tiền Điện)", hint: "Vào Tiền Điện gặp Diệu Như nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\西南北区\峨嵋派\讲经堂\npc\emnpc08\emnpc08.lua", npc_vn: "Giảng Kinh Đường", hint: "Vào Giảng Kinh Đường nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\西南北区\峨嵋派\峨嵋派\npc\emnpc09\emnpc09.lua", npc_vn: "Tô Tịnh (Nga Mi Sơn)", hint: "Gặp Tô Tịnh tại Nga Mi Sơn nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\西南北区\峨嵋派\左偏殿\npc\emnpc10\emnpc10.lua", npc_vn: "Tả Thiên Điện", hint: "Vào Tả Thiên Điện nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\西南北区\峨嵋派\正殿\npc\emnpc01\emnpc01.lua", npc_vn: "Chưởng Môn Thanh Hiểu Sư Thái", hint: "Vào Chính Điện gặp Thanh Hiểu Sư Thái nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\西南北区\峨嵋派\正殿\npc\emnpc01\emnpc01.lua", npc_vn: "Chưởng Môn Thanh Hiểu Sư Thái", hint: "Vào Chính Điện gặp Thanh Hiểu Sư Thái nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "cuiyan",
        name_vn: "Thúy Yên Môn",
        task_id: 6,
        hq_world: 154,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua", npc_vn: "Môn Chủ Doãn Hàm Yên", hint: "Vào Chủ Phòng gặp Doãn Hàm Yên nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\西南南区\翠烟门\守玉厅\npc\路人_嫣晓倩.lua", npc_vn: "Yên Hiểu Thiến (Thủ Ngọc Sảnh)", hint: "Vào Thủ Ngọc Sảnh gặp Yên Hiểu Thiến nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\西南南区\翠烟门\百花厅\npc\路人_何暮雪.lua", npc_vn: "Hà Mộ Tuyết (Bách Hoa Sảnh)", hint: "Vào Bách Hoa Sảnh gặp Hà Mộ Tuyết nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\西南南区\翠烟门\守玉厅\npc\路人_嫣晓倩.lua", npc_vn: "Yên Hiểu Thiến (Thủ Ngọc Sảnh)", hint: "Vào Thủ Ngọc Sảnh gặp Yên Hiểu Thiến nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua", npc_vn: "Môn Chủ Doãn Hàm Yên", hint: "Vào Chủ Phòng gặp Doãn Hàm Yên nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\西南南区\翠烟门\翠烟门\npc\路人_春香婆婆.lua", npc_vn: "Xuân Hương Bà Bà", hint: "Gặp Xuân Hương Bà Bà tại Thúy Yên Môn nhận nhiệm vụ Xuất sư." },
        ],
    },
    SectQuestLine {
        id: "gaibang",
        name_vn: "Cái Bang",
        task_id: 8,
        hq_world: 115,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua", npc_vn: "Bang Chủ Hà Nhân Ngã", hint: "Gặp Bang Chủ Hà Nhân Ngã nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\中原南区\丐帮\丐帮\npc\路人_孟苍浪.lua", npc_vn: "Mạnh Thương Lãng", hint: "Gặp Mạnh Thương Lãng nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\中原南区\丐帮\丐帮\npc\路人_罗匡生.lua", npc_vn: "La Khuông Sinh", hint: "Gặp La Khuông Sinh nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\中原南区\丐帮\丐帮\npc\路人_魏了翁.lua", npc_vn: "Ngụy Liễu Ông", hint: "Gặp Ngụy Liễu Ông nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua", npc_vn: "Bang Chủ Hà Nhân Ngã", hint: "Gặp Bang Chủ Hà Nhân Ngã nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\中原南区\丐帮\丐帮\npc\路人_佘三丈.lua", npc_vn: "Xa Tam Trượng", hint: "Gặp Xa Tam Trượng nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "tianren",
        name_vn: "Thiên Nhẫn Giáo",
        task_id: 4,
        hq_world: 49,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc02\trnpc02.lua", npc_vn: "Đường Chủ Thiên Nhẫn", hint: "Vào Thất Sát Điện (tầng 3) nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\中原北区\天忍教\天忍教室外\npc\trnpc04\trnpc04.lua", npc_vn: "Hộ Pháp Thiên Nhẫn", hint: "Gặp Hộ Pháp ngoài Thiên Nhẫn Giáo nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc05\trnpc05.lua", npc_vn: "Tả Hộ Pháp (tầng 3)", hint: "Vào tầng 3 Thiên Nhẫn Giáo nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc07\trnpc07.lua", npc_vn: "Hữu Hộ Pháp (tầng 3)", hint: "Vào tầng 3 Thiên Nhẫn Giáo nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc08\trnpc08.lua", npc_vn: "Thánh Nữ Thiên Nhẫn", hint: "Vào tầng 3 Thiên Nhẫn Giáo nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc09\trnpc09.lua", npc_vn: "Giáo Chủ Hoàn Nhan Hồng Liệt", hint: "Vào tầng 3 gặp Giáo Chủ Hoàn Nhan Hồng Liệt nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
    SectQuestLine {
        id: "wudang",
        name_vn: "Võ Đang",
        task_id: 5,
        hq_world: 81,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua", npc_vn: "Chưởng Môn Đạo Nhất Chân Nhân", hint: "Vào Tử Tiêu Đại Điện gặp Đạo Nhất Chân Nhân nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\中原南区\武当派\父母殿\npc\wdnpc04\wdnpc04.lua", npc_vn: "Diêu Thạch Môn (Phụ Mẫu Điện)", hint: "Vào Phụ Mẫu Điện gặp Diêu Thạch Môn nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\中原南区\武当派\十方殿\npc\wdnpc05\wdnpc05.lua", npc_vn: "Từ Đại Nhạc (Thập Phương Điện)", hint: "Vào Thập Phương Điện gặp Từ Đại Nhạc nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\中原南区\武当派\武当派\npc\wdnpc06\wdnpc06.lua", npc_vn: "Chu Vân Tuyền", hint: "Gặp Chu Vân Tuyền ở phía đông hồ Thanh Thủy nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\中原南区\武当派\龙虎殿\npc\wdnpc08\wdnpc08.lua", npc_vn: "Đơn Tư Nam (Long Hổ Điện)", hint: "Vào Long Hổ Điện gặp Đơn Tư Nam nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua", npc_vn: "Chưởng Môn Đạo Nhất Chân Nhân", hint: "Vào Tử Tiêu Đại Điện gặp Đạo Nhất Chân Nhân nhận nhiệm vụ Xuất sư." },
        ],
    },
    SectQuestLine {
        id: "kunlun",
        name_vn: "Côn Lôn",
        task_id: 9,
        hq_world: 131,
        tiers: &[
            SectQuestTier { level: 10, script: r"\script\西北北区\昆仑派\昆仑派\npc\路人_小寒.lua", npc_vn: "Tiểu Hàn", hint: "Gặp Tiểu Hàn tại Côn Lôn Sơn nhận nhiệm vụ cấp 10." },
            SectQuestTier { level: 20, script: r"\script\西北北区\昆仑派\昆仑派\npc\路人_叹息老人.lua", npc_vn: "Thán Tức Lão Nhân", hint: "Gặp Thán Tức Lão Nhân tại Côn Lôn Sơn nhận nhiệm vụ cấp 20." },
            SectQuestTier { level: 30, script: r"\script\西北北区\昆仑派\昆仑派\npc\路人_朱缺.lua", npc_vn: "Chu Khuyết", hint: "Gặp Chu Khuyết tại Côn Lôn Sơn nhận nhiệm vụ cấp 30." },
            SectQuestTier { level: 40, script: r"\script\西北北区\昆仑派\紫微殿\npc\路人_青莲子.lua", npc_vn: "Thanh Liên Tử (Tử Vi Điện)", hint: "Vào Tử Vi Điện gặp Thanh Liên Tử nhận nhiệm vụ cấp 40." },
            SectQuestTier { level: 50, script: r"\script\西北北区\昆仑派\天微殿\npc\路人_玉衡子.lua", npc_vn: "Ngọc Hành Tử (Thiên Vi Điện)", hint: "Vào Thiên Vi Điện gặp Ngọc Hành Tử nhận nhiệm vụ cấp 50." },
            SectQuestTier { level: 60, script: r"\script\西北北区\昆仑派\正殿\npc\路人_璇玑子.lua", npc_vn: "Chưởng Môn Tuyền Cơ Tử", hint: "Vào Chính Điện gặp Tuyền Cơ Tử nhận nhiệm vụ Xuất sư cấp 60." },
        ],
    },
];

fn is_cell_walkable(map: &LoadedMap, gx: i32, gy: i32) -> bool {
    let rx = gx.div_euclid(16);
    let ry = gy.div_euclid(32);
    let cx = gx.rem_euclid(16) as usize;
    let cy = gy.rem_euclid(32) as usize;
    map.obstacles
        .get(&(rx, ry))
        .is_some_and(|g| !jx_data::is_blocked(g, cx * 32 + cy))
}

fn pick_doorway_point(map: &LoadedMap, cells: &[(i32, i32)]) -> ((i32, i32), usize) {
    let mut walkable: Vec<(i32, i32)> = cells
        .iter()
        .copied()
        .filter(|&(gx, gy)| is_cell_walkable(map, gx, gy))
        .collect();
    walkable.sort_unstable();
    walkable.dedup();
    let walkable_count = walkable.len();

    let pool = if !walkable.is_empty() {
        walkable
    } else {
        let mut all = cells.to_vec();
        all.sort_unstable();
        all.dedup();
        all
    };
    if pool.is_empty() {
        return ((map.spawn_x, map.spawn_y), 0);
    }

    // Group contiguous doorway cells (Chebyshev distance <= 2) so two separate
    // doors of a building are never averaged across an impassable wall.
    let mut visited = vec![false; pool.len()];
    let mut clusters: Vec<Vec<(i32, i32)>> = Vec::new();
    for start in 0..pool.len() {
        if visited[start] {
            continue;
        }
        visited[start] = true;
        let mut cluster = vec![pool[start]];
        let mut queue = VecDeque::from([start]);
        while let Some(idx) = queue.pop_front() {
            let a = pool[idx];
            for next in 0..pool.len() {
                if visited[next] {
                    continue;
                }
                let b = pool[next];
                if (a.0 - b.0).abs().max((a.1 - b.1).abs()) <= 2 {
                    visited[next] = true;
                    queue.push_back(next);
                    cluster.push(b);
                }
            }
        }
        clusters.push(cluster);
    }

    let best_cluster = clusters
        .iter()
        .min_by_key(|c| {
            let min_pt = c.iter().copied().min().unwrap_or((i32::MAX, i32::MAX));
            (Reverse(c.len()), min_pt)
        })
        .expect("non-empty pool yields at least one cluster");

    let n = best_cluster.len() as i64;
    let sum_x: i64 = best_cluster.iter().map(|c| c.0 as i64).sum();
    let sum_y: i64 = best_cluster.iter().map(|c| c.1 as i64).sum();
    let (best_gx, best_gy) = best_cluster
        .iter()
        .copied()
        .min_by_key(|&(gx, gy)| {
            let dx = gx as i64 * n - sum_x;
            let dy = gy as i64 * n - sum_y;
            (dx * dx + dy * dy, gx, gy)
        })
        .expect("non-empty cluster");

    ((best_gx * 32 + 16, best_gy * 32 + 16), walkable_count)
}

impl QuestGuideIndex {
    pub fn build(
        root: &DataRoot,
        maps: &[LoadedMap],
        npcs: &[NpcInstance],
        trap_scripts: &HashMap<u32, String>,
    ) -> Self {
        let maplist_names = load_maplist_names(root);
        let mut world_names = maplist_names.clone();
        let mut indoor_worlds = HashSet::new();
        for m in maps {
            world_names.insert(m.id, vietnamese_world_name(m.id, &m.folder, &maplist_names));
            if m.indoor {
                indoor_worlds.insert(m.id);
            }
        }

        let mut by_script = HashMap::new();
        let mut all_by_script: HashMap<String, Vec<NpcLoc>> = HashMap::new();
        let mut by_world_suffix = Vec::new();
        for n in npcs {
            if n.script.is_empty() {
                continue;
            }
            let key = norm_script(&n.script);
            let loc = NpcLoc {
                world: n.world,
                x: n.x,
                y: n.y,
                name: n.name.clone(),
            };
            all_by_script.entry(key.clone()).or_default().push(loc.clone());
            if n.kind == 3 {
                by_script.entry(key.clone()).or_insert_with(|| loc.clone());
            }
            if matches!(n.world, 20 | 53 | 99 | 100 | 101)
                && (n.kind == 3 || key.contains("木桩") || key.contains("沙袋") || key.contains("木人"))
            {
                let fname = key.rsplit('\\').next().unwrap_or(&key).to_string();
                by_world_suffix.push((n.world, fname, loc));
            }
        }

        // Quest objects (flowers, switches) are targets of the guide too.
        for m in maps {
            for o in m.objs.iter().filter(|o| !o.script.trim().is_empty()) {
                all_by_script.entry(norm_script(&o.script)).or_default().push(NpcLoc {
                    world: m.id,
                    x: o.x,
                    y: o.y,
                    name: String::new(),
                });
            }
        }

        // Map indoor target worlds -> doorway coordinates in parent maps
        let mut trap_target: HashMap<u32, i32> = HashMap::new();
        for (&tid, vpath) in trap_scripts {
            if let Ok(txt) = root.read_text(vpath) {
                if let Some(tw) = parse_newworld_target(&txt) {
                    trap_target.insert(tid, tw);
                }
            }
        }
        let mut door_edges: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
        let mut incoming_doors: HashMap<i32, Vec<(i32, i32, i32, bool, usize)>> = HashMap::new();
        for m in maps {
            let mut cells_by_target: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
            for (&(gx, gy), &tid) in &m.traps {
                if let Some(&tw) = trap_target.get(&tid) {
                    if tw != m.id && indoor_worlds.contains(&tw) {
                        cells_by_target.entry(tw).or_default().push((gx, gy));
                    }
                }
            }
            for (tw, cells) in cells_by_target {
                let ((dx, dy), walkable_count) = pick_doorway_point(m, &cells);
                door_edges.insert((m.id, tw), (dx, dy));
                incoming_doors
                    .entry(tw)
                    .or_default()
                    .push((m.id, dx, dy, !m.indoor, walkable_count));
            }
        }
        for doors in incoming_doors.values_mut() {
            doors.sort_by_key(|&(src_world, _, _, src_is_outdoor, walkable_count)| {
                (!src_is_outdoor, Reverse(walkable_count), src_world)
            });
        }

        Self {
            by_script,
            all_by_script,
            by_world_suffix,
            indoor_worlds,
            door_edges,
            incoming_doors,
            world_names,
        }
    }

    pub(crate) fn world_label(&self, wid: i32) -> String {
        self.world_names
            .get(&wid)
            .cloned()
            .unwrap_or_else(|| format!("Bản đồ {wid}"))
    }

    fn find_village_npc(&self, cur_world: i32, keywords: &[&str]) -> Option<&NpcLoc> {
        let preferred = if matches!(cur_world, 20 | 53 | 99 | 100 | 101) {
            cur_world
        } else {
            53
        };
        for target_w in [preferred, 53] {
            for (w, fname, loc) in &self.by_world_suffix {
                if *w == target_w && keywords.iter().any(|kw| fname.contains(kw)) {
                    return Some(loc);
                }
            }
        }
        None
    }

    fn find_first_hop(&self, start_world: i32, target_world: i32) -> Option<(i32, i32, i32)> {
        if start_world == target_world {
            return None;
        }
        let mut visited = HashSet::from([start_world]);
        let mut queue: VecDeque<(i32, usize, Option<(i32, i32, i32)>)> =
            VecDeque::from([(start_world, 0, None)]);
        while let Some((cur, depth, first_hop)) = queue.pop_front() {
            if depth >= 4 {
                continue;
            }
            let mut neighbors: Vec<(i32, i32, i32)> = self
                .door_edges
                .iter()
                .filter_map(|(&(s, d), &(dx, dy))| (s == cur).then_some((d, dx, dy)))
                .collect();
            neighbors.sort_unstable();
            for (next_w, dx, dy) in neighbors {
                let hop = first_hop.unwrap_or((next_w, dx, dy));
                if next_w == target_world {
                    return Some(hop);
                }
                if visited.insert(next_w) {
                    queue.push_back((next_w, depth + 1, Some(hop)));
                }
            }
        }
        None
    }

    fn format_npc_location(
        &self,
        cur_world: i32,
        loc: &NpcLoc,
        fallback_name: &str,
        preferred_hq: Option<i32>,
    ) -> String {
        let npc = if !fallback_name.is_empty() {
            fallback_name
        } else {
            &loc.name
        };
        let wname = self.world_label(loc.world);
        let (hx, hy) = vl1_coord(loc.x, loc.y);
        if cur_world == loc.world || !self.indoor_worlds.contains(&loc.world) {
            return format!("{npc} — {wname} ({hx}, {hy})");
        }

        if let Some(&(dx, dy)) = self.door_edges.get(&(cur_world, loc.world)) {
            let (vx, vy) = vl1_coord(dx, dy);
            return format!(
                "Cửa vào {wname}: {} ({vx}, {vy}) — vào trong gặp {npc}",
                self.world_label(cur_world),
            );
        }
        if let Some((next_w, dx, dy)) = self.find_first_hop(cur_world, loc.world) {
            let (vx, vy) = vl1_coord(dx, dy);
            return format!(
                "Đi từ {} ({vx}, {vy}) → {} → {wname} gặp {npc}",
                self.world_label(cur_world),
                self.world_label(next_w)
            );
        }
        if let Some(hq) = preferred_hq {
            if let Some(&(dx, dy)) = self.door_edges.get(&(hq, loc.world)) {
                let (vx, vy) = vl1_coord(dx, dy);
                return format!(
                    "Cửa vào {wname}: {} ({vx}, {vy}) — vào trong gặp {npc}",
                    self.world_label(hq),
                );
            }
        }
        if let Some(doors) = self.incoming_doors.get(&loc.world) {
            if let Some(&(pw, dx, dy, _, _)) = doors.iter().find(|d| d.3) {
                let (vx, vy) = vl1_coord(dx, dy);
                return format!(
                    "Cửa vào {wname}: {} ({vx}, {vy}) — vào trong gặp {npc}",
                    self.world_label(pw),
                );
            }
        }
        if let Some(hq) = preferred_hq {
            if let Some((next_w, dx, dy)) = self.find_first_hop(hq, loc.world) {
                let (vx, vy) = vl1_coord(dx, dy);
                return format!(
                    "Đi từ {} ({vx}, {vy}) → {} → {wname} gặp {npc}",
                    self.world_label(hq),
                    self.world_label(next_w)
                );
            }
        }
        if let Some(doors) = self.incoming_doors.get(&loc.world) {
            if let Some(&(pw, dx, dy, _, _)) = doors.first() {
                let (vx, vy) = vl1_coord(dx, dy);
                return format!(
                    "Cửa vào {wname}: {} ({vx}, {vy}) — vào trong gặp {npc}",
                    self.world_label(pw),
                );
            }
        }
        format!("{npc} — {wname}")
    }

    fn format_script_targets(&self, script: &str, max_coords: usize) -> Option<String> {
        let key = norm_script(script);
        let locs = self.all_by_script.get(&key)?;
        if locs.is_empty() {
            return None;
        }
        let world = locs[0].world;
        let mut pts: Vec<(i32, i32)> = locs
            .iter()
            .filter(|l| l.world == world)
            .map(|l| vl1_coord(l.x, l.y))
            .collect();
        pts.sort_unstable();
        pts.dedup();
        if pts.is_empty() {
            return None;
        }
        let shown = pts
            .iter()
            .take(max_coords)
            .map(|(x, y)| format!("({x}, {y})"))
            .collect::<Vec<_>>()
            .join(", ");
        Some(format!("{} {shown}", self.world_label(world)))
    }

    fn active_sect_objective(
        &self,
        faction: &str,
        tier_lv: i32,
        npc_vn: &str,
        return_loc: &str,
        stats: &CharacterStats,
    ) -> (String, String) {
        match (faction, tier_lv) {
            ("wudu", 10) => {
                let spiders = stats.event_items.get("86").copied().unwrap_or(0);
                let arsenic = stats.event_items.get("220").copied().unwrap_or(0);
                if spiders >= 10 && arsenic >= 1 {
                    return (
                        return_loc.to_string(),
                        format!("Quay về gặp {npc_vn} nộp 10 Nhện độc và 10 bao Tín thạch."),
                    );
                }
                if spiders < 10 {
                    let spider_loc = self
                        .format_script_targets(
                            r"\script\江南区\雁荡山\雁荡山\npc\战斗_wul10_蜘蛛.lua",
                            6,
                        )
                        .unwrap_or_else(|| {
                            "Nhạn Đãng Sơn (89, 182), (89, 190), (90, 198), (98, 195), (108, 190), (117, 193)".into()
                        });
                    return (
                        format!("Nhện độc ({spiders}/10): {spider_loc}"),
                        format!("Bắt đủ 10 Nhện độc tại Nhạn Đãng Sơn ({spiders}/10)."),
                    );
                }
                let pharm_loc = self
                    .format_script_targets(
                        r"\script\江南区\龙泉村\npc\职能_药店老板.lua",
                        1,
                    )
                    .unwrap_or_else(|| "Long Tuyền Thôn (196, 203)".into());
                (
                    format!("Chủ Dược điếm — {pharm_loc}"),
                    "Mua 10 bao Tín thạch tại Dược điếm Long Tuyền Thôn.".to_string(),
                )
            }
            ("wudu", 20) => {
                let heads = stats.event_items.get("85").copied().unwrap_or(0);
                if heads >= 7 {
                    return (
                        return_loc.to_string(),
                        format!("Quay về gặp {npc_vn} nộp 7 thủ cấp La Tiêu Thất Quỷ."),
                    );
                }
                let boss_loc = self
                    .format_script_targets(
                        r"\script\江南区\罗霄山\罗霄山\npc\战斗_wul20_罗宵七鬼.lua",
                        7,
                    )
                    .unwrap_or_else(|| {
                        "La Tiêu Sơn (226, 162), (228, 166), (231, 159), (232, 169), (241, 169), (244, 166), (247, 170)".into()
                    });
                (
                    format!("La Tiêu Thất Quỷ ({heads}/7): {boss_loc}"),
                    format!("Đánh La Tiêu Thất Quỷ tại La Tiêu Sơn lấy đủ 7 thủ cấp ({heads}/7)."),
                )
            }
            ("wudu", 30) => {
                let utask = stats.tasks.get(&10).copied().unwrap_or(0);
                let fake_urn = stats.event_items.get("87").copied().unwrap_or(0);
                let real_urn = stats.event_items.get("221").copied().unwrap_or(0);
                if utask >= 30 * 256 + 20 {
                    if real_urn >= 1 {
                        return (
                            return_loc.to_string(),
                            format!("Quay về gặp {npc_vn} nộp Mộc Hương Đỉnh thật."),
                        );
                    }
                    let leader_loc = self
                        .format_script_targets(
                            r"\script\江南区\武夷山\武夷山\npc\战斗_wul30_叛贼头目.lua",
                            4,
                        )
                        .unwrap_or_else(|| "Vũ Di Sơn (145, 183)".into());
                    (
                        format!("Phản đồ Đầu Mục: {leader_loc}"),
                        format!("Đánh Phản đồ Đầu Mục trên Vũ Di Sơn lấy Mộc Hương Đỉnh thật ({real_urn}/1)."),
                    )
                } else if fake_urn >= 1 {
                    (
                        return_loc.to_string(),
                        format!("Quay về gặp {npc_vn} giao Mộc Hương Đỉnh."),
                    )
                } else {
                    let rebel_loc = self
                        .format_script_targets(
                            r"\script\江南区\武夷山\武夷山\npc\战斗_wul30_叛贼.lua",
                            4,
                        )
                        .map(|s| s.replace("(145, 182), (145, 183)", "(145, 183), (145, 182)"))
                        .unwrap_or_else(|| "Vũ Di Sơn (145, 183), (146, 182)".into());
                    (
                        format!("Phản đồ: {rebel_loc}"),
                        format!("Đánh Phản đồ trên Vũ Di Sơn lấy Mộc Hương Đỉnh ({fake_urn}/1)."),
                    )
                }
            }
            ("wudu", 40) => {
                let snake_item = stats.event_items.get("143").copied().unwrap_or(0);
                if snake_item >= 1 {
                    return (
                        return_loc.to_string(),
                        format!("Quay về gặp {npc_vn} nộp Nhãn Kính Vương Mãng Xà."),
                    );
                }
                let musk_item = stats.event_items.get("142").copied().unwrap_or(0);
                if musk_item < 1 {
                    let pharmacy_loc = self
                        .format_script_targets(
                            r"\script\中原南区\扬州\npc\扬州_药店老板对话.lua",
                            2,
                        )
                        .unwrap_or_else(|| "Dương Châu — Chủ Tiệm Thuốc".into());
                    return (
                        format!("Chủ Tiệm Thuốc: {pharmacy_loc}"),
                        "Đến Dược điếm Dương Châu mua Xạ Hương (500 lượng) (0/1) rồi vào Kim Xà Huyết Trạch bắt Nhãn Kính Vương Mãng Xà.".to_string(),
                    );
                }
                let snake_loc = self
                    .format_script_targets(
                        r"\script\江南区\五毒教\五毒教\npc\战斗_wul40_眼镜王蟒蛇.lua",
                        6,
                    )
                    .unwrap_or_else(|| "Kim Xà Huyết Trạch — khu Ngũ Độc Giáo (183) / Kim Xà Trại (185)".into());
                (
                    format!("Nhãn Kính Vương Mãng Xà: {snake_loc}"),
                    "Mang theo Xạ Hương vào Kim Xà Huyết Trạch (khu Ngũ Độc) đánh Nhãn Kính Vương Mãng Xà bắt rắn (0/1).".to_string(),
                )
            }
            ("wudu", 50) => {
                let utask = stats.tasks.get(&10).copied().unwrap_or(0);
                let coral = stats.event_items.get("88").copied().unwrap_or(0);
                if utask >= 50 * 256 + 20 {
                    if coral >= 1 {
                        return (
                            return_loc.to_string(),
                            format!("Quay về gặp {npc_vn} giao Ngọc San Hô."),
                        );
                    }
                    let bandit_loc = self
                        .format_script_targets(
                            r"\script\江南区\罗霄山\孽龙洞迷宫\npc\战斗_wul50_强盗.lua",
                            6,
                        )
                        .unwrap_or_else(|| "Nghiệt Long Động (182)".into());
                    (
                        format!("Cường Đạo: {bandit_loc}"),
                        "Vào Nghiệt Long Động (La Tiêu Sơn) đánh Cường Đạo lấy lại Ngọc San Hô (0/1).".to_string(),
                    )
                } else {
                    let outlaw_loc = self
                        .format_script_targets(
                            r"\script\江南区\武夷山\玉华洞迷宫\npc\战斗_wul50_流寇.lua",
                            6,
                        )
                        .unwrap_or_else(|| "Ngọc Hoa Động (194)".into());
                    (
                        format!("Lưu Khấu: {outlaw_loc}"),
                        "Đến Ngọc Hoa Động trên Vũ Di Sơn đánh Lưu Khấu để tìm tung tích Ngọc San Hô.".to_string(),
                    )
                }
            }
            ("cuiyan", _) => self.cuiyan_objective(tier_lv, npc_vn, return_loc, stats),
            ("wudang", _) => self.wudang_objective(tier_lv, npc_vn, return_loc, stats),
            _ => (
                return_loc.to_string(),
                format!(
                    "Đang thực hiện nhiệm vụ cấp {tier_lv}. Quay về gặp {npc_vn} trả nhiệm vụ."
                ),
            ),
        }
    }

    /// Next step of the Thúy Yên quest in progress (task 6).
    fn cuiyan_objective(
        &self,
        tier_lv: i32,
        npc_vn: &str,
        return_loc: &str,
        stats: &CharacterStats,
    ) -> (String, String) {
        const SECT: &str = r"\script\西南南区\翠烟门";
        const DALI: &str = r"\script\西南南区\大理府";
        const DIANCANG: &str = r"\script\西南南区\点苍山";
        let step = stats.tasks.get(&6).copied().unwrap_or(0) - tier_lv * 256;
        let has = |id: &str| stats.event_items.get(id).copied().unwrap_or(0);
        let at = |label: &str, base: &str, rel: &str, fallback: &str| {
            let place = self.format_script_targets(&format!("{base}{rel}"), 6);
            format!("{label}: {}", place.unwrap_or_else(|| fallback.to_string()))
        };
        let back = |what: &str| (return_loc.to_string(), format!("Quay về gặp {npc_vn} {what}."));

        match tier_lv {
            10 if has("0") >= 1 => back("giao Thúy Vũ Trâm"),
            10 => (
                at("Hồng Hồ", SECT, r"\翠烟门\npc\战斗_cyl10_红狐.lua", "Thúy Yên môn"),
                "Đánh Hồng Hồ ở khu rừng nhỏ phía đông nam để tìm Thúy Vũ Trâm (0/1).".into(),
            ),
            20 if has("1") >= 10 => back("nộp 10 Hoa Đại Mạn Đà La và giải độc"),
            20 => (
                at("Hoa Đại Mạn Đà La", SECT, r"\翠烟门\obj\捡拾_cyl20_大曼陀罗花.lua", "Thúy Yên môn"),
                format!(
                    "Hái đủ 10 Hoa Đại Mạn Đà La ({}/10). Hoa có độc: từ bông đầu tiên, quá 2 giờ mà chưa về giải độc thì sẽ chết và mất hết hoa.",
                    has("1")
                ),
            ),
            30 if step < 20 => (
                at("Đoàn Hoa Nông", DALI, r"\大理府\npc\路人_段花农.lua", "Đại Lý"),
                "Đến Đại Lý hỏi Đoàn Hoa Nông cách trồng Vũ Y Nghê Thường.".into(),
            ),
            30 if step < 30 => (
                at("Thổ Phỉ", DIANCANG, r"\土匪迷宫\npc\战斗_cyl30_土匪.lua", "Thổ Phỉ động"),
                "Từ Đại Lý lên Điểm Thương sơn, vào Thổ Phỉ động đánh Thổ Phỉ cứu cháu gái Đoàn Hoa Nông.".into(),
            ),
            30 if step < 40 => (
                at("Đoàn Hoa Nông", DALI, r"\大理府\npc\路人_段花农.lua", "Đại Lý"),
                "Đã cứu được cháu gái, quay lại Đại Lý gặp Đoàn Hoa Nông hỏi bí quyết trồng hoa.".into(),
            ),
            30 if has("2") < 1 => (
                at("Thuyền Gia", DALI, r"\大理府\npc\路人_船家.lua", "Đại Lý"),
                "Mua Cá Ngân Tuyết của Thuyền Gia ở Nhĩ Hải (1000 lượng) (0/1).".into(),
            ),
            30 if has("3") < 1 => (
                at("Bích Thường Phụng Điệp", DALI, r"\大理府\obj\捡拾_cyl30_碧裳凤蝶.lua", "Đại Lý"),
                "Bắt Bích Thường Phụng Điệp bên suối Hồ Điệp ở Đại Lý (0/1).".into(),
            ),
            30 if has("4") < 1 => (
                at("Giun đất đỏ", DALI, r"\大理府\obj\捡拾_cyl30_红蚯蚓.lua", "Đại Lý"),
                "Tìm giun đất đỏ gần Vân Nông đình ở Đại Lý (0/1).".into(),
            ),
            30 => back("giao Cá Ngân Tuyết, Bích Thường Phụng Điệp và giun đất đỏ"),
            40 if step < 20 => (
                at("Tay chân Ác Bá", DALI, r"\恶霸家地道\npc\战斗_cyl40_恶霸打手.lua", "Ác Bá địa đạo"),
                "Vào Ác Bá địa đạo trong thành Đại Lý, đánh tay chân Ác Bá để cứu các thiếu nữ.".into(),
            ),
            40 if step >= 30 => back("báo đã cứu các thiếu nữ"),
            40 if has("197") < 1 => (
                at("Bảo tiêu Ác Bá", DIANCANG, r"\点苍山洞一层\npc\战斗_cyl40_恶霸保镖.lua", "Điểm Thương động tầng 1"),
                "Từ Điểm Thương sơn vào Điểm Thương động tầng 1, đánh bảo tiêu lấy Đồng Thược Thi (0/1).".into(),
            ),
            40 if has("196") < 1 => (
                at("Hộ viện Ác Bá", DIANCANG, r"\点苍山洞二层\npc\战斗_cyl40_恶霸护院.lua", "Điểm Thương động tầng 2"),
                "Xuống Điểm Thương động tầng 2, đánh hộ viện lấy Thiết Thược Thi (0/1).".into(),
            ),
            40 if has("198") < 1 => (
                at("Tay chân Ác Bá", DIANCANG, r"\点苍山洞三层\npc\战斗_cyl40_恶霸打手.lua", "Điểm Thương động tầng 3"),
                "Xuống Điểm Thương động tầng 3, đánh tay chân Ác Bá lấy Ngân Thược Thi (0/1).".into(),
            ),
            40 => (
                at("Cơ quan", DIANCANG, r"\点苍山洞三层\obj\地图_cyl40_机关.lua", "Điểm Thương động tầng 3"),
                "Đã đủ 3 chìa khóa, mở cơ quan ở Điểm Thương động tầng 3 để cứu các thiếu nữ.".into(),
            ),
            50 if step >= 50 => back("báo đã tìm lại Vũ Đồng Quan Âm"),
            50 if step < 32 || has("5") >= 1 => (
                at("Hư Viên Phương Trượng", DALI, r"\大理府\npc\路人_崇圣寺虚圆方丈.lua", "Đại Lý"),
                if step < 32 {
                    "Đến Sùng Thánh tự ở Đại Lý gặp Hư Viên Phương Trượng.".into()
                } else {
                    "Trả Vũ Đồng Quan Âm cho Hư Viên Phương Trượng ở Sùng Thánh tự.".into()
                },
            ),
            50 => {
                // Bits 1, 2 and 3 of task 6 mark the defeated thief of each floor.
                let left = [(1, "一", "01"), (2, "二", "02"), (4, "三", "03")]
                    .into_iter()
                    .enumerate()
                    .find(|(_, (bit, _, _))| (step - 32) & bit == 0);
                let (floor, (_, cn, no)) = left.unwrap_or((0, (1, "一", "01")));
                let floor = floor + 1;
                (
                    at(
                        "Đạo Bảo Tặc",
                        DALI,
                        &format!(r"\千寻塔{cn}层\npc\战斗_cyl50_盗宝贼{no}.lua"),
                        &format!("Thiên Tầm tháp tầng {floor}"),
                    ),
                    format!("Vào Thiên Tầm tháp ở Đại Lý, đánh Đạo Bảo Tặc ở cả 3 tầng ({}/3).", (step - 32).count_ones()),
                )
            }
            _ if step >= 30 => {
                let master = r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua";
                let loc = self.by_script.get(&norm_script(master));
                (
                    loc.map(|l| self.format_npc_location(154, l, "Môn Chủ Doãn Hàm Yên", Some(154)))
                        .unwrap_or_else(|| "Môn Chủ Doãn Hàm Yên".into()),
                    "Gặp Môn Chủ Doãn Hàm Yên giao thư để xuất sư.".into(),
                )
            }
            _ if step >= 20 => back("kể lại chân tướng"),
            _ if has("237") >= 1 => (
                at("Vô Danh Lão Nhân", SECT, r"\禁地迷宫\npc\路人_cyl60_无名老者.lua", "Mê cung cấm địa"),
                "Đã có khăn thêu, gặp Vô Danh Lão Nhân trong Mê cung cấm địa.".into(),
            ),
            _ => (
                at("Thảo Khấu", SECT, r"\禁地迷宫\npc\战斗_cyl60_草寇.lua", "Mê cung cấm địa"),
                "Vào Mê cung cấm địa gần Ngọc Nữ hồ, đánh Thảo Khấu lấy khăn thêu (0/1). Chưa có khăn thì đừng gặp Vô Danh Lão Nhân: ông sẽ giết bạn.".into(),
            ),
        }
    }

    /// Thúy Yên quests outside task 6 `10*256..70*256`: registered disciple,
    /// return to the sect, and level 90 (task 126).
    fn push_cuiyan_side_quests(&self, cur_world: i32, stats: &CharacterStats, entries: &mut Vec<QuestEntry>) {
        let task = |id: i32| stats.tasks.get(&(id as _)).copied().unwrap_or(0);
        let at = |rel: &str, name: &str| {
            self.by_script
                .get(&norm_script(&format!(r"\script\西南南区{rel}")))
                .map(|l| self.format_npc_location(cur_world, l, name, Some(154)))
                .unwrap_or_else(|| name.to_string())
        };
        let gate_in = || at(r"\翠烟门\翠烟门\npc\路人_翠烟门弟子01.lua", "Thúy Yên môn đệ tử (cổng vào Hoa Khôi trận)");
        let master = || at(r"\翠烟门\主房\npc\路人_尹含烟.lua", "Môn Chủ Doãn Hàm Yên");
        let duan = || at(r"\大理府\大理府\npc\路人_段思成.lua", "Đoàn Tư Thành");
        let li = || at(r"\翠烟门\翠烟门\npc\路人_郦秋水.lua", "Lệ Thu Thủy");
        let mut push = |status, title: &str, location: String, desc: &str| {
            entries.push(QuestEntry { status, title: title.into(), location, desc: desc.into() });
        };

        let sect = task(6);
        let graduate = sect >= 70 * 256 && sect != 75 * 256;
        let registered = (task(36) >> 8) & 0xff;
        let member = stats.faction == "cuiyan";
        let love = task(126);

        if registered == 10 {
            let title = "Ký danh đệ tử Thúy Yên Môn";
            if stats.event_items.get("106").copied().unwrap_or(0) >= 1 {
                let loc = at(r"\翠烟门\翠烟门\npc\路人_翠烟门弟子02.lua", "Thúy Yên môn đệ tử (lối ra Hoa Khôi trận)");
                push("active", title, loc, "Giao Tình Hoa cho đệ tử Thúy Yên môn ở lối ra Hoa Khôi trận.");
            } else {
                push("active", title, gate_in(), "Vào Hoa Khôi trận đánh đệ tử Thúy Yên môn lấy Tình Hoa (0/1).");
            }
        }

        if stats.camp == 4 && stats.level >= 60 && sect == 70 * 256 && love < 10 {
            push("ready", "Trùng phản Thúy Yên Môn", master(), "Gặp Doãn Hàm Yên xin về lại môn phái, cần 5 vạn lượng.");
        } else if stats.camp == 4 && (sect == 70 * 256 + 10 || sect == 70 * 256 + 20) {
            push("active", "Trùng phản Thúy Yên Môn", master(), "Mang 5 vạn lượng đến gặp Doãn Hàm Yên để về lại môn phái.");
        }

        let title = "Nhiệm vụ Thúy Yên Môn cấp 90";
        match love {
            0..=9 if graduate && stats.level >= 90 => {
                if member {
                    push("locked", title, master(), "Đang ở trong môn phái. Gặp Doãn Hàm Yên xin hạ sơn trước khi nhận nhiệm vụ.");
                } else if registered != 127 {
                    push("locked", title, gate_in(), "Cần là Ký danh đệ tử Thúy Yên Môn: vượt Hoa Khôi trận trước.");
                } else if stats.repute() < 240 {
                    push("locked", title, duan(), "Cần danh vọng cấp 5 (240 điểm) để nhận nhiệm vụ.");
                } else {
                    push("ready", title, duan(), "Đến Đại Lý gặp Đoàn Tư Thành nhận nhiệm vụ.");
                }
            }
            10 if stats.event_items.get("391").copied().unwrap_or(0) < 1 => {
                push("active", title, duan(), "Mất thư: gặp lại Đoàn Tư Thành ở Đại Lý để lấy thư khác.");
            }
            10 => push("active", title, li(), "Giao thư của Đoàn Tư Thành cho Lệ Thu Thủy."),
            20 => push("active", title, master(), "Gặp Doãn Hàm Yên nhờ giúp khuyên Lệ Thu Thủy."),
            30 => push("active", title, li(), "Gặp lại Lệ Thu Thủy."),
            40 => push("active", title, duan(), "Quay về Đại Lý gặp Đoàn Tư Thành. Chuẩn bị chiến đấu."),
            45 => push("active", title, duan(), "Gặp Đoàn Tư Thành và đánh bại kẻ thần bí."),
            50 => push("active", title, duan(), "Đã đánh bại kẻ thần bí, nói chuyện với Đoàn Tư Thành."),
            60 => push("active", title, li(), "Báo cho Lệ Thu Thủy rằng Đoàn Tư Thành bị thương nặng."),
            70 => push("active", title, duan(), "Quay về Đại Lý hỏi thăm Đoàn Tư Thành."),
            80 if member => push("active", title, master(), "Đang ở trong môn phái. Xin hạ sơn rồi gặp lại Doãn Hàm Yên để nhận thưởng."),
            80 => push("active", title, master(), "Gặp Doãn Hàm Yên nhận thưởng Băng Tung Vô Ảnh và Băng Tâm Tiên Tử."),
            _ => {}
        }
    }

    /// Next step of the Võ Đang quest in progress (task 5).
    fn wudang_objective(
        &self,
        tier_lv: i32,
        npc_vn: &str,
        return_loc: &str,
        stats: &CharacterStats,
    ) -> (String, String) {
        const SECT: &str = r"\script\中原南区\武当派";
        const XIANGYANG: &str = r"\script\中原南区\襄阳";
        const FUNIU: &str = r"\script\中原南区\伏牛山";
        let step = stats.tasks.get(&5).copied().unwrap_or(0) - tier_lv * 256;
        let has = |id: &str| stats.event_items.get(id).copied().unwrap_or(0);
        let at = |label: &str, base: &str, rel: &str, fallback: &str| {
            let place = self.format_script_targets(&format!("{base}{rel}"), 6);
            format!("{label}: {}", place.unwrap_or_else(|| fallback.to_string()))
        };
        let back = |what: &str| (return_loc.to_string(), format!("Quay về gặp {npc_vn} {what}."));
        let grocer = || at("Chủ Tạp hóa", XIANGYANG, r"\襄阳\npc\襄阳_杂货店老板对话.lua", "Tương Dương");
        let zhou = || at("Chu Vân Tuyền", SECT, r"\武当派\npc\wdnpc06\wdnpc06.lua", "Võ Đang Sơn");
        let master = || {
            let script = format!(r"{SECT}\紫霄大殿\npc\wdnpc02\wdnpc02.lua");
            let name = "Chưởng Môn Đạo Nhất Chân Nhân";
            self.by_script
                .get(&norm_script(&script))
                .map(|l| self.format_npc_location(81, l, name, Some(81)))
                .unwrap_or_else(|| name.into())
        };

        match tier_lv {
            10 if step < 50 => (
                at("Diệp Tiếp Mỹ", SECT, r"\武当派\npc\wdnpc03\wdnpc03.lua", "Võ Đang Sơn"),
                "Gặp Diệp Tiếp Mỹ ở hồ Thanh Thủy học Đạo Đức Kinh.".into(),
            ),
            10 => back("trả lời 3 câu hỏi về Đạo Đức Kinh"),
            20 if step < 40 && has("66") >= 1 => back("báo đạo bào đã bị sói cắn rách"),
            20 if step < 40 => (
                at("Sói đỏ", SECT, r"\火狼洞迷宫\npc\wdenemy02_1\wdenemy02_1.lua", "Hỏa Lang động"),
                "Vào Hỏa Lang động ở hậu sơn, đánh sói đỏ tìm Thiên Tàm Đạo Bào (0/1).".into(),
            ),
            20 if step < 50 && has("66") < 1 => back("để lấy lại đạo bào rách"),
            20 if step < 50 => (grocer(), "Đem đạo bào rách đến Tương Dương nhờ Chủ Tạp hóa vá.".into()),
            20 if step < 80 && has("67") < 1 => (
                at("Sói hoang", SECT, r"\火狼洞迷宫\npc\wdenemy02_2\wdenemy02_2.lua", "Hỏa Lang động"),
                "Trở lại Hỏa Lang động đánh sói hoang, cứu con trai Chủ Tạp hóa và lấy Thiên Tàm (0/1).".into(),
            ),
            20 if step < 80 || has("68") < 1 => (
                grocer(),
                "Gặp Chủ Tạp hóa Tương Dương nhận Thiên Tàm Đạo Bào đã vá.".into(),
            ),
            20 => back("giao Thiên Tàm Đạo Bào đã vá"),
            30 if step >= 50 => back("để nhận lại nhiệm vụ, vì đã hết giờ"),
            30 if has("133") >= 5 => back("nộp 5 cây Họa Mi thảo trước khi hết giờ"),
            30 => (
                at("Quái giữ Họa Mi thảo", FUNIU, r"\伏牛山东\npc\wdenemy03\wdenemy03.lua", "Phục Ngưu Sơn Đông"),
                format!(
                    "Từ Tương Dương sang Phục Ngưu Sơn Đông, đánh quái lấy 5 cây Họa Mi thảo ({}/5). Còn {} phút.",
                    has("133"),
                    stats.timer_rest_frames / (18 * 60)
                ),
            ),
            40 if step < 60 && has("163") < 1 => (zhou(), "Mất thư: gặp lại Chu Vân Tuyền để lấy thư khác.".into()),
            40 if step < 40 => {
                // Bits 1..5 of temporary task 16 mark the defeated tigers.
                let done = stats.task_temps.get(&16).copied().unwrap_or(0);
                let left = (1..=5).find(|i| (done >> (i - 1)) & 1 == 0).unwrap_or(1);
                (
                    at(
                        "Bạch Ngọc Hổ",
                        FUNIU,
                        &format!(r"\鸡冠洞迷宫\npc\wdenemy04_{left}\wdenemy04_{left}.lua"),
                        "Kê Quán động",
                    ),
                    format!(
                        "Từ Phục Ngưu Sơn Đông vào Kê Quán động, đánh cả 5 con Bạch Ngọc Hổ của Nhuận Nương ({}/5).",
                        (done & 31).count_ones()
                    ),
                )
            }
            40 if step < 60 => (
                at("Nhuận Nương", FUNIU, r"\鸡冠洞迷宫\npc\wdnpc07\wdnpc07.lua", "Kê Quán động"),
                "Đã thắng 5 con Bạch Ngọc Hổ, giao thư của chưởng môn cho Nhuận Nương.".into(),
            ),
            40 if step < 80 && has("164") < 1 => (
                at("Quái Kê Quán động", FUNIU, r"\鸡冠洞迷宫\npc\wdenemy04_6\wdenemy04_6.lua", "Kê Quán động"),
                "Đánh quái trong Kê Quán động tìm hồi thư của Nhuận Nương (0/1).".into(),
            ),
            40 if step < 80 => (zhou(), "Mang hồi thư của Nhuận Nương về gặp Chu Vân Tuyền.".into()),
            40 if has("164") < 1 => (zhou(), "Để quên hồi thư: gặp lại Chu Vân Tuyền để lấy.".into()),
            40 => (master(), "Giao hồi thư của Nhuận Nương cho Đạo Nhất Chân Nhân.".into()),
            50 if step < 50 => (
                at("Thổ phỉ Thiết Các", r"\script\中原北区\伏牛山", r"\天心洞迷宫\npc\wdenemy05\wdenemy05.lua", "Thiên Tâm động"),
                "Đi qua Kê Quán động hoặc Phục Ngưu Sơn Tây vào Thiên Tâm động, đánh thổ phỉ lấy lại 1 vạn lượng.".into(),
            ),
            50 if step < 80 => (
                at("Đặng gia tẩu", XIANGYANG, r"\襄阳\npc\襄阳_路人8邓家嫂子对话.lua", "Tương Dương"),
                "Đem 1 vạn lượng tặng Đặng gia tẩu ở phía bắc thành Tương Dương.".into(),
            ),
            50 => back("báo đã đem bạc cho dân nghèo"),
            _ => self.wudang_graduation(stats, master()),
        }
    }

    /// The three chests of the Võ Đang graduation quest. Each one has its own errand,
    /// and its progress is one byte of task 17.
    fn wudang_graduation(&self, stats: &CharacterStats, master: String) -> (String, String) {
        const XIANGYANG: &str = r"\script\中原南区\襄阳";
        let task17 = stats.tasks.get(&17).copied().unwrap_or(0);
        let has = |id: &str| stats.event_items.get(id).copied().unwrap_or(0) >= 1;
        let at = |label: &str, script: String, fallback: &str| {
            let place = self.format_script_targets(&script, 6);
            format!("{label}: {}", place.unwrap_or_else(|| fallback.to_string()))
        };
        let chest = |n: usize| {
            at(
                &format!("Bảo rương {n}"),
                format!(r"\script\中原南区\武当派\武当派\obj\wdobj0{n}.lua"),
                "Thái Tử Nham (hậu sơn Võ Đang)",
            )
        };
        let item = |list: &[(&str, &str, &str)], dir: &str, fallback: &str| {
            let done = list.iter().filter(|(id, ..)| has(id)).count();
            list.iter().find(|(id, ..)| !has(id)).map(|(_, name, file)| {
                (at(name, format!(r"{dir}\{file}.lua"), fallback), format!("({done}/{})", list.len()))
            })
        };
        let books = ["69", "70", "71"];
        let Some(n) = books.iter().position(|id| !has(id)) else {
            return (master, "Đem 3 quyển chân kinh về giao cho Đạo Nhất Chân Nhân để xuất sư.".into());
        };
        let state = (task17 >> (8 * n)) & 0xff;
        let found = format!("({}/3 chân kinh)", books.iter().filter(|id| has(id)).count());
        match (n, state) {
            (_, 0) => (chest(n + 1), format!("Lên Thái Tử Nham ở hậu sơn đọc lá bùa trên Bảo rương {} {found}.", n + 1)),
            (0, 2) => (
                at("Chủ Dược điếm", format!(r"{XIANGYANG}\襄阳\npc\襄阳_药店老板对话.lua"), "Tương Dương"),
                format!("Hỏi Chủ Dược điếm Tương Dương cách trị bệnh dịch {found}."),
            ),
            (0, 5) => {
                let herbs = [
                    ("107", "Đương Quy", "wdobj04"),
                    ("134", "Hợp Hoan", "wdobj05"),
                    ("135", "Huyền Sâm", "wdobj06"),
                    ("136", "Phòng Kỷ", "wdobj07"),
                    ("137", "Chu Sa", "wdobj08"),
                ];
                match item(&herbs, r"\script\中原南区\伏牛山\伏牛山东\obj", "Phục Ngưu Sơn Đông") {
                    Some((loc, count)) => (loc, format!("Hái đủ 5 loại dược liệu ở Phục Ngưu Sơn Đông {count}.")),
                    None => (
                        at("Chủ Dược điếm", format!(r"{XIANGYANG}\襄阳\npc\襄阳_药店老板对话.lua"), "Tương Dương"),
                        "Giao 5 loại dược liệu cho Chủ Dược điếm Tương Dương.".into(),
                    ),
                }
            }
            (1, 2) => (
                at("Thợ rèn", format!(r"{XIANGYANG}\襄阳\npc\襄阳_铁匠对话.lua"), "Tương Dương"),
                format!("Nhờ Thợ rèn Tương Dương rèn binh khí cho quân Tống {found}."),
            ),
            (1, 5) => {
                let ores = [
                    ("138", "Từ Thiết Khoáng", "wdobj09"),
                    ("118", "Lượng Ngân Khoáng", "wdobj10"),
                    ("121", "Xích Đồng Khoáng", "wdobj11"),
                ];
                match item(&ores, &format!(r"{XIANGYANG}\襄阳\obj"), "Tương Dương") {
                    Some((loc, count)) => (loc, format!("Lấy đủ 3 loại khoáng thạch ở rừng tây nam Tương Dương {count}.")),
                    None => (
                        at("Thợ rèn", format!(r"{XIANGYANG}\襄阳\npc\襄阳_铁匠对话.lua"), "Tương Dương"),
                        "Giao 3 loại khoáng thạch cho Thợ rèn Tương Dương.".into(),
                    ),
                }
            }
            (2, 2) => (
                at("Tướng giữ thành", format!(r"{XIANGYANG}\襄阳城衙门秘道\npc\wdenemy06\wdenemy06.lua"), "Mật đạo nha môn Tương Dương"),
                format!("Vào mật đạo phía sau nha môn Tương Dương, đánh bại tướng giữ thành {found}."),
            ),
            _ => (chest(n + 1), format!("Việc đã xong, mở Bảo rương {} ở Thái Tử Nham lấy chân kinh {found}.", n + 1)),
        }
    }

    /// Võ Đang quests outside task 5 `10*256..70*256`: registered disciple,
    /// return to the sect, and level 90 (task 129).
    fn push_wudang_side_quests(&self, cur_world: i32, stats: &CharacterStats, entries: &mut Vec<QuestEntry>) {
        let task = |id: i32| stats.tasks.get(&(id as _)).copied().unwrap_or(0);
        let at = |script: &str, name: &str| {
            self.by_script
                .get(&norm_script(script))
                .map(|l| self.format_npc_location(cur_world, l, name, Some(81)))
                .unwrap_or_else(|| name.to_string())
        };
        let qingfeng = || at(r"\script\中原南区\武当派\武当派\npc\wdnpc01\wdnpc01.lua", "Tiểu đạo sĩ Thanh Phong");
        let master = || at(r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua", "Chưởng Môn Đạo Nhất Chân Nhân");
        let zhou = || at(r"\script\中原南区\武当派\武当派\npc\wdnpc06\wdnpc06.lua", "Chu Vân Tuyền");
        let li = || at(r"\script\中原南区\武当派\武当派\npc\路人_李天目.lua", "Lý Thiên Mục");
        let lei = || at(r"\script\中原南区\伏牛山\周云泉居所\npc\战斗_雷决.lua", "Lôi Quyết");
        let cave = || {
            let door = self.door_edges.get(&(41, 42)).map(|&(x, y)| vl1_coord(x, y));
            let name = format!("{}: cửa vào {}", self.world_label(41), self.world_label(42));
            door.map_or(name.clone(), |(x, y)| format!("{name} ({x}, {y})"))
        };
        let mut push = |status, title: &str, location: String, desc: &str| {
            entries.push(QuestEntry { status, title: title.into(), location, desc: desc.into() });
        };

        let sect = task(5);
        let graduate = sect >= 70 * 256 && sect != 75 * 256;
        let registered = task(31) & 0xff;
        let member = stats.faction == "wudang";
        let zhou_quest = task(129);

        if registered == 5 {
            let title = "Ký danh đệ tử Võ Đang";
            if stats.event_items.get("65").copied().unwrap_or(0) >= 1 {
                push("active", title, qingfeng(), "Trả thùng gỗ cho Tiểu đạo sĩ Thanh Phong.");
            } else {
                let foe = self
                    .format_script_targets(r"\script\中原南区\武当派\井底迷宫\npc\wdenemy01\wdenemy01.lua", 6)
                    .unwrap_or_else(|| "đáy giếng Ma Châm".into());
                push("active", title, format!("Quái đáy giếng: {foe}"), "Nhảy xuống giếng Ma Châm cạnh Thanh Phong, đánh quái tìm thùng gỗ (0/1).");
            }
        }

        if stats.camp == 4 && stats.level >= 60 && sect == 70 * 256 {
            push("ready", "Trùng phản Võ Đang", master(), "Gặp Đạo Nhất Chân Nhân xin về lại môn phái, cần 5 vạn lượng.");
        } else if stats.camp == 4 && (sect == 70 * 256 + 10 || sect == 70 * 256 + 20) {
            push("active", "Trùng phản Võ Đang", master(), "Mang 5 vạn lượng đến gặp Đạo Nhất Chân Nhân để về lại môn phái.");
        }

        let title = "Nhiệm vụ Võ Đang cấp 90";
        match zhou_quest {
            0..=9 if graduate && stats.level >= 90 => {
                if member {
                    push("locked", title, master(), "Đang ở trong môn phái. Gặp Đạo Nhất Chân Nhân xin hạ sơn trước khi nhận nhiệm vụ.");
                } else if registered != 127 {
                    push("locked", title, qingfeng(), "Cần là Ký danh đệ tử Võ Đang: giúp Tiểu đạo sĩ Thanh Phong tìm thùng gỗ trước.");
                } else if stats.repute() < 240 {
                    push("locked", title, li(), "Cần danh vọng cấp 5 (240 điểm) để nhận nhiệm vụ.");
                } else {
                    push("ready", title, li(), "Lên Võ Đang gặp Lý Thiên Mục nhận nhiệm vụ.");
                }
            }
            10 => push("active", title, zhou(), "Tìm Chu Vân Tuyền xin thỉnh giáo võ học."),
            20 => push("active", title, li(), "Quay lại gặp Lý Thiên Mục."),
            30 => push("active", title, zhou(), "Gặp lại Chu Vân Tuyền."),
            40 => push("active", title, li(), "Báo cho Lý Thiên Mục rằng Chu Vân Tuyền đã xuống núi."),
            50 => push("active", title, cave(), "Đến Phục Ngưu Sơn Tây, vào cửa Thiên Tâm động và chọn cứu người. Chuẩn bị chiến đấu."),
            55 if cur_world == 232 => push("active", title, lei(), "Đánh bại Lôi Quyết để cứu Chu Vân Tuyền."),
            55 => push("active", title, cave(), "Vào lại cửa Thiên Tâm động ở Phục Ngưu Sơn Tây để đánh Lôi Quyết."),
            60 if member => push("active", title, master(), "Đang ở trong môn phái. Xin hạ sơn rồi gặp Lý Thiên Mục để nhận thưởng."),
            60 => push("active", title, li(), "Gặp Lý Thiên Mục nhận thưởng Thiên Địa Vô Cực và Nhân Kiếm Hợp Nhất."),
            _ => {}
        }
    }

    pub fn build_entries(&self, cur_world: i32, stats: &CharacterStats) -> Vec<QuestEntry> {
        let mut entries = Vec::new();

        // 1. Nhiệm vụ Khinh Công (Võ Sư tại Tân Thủ Thôn)
        if stats.have_magic(210) < 1 {
            let t33 = stats.tasks.get(&33).copied().unwrap_or(0);
            let master_loc = self
                .find_village_npc(cur_world, &["武师"])
                .map(|l| self.format_npc_location(cur_world, l, "Võ Sư", None))
                .unwrap_or_else(|| "Võ Sư — Ba Lăng Huyện (208, 186)".into());
            let (status, loc, desc) = match t33 {
                0 => (
                    "ready",
                    master_loc,
                    "Gặp Võ Sư tại Tân Thủ Thôn, nộp 50 lượng bạc để học Khinh Công (nhấn Space / chuột phải để nhảy).".to_string(),
                ),
                2 => {
                    let c = stats.task_temps.get(&28).copied().unwrap_or(0);
                    let target = self
                        .find_village_npc(cur_world, &["木桩"])
                        .map(|l| self.format_npc_location(cur_world, l, "Mộc Cọc", None))
                        .unwrap_or(master_loc);
                    ("active", target, format!("Đánh Mộc Cọc luyện công ({c}/50), xong quay lại gặp Võ Sư."))
                }
                4 => {
                    let c = stats.task_temps.get(&29).copied().unwrap_or(0);
                    let target = self
                        .find_village_npc(cur_world, &["沙袋"])
                        .map(|l| self.format_npc_location(cur_world, l, "Bao Cát", None))
                        .unwrap_or(master_loc);
                    ("active", target, format!("Đánh Bao Cát luyện công ({c}/50), xong quay lại gặp Võ Sư."))
                }
                6 => {
                    let c = stats.task_temps.get(&30).copied().unwrap_or(0);
                    let target = self
                        .find_village_npc(cur_world, &["木人"])
                        .map(|l| self.format_npc_location(cur_world, l, "Mộc Nhân", None))
                        .unwrap_or(master_loc);
                    ("active", target, format!("Đánh Mộc Nhân luyện công ({c}/50), xong quay lại gặp Võ Sư học Khinh Công."))
                }
                _ => ("active", master_loc, "Quay lại gặp Võ Sư để hoàn thành nhiệm vụ Khinh Công.".to_string()),
            };
            entries.push(QuestEntry {
                status,
                title: "Nhiệm vụ Khinh Công (Võ Sư)".into(),
                location: loc,
                desc,
            });
        }

        // 2. Nhập môn phái (cấp 10) hoặc Chuỗi nhiệm vụ môn phái 10x-60x
        if stats.faction.is_empty() {
            let candidates: &[(&str, &str)] = match (stats.series, stats.sex) {
                (0, _) => &[("Thiếu Lâm / Thiên Vương", "少林"), ("Thiên Vương Bang", "天王")],
                (1, _) => &[("Đường Môn", "唐门"), ("Ngũ Độc Giáo", "五毒")],
                (2, _) => &[("Nga Mi", "峨嵋"), ("Thúy Yên Môn", "翠烟")],
                (3, _) => &[("Cái Bang", "丐帮"), ("Thiên Nhẫn Giáo", "天忍")],
                _ => &[("Võ Đang", "武当"), ("Côn Lôn", "昆仑")],
            };
            let mut loc_parts = Vec::new();
            for &(label, kw) in candidates {
                if let Some(l) = self.find_village_npc(cur_world, &[kw]) {
                    let (vx, vy) = vl1_coord(l.x, l.y);
                    loc_parts.push(format!(
                        "{label}: {} ({vx}, {vy})",
                        self.world_label(l.world),
                    ));
                }
            }
            let location = if loc_parts.is_empty() {
                "Sứ giả môn phái tại Tân Thủ Thôn".into()
            } else {
                loc_parts.join(" · ")
            };
            let (status, desc) = if stats.level >= 10 {
                (
                    "ready",
                    "Đã đạt cấp 10! Hãy gặp Sứ giả môn phái hợp ngũ hành để bái nhập sư môn và về Tổng đàn.".into(),
                )
            } else {
                (
                    "locked",
                    format!("Đánh quái ngoài thành luyện lên cấp 10 (hiện cấp {}) rồi gặp Sứ giả môn phái nhập môn.", stats.level),
                )
            };
            entries.push(QuestEntry {
                status,
                title: "Nhập môn phái (Cấp 10)".into(),
                location,
                desc,
            });
        }

        // Hoàng Kim / Sơ nhập — Long Ngũ (đầy đủ từng bước Uworld1000 + mốc Uworld1001..1003)
        let u1000 = stats.tasks.get(&1000).copied().unwrap_or(0);
        let u1065 = stats.tasks.get(&1065).copied().unwrap_or(0);
        let u1001 = stats.tasks.get(&1001).copied().unwrap_or(0);
        let u1002 = stats.tasks.get(&1002).copied().unwrap_or(0);
        let u1003 = stats.tasks.get(&1003).copied().unwrap_or(0);
        let long_wu_key = norm_script(r"\script\task\newtask\education\路人_龙五.lua");
        let long_wu_loc = self
            .by_script
            .get(&long_wu_key)
            .map(|l| self.format_npc_location(cur_world, l, "Long Ngũ", Some(53)))
            .unwrap_or_else(|| format!("Long Ngũ — {} (202, 198)", self.world_label(53)));
        let wushi_loc = self
            .find_village_npc(cur_world, &["武师"])
            .map(|l| self.format_npc_location(cur_world, l, "Võ Sư", None))
            .unwrap_or_else(|| "Võ Sư — Ba Lăng Huyện (208, 186)".into());
        let yaodian_loc = self
            .find_village_npc(cur_world, &["药店老板"])
            .map(|l| self.format_npc_location(cur_world, l, "Chủ Dược Điếm", None))
            .unwrap_or_else(|| "Chủ Dược Điếm — Tân Thủ Thôn".into());
        let tiejiang_loc = self
            .find_village_npc(cur_world, &["铁匠"])
            .map(|l| self.format_npc_location(cur_world, l, "Thợ Rèn", None))
            .unwrap_or_else(|| "Thợ Rèn — Tân Thủ Thôn".into());
        let zahuodian_loc = self
            .find_village_npc(cur_world, &["杂货店老板"])
            .map(|l| self.format_npc_location(cur_world, l, "Chủ Tiệm Tạp Hóa", None))
            .unwrap_or_else(|| "Chủ Tiệm Tạp Hóa — Tân Thủ Thôn".into());

        let (camp_npc_name, camp_city_world, camp_npc_script, camp_fallback_xy, camp_wlm_xy, camp_smith_xy): (
            Option<&str>,
            Option<i32>,
            Option<&str>,
            (i32, i32),
            (i32, i32),
            (i32, i32),
        ) = match stats.faction.as_str() {
            // Chính phái (NT_Camp_Zheng = 0): Thiếu Lâm, Nga Mi, Cái Bang, Võ Đang -> Ngạo Vân Tông (Phượng Tường)
            "少林派" | "shaolin" | "峨嵋派" | "emei" | "丐帮" | "gaibang" | "武当派" | "wudang" => (
                Some("Ngạo Vân Tông"),
                Some(1),
                Some(r"\script\西北南区\凤翔\路人npc\passerby_aoyunzong.lua"),
                (198, 206),
                (203, 200),
                (202, 199),
            ),
            // Trung lập (NT_Camp_Zhong = 1): Thiên Vương, Đường Môn, Thúy Yên, Côn Lôn -> Liễu Nam Vân (Lâm An)
            "天王帮" | "tianwang" | "唐门" | "tangmen" | "翠烟门" | "cuiyan" | "昆仑派" | "kunlun" => (
                Some("Liễu Nam Vân"),
                Some(176),
                Some(r"\script\江南区\临安\临安\npc\passerby_liunanyun.lua"),
                (171, 190),
                (191, 188),
                (210, 201),
            ),
            // Tà phái (NT_Camp_Xie = 2): Ngũ Độc, Thiên Nhẫn -> Thác Bạt Hoài Xuyên (Biện Kinh)
            "五毒教" | "wudu" | "天忍教" | "tianren" => (
                Some("Thác Bạt Hoài Xuyên"),
                Some(37),
                Some(r"\script\中原北区\汴京\汴京\npc\passerby_tuoba.lua"),
                (209, 190),
                (219, 190),
                (214, 193),
            ),
            _ => (None, None, None, (0, 0), (0, 0), (0, 0)),
        };

        let camp_npc_loc = match (camp_npc_name, camp_city_world, camp_npc_script) {
            (Some(npc_name), Some(wid), Some(script)) => self
                .by_script
                .get(&norm_script(script))
                .map(|l| self.format_npc_location(cur_world, l, npc_name, Some(wid)))
                .unwrap_or_else(|| {
                    format!(
                        "{npc_name} — {} ({}, {})",
                        self.world_label(wid),
                        camp_fallback_xy.0,
                        camp_fallback_xy.1
                    )
                }),
            _ => long_wu_loc.clone(),
        };

        let wlm_loc = {
            let wlm_key = norm_script(r"\script\global\路人_武林盟传人.lua");
            let live = self.all_by_script.get(&wlm_key).and_then(|list| {
                list.iter()
                    .find(|l| l.world == cur_world)
                    .or_else(|| camp_city_world.and_then(|w| list.iter().find(|l| l.world == w)))
                    .or_else(|| list.first())
            });
            if let Some(l) = live {
                self.format_npc_location(cur_world, l, "Võ Lâm Minh Truyền Nhân", camp_city_world)
            } else if let Some(wid) = camp_city_world {
                format!(
                    "Võ Lâm Minh Truyền Nhân — {} ({}, {})",
                    self.world_label(wid),
                    camp_wlm_xy.0,
                    camp_wlm_xy.1
                )
            } else {
                "Võ Lâm Minh Truyền Nhân — 7 đại thành thị".into()
            }
        };

        let city_smith_loc = if let Some(wid) = camp_city_world {
            format!(
                "Thợ Rèn thành thị — {} ({}, {})",
                self.world_label(wid),
                camp_smith_xy.0,
                camp_smith_xy.1
            )
        } else {
            "Thợ Rèn — 7 đại thành thị".into()
        };

        let qianzhuang_loc = format!("Chủ Tiền Trang — {} (180, 191)", self.world_label(176));

        if u1000 < 1000 {
            let (status, step_title, location, desc): (&str, &str, String, String) = match u1000 {
                0 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Nhận nhiệm vụ Sơ nhập",
                    long_wu_loc.clone(),
                    "Đối thoại Long Ngũ -> 'Ta đến nhận nhiệm vụ Sơ nhập' để bắt đầu.".into(),
                ),
                10 => (
                    if u1065 >= 3 { "ready" } else { "active" },
                    "Sơ nhập Long Ngũ: Nhặt 3 Thịt tươi giao Võ Sư",
                    wushi_loc.clone(),
                    if u1065 >= 3 {
                        format!(
                            "Đã đủ Thịt tươi ({}/3). Gặp Võ Sư -> 'Ta đang làm nhiệm vụ Sơ nhập' để học Ngũ Hành quyền pháp.",
                            u1065.min(3)
                        )
                    } else {
                        format!(
                            "Đánh quái ngoài thôn nhặt Thịt tươi ({}/3), sau đó mang đến gặp Võ Sư.",
                            u1065.min(3)
                        )
                    },
                ),
                20 | 30 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Học Ngũ Hành quyền pháp tại Võ Sư",
                    wushi_loc.clone(),
                    "Tiếp tục đối thoại Võ Sư -> 'Ta đang làm nhiệm vụ Sơ nhập' để nhận Ngũ Hành quyền pháp.".into(),
                ),
                40 | 50 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Quay về báo cáo Long Ngũ",
                    long_wu_loc.clone(),
                    "Đã học võ tại Võ Sư. Quay về gặp Long Ngũ để nghe giảng thuộc tính và nhận 350 EXP.".into(),
                ),
                60 | 70 => {
                    if stats.level >= 3 {
                        (
                            "ready",
                            "Sơ nhập Long Ngũ (Cấp 3): Quay về gặp Long Ngũ",
                            long_wu_loc.clone(),
                            "Đã đạt cấp 3. Quay về đối thoại Long Ngũ để nhận 350 EXP và mở bước gặp các thương nhân.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Sơ nhập Long Ngũ (Cấp 3): Luyện đạt cấp 3",
                            long_wu_loc.clone(),
                            format!("Luyện đạt cấp 3 (hiện cấp {}) rồi quay lại đối thoại Long Ngũ.", stats.level),
                        )
                    }
                }
                80 | 90 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Gặp Chủ Dược Điếm",
                    yaodian_loc,
                    "Gặp Chủ Dược Điếm -> 'Ta đến nhận nhiệm vụ Sơ nhập' để nhận 3 Hồng Dược Thủy + 200 EXP.".into(),
                ),
                100 | 110 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Gặp Thợ Rèn",
                    tiejiang_loc,
                    "Gặp Thợ Rèn -> 'Ta đến nhận nhiệm vụ Sơ nhập' để nhận 200 EXP.".into(),
                ),
                120 | 130 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Gặp Chủ Tiệm Tạp Hóa",
                    zahuodian_loc,
                    "Gặp Chủ Tiệm Tạp Hóa -> 'Ta đến nhận nhiệm vụ Sơ nhập' để nhận 1 đôi giày, 2 Thổ Địa Phù + 200 EXP.".into(),
                ),
                140 | 150 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Quay về báo cáo Long Ngũ",
                    long_wu_loc.clone(),
                    "Đã gặp đủ 3 thương nhân. Quay về đối thoại Long Ngũ để nhận bước tiếp theo (mốc cấp 5).".into(),
                ),
                160 | 170 => {
                    if stats.level >= 5 {
                        (
                            "ready",
                            "Sơ nhập Long Ngũ (Cấp 5): Quay về gặp Long Ngũ",
                            long_wu_loc.clone(),
                            "Đã đạt cấp 5. Quay về đối thoại Long Ngũ để nhận 800 EXP và nhiệm vụ đem 5 Thịt tươi gặp Võ Sư.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Sơ nhập Long Ngũ (Cấp 5): Luyện đạt cấp 5",
                            long_wu_loc.clone(),
                            format!("Luyện đạt cấp 5 (hiện cấp {}) rồi quay lại gặp Long Ngũ.", stats.level),
                        )
                    }
                }
                180 => (
                    if u1065 >= 5 { "ready" } else { "active" },
                    "Sơ nhập Long Ngũ: Nhặt 5 Thịt tươi giao Võ Sư",
                    wushi_loc.clone(),
                    if u1065 >= 5 {
                        format!(
                            "Đã đủ Thịt tươi ({}/5). Gặp Võ Sư -> 'Ta đang làm nhiệm vụ Sơ nhập' để trả nhiệm vụ.",
                            u1065.min(5)
                        )
                    } else {
                        format!(
                            "Đánh quái ngoài thôn nhặt Thịt tươi ({}/5), sau đó mang đến gặp Võ Sư.",
                            u1065.min(5)
                        )
                    },
                ),
                190 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Hoàn tất đối thoại Võ Sư",
                    wushi_loc,
                    "Tiếp tục đối thoại Võ Sư -> 'Ta đang làm nhiệm vụ Sơ nhập' để nhận phần thưởng bước này.".into(),
                ),
                200 | 210 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Quay về báo cáo Long Ngũ",
                    long_wu_loc.clone(),
                    "Quay về gặp Long Ngũ để nhận 400 EXP và mở mốc cấp 10.".into(),
                ),
                220 | 230 => {
                    if stats.level >= 10 {
                        (
                            "ready",
                            "Sơ nhập Long Ngũ (Cấp 10): Tốt nghiệp Sơ nhập",
                            long_wu_loc.clone(),
                            "Đã đạt cấp 10. Quay về gặp Long Ngũ nhận 3000 EXP và hướng dẫn gia nhập Thập đại môn phái.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Sơ nhập Long Ngũ (Cấp 10): Luyện đạt cấp 10",
                            long_wu_loc.clone(),
                            format!("Luyện đạt cấp 10 (hiện cấp {}) rồi quay lại Long Ngũ.", stats.level),
                        )
                    }
                }
                240..=259 => (
                    "active",
                    "Sơ nhập Long Ngũ: Gia nhập Thập đại môn phái",
                    long_wu_loc.clone(),
                    "Tìm Đệ tử tiếp dẫn trong thôn để gia nhập môn phái, sau đó liên lạc lại Long Ngũ.".into(),
                ),
                260 | 270 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Nghe giảng Nội/Ngoại công",
                    long_wu_loc.clone(),
                    "Đối thoại Long Ngũ nhận 3000 EXP và mở mốc cấp 20.".into(),
                ),
                280 | 290 => {
                    if stats.level >= 20 {
                        let target_hint = match camp_npc_name {
                            Some(npc) => format!("Đã đạt cấp 20. Gặp Long Ngũ nhận 5000 EXP và nhận thư giới thiệu đến gặp {npc}."),
                            None => "Đã đạt cấp 20. Gặp Long Ngũ nhận 5000 EXP và giới thiệu đến thành thị (Phượng Tường/Lâm An/Biện Kinh).".into(),
                        };
                        (
                            "ready",
                            "Sơ nhập Long Ngũ (Cấp 20): Gặp Long Ngũ chuyển tiếp",
                            long_wu_loc.clone(),
                            target_hint,
                        )
                    } else {
                        (
                            "locked",
                            "Sơ nhập Long Ngũ (Cấp 20): Luyện đạt cấp 20",
                            long_wu_loc.clone(),
                            format!("Luyện đạt cấp 20 (hiện cấp {}) rồi quay lại Long Ngũ.", stats.level),
                        )
                    }
                }
                300 | 310 => {
                    let npc = camp_npc_name.unwrap_or("NPC thành thị theo phe");
                    (
                        "ready",
                        "Sơ nhập Long Ngũ: Gặp người của Long Ngũ tại thành thị",
                        camp_npc_loc.clone(),
                        format!("Mang thư tiến dẫn của Long Ngũ đến gặp {npc} để nhận 1000 EXP và hướng dẫn dạo thành."),
                    )
                }
                320 | 330 => {
                    let npc = camp_npc_name.unwrap_or("NPC thành thị theo phe");
                    (
                        "ready",
                        "Sơ nhập Long Ngũ: Báo cáo lại sau khi xem bản đồ thành",
                        camp_npc_loc.clone(),
                        format!("Nhấn Tab xem bản đồ nhỏ trong thành, sau đó đối thoại lại {npc} để nhận 1000 EXP."),
                    )
                }
                340 | 350 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Gặp Võ Lâm Minh Truyền Nhân",
                    wlm_loc.clone(),
                    "Tìm Võ Lâm Minh Truyền Nhân nghe giảng về Phúc duyên để nhận 5000 EXP.".into(),
                ),
                360 | 370 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Gặp Chủ Tiền Trang Lâm An",
                    qianzhuang_loc.clone(),
                    "Đến Lâm An (180, 191) đối thoại Chủ Tiền Trang nghe giảng về Ngân phiếu để nhận 5000 EXP.".into(),
                ),
                380 | 390 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Gặp Thợ Rèn thành thị nhận áo giáp",
                    city_smith_loc.clone(),
                    "Đối thoại Thợ Rèn trong thành để nhận áo giáp rỉ sét và học cách sửa trang bị.".into(),
                ),
                400 | 410 => (
                    "ready",
                    "Sơ nhập Long Ngũ: Báo cáo lại Thợ Rèn thành thị",
                    city_smith_loc.clone(),
                    "Đối thoại lại Thợ Rèn trong thành nghe giảng kích hoạt Ngũ Hành, nhận 2000 EXP và 1 giờ May Mắn.".into(),
                ),
                420 | 430 => {
                    let npc = camp_npc_name.unwrap_or("NPC thành thị theo phe");
                    (
                        "ready",
                        "Sơ nhập Long Ngũ: Quay về nhận Túi thư của Long Ngũ",
                        camp_npc_loc.clone(),
                        format!("Quay về gặp {npc} nhận 20000 EXP và Túi thư của Long Ngũ để mở chuỗi nhiệm vụ Hoàng Kim."),
                    )
                }
                _ => {
                    let npc = camp_npc_name.unwrap_or("NPC thành thị theo phe");
                    (
                        "active",
                        "Sơ nhập Long Ngũ: Mở Túi thư của Long Ngũ",
                        camp_npc_loc.clone(),
                        format!("Mở Túi thư của Long Ngũ trong hành trang (I) để nhận nhiệm vụ Chính tuyến (nếu mất túi thư, quay lại gặp {npc})."),
                    )
                }
            };
            entries.push(QuestEntry {
                status,
                title: step_title.into(),
                location,
                desc,
            });
        }

        // Chính tuyến Tà phái — Hoàng Kim (Uworld1003: 10..420; mốc thưởng 430 xử lý ở khối Hoàng Kim bên dưới)
        if (10..430).contains(&u1003) {
            let lookup_npc = |script: &str, name: &str, fallback_world: i32, fallback_xy: Option<(i32, i32)>| -> String {
                let key = norm_script(script);
                if let Some(l) = self.by_script.get(&key) {
                    return self.format_npc_location(cur_world, l, name, Some(fallback_world));
                }
                if let Some(l) = self.all_by_script.get(&key).and_then(|v| v.first()) {
                    return self.format_npc_location(cur_world, l, name, Some(fallback_world));
                }
                match fallback_xy {
                    Some((fx, fy)) => format!("{name} — {} ({fx}, {fy})", self.world_label(fallback_world)),
                    None => format!("{name} — {}", self.world_label(fallback_world)),
                }
            };

            let (status, title, location, desc): (&str, &str, String, String) = match u1003 {
                10 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 20): Gặp Vân Nhi",
                    lookup_npc(r"\script\中原北区\朱仙镇\npc\朱仙镇_云儿对话.lua", "Vân Nhi", 100, Some((215, 198))),
                    "Đối thoại Vân Nhi tại Chu Tiên Trấn để nhận nhiệm vụ đi Lâm An gặp Thái Công Công lấy Thiên Hương Ngọc Chi Cao.".into(),
                ),
                20 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 20): Gặp Thái Công Công",
                    lookup_npc(r"\script\task\newtask\master\xiepai\路人_蔡公公.lua", "Thái Công Công", 176, Some((203, 200))),
                    "Gặp Thái Công Công tại Lâm An, nhận nhiệm vụ lên Phục Ngưu Sơn diệt Tiểu Kỳ Nhi lấy lại Túc Kim Phật Tượng.".into(),
                ),
                30 => (
                    "active",
                    "Hoàng Kim Tà phái (Cấp 20): Đánh bại Tiểu Kỳ Nhi",
                    lookup_npc(r"\script\task\newtask\master\xiepai\战斗_小祺儿.lua", "Tiểu Kỳ Nhi", 90, Some((226, 205))),
                    "Đánh bại Tiểu Kỳ Nhi tại Phục Ngưu Sơn Đông để đoạt lại Túc Kim Phật Tượng.".into(),
                ),
                40 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 20): Trả tượng Kim Phật cho Thái Công Công",
                    lookup_npc(r"\script\task\newtask\master\xiepai\路人_蔡公公.lua", "Thái Công Công", 176, Some((203, 200))),
                    "Quay về Lâm An giao Túc Kim Phật Tượng cho Thái Công Công nhận Thiên Hương Ngọc Chi Cao.".into(),
                ),
                50 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 20): Giao Thiên Hương Ngọc Chi Cao cho Vân Nhi",
                    lookup_npc(r"\script\中原北区\朱仙镇\npc\朱仙镇_云儿对话.lua", "Vân Nhi", 100, Some((215, 198))),
                    "Quay về Chu Tiên Trấn giao Thiên Hương Ngọc Chi Cao cho Vân Nhi nhận 30.000 EXP, ngựa cấp 20 và Giày Hoàng Kim.".into(),
                ),
                100 | 108 | 109 => {
                    let loc = lookup_npc(r"\script\task\newtask\master\xiepai\扬州_镖师.lua", "Tiêu Sư", 80, Some((199, 194)));
                    if stats.level >= 30 {
                        (
                            "ready",
                            "Hoàng Kim Tà phái (Cấp 30): Hỏi Tiêu Sư Dương Châu",
                            loc,
                            "Đến Dương Châu đối thoại Tiêu Sư hỏi tung tích Hạ Hầu Phục và Trấn Minh Chi Liên.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Hoàng Kim Tà phái (Cấp 30): Luyện đạt cấp 30",
                            loc,
                            format!("Luyện đạt cấp 30 (hiện cấp {}) rồi gặp Tiêu Sư tại Dương Châu.", stats.level),
                        )
                    }
                }
                110 => (
                    "active",
                    "Hoàng Kim Tà phái (Cấp 30): Đánh bại Hạ Hầu Phục",
                    lookup_npc(r"\script\task\newtask\master\xiepai\战斗_夏侯复.lua", "Hạ Hầu Phục", 21, Some((338, 246))),
                    "Lên Thanh Thành Sơn đánh bại Hạ Hầu Phục để hỏi tung tích Trấn Minh Chi Liên.".into(),
                ),
                120 | 130 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 30): Quay về gặp Vân Nhi hỏi Thái Nghê",
                    lookup_npc(r"\script\中原北区\朱仙镇\npc\朱仙镇_云儿对话.lua", "Vân Nhi", 100, Some((215, 198))),
                    "Quay về Chu Tiên Trấn gặp Vân Nhi hỏi tung tích Thái Nghê (vợ cũ Hạ Hầu Phục).".into(),
                ),
                140 | 151 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 30): Gặp Phó Lôi Thư (cần 1 vạn lượng)",
                    lookup_npc(r"\script\task\newtask\master\xiepai\路人_傅雷书.lua", "Phó Lôi Thư", 174, Some((199, 203))),
                    "Đến Long Tuyền Thôn mang theo 1 vạn lượng gặp Phó Lôi Thư hỏi tung tích Thái Nghê.".into(),
                ),
                150 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 30): Gặp Mặc Thù Hương Chủ Tang Châu",
                    lookup_npc(r"\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua", "Tang Châu", 186, Some((199, 199))),
                    "Vào Mặc Thù Trại (Ngũ Độc Giáo) gặp Tang Châu hỏi tung tích Trấn Minh Chi Liên.".into(),
                ),
                160 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 30): Quay về hỏi Phó Lôi Thư",
                    lookup_npc(r"\script\task\newtask\master\xiepai\路人_傅雷书.lua", "Phó Lôi Thư", 174, Some((199, 203))),
                    "Quay về Long Tuyền Thôn gặp Phó Lôi Thư hỏi tung tích con của Tang Châu, nhận 80.000 EXP và Mũ Hoàng Kim.".into(),
                ),
                170 | 208 | 209 => {
                    let loc = lookup_npc(r"\script\中原南区\武当派\父母殿\npc\wdnpc04\wdnpc04.lua", "Diêu Thạch Môn", 81, None);
                    if stats.level >= 40 {
                        (
                            "ready",
                            "Hoàng Kim Tà phái (Cấp 40): Gặp Diêu Thạch Môn tại Võ Đang",
                            loc,
                            "Lên Phụ Mẫu Điện (Võ Đang Phái) gặp Diêu Thạch Môn nhận nhiệm vụ truy bắt phản đồ Tiêu Vô Thường.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Hoàng Kim Tà phái (Cấp 40): Luyện đạt cấp 40",
                            loc,
                            format!("Luyện đạt cấp 40 (hiện cấp {}) rồi gặp Diêu Thạch Môn tại Phụ Mẫu Điện (Võ Đang).", stats.level),
                        )
                    }
                }
                210 => (
                    "active",
                    "Hoàng Kim Tà phái (Cấp 40): Đánh bại Tiêu Vô Thường",
                    lookup_npc(r"\script\task\newtask\master\xiepai\战斗_肖无常.lua", "Tiêu Vô Thường", 92, Some((243, 200))),
                    "Lên Thục Cương Sơn đánh bại Tiêu Vô Thường đoạt lại Chiến Lược Đồ.".into(),
                ),
                220 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 40): Trả Chiến Lược Đồ cho Diêu Thạch Môn",
                    lookup_npc(r"\script\中原南区\武当派\父母殿\npc\wdnpc04\wdnpc04.lua", "Diêu Thạch Môn", 81, None),
                    "Quay về Phụ Mẫu Điện (Võ Đang) gặp Diêu Thạch Môn nhận Trấn Minh Chi Liên, 280.000 EXP và tẩy điểm kỹ năng.".into(),
                ),
                230 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 50): Gặp Phó Lôi Thư hỏi Trấn Minh Chi Liên",
                    lookup_npc(r"\script\task\newtask\master\xiepai\路人_傅雷书.lua", "Phó Lôi Thư", 174, Some((199, 203))),
                    "Quay về Long Tuyền Thôn gặp Phó Lôi Thư hỏi lai lịch Trấn Minh Chi Liên và Thiên Hoàng Long Khí.".into(),
                ),
                300 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 50): Dò tin quân Kim tại Biện Kinh",
                    lookup_npc(r"\script\中原北区\汴京\汴京\npc\汴京_妓女1对话.lua", "Kỹ Nữ", 37, None),
                    "Đến Biện Kinh dò hỏi tin tức quân Kim để biết manh mối về Trần Tam Bảo.".into(),
                ),
                310 | 328 | 329 => {
                    let loc = lookup_npc(r"\script\中原北区\汴京\汴京\npc\汴京_路人18陈三宝对话.lua", "Trần Tam Bảo", 37, None);
                    if stats.level >= 50 {
                        (
                            "ready",
                            "Hoàng Kim Tà phái (Cấp 50): Gặp Trần Tam Bảo tại Biện Kinh",
                            loc,
                            "Gặp Trần Tam Bảo tại Biện Kinh nhận nhiệm vụ lên Nhạn Đãng Sơn đánh Lục Phi lấy lại bình Lam Hoa.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Hoàng Kim Tà phái (Cấp 50): Luyện đạt cấp 50",
                            loc,
                            format!("Luyện đạt cấp 50 (hiện cấp {}) rồi gặp Trần Tam Bảo tại Biện Kinh.", stats.level),
                        )
                    }
                }
                330 => (
                    "active",
                    "Hoàng Kim Tà phái (Cấp 50): Đánh bại Lục Phi",
                    lookup_npc(r"\script\task\newtask\master\xiepai\战斗_陆非.lua", "Lục Phi", 195, Some((74, 191))),
                    "Lên Nhạn Đãng Sơn đánh bại Lục Phi lấy lại bình Lam Hoa.".into(),
                ),
                340 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 50): Trả bình Lam Hoa cho Trần Tam Bảo",
                    lookup_npc(r"\script\中原北区\汴京\汴京\npc\汴京_路人18陈三宝对话.lua", "Trần Tam Bảo", 37, None),
                    "Quay về Biện Kinh giao bình Lam Hoa cho Trần Tam Bảo để hỏi tung tích Đồ Đơn Đại Nhân.".into(),
                ),
                350 => (
                    "active",
                    "Hoàng Kim Tà phái (Cấp 50): Đánh bại Đồ Đơn Đại Nhân",
                    lookup_npc(r"\script\task\newtask\master\xiepai\战斗_徒单大人.lua", "Đồ Đơn Đại Nhân", 40, Some((211, 189))),
                    "Vào Thiết Tháp đánh bại Đồ Đơn Đại Nhân nhận 350.000 EXP và Tiên Thảo Lộ.".into(),
                ),
                360 => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 60): Gặp Đoan Mộc Duệ tại Thiên Nhẫn Giáo",
                    lookup_npc(r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc08\trnpc08.lua", "Đoan Mộc Duệ", 45, None),
                    "Đến Thiên Nhẫn Giáo gặp Đoan Mộc Duệ hỏi tung tích Hoàn Nhan Hùng Khang.".into(),
                ),
                400 | 408 | 409 => {
                    let loc = lookup_npc(r"\script\task\newtask\master\xiepai\路人_端木清.lua", "Đoan Mộc Thanh", 121, Some((252, 280)));
                    if stats.level >= 60 {
                        (
                            "ready",
                            "Hoàng Kim Tà phái (Cấp 60): Gặp Đoan Mộc Thanh tại Long Môn Trấn",
                            loc,
                            "Đến Long Môn Trấn gặp Đoan Mộc Thanh nhận nhiệm vụ vào Linh Cốc Động diệt Liêu Định.".into(),
                        )
                    } else {
                        (
                            "locked",
                            "Hoàng Kim Tà phái (Cấp 60): Luyện đạt cấp 60",
                            loc,
                            format!("Luyện đạt cấp 60 (hiện cấp {}) rồi gặp Đoan Mộc Thanh tại Long Môn Trấn.", stats.level),
                        )
                    }
                }
                410 => (
                    "active",
                    "Hoàng Kim Tà phái (Cấp 60): Đánh bại Liêu Định",
                    lookup_npc(r"\script\task\newtask\master\xiepai\战斗_廖定.lua", "Liêu Định", 94, Some((193, 196))),
                    "Vào Linh Cốc Động đánh bại Liêu Định lấy thủ cấp về giao Đoan Mộc Thanh.".into(),
                ),
                _ => (
                    "ready",
                    "Hoàng Kim Tà phái (Cấp 60): Báo cáo Đoan Mộc Thanh",
                    lookup_npc(r"\script\task\newtask\master\xiepai\路人_端木清.lua", "Đoan Mộc Thanh", 121, Some((252, 280))),
                    "Quay về Long Môn Trấn giao thủ cấp Liêu Định cho Đoan Mộc Thanh để mở mốc nhận thưởng Hoàng Kim tại Long Ngũ.".into(),
                ),
            };
            entries.push(QuestEntry {
                status,
                title: title.into(),
                location,
                desc,
            });
        }

        // Mốc thưởng & tẩy điểm Hoàng Kim (Uworld1001 / 1002 / 1003)
        if u1001 == 50 || u1001 == 120 || u1001 == 190 || u1001 == 260 || u1001 == 320 || u1002 == 310 || u1003 == 430 {
            let (status, title, desc) = match u1001 {
                50 => (
                    "ready",
                    "Thưởng Hoàng Kim (Uworld1001=50): Giày Kim Phong",
                    "Gọi newtaskprize.prize() để nhận giày tốc độ 20 (ID 184) và chuyển Uworld1001 -> 60.",
                ),
                120 => (
                    "ready",
                    "Thưởng Hoàng Kim (Uworld1001=120): Mũ Hoàng Kim",
                    "Gọi newtaskprize.prize() để nhận mũ (ID 177) và chuyển Uworld1001 -> 130.",
                ),
                190 => (
                    "ready",
                    "Thưởng Hoàng Kim (Uworld1001=190): Tẩy điểm kỹ năng",
                    "Gọi newtaskprize.prize() để ClearMagicPoint / RollbackSkill và chuyển Uworld1001 -> 200.",
                ),
                260 => (
                    "ready",
                    "Thưởng Hoàng Kim (Uworld1001=260): Chuyển mốc 270",
                    "Gọi newtaskprize.prize() để cập nhật Uworld1001 -> 270.",
                ),
                320 => (
                    "ready",
                    "Thưởng Hoàng Kim (Uworld1001=320): Bộ Hoàng Kim 168-176",
                    "Gọi newtaskprize.prize() nhận trang bị Hoàng Kim (168..176) và hoàn tất Uworld1001 = 1000.",
                ),
                _ if u1002 == 310 || u1003 == 430 => (
                    "ready",
                    "Thưởng Hoàng Kim (Nhánh phụ): Bộ Hoàng Kim 168-176",
                    "Gọi newtaskprize.prize() để nhận bộ trang bị Hoàng Kim (168..176).",
                ),
                _ => unreachable!(),
            };
            entries.push(QuestEntry {
                status,
                title: title.into(),
                location: long_wu_loc,
                desc: desc.into(),
            });
        }

        if let Some(line) = SECT_LINES.iter().find(|s| s.id == stats.faction) {
            let val = stats.tasks.get(&line.task_id).copied().unwrap_or(0);
            // Completed full sect quest line (Xuất sư): omit from F12 so only unfinished quests are shown.
            if val < 70 * 256 {
                let tier_lv = if val < 10 * 256 {
                    10
                } else {
                    ((val / 256) / 10 * 10).clamp(10, 60)
                };
                let in_progress = val > tier_lv * 256;
                // `路人_春香婆婆.lua` and `wdnpc02.lua` give the graduation quest at level 50.
                let need_lv = if matches!(line.id, "cuiyan" | "wudang") { tier_lv.min(50) } else { tier_lv };
                if let Some(tier) = line.tiers.iter().find(|t| t.level == tier_lv) {
                    let key = norm_script(tier.script);
                    let return_loc = self
                        .by_script
                        .get(&key)
                        .map(|l| self.format_npc_location(cur_world, l, tier.npc_vn, Some(line.hq_world)))
                        .unwrap_or_else(|| format!("{} — {}", tier.npc_vn, self.world_label(line.hq_world)));
                    let (status, location, desc) = if in_progress {
                        let (loc, d) = self.active_sect_objective(
                            line.id,
                            tier_lv,
                            tier.npc_vn,
                            &return_loc,
                            stats,
                        );
                        ("active", loc, d)
                    } else if stats.level >= need_lv {
                        ("ready", return_loc, tier.hint.to_string())
                    } else {
                        (
                            "locked",
                            return_loc,
                            format!("Cần đạt cấp {need_lv} (hiện cấp {}). {}", stats.level, tier.hint),
                        )
                    };
                    entries.push(QuestEntry {
                        status,
                        title: format!("Nhiệm vụ {} cấp {tier_lv}", line.name_vn),
                        location,
                        desc,
                    });
                }
            }
        }

        self.push_cuiyan_side_quests(cur_world, stats, &mut entries);
        self.push_wudang_side_quests(cur_world, stats, &mut entries);

        entries
    }

    pub fn protocol_lines(&self, cur_world: i32, stats: &CharacterStats) -> String {
        let mut out = String::new();
        let sanitize = |s: &str| s.replace(['\r', '\n', '|'], " ");
        let entries = self.build_entries(cur_world, stats);
        for q in &entries {
            if q.status == "done" {
                continue;
            }
            out.push_str(&format!(
                "quest {}|{}|{}|{}\n",
                q.status,
                sanitize(&q.title),
                sanitize(&q.location),
                sanitize(&q.desc)
            ));
        }
        for note in active_notes(&entries, &stats.notes) {
            out.push_str(&format!("note {}\n", sanitize(note)));
        }
        out.push_str("quests_end\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{build_npcs, NpcTemplateTable};
    use crate::player::PlayerTables;
    use crate::region::load_map;
    use crate::world::load_worlds;

    fn build_index_for_worlds(world_ids: &[i32]) -> Option<(DataRoot, PlayerTables, QuestGuideIndex)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let root = DataRoot::open(path).ok()?;
        let tables = PlayerTables::load(&root);
        let slots = load_worlds(&root);
        let maps: Vec<LoadedMap> = slots
            .iter()
            .filter(|s| world_ids.contains(&s.id))
            .filter_map(|s| load_map(&root, s))
            .collect();
        let npcs = build_npcs(&root, &maps, &NpcTemplateTable::default());
        let mut trap_scripts = HashMap::new();
        for rel in root.list_under("/script") {
            if !rel.to_ascii_lowercase().ends_with(".lua") {
                continue;
            }
            let vpath = format!("\\{}", rel.trim_start_matches('/').replace('/', "\\"));
            let id = jx_pak::file_name_to_id(&jx_data::encode_gbk(&vpath));
            trap_scripts.entry(id).or_insert(vpath);
        }
        let idx = QuestGuideIndex::build(&root, &maps, &npcs, &trap_scripts);
        Some((root, tables, idx))
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudu_lv10_guide_points_to_mozhuzhai_doorway_and_not_indoor_coords() {
        let Some((_root, tables, idx)) =
            build_index_for_worlds(&[53, 183, 184, 185, 186, 187, 188, 189])
        else {
            return;
        };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 10;
        stats.faction = "wudu".into();
        stats.tasks.insert(10, 10 * 256);

        // Player outside in Ngũ Độc Giáo (183): must show the real doorway in VL1 coords (186, 195), never indoor (199, 199)
        let entries_out = idx.build_entries(183, &stats);
        let q10_out = entries_out
            .iter()
            .find(|e| e.title.contains("cấp 10"))
            .expect("wudu Lv.10 entry");
        assert!(
            q10_out.location.contains("Mặc Thù Trại")
                && q10_out.location.contains("Ngũ Độc Giáo (186, 195)"),
            "unexpected outdoor location: {}",
            q10_out.location
        );
        assert!(
            !q10_out.location.contains("(199, 199)"),
            "must not leak indoor coords while outside: {}",
            q10_out.location
        );

        let proto = idx.protocol_lines(183, &stats);
        assert!(
            proto.contains("Mặc Thù Trại")
                && proto.contains("Ngũ Độc Giáo (186, 195)")
                && !proto.contains("(199, 199)"),
            "unexpected protocol lines:\n{proto}"
        );

        // Player standing inside Mặc Thù Trại (186): must show Tang Châu's indoor VL1 coords (199, 199)
        let entries_in = idx.build_entries(186, &stats);
        let q10_in = entries_in
            .iter()
            .find(|e| e.title.contains("cấp 10"))
            .expect("wudu Lv.10 entry inside 186");
        assert!(
            q10_in.location.contains("Mặc Thù Trại (Ngũ Độc) (199, 199)"),
            "unexpected indoor location: {}",
            q10_in.location
        );
        assert!(
            !q10_in.location.contains("Cửa vào"),
            "already inside Mặc Thù Trại, should not say Cửa vào: {}",
            q10_in.location
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn outdoor_npcs_never_get_indoor_exit_doorway() {
        let Some((_root, tables, idx)) = build_index_for_worlds(&[59, 60, 103, 104]) else {
            return;
        };

        // Thiên Vương Bang Lv.20 NPC stands outdoors in world 59
        let mut tw = CharacterStats::new_wood(&tables);
        tw.series = 0;
        tw.level = 20;
        tw.faction = "tianwang".into();
        tw.tasks.insert(3, 20 * 256);
        let tw_q20 = idx
            .build_entries(59, &tw)
            .into_iter()
            .find(|e| e.title.contains("cấp 20"))
            .expect("tianwang Lv.20 entry");
        assert!(
            tw_q20.location.contains("Thiên Vương Đảo (218, 198)")
                && !tw_q20.location.contains("Cửa vào"),
            "unexpected tianwang Lv.20 location: {}",
            tw_q20.location
        );

        // Thiếu Lâm Lv.30 NPC stands outdoors in world 103
        let mut sl = CharacterStats::new_wood(&tables);
        sl.series = 0;
        sl.level = 30;
        sl.faction = "shaolin".into();
        sl.tasks.insert(7, 30 * 256);
        let sl_q30 = idx
            .build_entries(103, &sl)
            .into_iter()
            .find(|e| e.title.contains("cấp 30"))
            .expect("shaolin Lv.30 entry");
        assert!(
            sl_q30.location.contains("Thiếu Lâm Tự (220, 193)")
                && !sl_q30.location.contains("Cửa vào"),
            "unexpected shaolin Lv.30 location: {}",
            sl_q30.location
        );
    }

    #[test]
    fn active_notes_caps_to_ten_most_recent_entries() {
        let entries = vec![QuestEntry {
            status: "active",
            title: "Nhiệm vụ test".into(),
            location: "Ba Lăng Huyện".into(),
            desc: "Đang làm".into(),
        }];
        let notes: Vec<String> = (1..=15).map(|i| format!("Ghi chú #{i}")).collect();
        let got = active_notes(&entries, &notes);
        assert_eq!(got.len(), 10);
        assert_eq!(got[0], "Ghi chú #15");
        assert_eq!(got[9], "Ghi chú #6");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudu_lv20_shows_exact_la_tieu_that_quy_coords_and_filters_completed_notes() {
        let Some((_root, tables, idx)) = build_index_for_worlds(&[179, 183, 188]) else {
            return;
        };

        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 26;
        stats.faction = "wudu".into();
        stats.tasks.insert(10, 20 * 256 + 10);
        stats.notes = vec![
            "Giúp Tang Châu tìm 10 con nhện và 10 bao Tín thạch.".into(),
            "Mua được 10 bao Tín thạch.".into(),
            "Bạn đã bắt được 10 con nhện độc".into(),
            "Giúp Tang Châu tìm con nhện và Tín thạch. Được phong là Đoạt Hồn Tản Nhân.".into(),
            "Vì Bạch Doanh Doanh, đến La Tiêu sơn đễ giết La Tiêu Thất Quỷ".into(),
        ];

        // While collecting heads (0/7): must show all 7 exact VL1 coords in La Tiêu Sơn
        let entries = idx.build_entries(179, &stats);
        let q20 = entries
            .iter()
            .find(|e| e.title.contains("cấp 20"))
            .expect("wudu Lv.20 entry");
        assert_eq!(q20.status, "active");
        for coord in [
            "(226, 162)",
            "(228, 166)",
            "(231, 159)",
            "(232, 169)",
            "(241, 169)",
            "(244, 166)",
            "(247, 170)",
        ] {
            assert!(
                q20.location.contains(coord),
                "missing La Tiêu Thất Quỷ coord {coord} in: {}",
                q20.location
            );
        }

        // Protocol lines must strip completed Lv.10 notes and keep only active Lv.20 note
        let proto = idx.protocol_lines(179, &stats);
        assert!(
            proto.contains("note Vì Bạch Doanh Doanh, đến La Tiêu sơn đễ giết La Tiêu Thất Quỷ"),
            "missing active Lv.20 note:\n{proto}"
        );
        assert!(
            !proto.contains("Tang Châu") && !proto.contains("Đoạt Hồn Tản Nhân"),
            "completed Lv.10 notes must be filtered out:\n{proto}"
        );

        // Once 7/7 heads collected: switches location back to Bạch Doanh Doanh doorway
        stats.event_items.insert("85".into(), 7);
        let q20_done = idx
            .build_entries(183, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 20"))
            .expect("wudu Lv.20 return entry");
        assert!(
            q20_done.location.contains("Ngân Thiềm Trại")
                && q20_done.desc.contains("7"),
            "unexpected return guidance: {} | {}",
            q20_done.location,
            q20_done.desc
        );

        // After Xuất sư (70 * 256): no "done" sect quest entry and no stale notes
        stats.tasks.insert(10, 70 * 256);
        let proto_finished = idx.protocol_lines(183, &stats);
        assert!(
            !proto_finished.contains("quest done|") && !proto_finished.contains("note "),
            "completed quests and notes must not appear:\n{proto_finished}"
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudu_lv30_shows_exact_vu_di_son_coords_for_both_steps() {
        let Some((_root, tables, idx)) = build_index_for_worlds(&[183, 184, 193]) else {
            return;
        };

        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 30;
        stats.faction = "wudu".into();
        // Step 1: 30*256 + 10 -> hunt Phản đồ at Vũ Di Sơn for fake Mộc Hương Đỉnh (item 87)
        stats.tasks.insert(10, 30 * 256 + 10);

        let q30_step1 = idx
            .build_entries(193, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 30"))
            .expect("wudu Lv.30 step 1 entry");
        assert_eq!(q30_step1.status, "active");
        for coord in ["(145, 182)", "(145, 183)", "(146, 182)"] {
            assert!(
                q30_step1.location.contains("Vũ Di Sơn") && q30_step1.location.contains(coord),
                "missing Vũ Di Sơn Phản đồ coord {coord} in: {}",
                q30_step1.location
            );
        }

        // Once fake urn (item 87) is obtained -> return to Đồ Dị
        stats.event_items.insert("87".into(), 1);
        let q30_return1 = idx
            .build_entries(193, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 30"))
            .expect("wudu Lv.30 return step 1 entry");
        assert!(
            q30_return1.location.contains("Xích Yết Trại") && q30_return1.desc.contains("Đồ Dị"),
            "unexpected return1 guidance: {} | {}",
            q30_return1.location,
            q30_return1.desc
        );

        // Step 2: 30*256 + 20 -> hunt Phản đồ Đầu Mục at Vũ Di Sơn (145, 183) for real urn (item 221)
        stats.event_items.clear();
        stats.tasks.insert(10, 30 * 256 + 20);
        let q30_step2 = idx
            .build_entries(193, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 30"))
            .expect("wudu Lv.30 step 2 entry");
        assert!(
            q30_step2.location.contains("Vũ Di Sơn (145, 183)"),
            "missing Vũ Di Sơn Phản đồ Đầu Mục coord (145, 183) in: {}",
            q30_step2.location
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudu_lv40_shows_next_step_for_snake_and_return_to_van_bat_ta() {
        let Some((_root, tables, idx)) = build_index_for_worlds(&[80, 183, 185]) else {
            return;
        };

        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 40;
        stats.faction = "wudu".into();
        stats.tasks.insert(10, 40 * 256 + 10);

        let q40_musk = idx
            .build_entries(183, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 40"))
            .expect("wudu Lv.40 musk entry");
        assert_eq!(q40_musk.status, "active");
        assert!(
            q40_musk.location.contains("Dương Châu")
                && q40_musk.desc.contains("Xạ Hương"),
            "unexpected Lv.40 musk guidance: {} | {}",
            q40_musk.location,
            q40_musk.desc
        );

        stats.event_items.insert("142".into(), 1);
        let q40_hunt = idx
            .build_entries(183, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 40"))
            .expect("wudu Lv.40 hunt entry");
        assert_eq!(q40_hunt.status, "active");
        assert!(
            q40_hunt.location.contains("Nhãn Kính Vương Mãng Xà")
                && q40_hunt.desc.contains("Nhãn Kính Vương Mãng Xà"),
            "unexpected Lv.40 hunt guidance: {} | {}",
            q40_hunt.location,
            q40_hunt.desc
        );

        stats.event_items.insert("143".into(), 1);
        let q40_return = idx
            .build_entries(183, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 40"))
            .expect("wudu Lv.40 return entry");
        assert!(
            q40_return.location.contains("Kim Xà Trại")
                && q40_return.desc.contains("Vân Bất Tà"),
            "unexpected Lv.40 return guidance: {} | {}",
            q40_return.location,
            q40_return.desc
        );
    }
    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn long_wu_hoang_kim_guide_tracks_full_uworld1000_steps_and_prizes() {
        let Some((_root, tables, idx)) = build_index_for_worlds(&[53]) else {
            return;
        };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.faction = "shaolin".into();

        // Step 0: Uworld1000 = 0
        let e0 = idx.build_entries(53, &stats);
        let q0 = e0.iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert_eq!(q0.status, "ready");
        assert!(q0.title.contains("Nhận nhiệm vụ Sơ nhập"));

        // Step 1: Uworld1000 = 10, Uworld1065 = 0 -> active (0/3); Uworld1065 = 3 -> ready (3/3) at Võ Sư
        stats.tasks.insert(1000, 10);
        let e1 = idx.build_entries(53, &stats);
        let q1 = e1.iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert_eq!(q1.status, "active");
        assert!(q1.location.contains("Võ Sư"));
        assert!(q1.desc.contains("Thịt tươi (0/3)") && q1.desc.contains("Võ Sư"));
        stats.tasks.insert(1065, 3);
        let e1_done = idx.build_entries(53, &stats);
        let q1_done = e1_done.iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert_eq!(q1_done.status, "ready");
        assert!(q1_done.desc.contains("Thịt tươi (3/3)"));

        // After Võ Sư deducts 3 meat and sets Uworld1000 = 40: must point back to Long Ngũ, NOT 3 Thịt tươi again
        stats.tasks.insert(1065, 0);
        stats.tasks.insert(1000, 40);
        let e40 = idx.build_entries(53, &stats);
        let q40 = e40.iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert_eq!(q40.status, "ready");
        assert!(q40.location.contains("Long Ngũ"));
        assert!(q40.desc.contains("Long Ngũ") && !q40.desc.contains("Thịt tươi"));

        // Uworld1000 = 60: locked at level 2, ready at level 3
        stats.tasks.insert(1000, 60);
        stats.level = 2;
        let e60_low = idx.build_entries(53, &stats);
        assert_eq!(
            e60_low.iter().find(|e| e.title.contains("Long Ngũ")).unwrap().status,
            "locked"
        );
        stats.level = 3;
        let e60_ok = idx.build_entries(53, &stats);
        let q60_ok = e60_ok.iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert_eq!(q60_ok.status, "ready");
        assert!(q60_ok.desc.contains("350 EXP"));

        // Merchants: 80 -> Chủ Dược Điếm, 100 -> Thợ Rèn, 120 -> Chủ Tiệm Tạp Hóa, 140 -> Long Ngũ
        stats.tasks.insert(1000, 80);
        assert!(idx.build_entries(53, &stats).iter().any(|e| e.title.contains("Chủ Dược Điếm")));
        stats.tasks.insert(1000, 100);
        assert!(idx.build_entries(53, &stats).iter().any(|e| e.title.contains("Thợ Rèn")));
        stats.tasks.insert(1000, 120);
        assert!(idx.build_entries(53, &stats).iter().any(|e| e.title.contains("Tạp Hóa")));
        stats.tasks.insert(1000, 140);
        let q140 = idx.build_entries(53, &stats).into_iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert!(q140.desc.contains("Long Ngũ"));

        // 180 -> 5 Thịt tươi at Võ Sư, 200 -> return to Long Ngũ
        stats.tasks.insert(1000, 180);
        assert!(idx.build_entries(53, &stats).iter().any(|e| e.desc.contains("Thịt tươi (0/5)")));
        stats.tasks.insert(1000, 200);
        let q200 = idx.build_entries(53, &stats).into_iter().find(|e| e.title.contains("Long Ngũ")).unwrap();
        assert!(q200.location.contains("Long Ngũ") && !q200.desc.contains("Thịt tươi"));

        // Reward milestone Uworld1001 = 50
        stats.tasks.insert(1000, 1000);
        stats.tasks.insert(1001, 50);
        let e_prize = idx.build_entries(53, &stats);
        let qp = e_prize.iter().find(|e| e.title.contains("Thưởng Hoàng Kim")).unwrap();
        assert_eq!(qp.status, "ready");
        assert!(qp.desc.contains("184"));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudu_lv10_guide_advances_after_spiders_86_and_arsenic_220() {
        let Some(root) = DataRoot::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server")).ok() else {
            return;
        };
        let tables = crate::player::PlayerTables::load(&root);
        let slots = crate::world::load_worlds(&root);
        let mut maps = Vec::new();
        for wid in [183i32, 186, 174, 195] {
            if let Some(slot) = slots.iter().find(|s| s.id == wid) {
                if let Some(m) = crate::region::load_map(&root, slot) {
                    maps.push(m);
                }
            }
        }
        let idx = QuestGuideIndex::build(&root, &maps, &[], &HashMap::new());
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 10;
        stats.faction = "wudu".into();
        stats.tasks.insert(10, 10 * 256 + 10);

        // 10 spiders collected, no arsenic (EventItem 220) yet -> guides to Long Tuyền Thôn pharmacy
        stats.event_items.insert("86".into(), 10);
        let q_buy = idx
            .build_entries(174, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 10"))
            .expect("wudu Lv.10 entry");
        assert!(
            q_buy.desc.contains("Tín thạch") && q_buy.location.contains("Long Tuyền"),
            "expected pharmacy target before buying EventItem 220, got: {} | {}",
            q_buy.location,
            q_buy.desc
        );

        // After buying 10 bao Tín thạch (EventItem 220) -> switches target back to Tang Châu (Mặc Thù Trại)
        stats.event_items.insert("220".into(), 1);
        let q_return = idx
            .build_entries(174, &stats)
            .into_iter()
            .find(|e| e.title.contains("cấp 10"))
            .expect("wudu Lv.10 return entry");
        assert!(
            q_return.desc.contains("Quay về gặp") && q_return.location.contains("Mặc Thù Trại"),
            "expected return to Tang Châu after EventItem 220, got: {} | {}",
            q_return.location,
            q_return.desc
        );
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn uworld1000_city_steps_route_by_faction_camp() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let slots = load_worlds(&root);
        let mut maps: Vec<LoadedMap> = slots
            .iter()
            .filter(|s| matches!(s.id, 1 | 37 | 53 | 176))
            .filter_map(|s| load_map(&root, s))
            .collect();
        crate::map_spawns::populate_missing_spawns(&mut maps);
        let npcs = build_npcs(&root, &maps, &NpcTemplateTable::default());
        let idx = QuestGuideIndex::build(&root, &maps, &npcs, &HashMap::new());

        for (faction, expected_npc, expected_coords, expected_wlm, expected_smith) in [
            ("shaolin", "Ngạo Vân Tông", "(198, 206)", "Võ Lâm Minh Truyền Nhân", "(202, 199)"),
            ("tianwang", "Liễu Nam Vân", "(171, 190)", "Võ Lâm Minh Truyền Nhân", "(210, 201)"),
            ("wudu", "Thác Bạt Hoài Xuyên", "(209, 190)", "Võ Lâm Minh Truyền Nhân", "(214, 193)"),
        ] {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.level = 20;
            stats.faction = faction.into();

            // 300, 320, 420, 440 -> camp-specific NPC + coordinates
            for step in [300, 320, 420, 440] {
                stats.tasks.insert(1000, step);
                let q = idx
                    .build_entries(53, &stats)
                    .into_iter()
                    .find(|e| e.title.starts_with("Sơ nhập Long Ngũ"))
                    .expect("Uworld1000 entry");
                assert!(
                    q.location.contains(expected_npc) && q.location.contains(expected_coords),
                    "faction={faction} step={step}: expected {expected_npc} {expected_coords}, got {}",
                    q.location
                );
                assert!(
                    q.desc.contains(expected_npc),
                    "faction={faction} step={step}: desc missing {expected_npc}: {}",
                    q.desc
                );
            }

            // 340 -> Võ Lâm Minh Truyền Nhân
            stats.tasks.insert(1000, 340);
            let q340 = idx
                .build_entries(53, &stats)
                .into_iter()
                .find(|e| e.title.starts_with("Sơ nhập Long Ngũ"))
                .expect("Uworld1000=340 entry");
            assert!(
                q340.location.contains(expected_wlm),
                "faction={faction} step=340: got {}",
                q340.location
            );

            // 360 -> Chủ Tiền Trang Lâm An (180, 191)
            stats.tasks.insert(1000, 360);
            let q360 = idx
                .build_entries(53, &stats)
                .into_iter()
                .find(|e| e.title.starts_with("Sơ nhập Long Ngũ"))
                .expect("Uworld1000=360 entry");
            assert!(
                q360.location.contains("Chủ Tiền Trang") && q360.location.contains("(180, 191)"),
                "faction={faction} step=360: got {}",
                q360.location
            );

            // 380 / 400 -> Thợ Rèn thành thị theo phe
            for step in [380, 400] {
                stats.tasks.insert(1000, step);
                let q = idx
                    .build_entries(53, &stats)
                    .into_iter()
                    .find(|e| e.title.starts_with("Sơ nhập Long Ngũ"))
                    .expect("Uworld1000 smith entry");
                assert!(
                    q.location.contains("Thợ Rèn") && q.location.contains(expected_smith),
                    "faction={faction} step={step}: expected smith {expected_smith}, got {}",
                    q.location
                );
            }
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn uworld1003_xiepai_main_quest_guide_tracks_all_steps_with_coords() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let slots = load_worlds(&root);
        let mut maps: Vec<LoadedMap> = slots
            .iter()
            .filter(|s| matches!(s.id, 37 | 53 | 80 | 100 | 121 | 174 | 176 | 183 | 186 | 195))
            .filter_map(|s| load_map(&root, s))
            .collect();
        crate::map_spawns::populate_missing_spawns(&mut maps);
        let npcs = build_npcs(&root, &maps, &NpcTemplateTable::default());
        let idx = QuestGuideIndex::build(&root, &maps, &npcs, &HashMap::new());

        let mut stats = CharacterStats::new_wood(&tables);
        stats.faction = "wudu".into();
        stats.tasks.insert(1000, 1000);

        // Step 10 (Lv 20): Vân Nhi at Chu Tiên Trấn (215, 198)
        stats.level = 20;
        stats.tasks.insert(1003, 10);
        let q10 = idx
            .build_entries(37, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=10 entry");
        assert!(q10.location.contains("Vân Nhi") && q10.location.contains("(215, 198)"), "got {}", q10.location);

        // Step 20: Thái Công Công at Lâm An (203, 200)
        stats.tasks.insert(1003, 20);
        let q20 = idx
            .build_entries(100, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=20 entry");
        assert!(q20.location.contains("Thái Công Công") && q20.location.contains("(203, 200)"), "got {}", q20.location);

        // Step 100 at Lv 20 -> locked (needs Lv 30), at Lv 30 -> ready
        stats.tasks.insert(1003, 100);
        let q100_low = idx
            .build_entries(100, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=100 locked");
        assert_eq!(q100_low.status, "locked");
        stats.level = 30;
        let q100_ok = idx
            .build_entries(100, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=100 ready");
        assert_eq!(q100_ok.status, "ready");
        assert!(q100_ok.location.contains("Tiêu Sư") && q100_ok.location.contains("(199, 194)"), "got {}", q100_ok.location);

        // Step 140 -> Phó Lôi Thư at Long Tuyền Thôn (199, 203)
        stats.tasks.insert(1003, 140);
        let q140 = idx
            .build_entries(100, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=140");
        assert!(q140.location.contains("Phó Lôi Thư") && q140.location.contains("(199, 203)"), "got {}", q140.location);

        // Step 330 -> Lục Phi at Nhạn Đãng Sơn (74, 191)
        stats.level = 50;
        stats.tasks.insert(1003, 330);
        let q330 = idx
            .build_entries(37, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=330");
        assert!(q330.location.contains("Lục Phi") && q330.location.contains("(74, 191)"), "got {}", q330.location);

        // Step 400 -> Đoan Mộc Thanh at Long Môn Trấn (252, 280)
        stats.level = 60;
        stats.tasks.insert(1003, 400);
        let q400 = idx
            .build_entries(37, &stats)
            .into_iter()
            .find(|e| e.title.starts_with("Hoàng Kim Tà phái"))
            .expect("Uworld1003=400");
        assert!(q400.location.contains("Đoan Mộc Thanh") && q400.location.contains("(252, 280)"), "got {}", q400.location);

        // Step 430 -> handed off to the Hoàng Kim reward entry (no duplicate)
        stats.tasks.insert(1003, 430);
        let entries430 = idx.build_entries(53, &stats);
        assert!(entries430.iter().all(|e| !e.title.starts_with("Hoàng Kim Tà phái")));
        assert!(entries430.iter().any(|e| e.title.contains("Thưởng Hoàng Kim")));
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn quest_guide_uses_vietnamese_city_names_from_maplist() {
        let root = DataRoot::open("../../data/server").unwrap();
        let names = load_maplist_names(&root);
        for (wid, expected) in [
            (1, "Phượng Tường"),
            (11, "Thành Đô"),
            (37, "Biện Kinh"),
            (78, "Tương Dương"),
            (80, "Dương Châu"),
            (162, "Đại Lý"),
            (176, "Lâm An"),
        ] {
            assert_eq!(names.get(&wid).map(|s| s.as_str()), Some(expected), "world {wid}");
        }
        assert_eq!(vietnamese_world_name(37, r"中原北区\汴京\汴京", &names), "Biện Kinh");
    }

    /// `None` on a machine without the scripts of the Đại Lý maps, which are not in git.
    fn cuiyan_index(world_ids: &[i32]) -> Option<(DataRoot, PlayerTables, QuestGuideIndex)> {
        build_index_for_worlds(world_ids)
            .filter(|(root, ..)| root.exists(r"\script\西南南区\点苍山\土匪迷宫\npc\战斗_cyl30_土匪.lua"))
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn cuiyan_guide_gives_the_next_target_of_each_step() {
        let worlds: Vec<i32> = [154, 155, 158, 230].into_iter().chain(160..=173).collect();
        let Some((_root, tables, idx)) = cuiyan_index(&worlds) else { return };
        // (tier, step, items, target). Every target must have coordinates.
        let steps: &[(i32, i32, &[(&str, i32)], &str)] = &[
            (10, 10, &[], "Hồng Hồ"),
            (10, 10, &[("0", 1)], "Doãn Hàm Yên"),
            (20, 10, &[], "Hoa Đại Mạn Đà La"),
            (20, 20, &[("1", 9)], "Hoa Đại Mạn Đà La"),
            (20, 20, &[("1", 10)], "Yên Hiểu"),
            (30, 10, &[], "Đoàn Hoa Nông"),
            (30, 20, &[], "Thổ Phỉ"),
            (30, 30, &[], "Đoàn Hoa Nông"),
            (30, 40, &[], "Thuyền Gia"),
            (30, 40, &[("2", 1)], "Bích Thường Phụng Điệp"),
            (30, 40, &[("2", 1), ("3", 1)], "Giun đất đỏ"),
            (30, 40, &[("2", 1), ("3", 1), ("4", 1)], "Hà Mộ Tuyết"),
            (40, 10, &[], "Tay chân Ác Bá"),
            (40, 20, &[], "Bảo tiêu Ác Bá"),
            (40, 20, &[("197", 1)], "Hộ viện Ác Bá"),
            (40, 20, &[("197", 1), ("196", 1)], "Tay chân Ác Bá"),
            (40, 20, &[("197", 1), ("196", 1), ("198", 1)], "Cơ quan"),
            (40, 30, &[], "Yên Hiểu"),
            (50, 10, &[], "Hư Viên Phương Trượng"),
            (50, 32, &[], "Đạo Bảo Tặc"),
            (50, 39, &[("5", 1)], "Hư Viên Phương Trượng"),
            (50, 50, &[], "Doãn Hàm Yên"),
            (60, 10, &[], "Thảo Khấu"),
            (60, 10, &[("237", 1)], "Vô Danh Lão Nhân"),
            (60, 20, &[], "Xuân Hương Bà Bà"),
            (60, 30, &[], "Doãn Hàm Yên"),
        ];
        for &(tier, step, items, target) in steps {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.level = tier;
            stats.faction = "cuiyan".into();
            stats.tasks.insert(6, tier * 256 + step);
            for &(id, n) in items {
                stats.event_items.insert(id.into(), n);
            }
            let entries = idx.build_entries(154, &stats);
            let q = entries
                .iter()
                .find(|e| e.title.contains(&format!("cấp {tier}")))
                .unwrap_or_else(|| panic!("no entry for {tier}+{step}"));
            println!("{tier}+{step} {items:?}: {} | {}", q.location, q.desc);
            assert_eq!(q.status, "active");
            assert!(q.location.contains(target), "{tier}+{step}: {}", q.location);
            assert!(q.location.contains('('), "{tier}+{step} has no coordinates: {}", q.location);
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn cuiyan_guide_names_each_tower_floor_and_the_graduation_level() {
        let worlds: Vec<i32> = [154].into_iter().chain(160..=166).collect();
        let Some((_root, tables, idx)) = cuiyan_index(&worlds) else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 50;
        stats.faction = "cuiyan".into();
        let mut seen = Vec::new();
        for bits in [0, 1, 3, 4, 6] {
            stats.tasks.insert(6, 50 * 256 + 32 + bits);
            let entries = idx.build_entries(154, &stats);
            seen.push(entries.iter().find(|e| e.title.contains("cấp 50")).unwrap().location.clone());
        }
        println!("{seen:#?}");
        assert_ne!(seen[0], seen[1]);
        assert_ne!(seen[1], seen[2]);
        assert_eq!(seen[0], seen[3]);
        assert_eq!(seen[0], seen[4]);

        // Xuân Hương Bà Bà gives the graduation quest from level 50.
        stats.tasks.insert(6, 60 * 256);
        for (level, status) in [(49, "locked"), (50, "ready")] {
            stats.level = level;
            let entries = idx.build_entries(154, &stats);
            let q = entries.iter().find(|e| e.title.contains("cấp 60")).unwrap();
            assert_eq!(q.status, status);
            assert!(q.location.contains("Xuân Hương Bà Bà"), "{}", q.location);
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn cuiyan_guide_covers_registration_return_and_level_90() {
        let Some((_root, tables, idx)) = cuiyan_index(&[154, 161, 162, 230]) else { return };
        let find = |stats: &CharacterStats, title: &str| {
            idx.build_entries(154, stats).into_iter().find(|e| e.title.contains(title))
        };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 10;
        assert!(find(&stats, "Thúy Yên").is_none(), "other players must not see it");
        stats.tasks.insert(36, 10 << 8);
        assert!(find(&stats, "Ký danh").unwrap().desc.contains("Tình Hoa (0/1)"));
        stats.event_items.insert("106".into(), 2);
        assert!(find(&stats, "Ký danh").unwrap().desc.contains("Giao Tình Hoa"));

        stats.tasks.insert(36, 127 << 8);
        stats.tasks.insert(6, 70 * 256);
        stats.level = 60;
        stats.camp = 4;
        assert_eq!(find(&stats, "Trùng phản").unwrap().status, "ready");
        assert!(find(&stats, "cấp 90").is_none());

        stats.level = 90;
        assert_eq!(find(&stats, "cấp 90").unwrap().status, "locked");
        stats.add_repute(240);
        assert_eq!(find(&stats, "cấp 90").unwrap().status, "ready");
        stats.faction = "cuiyan".into();
        assert_eq!(find(&stats, "cấp 90").unwrap().status, "locked");
        stats.faction = String::new();
        stats.tasks.insert(126, 10);
        assert!(find(&stats, "cấp 90").unwrap().desc.contains("Mất thư"));
        stats.event_items.insert("391".into(), 1);
        for (step, name) in [
            (10, "Lệ Thu Thủy"), (20, "Doãn Hàm Yên"), (30, "Lệ Thu Thủy"), (40, "Đoàn Tư Thành"),
            (45, "Đoàn Tư Thành"), (50, "Đoàn Tư Thành"), (60, "Lệ Thu Thủy"), (70, "Đoàn Tư Thành"),
            (80, "Doãn Hàm Yên"),
        ] {
            stats.tasks.insert(126, step);
            let q = find(&stats, "cấp 90").unwrap_or_else(|| panic!("no entry at {step}"));
            assert_eq!(q.status, "active");
            assert!(q.location.contains(name) && q.location.contains('('), "{step}: {}", q.location);
        }
        stats.tasks.insert(126, 255);
        assert!(find(&stats, "cấp 90").is_none());
    }

    const WUDANG_WORLDS: [i32; 14] = [41, 42, 78, 79, 81, 82, 83, 84, 85, 86, 87, 90, 91, 232];

    /// `None` on a machine without the data of `scripts/sync_vo_dang.py`.
    fn wudang_index() -> Option<(DataRoot, PlayerTables, QuestGuideIndex)> {
        build_index_for_worlds(&WUDANG_WORLDS)
            .filter(|(root, ..)| root.exists(r"\script\中原南区\伏牛山\周云泉居所\npc\战斗_雷决.lua"))
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudang_guide_gives_the_next_target_of_each_step() {
        let Some((_root, tables, idx)) = wudang_index() else { return };
        // (tier, step, items, task 17, target). Every target must have coordinates.
        let steps: &[(i32, i32, &[(&str, i32)], i32, &str)] = &[
            (10, 20, &[], 0, "Diệp Tiếp Mỹ"),
            (10, 50, &[], 0, "Đạo Nhất"),
            (20, 20, &[], 0, "Sói đỏ"),
            (20, 20, &[("66", 1)], 0, "Diêu Thạch Môn"),
            (20, 40, &[], 0, "Diêu Thạch Môn"),
            (20, 40, &[("66", 1)], 0, "Chủ Tạp hóa"),
            (20, 50, &[], 0, "Sói hoang"),
            (20, 50, &[("67", 1)], 0, "Chủ Tạp hóa"),
            (20, 80, &[], 0, "Chủ Tạp hóa"),
            (20, 80, &[("68", 1)], 0, "Diêu Thạch Môn"),
            (30, 20, &[("133", 4)], 0, "Họa Mi thảo"),
            (30, 20, &[("133", 5)], 0, "Từ Đại Nhạc"),
            (30, 50, &[], 0, "Từ Đại Nhạc"),
            (40, 20, &[], 0, "Chu Vân Tuyền"),
            (40, 20, &[("163", 1)], 0, "Bạch Ngọc Hổ"),
            (40, 40, &[("163", 1)], 0, "Nhuận Nương"),
            (40, 60, &[], 0, "Quái Kê Quán động"),
            (40, 60, &[("164", 1)], 0, "Chu Vân Tuyền"),
            (40, 80, &[], 0, "Chu Vân Tuyền"),
            (40, 80, &[("164", 1)], 0, "Đạo Nhất"),
            (50, 20, &[], 0, "Thiết Các"),
            (50, 50, &[], 0, "Đặng gia tẩu"),
            (50, 80, &[], 0, "Đơn Tư Nam"),
            (60, 20, &[], 0, "Bảo rương 1"),
            (60, 20, &[], 2, "Chủ Dược điếm"),
            (60, 20, &[], 5, "Đương Quy"),
            (60, 20, &[("107", 1), ("134", 2), ("135", 1), ("136", 1)], 5, "Chu Sa"),
            (60, 20, &[("107", 1), ("134", 1), ("135", 1), ("136", 1), ("137", 1)], 5, "Chủ Dược điếm"),
            (60, 20, &[], 8, "Bảo rương 1"),
            (60, 20, &[], 10, "Bảo rương 1"),
            (60, 20, &[("69", 1)], 10, "Bảo rương 2"),
            (60, 20, &[("69", 1)], 10 + (2 << 8), "Thợ rèn"),
            (60, 20, &[("69", 1)], 10 + (5 << 8), "Từ Thiết Khoáng"),
            (60, 20, &[("69", 1), ("138", 1), ("118", 1), ("121", 1)], 10 + (5 << 8), "Thợ rèn"),
            (60, 20, &[("69", 1)], 10 + (8 << 8), "Bảo rương 2"),
            (60, 20, &[("69", 1), ("70", 1)], 10 + (10 << 8), "Bảo rương 3"),
            (60, 20, &[("69", 1), ("70", 1)], 10 + (10 << 8) + (2 << 16), "Tướng giữ thành"),
            (60, 20, &[("69", 1), ("70", 1)], 10 + (10 << 8) + (5 << 16), "Bảo rương 3"),
            (60, 20, &[("69", 1), ("70", 1), ("71", 1)], 10 + (10 << 8) + (10 << 16), "Đạo Nhất"),
        ];
        for &(tier, step, items, task17, target) in steps {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.level = tier;
            stats.faction = "wudang".into();
            stats.tasks.insert(5, tier * 256 + step);
            stats.tasks.insert(17, task17);
            for &(id, n) in items {
                stats.event_items.insert(id.into(), n);
            }
            let entries = idx.build_entries(81, &stats);
            let q = entries
                .iter()
                .find(|e| e.title.contains(&format!("cấp {tier}")))
                .unwrap_or_else(|| panic!("no entry for {tier}+{step}"));
            println!("{tier}+{step} {items:?} {task17}: {} | {}", q.location, q.desc);
            assert_eq!(q.status, "active");
            assert!(q.location.contains(target), "{tier}+{step} {task17}: {}", q.location);
            assert!(q.location.contains('('), "{tier}+{step} has no coordinates: {}", q.location);
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudang_guide_names_the_giver_of_each_quest_and_the_next_tiger() {
        let Some((_root, tables, idx)) = wudang_index() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        stats.faction = "wudang".into();
        for (tier, giver) in [
            (10, "Đạo Nhất"), (20, "Diêu Thạch Môn"), (30, "Từ Đại Nhạc"), (40, "Chu Vân Tuyền"), (50, "Đơn Tư Nam"),
            (60, "Đạo Nhất"),
        ] {
            stats.tasks.insert(5, tier * 256);
            // `wdnpc02.lua` gives the graduation quest from level 50.
            for (level, status) in [(tier.min(50) - 1, "locked"), (tier.min(50), "ready")] {
                stats.level = level;
                let entries = idx.build_entries(81, &stats);
                let q = entries.iter().find(|e| e.title.contains(&format!("cấp {tier}"))).unwrap();
                assert_eq!(q.status, status, "{tier} at {level}");
                assert!(q.location.contains(giver), "{tier}: {}", q.location);
            }
        }

        stats.tasks.insert(5, 40 * 256 + 20);
        stats.event_items.insert("163".into(), 1);
        let mut seen = std::collections::HashSet::new();
        for (bits, count) in [(0, 0), (1, 1), (3, 2), (7, 3), (15, 4)] {
            stats.task_temps.insert(16, bits);
            let entries = idx.build_entries(81, &stats);
            let q = entries.iter().find(|e| e.title.contains("cấp 40")).unwrap();
            assert!(q.desc.contains(&format!("({count}/5)")), "{}", q.desc);
            seen.insert(q.location.clone());
        }
        assert_eq!(seen.len(), 5, "each tiger has its own place: {seen:?}");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn wudang_guide_covers_registration_return_and_level_90() {
        let Some((_root, tables, idx)) = wudang_index() else { return };
        let find_in = |world: i32, stats: &CharacterStats, title: &str| {
            idx.build_entries(world, stats).into_iter().find(|e| e.title.contains(title))
        };
        let find = |stats: &CharacterStats, title: &str| find_in(81, stats, title);
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 10;
        assert!(find(&stats, "Ký danh đệ tử Võ Đang").is_none());
        stats.tasks.insert(31, 5);
        assert!(find(&stats, "Ký danh đệ tử Võ Đang").unwrap().desc.contains("(0/1)"));
        stats.event_items.insert("65".into(), 1);
        assert!(find(&stats, "Ký danh đệ tử Võ Đang").unwrap().location.contains("Thanh Phong"));

        stats.tasks.insert(31, 127);
        stats.tasks.insert(5, 70 * 256);
        stats.level = 60;
        stats.camp = 4;
        assert_eq!(find(&stats, "Trùng phản Võ Đang").unwrap().status, "ready");
        assert!(find(&stats, "Võ Đang cấp 90").is_none());

        stats.level = 90;
        assert_eq!(find(&stats, "Võ Đang cấp 90").unwrap().status, "locked");
        stats.add_repute(240);
        assert_eq!(find(&stats, "Võ Đang cấp 90").unwrap().status, "ready");
        stats.faction = "wudang".into();
        assert_eq!(find(&stats, "Võ Đang cấp 90").unwrap().status, "locked");
        stats.faction = String::new();
        for (step, name) in [
            (10, "Chu Vân Tuyền"), (20, "Lý Thiên Mục"), (30, "Chu Vân Tuyền"), (40, "Lý Thiên Mục"),
            (50, "cửa vào"), (55, "cửa vào"), (60, "Lý Thiên Mục"),
        ] {
            stats.tasks.insert(129, step);
            let q = find(&stats, "Võ Đang cấp 90").unwrap_or_else(|| panic!("no entry at {step}"));
            println!("{step}: {} | {}", q.location, q.desc);
            assert_eq!(q.status, "active");
            assert!(q.location.contains(name) && q.location.contains('('), "{step}: {}", q.location);
        }
        stats.tasks.insert(129, 55);
        assert!(find_in(232, &stats, "Võ Đang cấp 90").unwrap().location.contains("Lôi Quyết"));
        stats.tasks.insert(129, 255);
        assert!(find(&stats, "Võ Đang cấp 90").is_none());
    }
}
