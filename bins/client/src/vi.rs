//! Vietnamese localization (Võ Lâm Truyền Kỳ) for client-displayed game data:
//! map names, skills, NPCs, equipment/items, NPC dialogs, options, and system messages.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::dialog_ui::strip_jx_tags;

#[derive(Default)]
struct ViDict {
    skills: HashMap<String, String>,
    npcs: HashMap<String, String>,
    items: HashMap<String, String>,
    maps: HashMap<String, String>,
}

static VI_DICT: OnceLock<ViDict> = OnceLock::new();

/// Load the comprehensive official VLTK 1 Vietnamese dictionary (`settings/vi_dict.tsv`)
/// extracted from `vltk_core.pak` (TCVN3 -> UTF-8) covering all skills, NPCs, items, and maps.
pub fn load_dict(files: &crate::files::Files) {
    let Some(path) = files.find(r"\settings\vi_dict.tsv") else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let mut dict = ViDict::default();
    for line in text.lines() {
        let mut cols = line.splitn(3, '\t');
        let (Some(kind), Some(cn), Some(vn)) = (cols.next(), cols.next(), cols.next()) else {
            continue;
        };
        let cn = cn.trim();
        let vn = vn.trim();
        if cn.is_empty() || vn.is_empty() {
            continue;
        }
        match kind {
            "skill" => { dict.skills.insert(cn.to_string(), vn.to_string()); }
            "npc" => { dict.npcs.insert(cn.to_string(), vn.to_string()); }
            "item" => { dict.items.insert(cn.to_string(), vn.to_string()); }
            "map" => { dict.maps.insert(cn.to_string(), vn.to_string()); }
            _ => {}
        }
    }
    bevy::log::info!(
        "vi_dict loaded: {} skills, {} npcs, {} items, {} maps",
        dict.skills.len(),
        dict.npcs.len(),
        dict.items.len(),
        dict.maps.len()
    );
    let _ = VI_DICT.set(dict);
}

fn dict() -> Option<&'static ViDict> {
    VI_DICT.get()
}

pub fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{3400}'..='\u{9FFF}').contains(&c))
}

pub fn map_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "Giang Hồ".to_string();
    }
    let key = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    let translated = match key {
        // Thành thị & Tân thủ thôn
        "巴陵县" => "Ba Lăng Huyện",
        "南岳镇" => "Nam Nhạc Trấn",
        "桃花源" => "Đào Hoa Nguyên",
        "稻香村" => "Đạo Hương Thôn",
        "江津村" => "Giang Tân Thôn",
        "朱仙镇" => "Chu Tiên Trấn",
        "永乐镇" => "Vĩnh Lạc Trấn",
        "扬州" => "Dương Châu",
        "襄阳" => "Tương Dương",
        "凤翔" => "Phượng Tường",
        "成都" => "Thành Đô",
        "汴京" => "Biện Kinh",
        "新手客栈" => "Khách Điếm Tân Thủ",
        "江津新手洞" | "江津村无名洞" => "Vô Danh Động (Giang Tân)",
        "巴陵新手洞" | "巴陵县清溪洞" => "Thanh Khê Động (Ba Lăng)",
        "宋金战场" => "Chiến Trường Tống Kim",

        // Môn phái
        "少林派" => "Thiếu Lâm Phái",
        "藏经阁" => "Tàng Kinh Các",
        "天王帮" => "Thiên Vương Bang",
        "前殿" => "Tiền Điện",
        "天王大殿" => "Thiên Vương Đại Điện",
        "寝宫" => "Tẩm Cung",
        "帮众家1" => "Nhà Bang Chúng 1",
        "帮众家2" => "Nhà Bang Chúng 2",
        "天王岛山洞" => "Sơn Động Thiên Vương Đảo",
        "洞庭湖底山洞1" | "洞庭湖底山洞第一层" => "Động Đáy Hồ Động Đình Tầng 1",
        "洞庭湖底山洞2" | "洞庭湖底山洞第二层" => "Động Đáy Hồ Động Đình Tầng 2",
        "青螺岛" => "Thanh Loa Đảo",
        "青螺岛山洞" => "Sơn Động Thanh Loa Đảo",
        "唐门" => "Đường Môn",
        "竹丝洞一层" => "Trúc Ti Động Tầng 1",
        "竹丝洞二层" => "Trúc Ti Động Tầng 2",
        "竹丝洞三层" => "Trúc Ti Động Tầng 3",
        "暗器房" => "Ám Khí Phòng",
        "火器房" => "Hỏa Khí Phòng",
        "武功房" => "Võ Công Phòng",
        "医药房" => "Y Dược Phòng",
        "会客大厅" => "Hội Khách Đại Sảnh",
        "议事大厅" => "Nghị Sự Đại Sảnh",
        "正房" => "Chính Phòng",
        "祭祖厅" => "Tế Tổ Sảnh",
        "五毒教" => "Ngũ Độc Giáo",
        "峨嵋派" => "Nga Mi Phái",
        "猛虎洞穴迷宫" => "Mê Cung Mãnh Hổ Động",
        "讲经堂" => "Giảng Kinh Đường",
        "正殿" => "Chính Điện",
        "左偏殿" => "Tả Thiên Điện",
        "翠烟门" => "Thúy Yên Môn",
        "丐帮" => "Cái Bang",
        "天忍教" | "天忍教室外" => "Thiên Nhẫn Giáo",
        "天忍教室内1" | "天忍教室内第一层" => "Thiên Nhẫn Giáo Nội Tầng 1",
        "天忍教室内左2" | "天忍教室内第二层左室" => "Thiên Nhẫn Giáo Tầng 2 Tả Thất",
        "天忍教室内右2" | "天忍教室内第二层右室" => "Thiên Nhẫn Giáo Tầng 2 Hữu Thất",
        "天忍教室内3" | "天忍教室内第三层" => "Thiên Nhẫn Giáo Nội Tầng 3",
        "七杀洞迷宫" => "Mê Cung Thất Sát Động",
        "天忍教圣洞1" | "天忍教圣洞第一层" => "Thiên Nhẫn Thánh Động Tầng 1",
        "天忍教圣洞2" | "天忍教圣洞第二层" => "Thiên Nhẫn Thánh Động Tầng 2",
        "天忍教圣洞二层密室" => "Mật Thất Thánh Động Tầng 2",
        "武当派" => "Võ Đang Phái",
        "井底迷宫" => "Mê Cung Đáy Giếng",
        "火狼洞迷宫" => "Mê Cung Hỏa Lang Động",
        "紫霄大殿" => "Tử Tiêu Đại Điện",
        "十方殿" => "Thập Phương Điện",
        "父母殿" => "Phụ Mẫu Điện",
        "龙虎殿" => "Long Hổ Điện",
        "雅室1" => "Nhã Thất 1",
        "雅室2" => "Nhã Thất 2",
        "昆仑派" => "Côn Lôn Phái",
        "衡山派" => "Hành Sơn Phái",
        "衡山大厅" => "Hành Sơn Đại Sảnh",
        "独孤剑卧室" => "Phòng Ngủ Độc Cô Kiếm",

        // Khu luyện công & Mê cung
        "华山" => "Hoa Sơn",
        "剑阁西北" => "Kiếm Các Tây Bắc",
        "金光洞迷宫" => "Mê Cung Kim Quang Động",
        "经皇洞迷宫" => "Mê Cung Kinh Hoàng Động",
        "锁云洞迷宫" => "Mê Cung Tỏa Vân Động",
        "秦陵" => "Tần Lăng",
        "秦始皇陵地下一层" | "秦始皇陵地下" => "Tần Thủy Hoàng Lăng Tầng 1",
        "长江源头" => "Trường Giang Nguyên Đầu",
        "雁石洞迷宫" => "Mê Cung Nhạn Thạch Động",
        "成都信相寺后院地道迷宫" => "Địa Đạo Tín Tướng Tự",
        "剑阁西南" => "Kiếm Các Tây Nam",
        "青城山" => "Thanh Thành Sơn",
        "白云洞迷宫" => "Mê Cung Bạch Vân Động",
        "神仙洞迷宫" => "Mê Cung Thần Tiên Động",
        "响水洞迷宫" => "Mê Cung Hưởng Thủy Động",
        "铁塔迷宫1" | "铁塔迷宫第一层" => "Thiết Tháp Mê Cung Tầng 1",
        "铁塔迷宫2" | "铁塔迷宫第二层" => "Thiết Tháp Mê Cung Tầng 2",
        "铁塔迷宫3" | "铁塔迷宫第三层" => "Thiết Tháp Mê Cung Tầng 3",
        "伏牛山西" => "Phục Ngưu Sơn Tây",
        "伏牛山东" => "Phục Ngưu Sơn Đông",
        "天心洞迷宫" => "Mê Cung Thiên Tâm Động",
        "鸡冠洞迷宫" => "Mê Cung Kê Quan Động",
        "剑阁中原" => "Kiếm Các Trung Nguyên",
        "武陵山" => "Vũ Lăng Sơn",
        "白水洞迷宫" => "Mê Cung Bạch Thủy Động",
        "大酋洞迷宫" => "Mê Cung Đại Tù Động",
        "伏流洞迷宫" => "Mê Cung Phục Lưu Động",
        "神农架" => "Thần Nông Giá",
        "苗岭" => "Miêu Lĩnh",
        "蚩尤洞迷宫" => "Mê Cung Xi Vưu Động",
        "山宝洞迷宫" => "Mê Cung Sơn Bảo Động",
        "燕子洞迷宫" => "Mê Cung Yến Tử Động",
        "襄阳城衙门秘道" => "Mật Đạo Nha Môn Tương Dương",
        "蜀冈山" => "Thục Cương Sơn",
        "荐菊洞密宫" => "Mật Cung Tiến Cúc Động",
        "灵谷洞密宫" => "Mật Cung Linh Cốc Động",
        "黄河源头" => "Hoàng Hà Nguyên Đầu",
        "冰穴迷宫" => "Băng Huyệt Mê Cung",
        "见性峰山洞" => "Kiến Tính Phong Sơn Động",
        "快活林迷宫" => "Khoái Hoạt Lâm Mê Cung",
        "药王谷" => "Dược Vương Cốc",
        "药王洞一层" => "Dược Vương Động Tầng 1",
        "雪豹洞一层" => "Tuyết Báo Động Tầng 1",
        "千寻塔一层" => "Thiên Tầm Tháp Tầng 1",
        "点苍山" => "Điểm Thương Sơn",
        "罗霄山" => "La Tiêu Sơn",
        "武夷山" => "Vũ Di Sơn",
        "雁荡山" => "Nhạn Đãng Sơn",
        "清溪洞迷宫" => "Thanh Khê Động",
        "武陵洞迷宫" => "Vũ Lăng Động",
        "古阳洞迷宫" => "Cổ Dương Động",
        "冰河洞迷宫" => "Băng Hà Động",
        "芙蓉洞迷宫" => "Phù Dung Động",
        "无名洞迷宫" => "Vô Danh Động",
        "飞天洞迷宫" => "Phi Thiên Động",
        "阳中洞迷宫" => "Dương Trung Động",
        "秦始皇陵地下二层" => "Tần Thủy Hoàng Lăng Tầng 2",
        "秦始皇陵地下三层" => "Tần Thủy Hoàng Lăng Tầng 3",
        "沙漠地表" => "Sa Mạc Địa Biểu",
        "沙漠山洞1" => "Sa Mạc Sơn Động 1",
        "沙漠山洞2" => "Sa Mạc Sơn Động 2",
        "沙漠山洞3" => "Sa Mạc Sơn Động 3",
        "临渝关" => "Lâm Du Quan",
        "长白山脚" => "Chân Núi Trường Bạch",
        "长白山南" => "Trường Bạch Sơn Nam",
        "长白山北麓" => "Trường Bạch Sơn Bắc",
        "风陵渡" => "Bến Thuyền Phong Lăng Độ",
        "莫高窟" => "Mạc Cao Quật",
        "漠北草原" => "Mạc Bắc Thảo Nguyên",
        _ => {
            if let Some(vn) = dict().and_then(|d| d.maps.get(key)) {
                return vn.clone();
            }
            return key.to_string();
        }
    };
    translated.to_string()
}

