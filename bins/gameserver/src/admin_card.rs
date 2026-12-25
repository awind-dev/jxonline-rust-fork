use std::collections::HashSet;
use std::sync::atomic::Ordering;

use crate::item::{ItemInstance, ITEM_GENRE_EQUIP, ITEM_GENRE_MAGIC};
use crate::listen::{ActiveDialog, Role, World};
use jx_role::faction_id_from_str;

const DETAIL: u16 = 1;
const PARTICULAR: u16 = u16::MAX;
const PAGE_SIZE: usize = 4;

// The ten schools use the same order as GetLastFactionNumber and the VLOFFLINE skill tables.
const SECT_SKILLS: [(&[u16], Option<u16>); 10] = [
    (&[318, 319, 321], None),
    (&[322, 323, 325], None),
    (&[339, 342, 302, 351], None),
    (&[353, 355, 390], None),
    (&[328, 380, 332], None), // Nga My: SHXT không có kỹ năng 120.
    (&[336, 337], Some(713)),
    (&[357, 359], None),
    (&[361, 362, 391], None), // Thiên Nhẫn: SHXT không có kỹ năng 120.
    (&[365, 368], Some(716)),
    (&[372, 375, 394], None),
];

const SECT_BASIC_SKILLS: [&[u16]; 10] = [
    // shaolin
    &[14, 10, 8, 4, 6, 15, 16, 20, 271, 11, 19, 273, 21],
    // tianwang
    &[34, 30, 29, 26, 23, 24, 33, 37, 35, 31, 40, 42, 32, 36, 41, 324],
    // tangmen
    &[45, 43, 347, 303, 50, 54, 47, 343, 345, 349, 249, 48, 58, 341],
    // wudu
    &[63, 65, 62, 60, 67, 70, 66, 68, 384, 64, 69, 356, 73, 72, 71, 75, 74],
    // emei
    &[85, 80, 77, 79, 93, 385, 82, 89, 86, 92, 88, 252, 91, 282],
    // cuiyan
    &[99, 102, 95, 97, 269, 105, 113, 100, 109, 108, 114, 111],
    // gaibang
    &[122, 119, 116, 115, 129, 274, 124, 277, 128, 125, 130, 360],
    // tianren
    &[135, 145, 132, 131, 136, 137, 141, 138, 140, 364, 143, 142, 150, 148],
    // wudang
    &[153, 155, 152, 151, 159, 164, 158, 160, 157, 165, 166, 267],
    // kunlun
    &[169, 179, 167, 168, 392, 171, 174, 178, 172, 393, 173, 175, 181, 176, 90, 275, 182, 630],
];

const SERIES_NAMES: [&str; 5] = [
    "Hệ Kim (Thiếu Lâm / Thiên Vương)",
    "Hệ Mộc (Đường Môn / Ngũ Độc)",
    "Hệ Thủy (Nga Mi / Thúy Yên)",
    "Hệ Hỏa (Cái Bang / Thiên Nhẫn)",
    "Hệ Thổ (Võ Đang / Côn Lôn)",
];

const FACTIONS: [(u8, &str, i32, &str); 10] = [
    (0, "shaolin", 1, "Thiếu Lâm"),
    (0, "tianwang", 3, "Thiên Vương"),
    (1, "tangmen", 3, "Đường Môn"),
    (1, "wudu", 2, "Ngũ Độc"),
    (2, "emei", 1, "Nga Mi"),
    (2, "cuiyan", 3, "Thúy Yên"),
    (3, "gaibang", 1, "Cái Bang"),
    (3, "tianren", 2, "Thiên Nhẫn"),
    (4, "wudang", 1, "Võ Đang"),
    (4, "kunlun", 3, "Côn Lôn"),
];

const GOLD_SETS: [(&str, u16); 4] = [
    ("Định Quốc (5 món)", 33),
    ("Kim Phong", 36),
    ("Nhu Tình", 38),
    ("An Bang", 34),
];

const BLUE_SLOTS: [&str; 10] = [
    "Vũ khí cận chiến",
    "Ám khí",
    "Áo",
    "Nhẫn",
    "Dây chuyền",
    "Giày",
    "Thắt lưng",
    "Mũ",
    "Bao tay",
    "Ngọc bội",
];

/// The kinds of `BLUE_SLOTS` that `magicattriblevel.txt` has lines for.
const PURPLE_KINDS: [u8; 7] = [0, 1, 2, 5, 6, 7, 8];

const LEVELS: [i32; 8] = [60, 80, 90, 100, 120, 150, 180, 200];
const REPUTE_GAINS: [i32; 5] = [1, 10, 50, 100, 500];
const SILVER_PER_VAN: i64 = 10_000;
/// Most silver the card lets a character carry (200 000 vạn).
const MAX_CARRIED_SILVER: i64 = 2_000_000_000;

pub(crate) struct Dialog {
    pub card_uid: u32,
    options: Vec<(String, Action)>,
}

