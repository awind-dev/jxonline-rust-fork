use std::collections::HashSet;
use std::sync::atomic::Ordering;

use crate::item::{ItemInstance, ITEM_GENRE_EQUIP, ITEM_GENRE_MAGIC};
use crate::listen::{ActiveDialog, Role, World};
use jx_role::faction_id_from_str;

const DETAIL: u16 = 1;
const PARTICULAR: u16 = u16::MAX;
const PAGE_SIZE: usize = 4;

// The ten schools use the same order as GetLastFactionNumber and the VLOFFLINE skill tables.
const SECT_SKILLS: [(&[u16], u16); 10] = [
    (&[318, 319, 321], 709),
    (&[322, 323, 325], 708),
    (&[339, 342, 302, 351], 710),
    (&[353, 355, 390], 711),
    (&[328, 380, 332], 712),
    (&[336, 337], 713),
    (&[357, 359], 714),
    (&[361, 362, 391], 715),
    (&[365, 368], 716),
    (&[372, 375, 394], 717),
];

const GOLD_SETS: [(&str, u16); 5] = [
    ("Định Quốc (6 món)", 32),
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
enum Page {
    Main,
    Skills,
    SectGold,
    Gold,
    Horses(usize),
    Blue(usize),
    Levels,
    Points,
    Repute,
    Lead,
}

#[derive(Clone, Copy)]
enum Action {
    Open(Page),
    Close,
    Learn { tier_120: bool, max: bool },
    Gold(u16),
    SectGold(u16),
    Horse { particular: u16, level: i32 },
    Blue(u8),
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
    let Some(card) =
        world
            .item_catalog
            .make_lua_item(ITEM_GENRE_MAGIC, DETAIL, PARTICULAR, 1, 0, uid)
    else {
        return false;
    };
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
            [
                ("Kỹ năng 90 và 120", Page::Skills),
                ("Hoàng Kim môn phái", Page::SectGold),
                ("Bộ trang bị Hoàng Kim", Page::Gold),
                ("Ngựa yêu cầu cấp 80 trở lên", Page::Horses(0)),
                ("Trang bị xanh ngẫu nhiên", Page::Blue(0)),
                ("Chọn cấp", Page::Levels),
                ("Nhận điểm", Page::Points),
            ]
            .into_iter()
            .map(|(label, page)| (label.into(), Action::Open(page)))
            .collect(),
        ),
        Page::Skills => (
            "Kỹ năng của môn phái hiện tại",
            vec![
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
            ],
        ),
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
) -> (String, bool) {
    let uid = dialog.card_uid;
    if !can_use(role, world, account, uid) {
        return ("dlg_close\nfail admin_card_denied\n".into(), false);
    }
    let Some((_, action)) = dialog.options.get(index) else {
        return ("dlg_close\nok choose\n".into(), false);
    };
    let (mut out, changed) = match *action {
        Action::Open(page) => (render(role, world, uid, page), false),
        Action::Close => ("dlg_close\n".into(), false),
        Action::Learn { tier_120, max } => learn(role, world, tier_120, max),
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
    (out, changed)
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

fn learn(role: &mut Role, world: &World, tier_120: bool, max: bool) -> (String, bool) {
    let Some(faction) = faction_id_from_str(&role.stats.faction) else {
        return (
            "dlg_close\nmsg Hãy gia nhập môn phái trước khi nhận kỹ năng.\n".into(),
            false,
        );
    };
    let (ids_90, id_120) = SECT_SKILLS[usize::from(faction)];
    let ids = if tier_120 {
        std::slice::from_ref(&id_120)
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
        _ => unreachable!(),
    };
    let Some(items) = items.filter(|items| !items.is_empty()) else {
        return ("dlg_close\nmsg Thiếu dữ liệu trang bị.\n".into(), false);
    };
    let count = items.len();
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
            "dlg_close\nmsg Đã nhận {count} trang bị.\n{}",
            role.stats.inv_lines()
        ),
        true,
    )
}