pub fn skill_name(id: u16, raw: &str) -> String {
    if let Some(d) = dict() {
        if let Some(vn) = d.skills.get(&format!("id:{id}")).or_else(|| d.skills.get(raw.trim())) {
            return vn.clone();
        }
    }
    let vi = match id {
        1 => "Trường Binh Vật Lý Công Kích",
        2 => "Viễn Trình Vật Lý Công Kích",
        // Thiếu Lâm
        3 => "Thiếu Lâm Kiếm Pháp",
        4 => "Thiếu Lâm Côn Pháp",
        5 => "Thiếu Lâm Thương Pháp",
        6 => "Thiếu Lâm Đao Pháp",
        7 => "Thiếu Lâm Chùy Pháp",
        8 => "Thiếu Lâm Quyền Pháp",
        9 => "Hỗn Nguyên Nhất Khí Công",
        10 => "Kim Cang Phục Ma",
        11 => "Hoành Tảo Lục Hợp",
        12 => "Kim Cang Hộ Thể",
        13 => "Thanh Tâm Phạn Âm",
        14 => "Hành Long Bất Vũ",
        15 => "Bất Động Minh Vương Chú",
        16 => "La Hán Trận",
        17 => "Long Trảo Hổ Trảo",
        18 => "Tuệ Nhãn Chú",
        19 => "Ma Ha Vô Lượng",
        20 => "Sư Tử Hống",
        21 => "Dịch Cân Kinh",
        22 => "Kim Ba",
        // Thiên Vương
        23 => "Thiên Vương Thương Pháp",
        24 => "Thiên Vương Đao Pháp",
        25 => "Thánh Vương Đao Pháp",
        26 => "Thiên Vương Chùy Pháp",
        27 => "Thiên Vương Phủ Pháp",
        28 => "Thánh Vương Phủ Pháp",
        29 => "Trảm Long Quyết",
        30 => "Hồi Phong Lạc Nhạn",
        31 => "Hành Vân Quyết",
        32 => "Vô Tâm Trảm",
        33 => "Tĩnh Tâm Quyết",
        34 => "Kinh Lôi Trảm",
        35 => "Dương Quan Tam Điệp",
        36 => "Thiên Vương Chiến Ý",
        37 => "Phá Phong Trảm",
        38 => "Bàn Cổ Cửu Thức",
        39 => "Triêm Y Thập Bát Điệt",
        40 => "Đoạn Hồn Thích",
        41 => "Huyết Chiến Bát Phương",
        42 => "Kim Chung Tráo",
        // Đường Môn
        43 => "Đường Môn Ám Khí",
        44 => "Đường Môn Đao Pháp",
        45 => "Phích Lịch Đạn",
        46 => "Đao Nhận Cơ Quan",
        47 => "Đoạt Hồn Tiêu",
        48 => "Tâm Nhãn",
        49 => "Địa Diễm Cơ Quan",
        50 => "Truy Tâm Tiễn",
        51 => "Thanh Mộc Công",
        52 => "Ám Lôi Cơ Quan",
        53 => "Đoản Binh Vật Lý Công Kích",
        54 => "Mạn Thiên Hoa Vũ",
        55 => "Thối Độc Thuật",
        56 => "Hàn Sương Cơ Quan",
        57 => "Băng Phách Hàn Quang",
        58 => "Thiên La Địa Võng",
        59 => "Cửu Cung Địa Sát",
        // Ngũ Độc
        60 => "Ngũ Độc Đao Pháp",
        61 => "Ngũ Độc Bổng Pháp",
        62 => "Ngũ Độc Chưởng Pháp",
        63 => "Độc Sa Chưởng",
        64 => "Băng Lam Huyền Tinh",
        65 => "Huyết Thủ Độc Sát",
        66 => "Tạp Nạn Dược Kinh",
        67 => "Lôi Động Cửu Thiên",
        68 => "U Minh Khô Lâu",
        69 => "Vô Hình Cổ",
        70 => "Xích Viêm Thực Thiên",
        71 => "Thiên Cương Địa Sát Thủ",
        72 => "Xuyên Tâm Độc Thích",
        73 => "Vạn Cổ Thực Tâm",
        74 => "Chu Cáp Thanh Minh",
        75 => "Ngũ Độc Kỳ Kinh",
        76 => "Di Hoa Tiếp Ngọc",
        // Nga Mi
        77 => "Nga Mi Kiếm Pháp",
        78 => "Tiếp Dẫn Kiếm Pháp",
        79 => "Nga Mi Chưởng Pháp",
        80 => "Phiêu Tuyết Xuyên Vân",
        81 => "Thu Phong Diệp",
        82 => "Tứ Tượng Đồng Quy",
        83 => "Vọng Nguyệt",
        84 => "Phong Vũ Phiêu Hương",
        85 => "Nhất Diệp Tri Thu",
        86 => "Lưu Thủy",
        87 => "Băng Tâm Quyết",
        88 => "Bất Diệt Bất Tuyệt",
        89 => "Mộng Điệp",
        90 => "Mê Tung Huyễn Ảnh",
        91 => "Phật Quang Phổ Chiếu",
        92 => "Phật Tâm Từ Hựu",
        93 | 94 => "Từ Hàng Phổ Độ",
        // Thúy Yên
        95 => "Thúy Yên Đao Pháp",
        96 => "Thúy Yên Kiếm Pháp",
        97 => "Bích Yên Đao Pháp",
        98 => "Bích Yên Kiếm Pháp",
        99 => "Phong Hoa Tuyết Nguyệt",
        100 => "Hộ Thể Hàn Băng",
        101 => "Trị Liệu Thuật",
        102 => "Phong Quyển Tàn Tuyết",
        103 => "Thiên Lý Băng Phong",
        104 => "Băng Hồn",
        105 => "Vũ Đả Lê Hoa",
        106 => "Băng Tung Vụ Ảnh",
        107 => "Nhiếp Tâm Thuật",
        108 => "Mục Dã Lưu Tinh",
        109 => "Tuyết Ảnh",
        110 => "Ngũ Hành Độn",
        111 | 112 => "Bích Hải Triều Sinh",
        113 => "Phù Vân Tán Tuyết",
        114 => "Băng Cốt Tuyết Tâm",
        // Cái Bang
        115 => "Cái Bang Bổng Pháp",
        116 => "Cái Bang Quyền Pháp",
        117 => "Đầu Thạch Vấn Lộ",
        118 => "Cô Mộc Độn Lôi",
        119 => "Duyên Môn Thác Bát",
        120 => "Bôn Lưu Đáo Hải",
        121 => "Diệu Thủ Không Không",
        122 => "Kiến Nhân Thân Thủ",
        123 => "Khuê Mộc Tinh Chiếu",
        124 => "Đả Cẩu Trận",
        125 => "Thiên Hạ Vô Cẩu",
        126 => "Kim Ô Ánh Tuyết",
        127 => "Hoạt Bất Lưu Thủ",
        128 => "Kháng Long Hữu Hối",
        129 => "Hóa Hiểm Vi Di",
        130 => "Túy Điệp Cuồng Vũ",
        // Thiên Nhẫn
        131 => "Thiên Nhẫn Đao Pháp",
        132 => "Thiên Nhẫn Mâu Pháp",
        133 => "Thiên Nhẫn Phủ Pháp",
        134 => "Thiên Nhẫn Chùy Pháp",
        135 => "Tàn Dương Như Huyết",
        136 => "Hỏa Liên Phần Hoa",
        137 => "Huyễn Ảnh Phi Hồ",
        138 => "Thôi Sơn Điền Hải",
        139 => "Hồn Thủy Mô Ngư",
        140 => "Phi Hồng Vô Tích",
        141 => "Liệt Hỏa Tình Thiên",
        142 => "Thâu Thiên Hoán Nhật",
        143 => "Lệ Ma Đoạt Hồn",
        144 => "Minh Tôn Bản Sinh",
        145 => "Đạn Chỉ Liệt Diễm",
        146 => "Ngũ Hành Trận",
        147 => "Huyền Minh Hấp Tinh",
        148 => "Thất Sát Thần Quyền",
        149 => "Thực Cốt Huyết Nhận",
        150 => "Thiên Ma Giải Thể",
        // Võ Đang
        151 => "Võ Đang Kiếm Pháp",
        152 => "Võ Đang Quyền Pháp",
        153 => "Nộ Lôi Chỉ",
        154 => "Âm Dương Khí",
        155 => "Thương Hải Minh Nguyệt",
        156 => "Thuần Dương Tâm Pháp",
        157 => "Tọa Vọng Vô Ngã",
        158 => "Kiếm Phi Kinh Thiên",
        159 => "Thất Tinh Trận",
        160 => "Thê Vân Tung",
        161 => "Lưỡng Nghi Tâm Pháp",
        162 => "Huyền Nhất Vô Tượng",
        163 => "Nhân Kiếm Hợp Nhất",
        164 => "Bác Cập Nhi Phục",
        165 => "Vô Ngã Vô Kiếm",
        166 => "Thái Cực Thần Công",
        // Côn Lôn
        167 => "Côn Lôn Đao Pháp",
        168 => "Côn Lôn Kiếm Pháp",
        169 => "Hô Phong Pháp",
        170 => "Đại Lãng Thực Không",
        171 => "Thanh Phong Phù",
        172 => "Tấn Lôi Chú",
        173 => "Thiên Thanh Địa Trọc",
        174 => "Kỳ Bạn Phù",
        175 => "Khi Hàn Ngạo Tuyết",
        176 => "Cuồng Phong Sậu Điện",
        177 => "Bách Xuyên Hối Hải",
        178 => "Nhất Khí Tam Thanh Phù",
        179 => "Cuồng Lôi Chấn Địa",
        180 => "Độc Tê Tị Tà",
        181 => "Khí Tâm Phù",
        182 => "Ngũ Lôi Chính Pháp",
        183 => "Tuế Nguyệt Vô Tình Phù",
        184 => "Kim Thiền Thoát Xác",
        // Khinh công & phụ trợ
        210 => "Khinh Công",
        229 => "Côn Bổng Công Kích",
        230 => "Song Chùy Công Kích",
        231 => "Không Thủ Công Kích",
        232 => "Song Đao Công Kích",
        249 | 250 => "Tiểu Lý Phi Đao",
        251 => "Pháo Hoa",
        252 => "Phật Pháp Vô Biên",
        253 => "Ngự Độc Thực Cốt",
        254 => "Huyết Dịch Chích Viêm",
        _ => return raw.to_string(),
    };
    vi.to_string()
}

pub fn npc_name(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || !has_cjk(s) {
        return s.to_string();
    }
    if let Some(vn) = dict().and_then(|d| d.npcs.get(s)) {
        return vn.clone();
    }
    if let Some(exact) = npc_exact(s) {
        return exact.to_string();
    }
    // Strip trailing ASCII digits (e.g. "华北山贼2" -> "Sơn Tặc Hoa Bắc 2")
    let trimmed_digits = s.trim_end_matches(|c: char| c.is_ascii_digit());
    if !trimmed_digits.is_empty() && trimmed_digits.len() < s.len() {
        let suffix = &s[trimmed_digits.len()..];
        if let Some(vn) = dict().and_then(|d| d.npcs.get(trimmed_digits)) {
            return format!("{vn} {suffix}");
        }
        if let Some(exact) = npc_exact(trimmed_digits) {
            return format!("{exact} {suffix}");
        }
    }
    s.to_string()
}