/// The card waits for the number of this reward. It is used up by the first answer.
pub(crate) struct NumberPrompt {
    card_uid: u32,
    points: Points,
}

/// Rewards whose amount the player types.
#[derive(Clone, Copy)]
enum Points {
    Skill,
    Attribute,
    Van,
    Lead,
}

impl Points {
    fn max(self) -> i32 {
        match self {
            Points::Skill | Points::Attribute | Points::Van => 100_000,
            Points::Lead => 1_000_000_000,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Points::Skill => "điểm kỹ năng",
            Points::Attribute => "điểm tiềm năng",
            Points::Van => "vạn lượng",
            Points::Lead => "kinh nghiệm lãnh đạo",
        }
    }
}

#[derive(Clone, Copy)]
enum BossTier {
    /// Boss Tiểu Hoàng Kim (`562..=568, 582, 583` from `data/server/script/missions/boss/make*.lua`;
    /// templates exist in `data/client/settings/npcs.txt`).
    Small,
    /// Boss Đại Hoàng Kim (`739..=748` from `data/client/script/missions/boss/callboss_incity.lua`).
    Big,
}

struct GoldBossSpec {
    template_id: i32,
    name: &'static str,
    level: i16,
    series_label: &'static str,
}

const SMALL_GOLD_BOSSES: &[GoldBossSpec] = &[
    GoldBossSpec { template_id: 562, name: "Đạo Thanh Chân Nhân", level: 95, series_label: "Thổ" },
    GoldBossSpec { template_id: 563, name: "Gia Luật Tị Ly", level: 95, series_label: "Hỏa" },
    GoldBossSpec { template_id: 564, name: "Hoàn Nhan Tuyết Y", level: 95, series_label: "Hỏa" },
    GoldBossSpec { template_id: 565, name: "Đoan Mộc Duệ", level: 95, series_label: "Hỏa" },
    GoldBossSpec { template_id: 566, name: "Cổ Bách", level: 95, series_label: "Kim" },
    GoldBossSpec { template_id: 567, name: "Chung Linh Tú", level: 95, series_label: "Thủy" },
    GoldBossSpec { template_id: 568, name: "Hà Linh Phiêu", level: 95, series_label: "Thủy" },
    GoldBossSpec { template_id: 582, name: "Lam Y Y", level: 95, series_label: "Mộc" },
    GoldBossSpec { template_id: 583, name: "Mạnh Thương Lương", level: 95, series_label: "Hỏa" },
];

const BIG_GOLD_BOSSES: &[GoldBossSpec] = &[
    GoldBossSpec { template_id: 739, name: "Vương Tá", level: 95, series_label: "Kim" },
    GoldBossSpec { template_id: 740, name: "Huyền Giác Đại Sư", level: 95, series_label: "Kim" },
    GoldBossSpec { template_id: 741, name: "Đường Bất Nhiễm", level: 95, series_label: "Mộc" },
    GoldBossSpec { template_id: 742, name: "Bạch Doanh Doanh", level: 95, series_label: "Mộc" },
    GoldBossSpec { template_id: 743, name: "Thanh Tuyệt Sư Thái", level: 95, series_label: "Thủy" },
    GoldBossSpec { template_id: 744, name: "Yên Hiểu Trái", level: 95, series_label: "Thủy" },
    GoldBossSpec { template_id: 745, name: "Hà Nhân Ngã", level: 95, series_label: "Hỏa" },
    GoldBossSpec { template_id: 746, name: "Đơn Tư Nam", level: 95, series_label: "Thổ" },
    GoldBossSpec { template_id: 747, name: "Tuyền Cơ Tử", level: 95, series_label: "Thổ" },
    GoldBossSpec { template_id: 748, name: "Hàn Mông", level: 95, series_label: "Kim" },
];

#[derive(Clone, Copy)]
enum Page {
    Main,
    Series,
    Faction(u8),
    Skills,
    SectGold,
    Gold,
    Horses(usize),
    Blue(usize),
    Purple { filled: bool },
    Ores,
    AttributeOres,
    Levels,
    Points,
    Repute,
    Lead,
    SmallGoldBoss,
    BigGoldBoss,
}

#[derive(Clone, Copy)]
enum Action {
    Open(Page),
    Close,
    SwitchFaction(usize),
    Learn { tier_120: bool, max: bool },
    UnlockAllSkills,
    ResetSkills,
    AddCash(i32),
    GiveShenXingFu,
    SpawnGoldBoss { tier: BossTier, template_id: Option<i32> },
    Gold(u16),
    SectGold(u16),
    Horse { particular: u16, level: i32 },
    Blue(u8),
    Purple { detail: u8, filled: bool },
    /// Three Huyền Tinh of one level.
    Stones(i32),
    /// One empty ore for each slot.
    EmptyOres,
    /// One level-10 ore for each slot, for one kind of item.
    AttributeOres(u8),
    SetLevel(i32),
    AddLevels(i32),
    Ask(Points),
    Give(Points, i32),
    Repute(i32),
}