fn npc_exact(s: &str) -> Option<&'static str> {
    Some(match s {
        // Ba Lăng Huyện NPCs
        "九斤老爹" => "Cửu Cân Lão Đa",
        "俞九州" => "Du Cửu Châu",
        "古老太" => "Cổ Lão Thái",
        "吴神医" => "Ngô Thần Y",
        "唐门侍卫" => "Đường Môn Thị Vệ",
        "唐门弟子" => "Đệ Tử Đường Môn",
        "天忍死士" => "Thiên Nhẫn Tử Sĩ",
        "天忍教徒" | "天忍教弟子" => "Đệ Tử Thiên Nhẫn",
        "天王将领" => "Thiên Vương Tướng Lĩnh",
        "天王帮众" | "天王弟子" => "Thiên Vương Bang Chúng",
        "小渔" => "Tiểu Ngư",
        "峨嵋锦衣尼" => "Nga Mi Cẩm Y Ni",
        "峨嵋弟子" => "Đệ Tử Nga Mi",
        "方可为" => "Phương Khả Vi",
        "木人" | "练功木人" => "Mộc Nhân",
        "木桩" | "练功木桩" => "Cọc Gỗ",
        "沙袋" | "练功沙袋" => "Bao Cát",
        "杂货铺老板" | "杂货店老板" => "Chủ Tiệm Tạp Hóa",
        "杂货店老板娘" => "Bà Chủ Tiệm Tạp Hóa",
        "梅花鹿" => "Hươu Sao",
        "武师" => "Võ Sư",
        "武当道人" | "武当弟子" => "Võ Đang Đạo Nhân",
        "沈九" => "Thẩm Cửu",
        "渔民" => "Ngư Dân",
        "游客" => "Du Khách",
        "白猪" => "Lợn Trắng",
        "罗家婶子" => "Thím La",
        "船夫" => "Phu Thuyền",
        "车夫" => "Xa Phu",
        "酒店老板" => "Chủ Tửu Điếm",
        "酒楼老板" => "Chủ Tửu Lâu",
        "金猫" => "Kim Miêu",
        "金猫王" => "Kim Miêu Vương",
        "铁匠" | "铁匠老板" => "Thợ Rèn",
        "铁匠学徒" => "Học Đồ Thợ Rèn",
        "阿芳" => "A Phương",
        "顺水" => "Thuận Thủy",

        // Thú dữ & Quái vật
        "东北虎" => "Hổ Đông Bắc",
        "华南虎" => "Hổ Hoa Nam",
        "白虎" => "Bạch Hổ",
        "白玉虎" => "Bạch Ngọc Hổ",
        "火云虎" => "Hỏa Vân Hổ",
        "火炎虎" => "Hỏa Viêm Hổ",
        "黄炎虎" => "Hoàng Viêm Hổ",
        "金钱豹" => "Báo Kim Tiền",
        "雪豹" => "Tuyết Báo",
        "野豹" => "Dã Báo",
        "花豹子" => "Hoa Báo Tử",
        "穿山豹" => "Xuyên Sơn Báo",
        "灰狼" => "Sói Xám",
        "火狼" => "Hỏa Lang",
        "青狼" => "Thanh Lang",
        "雪狼" => "Tuyết Lang",
        "苍狼" => "Thương Lang",
        "狐狸" => "Hồ Ly",
        "红狐" => "Hồng Hồ",
        "火狐" => "Hỏa Hồ",
        "野猪" => "Lợn Rừng",
        "刺猬" => "Nhím",
        "亚洲象" => "Voi Châu Á",
        "黄河象" => "Voi Hoàng Hà",
        "棕熊" => "Gấu Nâu",
        "黑熊" => "Gấu Đen",
        "野牛" => "Trâu Rừng",
        "扬子鳄" => "Cá Sấu Dương Tử",
        "鳄鱼" => "Cá Sấu",
        "鳄鱼精" => "Cá Sấu Tinh",
        "火鳄" => "Hỏa Ngạc",
        "火蜥蜴" => "Hỏa Thằn Lằn",
        "蜥蜴精" => "Thằn Lằn Tinh",
        "眼镜蛇" | "眼镜蟒蛇" => "Rắn Hổ Mang",
        "绿色蟒蛇" | "草蟒" => "Trăn Cỏ",
        "金环蛇" | "金环蟒蛇" => "Rắn Cạp Nong",
        "赤练蟒蛇" => "Xích Luyện Xà",
        "金雕" => "Kim Điêu",
        "苍鹰" => "Thương Ưng",
        "秃鹫" => "Kền Kền",
        "蝙蝠" => "Dơi",
        "吸血蝙蝠" | "血蝠" => "Dơi Hút Máu",
        "霸王蝙蝠" => "Bá Vương Bức",
        "红霸王蝙蝠" => "Hồng Bá Vương Bức",
        "溶洞蝙蝠" => "Dơi Hang Động",
        "猞猁" => "Linh Miêu",
        "猞猁精" => "Linh Miêu Tinh",
        "浣熊" => "Gấu Mèo",
        "大浣熊" => "Đại Gấu Mèo",
        "灵猫" => "Linh Miêu",
        "藏域猴" => "Khỉ Tây Tạng",
        "灰叶猴" | "灰猴" => "Khỉ Xám",
        "黑叶猴" => "Khỉ Đen",
        "金丝猴" => "Khỉ Vàng",
        "马猴" => "Mã Hầu",
        "豺" => "Sói Đỏ",
        "雪怪" => "Tuyết Quái",
        "水怪" => "Thủy Quái",
        "蛤蟆" => "Cóc",
        "蛤蟆精" => "Cóc Tinh",
        "蝎子" => "Bọ Cạp",
        "蜘蛛" => "Nhện",
        "蜈蚣" => "Rết",
        "母猪" => "Lợn Nái",
        "猪仔" => "Lợn Con",
        "公鸡" => "Gà Trống",
        "母鸡" => "Gà Mái",
        "鸡仔" => "Gà Con",
        "黄牛" => "Bò Vàng",
        "水牛" => "Trâu Nước",
        "兔子" => "Thỏ",
        "老鼠" => "Chuột",
        "喜鹊" => "Chim Khách",
        "麻雀" => "Chim Sẻ",
        "乌鸦" => "Quạ",
        "青蛙" => "Ếch",
        "蝴蝶" => "Bướm",
        "蜻蜓" => "Chuồn Chuồn",

        // Quái nhân hình / Sơn tặc / Chiến trường
        "华北山贼" => "Sơn Tặc Hoa Bắc",
        "西北山贼" => "Sơn Tặc Tây Bắc",
        "西南山贼" => "Sơn Tặc Tây Nam",
        "江南山贼" => "Sơn Tặc Giang Nam",
        "华南山贼" => "Sơn Tặc Hoa Nam",
        "东北山贼" => "Sơn Tặc Đông Bắc",
        "中原山贼" => "Sơn Tặc Trung Nguyên",
        "土匪头目" => "Thổ Phỉ Đầu Mục",
        "刀兵" => "Đao Binh",
        "刀客" => "Đao Khách",
        "弓兵" => "Cung Binh",
        "枪兵" => "Thương Binh",
        "城门卫兵" => "Vệ Binh Thành Môn",
        "衙门卫兵" => "Vệ Binh Nha Môn",
        "襄阳守将" => "Tương Dương Thủ Tướng",
        "夺命镰" => "Đoạt Mệnh Liêm",
        "飞镰" => "Phi Liêm",
        "影棍" => "Ảnh Côn",
        "狼棒" => "Lang Bổng",
        "蓝巾" => "Lam Cân",
        "黑巾" => "Hắc Cân",
        "钝斧汉" => "Độn Phủ Hán",
        "铁爪" => "Thiết Trảo",
        "铜锤" => "Đồng Chùy",
        "豹子头" => "Báo Tử Đầu",
        "屠人" => "Đồ Nhân",
        "行者" => "Hành Giả",
        "赌徒" => "Đổ Đồ",
        "镖头" => "Tiêu Đầu",

        // Môn phái & Nhân vật chính
        "独孤剑" => "Độc Cô Kiếm",
        "独孤雯" => "Độc Cô Văn",
        "张琳心" => "Trương Lâm Tâm",
        "天王帮主杨瑛" => "Thiên Vương Bang Chủ Dương Anh",
        "天护法路云远" => "Thiên Hộ Pháp Lộ Vân Viễn",
        "地护法夏诚" => "Địa Hộ Pháp Hạ Thành",
        "前使王佐" => "Tiền Sứ Vương Tá",
        "左使古柏" => "Tả Sứ Cổ Bách",
        "右使杨湖" => "Hữu Sứ Dương Hồ",
        "武当掌门道一真人" => "Võ Đang Chưởng Môn Đạo Nhất Chân Nhân",
        "武当侍童清风" => "Võ Đang Thị Đồng Thanh Phong",
        "武当侍童明月" => "Võ Đang Thị Đồng Minh Nguyệt",
        "叶继美" => "Diệp Kế Mỹ",
        "徐岱岳" => "Từ Đại Nhạc",
        "周云泉" => "Chu Vân Tuyền",
        "单思南" => "Đan Tư Nam",
        "姚石门" => "Diêu Thạch Môn",
        "衡山弟子" => "Đệ Tử Hành Sơn",
        "一苇法师" => "Nhất Vi Pháp Sư",
        "慈雨法师" => "Từ Vũ Pháp Sư",

        // NPC Thành thị & Dân làng
        "药店老板" => "Chủ Tiệm Thuốc",
        "卖药翁" => "Ông Lão Bán Thuốc",
        "卖兵器的人" => "Người Bán Binh Khí",
        "卖花女" => "Cô Gái Bán Hoa",
        "宠物店老板" => "Chủ Tiệm Thú Cưng",
        "宠物店老板娘" => "Bà Chủ Tiệm Thú Cưng",
        "客栈老板" => "Chủ Khách Điếm",
        "客栈小二" => "Tiểu Nhị Khách Điếm",
        "当铺老板" => "Chủ Tiệm Cầm Đồ",
        "当铺伙计" => "Hỏa Kế Cầm Đồ",
        "估价先生" => "Tiên Sinh Định Giá",
        "茶馆老板" => "Chủ Trà Quán",
        "茶博士" => "Trà Bác Sĩ",
        "茶客" => "Trà Khách",
        "钱庄老板" => "Chủ Tiền Trang",
        "赌场老板" => "Chủ Sòng Bạc",
        "赌场打手" => "Tay Đánh Sòng Bạc",
        "妓院老鸨" => "Tú Bà",
        "妓女" => "Kỹ Nữ",
        "嫖客" => "Khách Làng Chơi",
        "马贩子" => "Người Bán Ngựa",
        "驿站驿官" => "Dịch Quan Dịch Trạm",
        "钓鱼翁" => "Ông Lão Câu Cá",
        "花灯郎" => "Người Bán Hoa Đăng",
        "瓜贩" => "Người Bán Dưa",
        "乞丐" => "Ăn Mày",
        "贾神算" => "Giả Thần Toán",
        "乐清秋" => "Nhạc Thanh Thu",
        "任天涯" => "Nhậm Thiên Nhai",
        "何老板" => "Hà Lão Bản",
        "杜老板" => "Đỗ Lão Bản",
        "冉翁" => "Nhiễm Ông",
        "冯胖子" => "Phùng Béo",
        "冼晓真" => "Tiển Hiểu Chân",
        "华衡" => "Hoa Hành",
        "史铁嘴" => "Sử Thiết Chủy",
        "吴红梅" => "Ngô Hồng Mai",
        "吴老太" => "Ngô Lão Thái",
        "吴老爹" => "Ngô Lão Đa",
        "唐元" => "Đường Nguyên",
        "唐元舅舅" => "Cậu Đường Nguyên",
        "囡囡" => "Nam Nam",
        "天天" => "Thiên Thiên",
        "天天娘" => "Mẹ Thiên Thiên",
        "姚嘉" => "Diêu Gia",
        "姚姚" => "Diêu Diêu",
        "孙员外" => "Tôn Viên Ngoại",
        "孙道领" => "Tôn Đạo Lĩnh",
        "宋婆婆" => "Bà Tống",
        "宋思文" => "Tống Tư Văn",
        "小叶" => "Tiểu Diệp",
        "小邓子" => "Tiểu Đặng Tử",
        "州州" => "Châu Châu",
        "彭大爷" => "Bành Đại Gia",
        "柳大爷" => "Liễu Đại Gia",
        "段秀才" => "Đoàn Tú Tài",
        "水生" => "Thủy Sinh",
        "江一萧" => "Giang Nhất Tiêu",
        "润娘" => "Nhuận Nương",
        "渔妇荷嫂" => "Ngư Phụ Hà Tẩu",
        "玉树" => "Ngọc Thụ",
        "王守义" => "Vương Thủ Nghĩa",
        "田太婆" => "Điền Thái Bà",
        "耿老头" => "Cảnh Lão Đầu",
        "范二春" => "Phạm Nhị Xuân",
        "范大强" => "Phạm Đại Cường",
        "范爹爹" => "Phạm Đa Đa",
        "虎子" => "Hổ Tử",
        "虎子娘" => "Mẹ Hổ Tử",
        "虎子爹" => "Cha Hổ Tử",
        "谷之兰" => "Cốc Chi Lan",
        "赵百年" => "Triệu Bách Niên",
        "赵银娣" => "Triệu Ngân Đệ",
        "邓家嫂子" => "Chị Dâu Nhà Đặng",
        "郭勇" => "Quách Dũng",
        "郭员外" => "Quách Viên Ngoại",
        "闵四婶" => "Thím Tứ Mẫn",
        "闻慧" => "Văn Tuệ",
        "阿福" => "A Phúc",
        "陈大力" => "Trần Đại Lực",
        "陈嫂" => "Chị Trần",
        "陶侃" => "Đào Khản",
        "陶然" => "Đào Nhiên",
        "骆英" => "Lạc Anh",
        "龚老太" => "Cung Lão Thái",
        "龚阿牛" => "Cung A Ngưu",
        _ => return None,
    })
}

pub fn item_name(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || !has_cjk(s) {
        return s.to_string();
    }
    // Money drops like "123 两" or "123两银子"
    if let Some(prefix) = s.strip_suffix("两银子").or_else(|| s.strip_suffix("两")) {
        let num = prefix.trim();
        if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()) {
            return format!("{num} lượng");
        }
    }
    if let Some(vn) = dict().and_then(|d| d.items.get(s)) {
        return vn.clone();
    }
    if let Some(exact) = item_exact(s) {
        return exact.to_string();
    }
    // Handle female suffix "（女）"
    if let Some(base) = s.strip_suffix("（女）") {
        if let Some(vn) = dict().and_then(|d| d.items.get(base)) {
            return format!("{vn} (Nữ)");
        }
        if let Some(exact) = item_exact(base) {
            return format!("{exact} (Nữ)");
        }
    }
    s.to_string()
}

fn item_exact(s: &str) -> Option<&'static str> {
    Some(match s {
        // Melee weapons - Kiếm
        "铁匕首" => "Thiết Chủy Thủ",
        "钢剑" => "Cương Kiếm",
        "青峰剑" => "Thanh Phong Kiếm",
        "龙泉剑" => "Long Tuyền Kiếm",
        "斩马剑" => "Trảm Mã Kiếm",
        "乌金剑" => "Ô Kim Kiếm",
        "齿铗" => "Xỉ Giáp Kiếm",
        "七尺剑" => "Thất Xích Kiếm",
        "万仞剑" => "Vạn Nhận Kiếm",
        "玄铁剑" => "Huyền Thiết Kiếm",
        // Đao
        "腰刀" => "Yêu Đao",
        "单刀" => "Đơn Đao",
        "鬼头刀" => "Quỷ Đầu Đao",
        "雁翎刀" => "Nhạn Linh Đao",
        "月牙刀" => "Nguyệt Nha Đao",
        "破风刀" => "Phá Phong Đao",
        "滚珠宝刀" => "Cổn Châu Bảo Đao",
        "偃月刀" => "Yển Nguyệt Đao",
        "青龙刀" => "Thanh Long Đao",
        "大风刀" => "Đại Phong Đao",
        // Côn / Bổng
        "烧火棍" => "Thiêu Hỏa Côn",
        "齐眉棍" => "Tề Mi Côn",
        "盘花棍" => "Bàn Hoa Côn",
        "虎尾棍" => "Hổ Vĩ Côn",
        "哨棒" => "Tiêu Bổng",
        "杆棒" => "Can Bổng",
        "狼牙棒" => "Lang Nha Bổng",
        "混铁棒" => "Hỗn Thiết Bổng",
        "搅海棒" => "Giảo Hải Bổng",
        "金箍棒" => "Kim Cô Bổng",
        // Thương
        "铁枪" => "Thiết Thương",
        "长枪" => "Trường Thương",
        "点钢枪" => "Điểm Cương Thương",
        "钩镰枪" => "Câu Liêm Thương",
        "环子枪" => "Hoàn Tử Thương",
        "豹尾枪" => "Báo Vĩ Thương",
        "雁翎枪" => "Nhạn Linh Thương",
        "透骨枪" => "Thấu Cốt Thương",
        "火尖枪" => "Hỏa Tiêm Thương",
        "破天戟" => "Phá Thiên Kích",
        // Chùy
        "蒜头锤" => "Toán Đầu Chùy",
        "八棱锤" => "Bát Lăng Chùy",
        "五星锤" => "Ngũ Tinh Chùy",
        "霹雳锤" => "Phích Lịch Chùy",
        "亮银锤" => "Lượng Ngân Chùy",
        "狼牙锤" => "Lang Nha Chùy",
        "裂心锤" => "Liệt Tâm Chùy",
        "金瓜锤" => "Kim Qua Chùy",
        "孽龙锤" => "Nghiệt Long Chùy",
        "破天锤" => "Phá Thiên Chùy",
        // Song đao
        "峨嵋刺" => "Nga Mi Thích",
        "镔铁双刀" => "Tân Thiết Song Đao",
        "月牙刺" => "Nguyệt Nha Thích",
        "黑白双刀" => "Hắc Bạch Song Đao",
        "雪花亮银刀" => "Tuyết Hoa Lượng Ngân Đao",
        "鸳鸯刀" => "Uyên Ương Đao",
        "芙蓉刀" => "Phù Dung Đao",
        "蝴蝶双刀" => "Hồ Điệp Song Đao",
        "秋雨刀" => "Thu Vũ Đao",
        "吞日斩" => "Thôn Nhật Trảm",

        // Range weapons - Ám khí
        "金钱镖" => "Kim Tiền Tiêu",
        "少林枣仁镖" => "Thiếu Lâm Táo Nhân Tiêu",
        "燕子镖" => "Yến Tử Tiêu",
        "十字镖" => "Thập Tự Tiêu",
        "柳叶镖" => "Liễu Diệp Tiêu",
        "飞蝗镖" => "Phi Hoàng Tiêu",
        "少林亮银飞镖" => "Thiếu Lâm Lượng Ngân Tiêu",
        "蝴蝶镖" => "Hồ Điệp Tiêu",
        "金镖" => "Kim Tiêu",
        "霸王镖" => "Bá Vương Tiêu",
        "飞刀" => "Phi Đao",
        "钢飞刀" => "Cương Phi Đao",
        "柳叶刀" => "Liễu Diệp Đao",
        "雁尾刀" => "Nhạn Vĩ Đao",
        "带衣刀" => "Đái Y Đao",
        "桃花刀" => "Đào Hoa Đao",
        "光杆刀" => "Quang Can Đao",
        "心意刀" => "Tâm Ý Đao",
        "毒机刀" => "Độc Cơ Đao",
        "碎月刀" => "Toái Nguyệt Đao",
        "袖箭" => "Tụ Tiễn",
        "足底针" => "Túc Để Châm",
        "精装袖箭" => "Tinh Trang Tụ Tiễn",
        "青峰钉" => "Thanh Phong Đinh",
        "背装弩" => "Bối Trang Nỗ",
        "含沙射影" => "Hàm Sa Xạ Ảnh",
        "破甲弩" => "Phá Giáp Nỗ",
        "暴雨梨花针" => "Bạo Vũ Lê Hoa Châm",
        "诸葛弩" => "Gia Cát Nỗ",
        "孔雀翎" => "Khổng Tước Linh",

        // Armor - Y phục
        "沙弥服" => "Sa Di Phục",
        "沙尼服" => "Sa Ni Phục",
        "僧衣" => "Tăng Y",
        "百衲衣" => "Bách Nạp Y",
        "安陀会" => "An Đà Hội",
        "郁多罗僧" => "Úc Đa La Tăng",
        "僧伽梨" => "Tăng Già Lê",
        "月白袈裟" => "Nguyệt Bạch Cà Sa",
        "明静袈裟" => "Minh Tĩnh Cà Sa",
        "金缕袈裟" => "Kim Lũ Cà Sa",
        "七宝袈裟" => "Thất Bảo Cà Sa",
        "道士大褂" => "Đạo Sĩ Đại Quái",
        "道士长袍" => "Đạo Sĩ Trường Bào",
        "净衣" => "Tịnh Y",
        "青松法袍" => "Thanh Tùng Pháp Bào",
        "天师道袍" => "Thiên Sư Đạo Bào",
        "玄武法衣" => "Huyền Vũ Pháp Y",
        "七宝霞衣" => "Thất Bảo Hà Y",
        "三清袍" => "Tam Thanh Bào",
        "千年鹤氅" => "Thiên Niên Hạc Sưởng",
        "真武圣衣" => "Chân Võ Thánh Y",
        "蓑衣" => "Thoa Y",
        "细竹蓑衣" => "Tế Trúc Thoa Y",
        "刺客装" => "Thích Khách Trang",
        "梦迷衣" => "Mộng Mê Y",
        "无色衣" => "Vô Sắc Y",
        "渔忍装" => "Ngư Nhẫn Trang",
        "连云衣" => "Liên Vân Y",
        "天梦衣" => "Thiên Mộng Y",
        "无庸劲装" => "Vô Dung Kính Trang",
        "千忍秘装" => "Thiên Nhẫn Bí Trang",
        "粗布长袍" => "Thô Bố Trường Bào",
        "轻葛衫" => "Khinh Cát Sam",
        "缎袍" => "Đoạn Bào",
        "逸侠装" => "Dật Hiệp Trang",
        "任侠服" => "Nhậm Hiệp Phục",
        "流彩服" => "Lưu Thái Phục",
        "银丝袍" => "Ngân Ti Bào",
        "紫金袍" => "Tử Kim Bào",
        "寒霜袍" => "Hàn Sương Bào",
        "绛纱袍" => "Giáng Sa Bào",
        "锁子甲" => "Tỏa Tử Giáp",
        "两裆垲" => "Lưỡng Đang Khải",
        "明光铠" => "Minh Quang Khải",
        "细鳞甲" => "Tế Lân Giáp",
        "鸟锤甲" => "Điểu Chùy Giáp",
        "山文字甲" => "Sơn Văn Tự Giáp",
        "獬豸甲" => "Giải Trãi Giáp",
        "狻猊甲" => "Toan Nghê Giáp",
        "锁子黄金甲" => "Tỏa Tử Hoàng Kim Giáp",
        "唐猊甲" => "Đường Nghê Giáp",
        "烂布衣" => "Lạn Bố Y",
        "普通丐衣" => "Phổ Thông Cái Y",
        "叫化衣" => "Khiếu Hóa Y",
        "土麻丐衣" => "Thổ Ma Cái Y",
        "荨麻丐衣" => "Tầm Ma Cái Y",
        "火麻丐衣" => "Hỏa Ma Cái Y",
        "十方丐衣" => "Thập Phương Cái Y",
        "百结丐衣" => "Bách Kết Cái Y",
        "缠丝千结服" => "Triền Ti Thiên Kết Phục",
        "万流归宗衣" => "Vạn Lưu Quy Tông Y",
        "粗布衣" => "Thô Bố Y",
        "黄锦短衫" => "Hoàng Cẩm Đoản Sam",
        "织甲短衫" => "Chức Giáp Đoản Sam",
        "玄黄短甲" => "Huyền Hoàng Đoản Giáp",
        "碧华袍" => "Bích Hoa Bào",
        "相如袍" => "Tương Như Bào",
        "璇龙袍" => "Toàn Long Bào",
        "女式道衣" => "Nữ Thức Đạo Y",
        "修真道衣" => "Tu Chân Đạo Y",
        "火烷道衣" => "Hỏa Hoàn Đạo Y",
        "碧霞道衣" => "Bích Hà Đạo Y",
        "八卦道衣" => "Bát Quái Đạo Y",
        "寒梅道衣" => "Hàn Mai Đạo Y",
        "无极道衣" => "Vô Cực Đạo Y",
        "地缘道衣" => "Địa Duyên Đạo Y",
        "冰蚕道衣" => "Băng Tàm Đạo Y",
        "龙绡道衣" => "Long Tiêu Đạo Y",
        "蜀锦衣" => "Thục Cẩm Y",
        "绫丝衣" => "Lăng Ti Y",
        "锦仲衣" => "Cẩm Trọng Y",
        "灵蛇装" => "Linh Xà Trang",
        "玄狸裘" => "Huyền Ly Cừu",
        "黑貂裘" => "Hắc Điêu Cừu",
        "虎皮裘" => "Hổ Bì Cừu",
        "韵霓裳" => "Vận Nghê Thường",
        "迷魂裳" => "Mê Hồn Thường",
        "九尾白狐裘" => "Cửu Vĩ Bạch Hồ Cừu",
        "锦衫" => "Cẩm Sam",
        "绮丽衫" => "Khỉ Lệ Sam",
        "花纱衫" => "Hoa Sa Sam",
        "蜀锦衫" => "Thục Cẩm Sam",
        "宋锦衫" => "Tống Cẩm Sam",
        "云锦衫" => "Vân Cẩm Sam",
        "青罗衫" => "Thanh La Sam",
        "漆纱衫" => "Tất Sa Sam",
        "绫罗衫" => "Lăng La Sam",
        "沉香衫" => "Trầm Hương Sam",
        "镶铁女甲" => "Tương Thiết Nữ Giáp",
        "青铜女甲" => "Thanh Đồng Nữ Giáp",
        "白茸甲" => "Bạch Nhung Giáp",
        "蓝燕钢甲" => "Lam Yến Cương Giáp",
        "红茸甲" => "Hồng Nhung Giáp",
        "赤雁甲" => "Xích Nhạn Giáp",
        "血铜甲" => "Huyết Đồng Giáp",
        "烂银甲" => "Lạn Ngân Giáp",
        "玄铁雪银甲" => "Huyền Thiết Tuyết Ngân Giáp",
        "霹雳金凤甲" => "Phích Lịch Kim Phụng Giáp",
        "破麻衣" => "Phá Ma Y",
        "破棉衣" => "Phá Miên Y",
        "破蓑衣" => "Phá Thoa Y",
        "白补衣" => "Bạch Bổ Y",
        "千补衣" => "Thiên Bổ Y",
        "羊皮甲" => "Dương Bì Giáp",
        "牛皮甲" => "Ngưu Bì Giáp",
        "紫鼠衣" => "Tử Thử Y",
        "灰貂衣" => "Hôi Điêu Y",
        "万众齐心衣" => "Vạn Chúng Tề Tâm Y",
        "百迭裙" => "Bách Điệp Quần",
        "青罗裙" => "Thanh La Quần",
        "织锦石榴裙" => "Chức Cẩm Thạch Lựu Quần",
        "双蝶绣罗裙" => "Song Điệp Tú La Quần",
        "百鸟裙" => "Bách Điểu Quần",
        "月华裙" => "Nguyệt Hoa Quần",
        "凤尾裙" => "Phụng Vĩ Quần",
        "琼玉裙" => "Quỳnh Ngọc Quần",
        "百凤朝阳裙" => "Bách Phụng Triều Dương Quần",
        "留仙裙" => "Lưu Tiên Quần",

        // Helm - Nón / Mũ
        "沙弥戒箍" => "Sa Di Giới Cô",
        "僧戒箍" => "Tăng Giới Cô",
        "佛印戒箍" => "Phật Ấn Giới Cô",
        "僧迦戒箍" => "Tăng Già Giới Cô",
        "琨庐帽" => "Côn Lư Mạo",
        "琳莲帽" => "Lâm Liên Mạo",
        "芙蓉帽" => "Phù Dung Mạo",
        "谂仑帽" => "Thẩm Lôn Mạo",
        "念宁帽" => "Niệm Ninh Mạo",
        "毗卢帽" => "Tỳ Lư Mạo",
        "木簪" => "Mộc Trâm",
        "黄杨木簪" => "Hoàng Dương Mộc Trâm",
        "乾坤结" => "Càn Khôn Kết",
        "太极冠" => "Thái Cực Quán",
        "八卦巾" => "Bát Quái Cân",
        "乾莰巾" => "Càn Khảm Cân",
        "五岳冠" => "Ngũ Nhạc Quán",
        "上清冠" => "Thượng Thanh Quán",
        "星冠" => "Tinh Quán",
        "五老冠" => "Ngũ Lão Quán",
        "竹笠" => "Trúc Lạp",
        "渔笠" => "Ngư Lạp",
        "湛卢草帽" => "Trạm Lư Thảo Mạo",
        "茱臾草帽" => "Thù Du Thảo Mạo",
        "玄纱面罩" => "Huyền Sa Diện Tráo",
        "青煞面罩" => "Thanh Sát Diện Tráo",
        "人皮面罩" => "Nhân Bì Diện Tráo",
        "五毒发结" => "Ngũ Độc Phát Kết",
        "百毒发结" => "Bách Độc Phát Kết",
        "修罗发结" => "Tu La Phát Kết",
        "儒巾" => "Nho Cân",
        "进贤冠" => "Tiến Hiền Quán",
        "越美冠" => "Việt Mỹ Quán",
        "飞燕冠" => "Phi Yến Quán",
        "貂蝉冠" => "Điêu Thuyền Quán",
        "琅琊冠" => "Lang Gia Quán",
        "璎珞冠" => "Anh Lạc Quán",
        "紫金发冠" => "Tử Kim Phát Quán",
        "七宝发冠" => "Thất Bảo Phát Quán",
        "通天发冠" => "Thông Thiên Phát Quán",
        "铜盔" => "Đồng Khôi",
        "半面盔" => "Bán Diện Khôi",
        "双面盔" => "Song Diện Khôi",
        "铁盔" => "Thiết Khôi",
        "精铜头盔" => "Tinh Đồng Đầu Khôi",
        "钢盔" => "Cương Khôi",
        "银盔" => "Ngân Khôi",
        "乌钢盔" => "Ô Cương Khôi",
        "金盔" => "Kim Khôi",
        "掩日盔" => "Yểm Nhật Khôi",
        "破布巾" => "Phá Bố Cân",
        "八方巾" => "Bát Phương Cân",
        "逍遥巾" => "Tiêu Dao Cân",
        "露天巾" => "Lộ Thiên Cân",
        "白食环" => "Bạch Thực Hoàn",
        "琉璃环" => "Lưu Ly Hoàn",
        "双层琉璃环" => "Song Tầng Lưu Ly Hoàn",
        "信义环" => "Tín Nghĩa Hoàn",
        "情义环" => "Tình Nghĩa Hoàn",
        "摘星环" => "Trích Tinh Hoàn",
        "布巾" => "Bố Cân",
        "平顶巾" => "Bình Đỉnh Cân",
        "布绒巾" => "Bố Nhung Cân",
        "鹰羽巾" => "Ưng Vũ Cân",
        "旖丝发带" => "Ỷ Ti Phát Đái",
        "金丝冠" => "Kim Ti Quán",
        "朱绮冠" => "Chu Khỉ Quán",
        "莹珏帽" => "Oánh Giác Mạo",
        "蚕丝帽" => "Tàm Ti Mạo",
        "乌蚕帽" => "Ô Tàm Mạo",
        "释尼帽" => "Thích Ni Mạo",
        "青帽" => "Thanh Mạo",
        "青缨帽" => "Thanh Anh Mạo",
        "天青帽" => "Thiên Thanh Mạo",
        "赤影发冠" => "Xích Ảnh Phát Quán",
        "无相法冠" => "Vô Tướng Pháp Quán",
        "观音法冠" => "Quan Âm Pháp Quán",
        "银钗" => "Ngân Thoa",
        "银帘钗" => "Ngân Liêm Thoa",
        "银链钗" => "Ngân Liên Thoa",
        "银环钗" => "Ngân Hoàn Thoa",
        "金钗" => "Kim Thoa",
        "金环钗" => "Kim Hoàn Thoa",
        "金步摇" => "Kim Bộ Dao",
        "翡翠钗" => "Phỉ Thúy Thoa",
        "阴阳无极冠" => "Âm Dương Vô Cực Quán",
        "皮胄" => "Bì Trụ",
        "铜胄" => "Đồng Trụ",
        "精铜胄" => "Tinh Đồng Trụ",
        "赤豚皮帽" => "Xích Đồn Bì Mạo",
        "兽骨簪" => "Thú Cốt Trâm",
        "紫骨簪" => "Tử Cốt Trâm",
        "玄骨簪" => "Huyền Cốt Trâm",
        "虎皮面罩" => "Hổ Bì Diện Tráo",
        "貂皮面罩" => "Điêu Bì Diện Tráo",
        "玄犀面罩" => "Huyền Tê Diện Tráo",
        "粗铁头环" => "Thô Thiết Đầu Hoàn",
        "细铁头环" => "Tế Thiết Đầu Hoàn",
        "黄铜头环" => "Hoàng Đồng Đầu Hoàn",
        "绿玉头环" => "Lục Ngọc Đầu Hoàn",
        "鸡尾钗" => "Kê Vĩ Thoa",
        "鹦羽钗" => "Anh Vũ Thoa",
        "盘蛇钗" => "Bàn Xà Thoa",
        "朱砂头环" => "Chu Sa Đầu Hoàn",
        "明珠头环" => "Minh Châu Đầu Hoàn",
        "龙血头环" => "Long Huyết Đầu Hoàn",
        "圆帽" => "Viên Mạo",
        "堂帽" => "Đường Mạo",
        "巾管帽" => "Cân Quản Mạo",
        "四角帽" => "Tứ Giác Mạo",
        "青凤冠" => "Thanh Phụng Quán",
        "金凤冠" => "Kim Phụng Quán",
        "双凤朝天冠" => "Song Phụng Triều Thiên Quán",
        "翡翠盔" => "Phỉ Thúy Khôi",
        "獬豸盔" => "Giải Trãi Khôi",
        "龙鳞盔" => "Long Lân Khôi",
        "布帽" => "Bố Mạo",
        "圆顶帽" => "Viên Đỉnh Mạo",
        "梵纹帽" => "Phạn Văn Mạo",
        "青纹盔" => "Thanh Văn Khôi",
        "红缨钗" => "Hồng Anh Thoa",
        "赤血钗" => "Xích Huyết Thoa",
        "琉璃钗" => "Lưu Ly Thoa",
        "鹿茸钗" => "Lộc Nhung Thoa",
        "蓝晶钗" => "Lam Tinh Thoa",
        "青星钗" => "Thanh Tinh Thoa",
        "黄布发带" => "Hoàng Bố Phát Đái",
        "黄铜发叉" => "Hoàng Đồng Phát Xoa",
        "红玛瑙发叉" => "Hồng Mã Não Phát Xoa",
        "青琉璃发叉" => "Thanh Lưu Ly Phát Xoa",
        "戏水盔" => "Hí Thủy Khôi",
        "凤眠盔" => "Phụng Miên Khôi",
        "金凤展翅" => "Kim Phụng Triển Sí",

        // Boot - Giày
        "草鞋" => "Thảo Hài",
        "布鞋" => "Bố Hài",
        "千层布鞋" => "Thiên Tầng Bố Hài",
        "葛鞋" => "Cát Hài",
        "苍葛鞋" => "Thương Cát Hài",
        "百年苍葛鞋" => "Bách Niên Thương Cát Hài",
        "雉尾棕鞋" => "Trĩ Vĩ Tông Hài",
        "瑶鞋" => "Dao Hài",
        "凤尾棕鞋" => "Phụng Vĩ Tông Hài",
        "九节菖蒲鞋" => "Cửu Tiết Xương Bồ Hài",
        "牛皮靴" => "Ngưu Bì Ngoa",
        "蒺靴" => "Tật Ngoa",
        "乌皮靴" => "Ô Bì Ngoa",
        "藤萝靴" => "Đằng La Ngoa",
        "绯罗靴" => "Phi La Ngoa",
        "绿翠靴" => "Lục Thúy Ngoa",
        "虎皮靴" => "Hổ Bì Ngoa",
        "犀皮靴" => "Tê Bì Ngoa",
        "龙麟靴" => "Long Lân Ngoa",
        "天蚕靴" => "Thiên Tàm Ngoa",
        "绣鞋" => "Tú Hài",
        "绫丝靴" => "Lăng Ti Ngoa",
        "锦鞋" => "Cẩm Hài",
        "鸳鸯靴" => "Uyên Ương Ngoa",
        "缎鞋" => "Đoạn Hài",
        "蓝玉鞋" => "Lam Ngọc Hài",
        "连凤靴" => "Liên Phụng Ngoa",
        "梵红靴" => "Phạn Hồng Ngoa",
        "白绸靴" => "Bạch Trù Ngoa",
        "金缕鞋" => "Kim Lũ Hài",
        "鹿皮靴" => "Lộc Bì Ngoa",
        "芰鞋" => "Kỹ Hài",
        "银缎靴" => "Ngân Đoạn Ngoa",
        "芙蓉靴" => "Phù Dung Ngoa",
        "火翔靴" => "Hỏa Tường Ngoa",
        "苜云靴" => "Mục Vân Ngoa",
        "霜纨靴" => "Sương Hoàn Ngoa",
        "雪莹靴" => "Tuyết Oánh Ngoa",
        "骋沙靴" => "Sính Sa Ngoa",
        "飞凤靴" => "Phi Phụng Ngoa",

        // Belt - Đai lưng
        "牛皮腰带" => "Ngưu Bì Yêu Đái",
        "狼皮腰带" => "Lang Bì Yêu Đái",
        "乌藤腰带" => "Ô Đằng Yêu Đái",
        "蟒皮腰带" => "Mãng Bì Yêu Đái",
        "鳄皮腰带" => "Ngạc Bì Yêu Đái",
        "象皮腰带" => "Tượng Bì Yêu Đái",
        "鲨皮腰带" => "Sa Bì Yêu Đái",
        "犀角腰带" => "Tê Giác Yêu Đái",
        "龙鳞腰带" => "Long Lân Yêu Đái",
        "天蚕腰带" => "Thiên Tàm Yêu Đái",
        "青铜腰带" => "Thanh Đồng Yêu Đái",
        "锡腰带" => "Tích Yêu Đái",
        "黄铜腰带" => "Hoàng Đồng Yêu Đái",
        "铁腰带" => "Thiết Yêu Đái",
        "精钢腰带" => "Tinh Cương Yêu Đái",
        "银腰带" => "Ngân Yêu Đái",
        "秘银腰带" => "Bí Ngân Yêu Đái",
        "金腰带" => "Kim Yêu Đái",
        "乌金腰带" => "Ô Kim Yêu Đái",
        "白金腰带" => "Bạch Kim Yêu Đái",

        // Ring - Nhẫn
        "黄玉戒指" => "Hoàng Ngọc Giới Chỉ",
        "橄榄石戒指" => "Cảm Lãm Thạch Giới Chỉ",
        "芙蓉石戒指" => "Phù Dung Thạch Giới Chỉ",
        "翡翠戒指" => "Phỉ Thúy Giới Chỉ",
        "翠榴石戒指" => "Thúy Lựu Thạch Giới Chỉ",
        "祖母绿戒指" => "Tổ Mẫu Lục Giới Chỉ",
        "海蓝宝石戒指" => "Hải Lam Bảo Thạch Giới Chỉ",
        "红宝石戒指" => "Hồng Bảo Thạch Giới Chỉ",
        "蓝宝石戒指" => "Lam Bảo Thạch Giới Chỉ",
        "钻石戒指" => "Toàn Thạch Giới Chỉ",

        // Amulet - Dây chuyền / Hộ thân phù
        "铜项链" => "Đồng Hạng Liên",
        "银项链" => "Ngân Hạng Liên",
        "金项链" => "Kim Hạng Liên",
        "白金项链" => "Bạch Kim Hạng Liên",
        "玉珠项链" => "Ngọc Châu Hạng Liên",
        "绿松石项链" => "Lục Tùng Thạch Hạng Liên",
        "水晶项链" => "Thủy Tinh Hạng Liên",
        "孔雀石项链" => "Khổng Tước Thạch Hạng Liên",
        "珍珠项链" => "Trân Châu Hạng Liên",
        "钻石项链" => "Toàn Thạch Hạng Liên",
        "绿松石护身符" => "Lục Tùng Thạch Hộ Thân Phù",
        "珊瑚护身符" => "San Hô Hộ Thân Phù",
        "猫眼护身符" => "Miêu Nhãn Hộ Thân Phù",
        "虎睛护身符" => "Hổ Tình Hộ Thân Phù",
        "水晶护身符" => "Thủy Tinh Hộ Thân Phù",
        "琥珀护身符" => "Hổ Phách Hộ Thân Phù",
        "白翡翠护身符" => "Bạch Phỉ Thúy Hộ Thân Phù",
        "红翡翠护身符" => "Hồng Phỉ Thúy Hộ Thân Phù",
        "紫翡翠护身符" => "Tử Phỉ Thúy Hộ Thân Phù",
        "绿翡翠护身符" => "Lục Phỉ Thúy Hộ Thân Phù",

        // Cuff - Bao tay / Hộ uyển
        "青铜手镯" => "Thanh Đồng Thủ Trạc",
        "练铜手镯" => "Luyện Đồng Thủ Trạc",
        "镔铁护腕" => "Tân Thiết Hộ Uyển",
        "银丝镯" => "Ngân Ti Trạc",
        "金丝镯" => "Kim Ti Trạc",
        "白玉镯" => "Bạch Ngọc Trạc",
        "翡翠玉镯" => "Phỉ Thúy Ngọc Trạc",
        "温凉玉镯" => "Ôn Lương Ngọc Trạc",
        "冰魄寒玉镯" => "Băng Phách Hàn Ngọc Trạc",
        "龙凤血玉镯" => "Long Phụng Huyết Ngọc Trạc",
        "牛皮护腕" => "Ngưu Bì Hộ Uyển",
        "狼皮护腕" => "Lang Bì Hộ Uyển",
        "乌藤护腕" => "Ô Đằng Hộ Uyển",
        "蟒皮护腕" => "Mãng Bì Hộ Uyển",
        "鳄皮护腕" => "Ngạc Bì Hộ Uyển",
        "象皮护腕" => "Tượng Bì Hộ Uyển",
        "鲨皮护腕" => "Sa Bì Hộ Uyển",
        "犀角护腕" => "Tê Giác Hộ Uyển",
        "龙鳞护腕" => "Long Lân Hộ Uyển",
        "天蚕护腕" => "Thiên Tàm Hộ Uyển",

        // Pendant - Ngọc bội / Hương nang
        "熏衣香囊" => "Huân Y Hương Nang",
        "茉莉香囊" => "Mạt Lỵ Hương Nang",
        "乳香香囊" => "Nhũ Hương Hương Nang",
        "兰花香囊" => "Lan Hoa Hương Nang",
        "合欢香囊" => "Hợp Hoan Hương Nang",
        "紫苏香囊" => "Tử Tô Hương Nang",
        "沉檀香囊" => "Trầm Đàn Hương Nang",
        "仙麝香囊" => "Tiên Xạ Hương Nang",
        "迦楠香囊" => "Già Nam Hương Nang",
        "龙涎香囊" => "Long Diên Hương Nang",
        "绿蚰玉佩" => "Lục Do Ngọc Bội",
        "京白玉佩" => "Kinh Bạch Ngọc Bội",
        "桃花玉佩" => "Đào Hoa Ngọc Bội",
        "梅花玉佩" => "Mai Hoa Ngọc Bội",
        "五色玉佩" => "Ngũ Sắc Ngọc Bội",
        "青玉玉佩" => "Thanh Ngọc Ngọc Bội",
        "碧玉玉佩" => "Bích Ngọc Ngọc Bội",
        "墨玉玉佩" => "Mặc Ngọc Ngọc Bội",
        "黄玉玉佩" => "Hoàng Ngọc Ngọc Bội",
        "羊脂白玉" => "Dương Chi Bạch Ngọc",

        // Horse - Ngựa
        "劣黄马" => "Hoàng Mã Thường",
        "黄马" => "Hoàng Mã",
        "黄骠" => "Hoàng Phiêu",
        "大宛黄马" => "Đại Uyển Hoàng Mã",
        "飞黄" => "Phi Hoàng",
        "劣青马" => "Thanh Mã Thường",
        "青骢" => "Thanh Thông",
        "紫骝" => "Tử Lưu",
        "大宛青马" => "Đại Uyển Thanh Mã",
        "骅骝" => "Hoa Lưu",
        "劣白马" => "Bạch Mã Thường",
        "白马" => "Bạch Mã",
        "玉花骢" => "Ngọc Hoa Thông",
        "大宛白马" => "Đại Uyển Bạch Mã",
        "骕骦" => "Túc Sương",
        "劣黑马" => "Hắc Mã Thường",
        "黑马" => "Hắc Mã",
        "黑骐" => "Hắc Kỳ",
        "大宛黑马" => "Đại Uyển Hắc Mã",
        "乌骓" => "Ô Truy",
        "劣红马" => "Hồng Mã Thường",
        "红马" => "Hồng Mã",
        "红骊" => "Hồng Ly",
        "大宛汗血马" => "Đại Uyển Hãn Huyết Mã",
        "赤骥" => "Xích Ký",
        "乌云踏雪" => "Ô Vân Đạp Tuyết",
        "赤兔" => "Xích Thố",
        "绝影" => "Tuyệt Ảnh",
        "的卢" => "Đích Lô",
        "照夜玉狮子" => "Chiếu Dạ Ngọc Sư Tử",
        _ => return None,
    })
}