pub(crate) fn configured_accounts() -> HashSet<String> {
    std::env::var("JX_ADMIN_CARD_ACCOUNTS")
        .unwrap_or_default()
        .split(',')
        .map(|name| name.trim().to_ascii_lowercase())
        .filter(|name| !name.is_empty())
        .collect()
}

pub(crate) fn is_card(item: &ItemInstance) -> bool {
    item.genre == ITEM_GENRE_MAGIC && item.detail == DETAIL && item.particular == PARTICULAR
}

pub(crate) fn issue(role: &mut Role, world: &World, account: &str) -> bool {
    if !world.admin_card_accounts.contains(account)
        || role
            .stats
            .bag
            .iter()
            .chain(&role.stats.store_box)
            .any(is_card)
    {
        return false;
    }
    let uid = next_uid(world);
    let card = world
        .item_catalog
        .make_lua_item(ITEM_GENRE_MAGIC, DETAIL, PARTICULAR, 1, 0, uid)
        .unwrap_or_else(|| ItemInstance {
            uid,
            name: "Thẻ Admin".into(),
            genre: ITEM_GENRE_MAGIC,
            count: 1,
            detail: DETAIL,
            particular: PARTICULAR,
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
            price: 0,
            icon: r"\spr\item\questkey\obj_item_cardg.spr".into(),
            obj_idx: 41,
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
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            magic_times: Vec::new(),
            base_price: 0,
            magic: Vec::new(),
            ma_levels: [0; 6],
        });
    match role.stats.add_to_bag(card) {
        Ok((tab, _, _)) => {
            role.pending_msgs.push(format!(
                "Đã nhận Thẻ Admin ở trang {} hành trang [I]. Nhấp chuột phải vào thẻ để mở menu.",
                tab + 1
            ));
            true
        }
        Err(_) => {
            role.pending_msgs
                .push("Hành trang không đủ chỗ nhận Thẻ Admin.".into());
            false
        }
    }
}

fn next_uid(world: &World) -> u32 {
    world.next_uid.fetch_add(1, Ordering::Relaxed)
}

fn can_use(role: &Role, world: &World, account: &str, uid: u32) -> bool {
    world.admin_card_accounts.contains(account)
        && !role.stats.is_dead()
        && role
            .stats
            .bag
            .iter()
            .any(|item| item.uid == uid && is_card(item))
}

pub(crate) fn open(role: &mut Role, world: &World, account: &str, uid: u32) -> String {
    if !can_use(role, world, account, uid) {
        return "fail admin_card_denied\n".into();
    }
    format!("{}ok useitem {uid}\n", render(role, world, uid, Page::Main))
}

fn paginated(
    page: usize,
    options: Vec<(String, Action)>,
    page_action: impl Fn(usize) -> Page,
) -> Vec<(String, Action)> {
    let has_next = (page + 1) * PAGE_SIZE < options.len();
    let mut current: Vec<_> = options
        .into_iter()
        .skip(page * PAGE_SIZE)
        .take(PAGE_SIZE)
        .collect();
    if has_next {
        current.push(("Trang sau".into(), Action::Open(page_action(page + 1))));
    } else if page > 0 {
        current.push(("Trang đầu".into(), Action::Open(page_action(0))));
    }
    current
}