pub fn dialog_option(raw: &str) -> String {
    let s = raw.trim();
    if !has_cjk(s) {
        return s.to_string();
    }
    let translated = match s {
        "加入" => "Gia nhập",
        "不加入" => "Không gia nhập",
        "进入唐门" => "Gia nhập Đường Môn",
        "我再想想" => "Để ta suy nghĩ thêm",
        "交易" => "Giao dịch",
        "不交易" => "Không giao dịch",
        "买" => "Mua",
        "不买" => "Không mua",
        "卖" => "Bán",
        "不卖" => "Không bán",
        "帮忙" => "Giúp đỡ",
        "不帮" => "Không giúp",
        "学" => "Học võ",
        "不学" => "Không học",
        "有莲子卖吗？" => "Ở đây có bán hạt sen không?",
        "路经的地方" => "Các nơi đã đi qua",
        "路经的城市" => "Các thành thị đã đi qua",
        "前往五大門派" | "前往五大门派" => "Đi tới Ngũ Đại Môn Phái",
        "返回的地点" => "Nơi quay về",
        "不用了" => "Không cần nữa",
        "武當派" | "武当派" => "Võ Đang Phái",
        "天王幫" | "天王帮" => "Thiên Vương Bang",
        "峨嵋派" => "Nga Mi Phái",
        "唐門" | "唐门" => "Đường Môn",
        "天忍" | "天忍教" => "Thiên Nhẫn Giáo",
        "暫時不去" | "暂时不去" => "Tạm thời không đi",
        "去天王岛" => "Đi Thiên Vương Đảo",
        "不坐" => "Không đi thuyền",
        "坐船" => "Lên thuyền",
        "多谢了" => "Đa tạ",
        "好吧" => "Được thôi",
        "确定" | "确认" => "Xác nhận",
        "取消" => "Hủy bỏ",
        "离开" | "再见" => "Rời khỏi",
        _ => return s.to_string(),
    };
    translated.to_string()
}