fn render(role: &mut Role, world: &World, uid: u32, page: Page) -> String {
    let mut out = String::from("dlg_text Thẻ Admin");
    let has_120 = faction_id_from_str(&role.stats.faction)
        .map(|faction| SECT_SKILLS[usize::from(faction)].1.is_some())
        .unwrap_or(true);
    let status;
    let (title, mut options): (&str, Vec<_>) = match page {
        Page::Levels => {
            status = format!("Chọn cấp (cấp hiện tại: {}). Hạ cấp sẽ đưa kỹ năng về 0 và trả lại điểm", role.stats.level);
            let mut options: Vec<_> =
                LEVELS.iter().map(|&level| (format!("Cấp {level}"), Action::SetLevel(level))).collect();
            options.extend([10, 1].map(|n| (format!("Tăng thêm {n} cấp"), Action::AddLevels(n))));
            (&status, options)
        }
        Page::Points => (
            "Chọn loại điểm",
            vec![
                ("Điểm kỹ năng".into(), Action::Ask(Points::Skill)),
                ("Điểm tiềm năng".into(), Action::Ask(Points::Attribute)),
                ("Tiền vạn".into(), Action::Ask(Points::Van)),
                ("Danh vọng".into(), Action::Open(Page::Repute)),
                ("Kinh nghiệm lãnh đạo".into(), Action::Open(Page::Lead)),
            ],
        ),
        Page::Repute => {
            status = format!("Danh vọng hiện tại: {}", role.stats.repute());
            (&status, REPUTE_GAINS.iter().map(|&n| (format!("Thêm {n} điểm"), Action::Repute(n))).collect())
        }
        Page::Lead => {
            status = format!("Lãnh đạo: cấp {}, kinh nghiệm {}", role.stats.lead_level, role.stats.lead_exp);
            (
                &status,
                vec![
                    ("Thêm 100 điểm".into(), Action::Give(Points::Lead, 100)),
                    ("Nhập số điểm".into(), Action::Ask(Points::Lead)),
                ],
            )
        }
        Page::Main => (
            "",
            vec![
                (
                    if has_120 { "Kỹ năng 90 và 120" } else { "Kỹ năng 90" }.into(),
                    Action::Open(Page::Skills),
                ),
                ("Hoàng Kim môn phái".into(), Action::Open(Page::SectGold)),
                ("Bộ trang bị Hoàng Kim".into(), Action::Open(Page::Gold)),
                ("Ngựa yêu cầu cấp 80 trở lên".into(), Action::Open(Page::Horses(0))),
                ("Trang bị xanh ngẫu nhiên".into(), Action::Open(Page::Blue(0))),
                ("Trang bị tím ngẫu nhiên".into(), Action::Open(Page::Purple { filled: true })),
                ("Trang bị tím 6 ô trống".into(), Action::Open(Page::Purple { filled: false })),
                ("Huyền Tinh và khoáng thạch".into(), Action::Open(Page::Ores)),
                ("Chọn cấp".into(), Action::Open(Page::Levels)),
                ("Nhận điểm".into(), Action::Open(Page::Points)),
                ("Đổi hệ & Môn phái".into(), Action::Open(Page::Series)),
                ("Mở khóa toàn bộ kỹ năng".into(), Action::UnlockAllSkills),
                ("Reset kỹ năng".into(), Action::ResetSkills),
                ("Tặng 10 vạn lượng".into(), Action::AddCash(100_000)),
                ("Nhận Thần Hành Phù".into(), Action::GiveShenXingFu),
                ("Triệu hồi Boss Tiểu Hoàng Kim".into(), Action::Open(Page::SmallGoldBoss)),
                ("Triệu hồi Boss Đại Hoàng Kim".into(), Action::Open(Page::BigGoldBoss)),
            ],
        ),
        Page::SmallGoldBoss => {
            let mut opts = vec![(
                "Ngẫu nhiên (Tiểu Hoàng Kim)".into(),
                Action::SpawnGoldBoss { tier: BossTier::Small, template_id: None },
            )];
            for b in SMALL_GOLD_BOSSES {
                opts.push((
                    format!("{} ({}, cấp {})", b.name, b.series_label, b.level),
                    Action::SpawnGoldBoss {
                        tier: BossTier::Small,
                        template_id: Some(b.template_id),
                    },
                ));
            }
            ("Chọn Boss Tiểu Hoàng Kim để triệu hồi", opts)
        }
        Page::BigGoldBoss => {
            let mut opts = vec![(
                "Ngẫu nhiên (Đại Hoàng Kim)".into(),
                Action::SpawnGoldBoss { tier: BossTier::Big, template_id: None },
            )];
            for b in BIG_GOLD_BOSSES {
                opts.push((
                    format!("{} ({}, cấp {})", b.name, b.series_label, b.level),
                    Action::SpawnGoldBoss {
                        tier: BossTier::Big,
                        template_id: Some(b.template_id),
                    },
                ));
            }
            ("Chọn Boss Đại Hoàng Kim để triệu hồi", opts)
        }
        Page::Series => (
            "Chọn ngũ hành muốn chuyển sang (sẽ tẩy điểm kỹ năng)",
            SERIES_NAMES
                .iter()
                .enumerate()
                .map(|(series, name)| ((*name).into(), Action::Open(Page::Faction(series as u8))))
                .collect(),
        ),
        Page::Faction(series) => (
            "Chọn môn phái",
            FACTIONS
                .iter()
                .enumerate()
                .filter(|(_, (s, _, _, _))| *s == series)
                .map(|(idx, (_, _, _, name))| ((*name).into(), Action::SwitchFaction(idx)))
                .collect(),
        ),
        Page::Skills => {
            let mut options = vec![
                (
                    "Kỹ năng 90 — cấp 1".into(),
                    Action::Learn {
                        tier_120: false,
                        max: false,
                    },
                ),
                (
                    "Kỹ năng 90 — cấp tối đa".into(),
                    Action::Learn {
                        tier_120: false,
                        max: true,
                    },
                ),
            ];
            if has_120 {
                options.extend([
                    (
                        "Kỹ năng 120 — cấp 1".into(),
                        Action::Learn {
                            tier_120: true,
                            max: false,
                        },
                    ),
                    (
                        "Kỹ năng 120 — cấp tối đa".into(),
                        Action::Learn {
                            tier_120: true,
                            max: true,
                        },
                    ),
                ]);
            }
            ("Kỹ năng của môn phái hiện tại", options)
        }
        Page::SectGold => {
            let mut sets = Vec::new();
            if let Some(faction) = faction_id_from_str(&role.stats.faction) {
                for item in world
                    .item_catalog
                    .gold_equips
                    .iter()
                    .filter(|item| item.req_faction == Some(faction))
                {
                    if !sets.iter().any(
                        |(_, action)| matches!(action, Action::SectGold(id) if *id == item.set_id),
                    ) {
                        let name = item
                            .name
                            .split_whitespace()
                            .take(2)
                            .collect::<Vec<_>>()
                            .join(" ");
                        sets.push((name, Action::SectGold(item.set_id)));
                    }
                }
            }
            let title = if sets.is_empty() {
                "Hãy gia nhập môn phái để nhận bộ Hoàng Kim"
            } else {
                "Chọn bộ Hoàng Kim của môn phái hiện tại"
            };
            (title, sets)
        }
        Page::Gold => (
            "Chọn bộ trang bị",
            GOLD_SETS
                .iter()
                .map(|&(name, set_id)| (name.into(), Action::Gold(set_id)))
                .collect(),
        ),
        Page::Horses(page) => {
            let mut horses: Vec<_> = world
                .item_catalog
                .templates
                .iter()
                .filter(|tpl| tpl.detail == 10 && tpl.req_level >= 80)
                .collect();
            horses.sort_by_key(|tpl| (tpl.req_level, tpl.particular, tpl.level));
            let options = horses
                .into_iter()
                .map(|tpl| {
                    (
                        format!("{} (bậc {}, cấp {})", tpl.name, tpl.level, tpl.req_level),
                        Action::Horse {
                            particular: u16::from(tpl.particular),
                            level: tpl.level,
                        },
                    )
                })
                .collect();
            ("Chọn ngựa", paginated(page, options, Page::Horses))
        }
        Page::Blue(page) => {
            let options = BLUE_SLOTS
                .iter()
                .enumerate()
                .map(|(detail, name)| ((*name).into(), Action::Blue(detail as u8)))
                .collect();
            (
                "Chọn loại trang bị xanh",
                paginated(page, options, Page::Blue),
            )
        }
        Page::Ores => (
            "Chọn nguyên liệu khảm nạm (khoáng thạch theo hệ nhân vật)",
            (1..=10)
                .map(|lv| (format!("3 Huyền Tinh cấp {lv}"), Action::Stones(lv)))
                .chain([
                    ("6 khoáng thạch trống".into(), Action::EmptyOres),
                    ("Khoáng thạch có thuộc tính cấp 10".into(), Action::Open(Page::AttributeOres)),
                ])
                .collect(),
        ),
        Page::AttributeOres => (
            "Chọn loại trang bị sẽ khảm",
            PURPLE_KINDS.map(|detail| (BLUE_SLOTS[detail as usize].into(), Action::AttributeOres(detail))).into(),
        ),
        Page::Purple { filled } => (
            if filled { "Chọn loại trang bị tím" } else { "Chọn loại trang bị tím 6 ô trống" },
            PURPLE_KINDS
                .iter()
                .map(|&detail| (BLUE_SLOTS[detail as usize].into(), Action::Purple { detail, filled }))
                .collect(),
        ),
    };
    if !matches!(page, Page::Main) {
        out.push_str("\\n");
        out.push_str(title);
        options.push(("Quay lại".into(), Action::Open(Page::Main)));
    }
    // The client ignores Esc in a dialog, so every page needs a choice that only closes it.
    options.push(("Thoát".into(), Action::Close));
    out.push('\n');
    for (idx, (label, _)) in options.iter().enumerate() {
        out.push_str(&format!("dlg_opt {idx} {label}\n"));
    }
    out.push_str("dlg_end\n");
    role.dialog = Some(ActiveDialog::AdminCard(Dialog {
        card_uid: uid,
        options,
    }));
    out
}