pub fn dialog_text(raw: &str) -> String {
    let clean = strip_jx_tags(raw);
    let trimmed = clean.trim();
    if !has_cjk(trimmed) {
        return raw.to_string();
    }
    if let Some(exact) = dialog_exact(trimmed) {
        return exact.to_string();
    }
    // Try translating speaker prefix "Speaker：Body" even if body is not in exact table
    for sep in ['：', ':'] {
        if let Some((head, rest)) = trimmed.split_once(sep) {
            let head_t = head.trim();
            let rest_t = rest.trim();
            if !head_t.is_empty() && head_t.chars().count() <= 12 && !head_t.contains('\n') {
                let vi_head = npc_name(head_t);
                let vi_body = dialog_exact(rest_t).unwrap_or(rest_t);
                return format!("{vi_head}: {vi_body}");
            }
        }
    }
    raw.to_string()
}

fn dialog_exact(s: &str) -> Option<&'static str> {
    Some(match s {
        // Đường Môn Thị Vệ (Ba Lăng Huyện)
        "唐门侍卫：本门雄踞川蜀，凭借暗器和火器独步武林，饮誉江湖达数百年之久。江湖中人谈本门而色变，可见本门的厉害！" =>
            "Đường Môn Thị Vệ: Bổn môn hùng cứ đất Thục, nhờ ám khí và hỏa khí độc bộ võ lâm, vang danh giang hồ suốt mấy trăm năm. Người trong giang hồ nghe danh bổn môn đều biến sắc!",
        "什么武林正道、民族大义，全都是狗屁！咱们只按照自己的牌理出牌，既不愿与那些所谓的名门正派结交，也不屑与邪魔歪道为伍。想加入本门可不是一件容易的事，存心不良的人咱们可不要！" =>
            "Đường Môn Thị Vệ: Chính đạo võ lâm hay đại nghĩa gì đó đều là chuyện vớ vẩn! Bổn môn chỉ hành sự theo quy tắc riêng, không kết giao danh môn chính phái cũng chẳng đứng chung với tà ma ngoại đạo.",
        "唐门侍卫：想加入本门吗？" =>
            "Đường Môn Thị Vệ: Ngươi có muốn gia nhập Đường Môn không?",
        "唐门侍卫：你的基础这么差，入了本门也难以有所作为，先去自己磨练磨练，到了十级以后再来找我吧！" =>
            "Đường Môn Thị Vệ: Căn cơ của ngươi còn yếu quá, vào môn cũng khó nên trò trống. Hãy đi rèn luyện thêm, đạt cấp 10 rồi quay lại tìm ta!",
        "唐门侍卫：本门适合的是一些不循规蹈矩、蔑视常规的人，你不适合本门，还是另投别的门派吧！" =>
            "Đường Môn Thị Vệ: Bổn môn chỉ hợp với người hệ Mộc, ngươi không phù hợp với Đường Môn, hãy chọn môn phái khác đi!",
        "唐门侍卫：本门暗器功夫天下闻名，对机关陷阱也深有研究，你可要下番苦功学啰！但是要记住，千万不可泄漏本门秘技！" =>
            "Đường Môn Thị Vệ: Ám khí và cơ quan cạm bẫy của bổn môn nổi danh thiên hạ, ngươi hãy chăm chỉ khổ luyện! Nhưng nhớ kỹ, tuyệt đối không được tiết lộ bí kỹ bổn môn!",
        "唐门侍卫：掌门派你来是有什么吩咐吗？" =>
            "Đường Môn Thị Vệ: Chưởng môn phái ngươi tới có việc gì căn dặn sao?",
        "唐门侍卫：好久不见，出师以后有何奇遇啊，说来听听？" =>
            "Đường Môn Thị Vệ: Lâu ngày không gặp, sau khi xuất sư có kỳ ngộ gì kể ta nghe xem?",
        "唐门侍卫：你已经在竹海三关接了本门的入门任务，但是尚未完成，你必须拿到青、紫、白三柄竹杖，然后交给出口的同门。" =>
            "Đường Môn Thị Vệ: Ngươi đã nhận nhiệm vụ nhập môn ở Trúc Hải Tam Quan nhưng chưa hoàn thành. Hãy lấy đủ 3 thanh trúc trượng Thanh, Tử, Bạch rồi giao cho đồng môn ở lối ra.",

        // Võ Sư (Khinh Công quest)
        "武师：拳谚有云：“外练筋骨皮，内练一口气”，又有“外练筋骨膜皮毛，内练意志精气神”之说，总之，习武必须内外兼修。年轻人，看你资质不错，不如跟我练上几手，入门学费只需纹银50两。" =>
            "Võ Sư: Cổ nhân có câu 'ngoại luyện gân cốt, nội luyện một hơi', tập võ phải trong ngoài kiêm tu. Người trẻ tuổi, ta thấy tư chất ngươi không tệ, chi bằng theo ta luyện vài chiêu, học phí nhập môn chỉ 50 lượng bạc.",
        "武师：习武之道要从基本功开始，先去那边打木桩吧。" =>
            "Võ Sư: Đạo học võ phải bắt đầu từ căn bản, hãy qua bên kia đánh Cọc Gỗ trước đi.",
        "武师：你的修行还不够，耐下心来继续打木桩。" =>
            "Võ Sư: Tu hành của ngươi chưa đủ, hãy kiên nhẫn tiếp tục đánh Cọc Gỗ.",
        "武师：外功功力越强你的抗打能力就越强，外功的修练是在江湖上安身立命的根本。接下来你去打沙袋，注意出手的时机。" =>
            "Võ Sư: Ngoại công càng mạnh thì sức chịu đòn càng cao. Tiếp theo ngươi hãy đi đánh Bao Cát, chú ý thời cơ ra đòn.",
        "武师：你的修行还不够，耐下心来继续打沙袋。" =>
            "Võ Sư: Tu hành của ngươi chưa đủ, hãy kiên nhẫn tiếp tục đánh Bao Cát.",
        "武师：练拳不练功，到老一场空。等你有了足够的内功功力就能学会高深的武功了。你可以去打木人了。" =>
            "Võ Sư: Luyện quyền không luyện công, đến già cũng tay không. Bây giờ ngươi có thể sang đánh Mộc Nhân rồi.",
        "武师：你的修行还不够，耐下心来继续打木人。" =>
            "Võ Sư: Tu hành của ngươi chưa đủ, hãy kiên nhẫn tiếp tục đánh Mộc Nhân.",
        "武师：现在我教你轻功，使用轻功可以快速逃离战场。" =>
            "Võ Sư: Bây giờ ta truyền thụ cho ngươi Khinh Công, giúp di chuyển và thoát khỏi chiến trường nhanh chóng.",
        "武师：我已经没什么可教你的了，要记住勤学苦练，以后你可以随时来我这里练习。" =>
            "Võ Sư: Ta không còn gì để dạy ngươi nữa, hãy nhớ chăm chỉ khổ luyện, sau này lúc nào cũng có thể tới đây luyện tập.",
        "武师：夏练三伏，冬练三九，练武之道，一天都不可懈怠啊！" =>
            "Võ Sư: Hè luyện tam phục, đông luyện tam cửu, học võ một ngày cũng không thể lơ là!",
        "武师：凑够了银子再来学艺吧。" =>
            "Võ Sư: Đủ 50 lượng bạc rồi hãy quay lại bái sư học nghệ nhé.",
        "武师：没有名师指点，犹如瞎子摸门，事倍功半，有可能一辈子都无法窥得武学真境。" =>
            "Võ Sư: Không có minh sư chỉ điểm thì như người mù sờ cửa, cả đời khó chạm tới cảnh giới võ học.",

        // Thợ Rèn, Ngô Thần Y, Tạp Hóa, Xa Phu, Phu Thuyền, Ngư Dân
        "铁匠：我这里的生意红火得很，就连天王帮的弟兄们也经常来我这里打制兵器的。" =>
            "Thợ Rèn: Tiệm rèn ta làm ăn phát đạt lắm, ngay cả huynh đệ Thiên Vương Bang cũng thường xuyên ghé đây rèn binh khí.",
        "吴神医：我这里都是上好的药材，有病治病，无病强身，货真价实，如假包换，要买点什么药？" =>
            "Ngô Thần Y: Ở đây toàn dược liệu thượng hạng, có bệnh trị bệnh, không bệnh cường thân. Ngươi muốn mua thuốc gì?",
        "杂货店老板：我以前是做货郎担的，积攒了一点本钱之后，就在此地安定下来，开了这间小小的杂货店。" =>
            "Chủ Tiệm Tạp Hóa: Trước kia ta bán hàng rong, tích góp chút vốn liếng mới dừng chân nơi đây mở tiệm tạp hóa nhỏ này.",
        "杂货店老板：莲子可是咱们这里的特产啊，当然有啦，只要十两银子。" =>
            "Chủ Tiệm Tạp Hóa: Hạt sen là đặc sản vùng này, tất nhiên là có rồi, chỉ 10 lượng bạc thôi.",
        "杂货店老板：等存够了银子再来买吧，先看看其它的东西。" =>
            "Chủ Tiệm Tạp Hóa: Đủ bạc rồi hãy quay lại mua nhé, xem thử đồ khác trước đi.",
        "杂货店老板：要不要看看别的东西？" =>
            "Chủ Tiệm Tạp Hóa: Ngươi có muốn xem thêm món đồ nào khác không?",
        "车夫：这里虽然是湖区，但是陆路往来也很方便，你要坐车去哪里？" =>
            "Xa Phu: Nơi đây tuy là vùng sông hồ nhưng đường bộ qua lại cũng rất thuận tiện. Ngươi muốn đi đâu?",
        "车夫：对不起，没到十级的新手不能坐车出村。" =>
            "Xa Phu: Xin lỗi, tân thủ chưa đạt cấp 10 không thể đi xe ra khỏi thôn.",
        "车夫：有了钱再来坐车吧。" =>
            "Xa Phu: Có đủ bạc rồi hãy quay lại đi xe nhé.",
        "你想去哪個門派?" | "你想去哪个门派?" =>
            "Xa Phu: Ngươi muốn đi tới môn phái nào?",
        "船夫：我从小就在湖边长大，我爷爷和我爹都是渔民，这洞庭湖区就没有我不熟的地方。你要坐船吗？" =>
            "Phu Thuyền: Ta lớn lên bên hồ từ nhỏ, khắp vùng Động Đình Hồ không nơi nào ta không rành. Ngươi muốn đi thuyền không?",
        "船夫：原来是天王帮的兄弟，放心好了，我免费送兄弟去！" =>
            "Phu Thuyền: Hóa ra là huynh đệ Thiên Vương Bang, yên tâm, ta chở miễn phí!",
        "船夫：哟，那可不是寻常人去的地方，去可以，你得多给些银子。" =>
            "Phu Thuyền: Chỗ đó không phải nơi người thường lui tới, muốn đi thì phải trả thêm bạc đấy.",
        "船夫：对不起，没到十级的新手不能坐船出村。" =>
            "Phu Thuyền: Xin lỗi, tân thủ chưa đạt cấp 10 không thể đi thuyền ra khỏi thôn.",
        "船夫：我可不能白跑一次船。" =>
            "Phu Thuyền: Ta không thể chở không công được đâu.",
        "船夫：没银子可坐不了船！" =>
            "Phu Thuyền: Không có bạc thì không đi thuyền được đâu!",
        "船夫：我有个外号叫做“浪里白条”，说起游水的功夫，全巴陵县我认了第二，就没人敢认第一！所以坐我的船你保管放心，你要去哪个码头呀？" =>
            "Phu Thuyền: Ta có ngoại hiệu 'Lãng Lý Bạch Điều', khắp Ba Lăng Huyện không ai bơi giỏi hơn ta! Ngồi thuyền ta cứ yên tâm, ngươi muốn tới bến nào?",
        "渔民：刚从湖里打上来的新鲜鱼虾，快来买呀！" =>
            "Ngư Dân: Tôm cá tươi vừa đánh bắt dưới hồ lên đây, mau lại mua nào!",

        // Dân làng Ba Lăng Huyện
        "顺水：我叫顺水，我爹娘希望我一辈子都顺风顺水，不要遇着什么大风大浪。" =>
            "Thuận Thủy: Ta tên Thuận Thủy, cha mẹ mong ta cả đời thuận buồm xuôi gió, bình an vô sự.",
        "罗家婶子：想我年轻的时候也颇有姿色，如果当初能够嫁进有钱人家，那今生就可以吃穿不愁了。" =>
            "Thím La: Hồi trẻ ta cũng có chút nhan sắc, giá như ngày xưa gả vào nhà giàu thì nay đâu phải lo cơm áo.",
        "罗家婶子：唉！没想到我会嫁给一个穷光蛋，一辈子捱苦受穷，我真是后悔啊。" =>
            "Thím La: Ai ngờ lại lấy phải kẻ nghèo kiết xác, cả đời chịu khổ, thật hối hận quá đi!",
        "方可为：我们巴陵县是个小地方，但是老百姓的日子过得倒也安乐。" =>
            "Phương Khả Vi: Ba Lăng Huyện tuy nhỏ bé nhưng bá tánh sống cũng rất an vui.",
        "方可为：天王帮就是我们的青天，如果没有他们替天行道，那些贪官污吏还不知要怎么压榨我们老百姓呢！" =>
            "Phương Khả Vi: Thiên Vương Bang chính là ân nhân của bá tánh nơi đây, luôn thay trời hành đạo trừ gian diệt ác!",
        "方可为：在老百姓眼里，天王帮里个个都是大英雄，真好汉！我们这里的年轻小伙子都想加入天王帮呢！" =>
            "Phương Khả Vi: Trong mắt dân làng, người Thiên Vương Bang ai cũng là đại anh hùng, trai tráng trong huyện đều muốn gia nhập!",
        "九斤老爹：“江湖两害、十年九灾”，每年一到雨季，这洞庭湖一涨水，巴陵县就变成了“十垸九溃”，每年不知要死多少人呢！" =>
            "Cửu Cân Lão Đa: Mỗi mùa mưa nước hồ Động Đình dâng cao, Ba Lăng Huyện lại chịu cảnh lũ lụt, thật khổ cho bá tánh!",
        "古老太：渔民苦啊！我有两个儿子都是在湖上打鱼的时候遇上风浪淹死的。" =>
            "Cổ Lão Thái: Nghề chài lưới khổ lắm! Hai đứa con trai của ta đều gặp sóng lớn trên hồ mà bỏ mạng.",
        "古老太：打鱼的人家没鱼吃，不打鱼的话连饭也没的吃！" =>
            "Cổ Lão Thái: Nhà đánh cá chẳng có cá ăn, mà không đi đánh cá thì đến cơm cũng chẳng có!",
        "古老太：我的小儿子三天前出去打鱼，到现在还没有回来，我老了，走不动了。你帮我到湖边去看看他是不是回来了好么？" =>
            "Cổ Lão Thái: Con út ta đi đánh cá ba ngày rồi chưa về, ta già yếu không đi được. Ngươi giúp ta ra bờ hồ xem nó về chưa nhé?",
        "小渔：我爹爹是洞庭湖的渔民，每天都要到湖上去撒网捕鱼，如果遇到了刮风下雨，有时会好几天都回不了家呢。" =>
            "Tiểu Ngư: Cha ta là ngư dân hồ Động Đình, ngày nào cũng ra hồ quăng lưới, gặp mưa bão có khi mấy ngày chẳng về.",
        "小渔：爹很疼我，可是他老说如果我是男孩子就好了，那样我就可以帮他捕鱼了。" =>
            "Tiểu Ngư: Cha rất thương ta, nhưng cứ bảo giá ta là con trai thì đã phụ cha đánh cá được rồi.",
        "小渔：呜呜……我爹昨天打鱼遇上大风雨，被淋病了，现在还发烧呢。爹的病还没好，又不能打鱼，我们吃什么啊。你能帮我去求求吴神医么？吴神医是个大好人，他一定会帮我们的。" =>
            "Tiểu Ngư: Hu hu... Cha ta hôm qua đi đánh cá gặp bão bị cảm sốt rồi. Ngươi giúp ta đi hỏi Ngô Thần Y xin thuốc được không?",
        "游客：唉……我何时才能找到范文正公的墨宝呢？" =>
            "Du Khách: Haizz... Bao giờ ta mới tìm được bức mặc bảo của Phạm Văn Chính Công đây?",
        "俞九州：昔日大圣天王杨幺在洞庭湖起兵，替天行道、锄强扶弱，深得民心，结果引起朝廷恐慌，派兵剿灭，天王寡不敌众，被俘后惨遭杀害。" =>
            "Du Cửu Châu: Năm xưa Đại Thánh Thiên Vương Dương Yêu khởi nghĩa ở Động Đình Hồ, trừ cường phù nhược, được lòng dân chúng.",
        "俞九州：天王遇害时，他的少公子正在外学艺，因此幸免遇难。他回到洞庭湖后，重新聚集散落四处的义军弟兄，组织了天王帮。" =>
            "Du Cửu Châu: Khi Thiên Vương gặp nạn, thiếu chủ đang học võ bên ngoài nên thoát nạn, sau đó quay về lập nên Thiên Vương Bang.",
        "俞九州：杨公子武艺高强，胆识过人，天王帮在他的带领下，日渐兴盛，深得我们老百姓的拥戴。不过我从来没有见过杨公子的真面目，据说是个英俊少年喔。" =>
            "Du Cửu Châu: Dương công tử võ nghệ cao cường, dưới sự dẫn dắt của ngài Thiên Vương Bang ngày càng hưng thịnh.",
        "阿芳：渔民的女儿，最后只能嫁给渔民，做一个渔民的妻子。" =>
            "A Phương: Con gái nhà chài cuối cùng cũng chỉ gả cho ngư dân mà thôi.",
        "阿芳：爹娘已经给我安排了婚事，虽然我不愿做一个渔妇，但是也没有办法，父母之命不能违啊。" =>
            "A Phương: Cha mẹ đã định sẵn hôn sự cho ta, tuy không muốn nhưng lệnh cha mẹ khó lòng trái ý.",
        "沈九：你要给姑娘家买嫁妆呀，我这儿的货剩的不多了，这对纯金的耳环就便宜点给您喽，只要纹银二百两" =>
            "Thẩm Cửu: Ngươi muốn mua đồ trang sức sao? Đôi khuyên tai vàng ròng này ta bán rẻ cho ngươi chỉ 200 lượng bạc thôi!",
        "沈九：耳环已经给你包好了，货款两讫，你拿好了。" =>
            "Thẩm Cửu: Khuyên tai đã gói kỹ rồi, tiền trao cháo múc, ngươi cầm lấy nhé.",
        _ => return None,
    })
}