pub(crate) fn choose(
    role: &mut Role,
    world: &World,
    account: &str,
    dialog: Dialog,
    index: usize,
) -> (String, bool, Option<String>) {
    let uid = dialog.card_uid;
    if !can_use(role, world, account, uid) {
        return ("dlg_close\nfail admin_card_denied\n".into(), false, None);
    }
    let Some((_, action)) = dialog.options.get(index) else {
        return ("dlg_close\nok choose\n".into(), false, None);
    };
    let mut global_news = None;
    let (mut out, changed) = match *action {
        Action::Open(page) => (render(role, world, uid, page), false),
        Action::Close => ("dlg_close\n".into(), false),
        Action::SwitchFaction(idx) => switch_faction(role, world, idx),
        Action::Learn { tier_120, max } => learn(role, world, tier_120, max),
        Action::UnlockAllSkills => unlock_all_skills(role, world),
        Action::ResetSkills => reset_skills(role, world),
        Action::AddCash(amount) => {
            role.stats.cash = role.stats.cash.saturating_add(amount).max(0);
            (
                format!(
                    "dlg_close\nmsg Đã nhận {} lượng.\n{}",
                    amount,
                    role.stats.stat_line(&world.player_tables)
                ),
                true,
            )
        }
        Action::GiveShenXingFu => {
            let item_uid = next_uid(world);
            let Some(item) = world.item_catalog.make_lua_item(ITEM_GENRE_MAGIC, 1, 1266, 1, 0, item_uid) else {
                return ("dlg_close\nmsg Không tìm thấy Thần Hành Phù (6, 1, 1266) trong 004/magicscript.txt.\n".into(), false, None);
            };
            match role.stats.add_to_bag(item) {
                Ok((tab, _, _)) => (
                    format!(
                        "dlg_close\nmsg Đã nhận Thần Hành Phù ở trang {} hành trang [I]. Nhấp chuột phải để sử dụng.\n{}",
                        tab + 1,
                        role.stats.inv_lines()
                    ),
                    true,
                ),
                Err(_) => ("dlg_close\nmsg Hành trang không đủ chỗ trống!\n".into(), false),
            }
        }
        Action::SpawnGoldBoss { tier, template_id } => {
            let (msg, changed, news) = spawn_gold_boss(role, world, tier, template_id);
            global_news = news;
            (msg, changed)
        }
        Action::SetLevel(level) => set_level(role, world, level),
        Action::AddLevels(n) => set_level(role, world, role.stats.level + n),
        Action::Repute(n) => {
            role.stats.add_repute(n);
            received(role, world, n, "điểm danh vọng")
        }
        Action::Give(points, n) => give(role, world, points, n),
        Action::Ask(points) => {
            role.dialog = Some(ActiveDialog::AdminCardNumber(NumberPrompt { card_uid: uid, points }));
            let (max, name) = (points.max(), points.name());
            (format!("dlg_close\nmsg Nhập số {name} muốn nhận (1 - {max}).\nnum_input {max}\n"), false)
        }
        action => grant(role, world, action),
    };
    out.push_str("ok choose\n");
    (out, changed, global_news)
}

/// The typed number for `prompt`. The caller has taken the prompt, so an answer sent twice
/// gives nothing.
pub(crate) fn answer_number(
    role: &mut Role,
    world: &World,
    account: &str,
    prompt: NumberPrompt,
    number: Option<i32>,
) -> (String, bool) {
    if !can_use(role, world, account, prompt.card_uid) {
        return ("dlg_close\nfail admin_card_denied\n".into(), false);
    }
    let max = prompt.points.max();
    let Some(n) = number.filter(|n| (1..=max).contains(n)) else {
        return (format!("msg Hãy nhập số nguyên từ 1 đến {max}.\nfail dlg_number\n"), false);
    };
    let (mut out, changed) = give(role, world, prompt.points, n);
    out.push_str("ok dlg_number\n");
    (out, changed)
}

fn give(role: &mut Role, world: &World, points: Points, n: i32) -> (String, bool) {
    let stats = &mut role.stats;
    match points {
        Points::Skill => stats.skill_points = stats.skill_points.saturating_add(n),
        Points::Attribute => stats.attr_points = stats.attr_points.saturating_add(n),
        Points::Van => {
            let silver = i64::from(stats.cash) + i64::from(n) * SILVER_PER_VAN;
            if silver > MAX_CARRIED_SILVER {
                return ("dlg_close\nmsg Vượt quá số tiền mang theo (200000 vạn). Hãy cất bớt vào rương.\n".into(), false);
            }
            stats.cash = silver as i32;
        }
        Points::Lead => {
            if !stats.add_lead_exp(i64::from(n), &world.player_tables) {
                return ("dlg_close\nmsg Lãnh đạo đã đạt cấp tối đa.\n".into(), false);
            }
        }
    }
    received(role, world, n, points.name())
}

fn received(role: &Role, world: &World, n: i32, what: &str) -> (String, bool) {
    let tables = &world.player_tables;
    let (stat, lead) = (role.stats.stat_line(tables), role.stats.lead_line(tables));
    (format!("dlg_close\nmsg Đã nhận {n} {what}.\n{stat}{lead}"), true)
}

fn set_level(role: &mut Role, world: &World, level: i32) -> (String, bool) {
    let before = role.stats.level;
    let tables = &world.player_tables;
    if !role.stats.set_level(level, tables) {
        return (format!("dlg_close\nmsg Nhân vật đang ở cấp {before}.\n"), false);
    }
    let now = role.stats.level;
    let mut out = format!("dlg_close\nmsg Nhân vật đã chuyển sang cấp {now}.\n");
    if now < before {
        out.push_str("msg Hạ cấp: kỹ năng đã về 0, hãy cộng lại điểm.\n");
    }
    out.push_str(&role.stats.stat_line(tables));
    out.push_str(&role.stats.skill_lines(tables));
    out.push_str("skills_end\n");
    (out, true)
}