pub fn sys_msg(raw: &str) -> String {
    let clean = strip_jx_tags(raw);
    let s = clean.trim();
    if !has_cjk(s) {
        return s.to_string();
    }
    match s {
        "恭喜你加入唐门，先从杂役做起吧！" => return "Chúc mừng bạn đã gia nhập Đường Môn!".to_string(),
        "学会唐门特技“霹雳弹”。" => return "Đã lĩnh hội tuyệt kỹ Đường Môn: Phích Lịch Đạn!".to_string(),
        "恭喜你学会轻功！" => return "Chúc mừng bạn đã học được Khinh Công!".to_string(),
        "你到了" => return "Bạn đã đến nơi.".to_string(),
        "你得到一颗枇杷丸。" => return "Bạn nhận được 1 viên Tỳ Bà Hoàn.".to_string(),
        "买到莲子。" => return "Đã mua được Hạt Sen.".to_string(),
        _ => {}
    }
    // Translate item names inside `[...]` (e.g. "Đã trang bị [锁子甲]!", "Nhặt được [铁匕首]!")
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open + 1]);
        let after = &rest[open + 1..];
        if let Some(close) = after.find(']') {
            let inner = &after[..close];
            out.push_str(&item_name(inner));
            out.push(']');
            rest = &after[close + 1..];
        } else {
            out.push_str(after);
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

pub fn login_status(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix("fail connect ") {
        return format!("Không thể kết nối máy chủ ({rest})");
    }
    match raw {
        "fail password" => "Sai mật khẩu!".to_string(),
        "fail connection lost" => "Mất kết nối máy chủ!".to_string(),
        "fail no reply" => "Máy chủ không phản hồi!".to_string(),
        "fail login first" => "Vui lòng đăng nhập trước!".to_string(),
        "fail empty" => "Vui lòng nhập đầy đủ thông tin!".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn loads_official_vi_dict_and_translates_skills_npcs_items_maps() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = crate::files::Files::scan(&root);
        load_dict(&files);
        let d = dict().expect("vi_dict loaded");
        assert!(d.skills.len() >= 400, "expected >=400 skill entries, got {}", d.skills.len());
        assert!(d.npcs.len() >= 400, "expected >=400 npc entries, got {}", d.npcs.len());
        assert!(d.items.len() >= 700, "expected >=700 item entries, got {}", d.items.len());
        assert!(d.maps.len() >= 200, "expected >=200 map entries, got {}", d.maps.len());

        assert!(!has_cjk(&skill_name(3, "少林剑法")));
        assert!(!has_cjk(&npc_name("东北虎")));
        assert!(!has_cjk(&item_name("龙泉剑")));
        assert!(!has_cjk(&map_name("秦始皇陵地下一层")));
    }
}