fn switch_faction(role: &mut Role, world: &World, faction_idx: usize) -> (String, bool) {
    let Some(&(series, faction, camp, label)) = FACTIONS.get(faction_idx) else {
        return ("dlg_close\nmsg Môn phái không hợp lệ.\n".into(), false);
    };
    let mut refunded: i32 = 0;
    role.stats.skills.retain(|s| {
        if matches!(s.id, 1 | 2 | 53 | 210 | 400) {
            true
        } else {
            refunded = refunded.saturating_add(s.level.max(0));
            false
        }
    });
    role.stats.skill_points = role.stats.skill_points.saturating_add(refunded).max(0);
    role.stats.series = series;
    role.stats.faction = faction.to_string();
    role.stats.camp = camp;
    role.stats.cur_camp = camp;
    for &skill_id in SECT_BASIC_SKILLS[faction_idx] {
        if role.stats.have_magic(skill_id) < 0 {
            role.stats.learn_magic(skill_id, 0);
        }
    }
    role.stats.recalc_equip_bonuses(&world.player_tables);
    let mut out = String::from("dlg_close\n");
    out.push_str(&format!(
        "msg Đã chuyển sang {label}. Đã hoàn lại {refunded} điểm kỹ năng để cộng lại.\n"
    ));
    out.push_str(&role.stats.stat_line(&world.player_tables));
    out.push_str(&role.stats.skill_lines(&world.player_tables));
    (out, true)
}

fn spawn_gold_boss(
    role: &Role,
    world: &World,
    tier: BossTier,
    template_id: Option<i32>,
) -> (String, bool, Option<String>) {
    let (list, elite, tier_label) = match tier {
        BossTier::Small => (SMALL_GOLD_BOSSES, 1u8, "Tiểu Hoàng Kim"),
        BossTier::Big => (BIG_GOLD_BOSSES, 2u8, "Đại Hoàng Kim"),
    };
    let now = world.frames.load(Ordering::Relaxed);
    let new_id = {
        let npcs = world.npcs.lock().expect("npcs");
        npcs.iter().map(|n| n.id).max().unwrap_or(0).saturating_add(1)
    };
    let spec = match template_id {
        Some(tid) => list.iter().find(|b| b.template_id == tid),
        None => list.get((now as usize + new_id as usize) % list.len()),
    };
    let Some(spec) = spec else {
        return (
            "dlg_close\nmsg Không tìm thấy cấu hình Boss Hoàng Kim.\n".into(),
            false,
            None,
        );
    };
    let boss_opt = {
        let root = world.root.lock().expect("root");
        crate::combat::build_npc_from_template(
            &root,
            &world.npc_templates,
            new_id,
            role.world,
            spec.template_id,
            spec.level,
            role.x + 96,
            role.y,
            spec.name.to_string(),
            elite,
        )
    };
    let Some(boss) = boss_opt else {
        return (
            format!(
                "dlg_close\nmsg Thiếu mẫu NPC {} ({}) trong settings/NpcS.txt.\n",
                spec.name, spec.template_id
            ),
            false,
            None,
        );
    };
    let boss_world = boss.world;
    let boss_name = boss.name.clone();
    let msg = format!(
        "dlg_close\nmsg Đã triệu hồi {} {} (ID {}, cấp {}, HP {}).\n",
        tier_label, boss.name, boss.template, boss.level, boss.hp_max
    );
    world.npcs.lock().expect("npcs").push(boss);
    // Return global news to broadcast after caller drops `world.accounts`.
    let news = crate::listen::boss_spawn_news_msg(world, boss_world, &boss_name);
    (msg, false, Some(news))
}

fn unlock_all_skills(role: &mut Role, world: &World) -> (String, bool) {
    let Some(faction) = faction_id_from_str(&role.stats.faction) else {
        return (
            "dlg_close\nmsg Hãy gia nhập môn phái trước khi mở khóa kỹ năng.\n".into(),
            false,
        );
    };
    let fidx = usize::from(faction);
    let (ids_90, id_120) = SECT_SKILLS[fidx];
    let mut changed = 0;
    for &id in SECT_BASIC_SKILLS[fidx]
        .iter()
        .chain(ids_90.iter())
        .chain(id_120.iter())
    {
        if world.player_tables.skill_def(id).is_some() && role.stats.have_magic(id) < 1 {
            role.stats.learn_magic(id, 1);
            changed += 1;
        }
    }
    let mut out = String::from("dlg_close\n");
    if changed > 0 {
        out.push_str(&format!("msg Đã mở khóa {changed} kỹ năng môn phái (cấp 1).\n"));
        out.push_str(&role.stats.skill_lines(&world.player_tables));
    } else {
        out.push_str("msg Toàn bộ kỹ năng môn phái đã được mở khóa.\n");
    }
    (out, changed > 0)
}

fn reset_skills(role: &mut Role, world: &World) -> (String, bool) {
    let mut refunded: i32 = 0;
    for s in &mut role.stats.skills {
        if !matches!(s.id, 1 | 2 | 53 | 210 | 400) {
            refunded = refunded.saturating_add(s.level.max(0));
            s.level = 0;
        }
    }
    role.stats.skill_points = role.stats.skill_points.saturating_add(refunded).max(0);
    role.stats.recalc_equip_bonuses(&world.player_tables);
    let mut out = String::from("dlg_close\n");
    out.push_str(&format!(
        "msg Đã reset kỹ năng và hoàn lại {refunded} điểm kỹ năng.\n"
    ));
    out.push_str(&role.stats.stat_line(&world.player_tables));
    out.push_str(&role.stats.skill_lines(&world.player_tables));
    (out, true)
}

fn learn(role: &mut Role, world: &World, tier_120: bool, max: bool) -> (String, bool) {
    let Some(faction) = faction_id_from_str(&role.stats.faction) else {
        return (
            "dlg_close\nmsg Hãy gia nhập môn phái trước khi nhận kỹ năng.\n".into(),
            false,
        );
    };
    let (ids_90, id_120) = SECT_SKILLS[usize::from(faction)];
    let ids = if tier_120 {
        let Some(id) = id_120.as_ref() else {
            return (
                "dlg_close\nmsg Môn phái này chỉ mở kỹ năng đến cấp 90 trong SHXT.\n".into(),
                false,
            );
        };
        std::slice::from_ref(id)
    } else {
        ids_90
    };
    let Some(levels) = ids
        .iter()
        .map(|&id| {
            let def = world.player_tables.skill_def(id)?;
            Some((id, if max { def.max_level.clamp(1, 63) } else { 1 }))
        })
        .collect::<Option<Vec<_>>>()
    else {
        return (
            "dlg_close\nmsg Thiếu dữ liệu kỹ năng của môn phái.\n".into(),
            false,
        );
    };
    let mut changed = 0;
    for (id, level) in levels {
        if role.stats.have_magic(id) < level {
            role.stats.learn_magic(id, level);
            changed += 1;
        }
    }
    let mut out = String::from("dlg_close\n");
    if changed > 0 {
        out.push_str(&format!("msg Đã cấp hoặc nâng cấp {changed} kỹ năng.\n"));
        out.push_str(&role.stats.skill_lines(&world.player_tables));
        out.push_str("skills_end\n");
    } else {
        out.push_str("msg Các kỹ năng đã đạt cấp đã chọn.\n");
    }
    (out, changed > 0)
}

fn grant(role: &mut Role, world: &World, action: Action) -> (String, bool) {
    let catalog = &world.item_catalog;
    let items = match action {
        Action::Gold(_) | Action::SectGold(_) => {
            let faction = faction_id_from_str(&role.stats.faction);
            catalog
                .gold_equips
                .iter()
                .filter(|tpl| match action {
                    Action::Gold(id) => tpl.set_id == id,
                    Action::SectGold(id) => {
                        faction.is_some() && tpl.req_faction == faction && tpl.set_id == id
                    }
                    _ => unreachable!(),
                })
                .map(|tpl| {
                    let uid = next_uid(world);
                    catalog.make_gold_equip_by_id(i32::from(tpl.gold_id), uid, u64::from(uid))
                })
                .collect::<Option<Vec<_>>>()
        }
        Action::Horse { particular, level } => catalog
            .make_lua_item(ITEM_GENRE_EQUIP, 10, particular, level, 0, next_uid(world))
            .filter(|horse| horse.req_level >= 80)
            .map(|horse| vec![horse]),
        Action::Blue(detail) => catalog
            .make_card_blue(detail, role.stats.series, next_uid(world))
            .map(|item| vec![item]),
        Action::Purple { detail, filled } => catalog
            .make_card_purple(detail, role.stats.series, filled, next_uid(world))
            .map(|item| vec![item]),
        Action::Stones(level) => {
            (0..3).map(|_| catalog.make_ore(1, 147, level, 0, 0, next_uid(world))).collect()
        }
        Action::EmptyOres => {
            (149..=154).map(|kind| catalog.make_ore(1, kind, 1, role.stats.series, 0, next_uid(world))).collect()
        }
        Action::AttributeOres(detail) => {
            Some(catalog.make_card_ores(detail, role.stats.series, || next_uid(world)))
        }
        _ => unreachable!(),
    };
    let Some(items) = items.filter(|items| !items.is_empty()) else {
        return ("dlg_close\nmsg Thiếu dữ liệu trang bị.\n".into(), false);
    };
    let count = items.len();
    let what = if items[0].is_ore() { "nguyên liệu" } else { "trang bị" };
    // Stage placement so an interrupted grant or a full bag cannot leave part of a set behind.
    let mut staged = role.stats.clone();
    for item in items {
        if staged.add_to_bag(item).is_err() {
            return (
                "dlg_close\nmsg Hành trang không đủ chỗ nhận toàn bộ trang bị.\n".into(),
                false,
            );
        }
    }
    role.stats.bag = staged.bag;
    (
        format!(
            "dlg_close\nmsg Đã nhận {count} {what}.\n{}",
            role.stats.inv_lines()
        ),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::GOLD_SETS;

    #[test]
    fn gold_admin_menu_keeps_five_piece_dinh_quoc_only() {
        assert!(GOLD_SETS.iter().any(|&(_, id)| id == 33));
        assert!(!GOLD_SETS.iter().any(|&(_, id)| id == 32));
    }
}
