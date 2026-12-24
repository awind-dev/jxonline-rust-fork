//! NPC template -> animated sprite & starter-village player (`男主角`) appearance.
//!
//! Ordinary NPCs: `NpcS.txt` -> `NpcResType` + `StandFrame` -> `人物类型.txt` ->
//! `普通npc资源.txt` + `普通npc资源信息.txt`.
//! Starter player: `BaseValue.ini` + `HelmRes.txt`/`ArmorRes.txt` + `人物类型.txt` (`男主角`)
//! -> part tables (`头部`, `发型`, `肩膀`, `躯体`, `左手`, `右手`), `主角动作阴影对应表.txt`,
//! and `男主角贴图顺序表.txt`.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::files::Files;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NpcAction {
    Stand,
    Walk,
    Attack,
    Hurt,
    Dead,
}

impl NpcAction {
    pub fn parse(s: &str) -> Self {
        match s {
            "walk" => Self::Walk,
            "attack" => Self::Attack,
            "hurt" => Self::Hurt,
            "dead" => Self::Dead,
            _ => Self::Stand,
        }
    }
}

#[derive(Clone, Debug)]
pub struct NpcStandAnim {
    pub path: String,
    pub dirs: usize,
    pub frame_secs: f32,
}

#[derive(Resource, Default)]
pub struct NpcTables {
    template_res: Vec<String>,
    template_stand_ticks: Vec<u16>,
    folders: HashMap<String, String>,
    actions: HashMap<String, Vec<String>>,
    info: HashMap<String, Vec<String>>,
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|l| l.trim_end_matches('\r').split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

fn parse_info_cell(cell: &str) -> (usize, usize, u32) {
    let clean = cell.trim().trim_matches('"');
    let mut parts = clean.split(',').filter_map(|s| s.trim().parse::<u32>().ok());
    let total = parts.next().unwrap_or(0) as usize;
    let dirs = parts.next().unwrap_or(1) as usize;
    let interval_ms = parts.next().unwrap_or(0);
    (total, dirs.max(1), interval_ms)
}

impl NpcTables {
    pub fn load(files: &Files) -> Self {
        let mut t = Self::default();
        if let Some(npcs) = files.text("settings/NpcS.txt") {
            let r = rows(&npcs);
            if let Some(hdr) = r.first() {
                if let Some(col) = hdr.iter().position(|c| c == "NpcResType") {
                    t.template_res = r.iter().skip(1).map(|row| row.get(col).cloned().unwrap_or_default()).collect();
                }
                if let Some(col) = hdr.iter().position(|c| c == "StandFrame") {
                    t.template_stand_ticks = r
                        .iter()
                        .skip(1)
                        .map(|row| row.get(col).and_then(|s| s.parse().ok()).unwrap_or(0))
                        .collect();
                }
            }
        }
        if let Some(types) = files.text("settings/npcres/人物类型.txt") {
            for row in rows(&types).iter().skip(1) {
                if row.len() > 2 && (row[1] == "普通npc" || row[1].eq_ignore_ascii_case("NormalNpc")) {
                    t.folders.insert(row[0].clone(), row[2].clone());
                }
            }
        }
        if let Some(res) = files.text("settings/npcres/普通npc资源.txt") {
            for row in rows(&res).into_iter().skip(1) {
                if !row[0].is_empty() {
                    t.actions.insert(row[0].clone(), row);
                }
            }
        }
        if let Some(info) = files.text("settings/npcres/普通npc资源信息.txt") {
            for row in rows(&info).into_iter().skip(1) {
                if !row[0].is_empty() {
                    t.info.insert(row[0].clone(), row);
                }
            }
        }
        info!("npc tables: {} templates, {} sprite sets", t.template_res.len(), t.actions.len());
        t
    }

    pub fn res_type(&self, template: usize) -> Option<&str> {
        self.template_res.get(template).map(|s| s.as_str()).filter(|s| !s.is_empty())
    }

    /// Standing sprite path and animation timing for an ordinary NPC template.
    pub fn stand_anim(&self, template: usize) -> Option<NpcStandAnim> {
        self.action_anim(template, NpcAction::Stand)
    }

    pub fn action_anim(&self, template: usize, action: NpcAction) -> Option<NpcStandAnim> {
        let res_type = self.res_type(template)?;
        let folder = self.folders.get(res_type)?;
        let row = self.actions.get(res_type)?;
        // 普通npc资源.txt columns: 1=战斗站立, 2=普通站立1, 3=普通站立2, 4=战斗行走, 5=普通行走, 8=受伤, 9=死亡, 10=攻击1, 11=攻击2
        let cols: &[usize] = match action {
            NpcAction::Stand => &[2, 1, 3],
            NpcAction::Walk => &[5, 4, 2, 1, 3],
            NpcAction::Attack => &[10, 11, 2, 1],
            NpcAction::Hurt => &[8, 2, 1],
            NpcAction::Dead => &[9, 8, 2],
        };
        let (col, file) = cols
            .iter()
            .copied()
            .filter_map(|i| row.get(i).filter(|f| !f.is_empty()).map(|f| (i, f)))
            .next()?;
        let path = format!("{}\\{}", folder.trim_matches('\\'), file);
        let (total_frames, dirs, interval_ms) = self
            .info
            .get(res_type)
            .and_then(|r| r.get(col))
            .map(|c| parse_info_cell(c))
            .unwrap_or((0, 1, 0));
        let stand_ticks = self.template_stand_ticks.get(template).copied().unwrap_or(0);
        let frame_secs = if interval_ms >= 20 {
            interval_ms as f32 / 1000.0
        } else if stand_ticks > 0 && total_frames > 0 && action == NpcAction::Stand {
            let fpd = (total_frames / dirs.max(1)).max(1);
            (stand_ticks as f32 / 18.0) / fpd as f32
        } else {
            0.09
        };
        Some(NpcStandAnim {
            path,
            dirs: dirs.max(1),
            frame_secs: frame_secs.clamp(0.03, 0.5),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerAction {
    Stand,
    Walk,
    Run,
    Sit,
    Jump,
    Attack,
    Attack2,
    Magic,
    Hurt,
    Dead,
}

/// Body part slot indices matching `男主角部件列表.txt` (`MAX_BODY_PART_SECT = 4`):
/// 0=头部, 1=发型, 4=肩膀, 5=躯体, 6=左手, 7=右手, 8=左手武器, 9=右手武器,
/// 12=马前(MA_HH), 13=马中(MA_HB), 14=马后(MA_HT).
pub const PLAYER_PARTS: [u8; 11] = [0, 1, 4, 5, 6, 7, 8, 9, 12, 13, 14];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerAppearance {
    pub helm: usize,
    pub armor: usize,
    pub weapon: usize,
    /// `Some(horse_idx)` (0-based row in `男主角马前/马中/马后.txt`) when mounted, `None` when unmounted.
    pub horse: Option<usize>,
    /// `0` = Nam (`男主角`, `MA_*`), `1` = Nữ (`女主角`, `FM_*`).
    pub sex: i32,
}

pub struct GenderRes {
    /// `part_id -> equip_idx -> action_name -> spr_vpath`
    part_tables: HashMap<u8, Vec<HashMap<String, String>>>,
    /// `action_name -> shadow spr_vpath`
    shadows: HashMap<String, String>,
    /// `weapon_res_idx -> PlayerAction -> action_name` (unmounted)
    weapon_actions: Vec<HashMap<PlayerAction, String>>,
    /// `weapon_res_idx -> PlayerAction -> action_name` (mounted)
    horse_weapon_actions: Vec<HashMap<PlayerAction, String>>,
    /// 8 directions (`Dir1`..`Dir8`), back-to-front.
    sort_order: [Vec<u8>; 8],
}

impl Default for GenderRes {
    fn default() -> Self {
        let fallback = vec![1, 4, 9, 7, 5, 6, 8, 0];
        Self {
            part_tables: HashMap::new(),
            shadows: HashMap::new(),
            weapon_actions: Vec::new(),
            horse_weapon_actions: Vec::new(),
            sort_order: std::array::from_fn(|_| fallback.clone()),
        }
    }
}

fn resolve_res_vpath(res_path: &str, spr_name: &str) -> String {
    let spr_norm = spr_name.replace('/', "\\");
    if let Some(rest) = spr_norm.strip_prefix("..\\") {
        let base = res_path.rsplit_once('\\').map(|(p, _)| p).unwrap_or(res_path);
        format!("{base}\\{rest}")
    } else {
        format!("{res_path}\\{spr_norm}")
    }
}

fn load_gender_res(
    files: &Files,
    types_hdr: &[String],
    type_row: &[String],
    shadow_role_name: &str,
    default_res_path: &str,
) -> (GenderRes, usize) {
    let mut g = GenderRes::default();
    let res_path = type_row
        .get(2)
        .map(|s| s.trim_matches('\\'))
        .filter(|s| !s.is_empty())
        .unwrap_or(default_res_path);

    if let Some(sort_col) = types_hdr.iter().position(|h| h == "动作贴图顺序表" || h == "ActionRenderOrderTab") {
        if let Some(sort_file) = type_row.get(sort_col).filter(|s| !s.is_empty()) {
            if let Some(sort_txt) = files.text(&format!("settings/npcres/{sort_file}")) {
                if let Some(parsed) = parse_sort_dirs(&sort_txt) {
                    g.sort_order = parsed;
                }
            }
        }
    }

    // Load unmounted weapon -> action table (`武器行为关联表1` / `WeaponActionTab1`)
    if let Some(rel_col) = types_hdr.iter().position(|h| h == "武器行为关联表1" || h == "WeaponActionTab1") {
        if let Some(rel_file) = type_row.get(rel_col).filter(|s| !s.is_empty()) {
            if let Some(rel_txt) = files.text(&format!("settings/npcres/{rel_file}")) {
                let rel_rows = rows(&rel_txt);
                if let Some(hdr) = rel_rows.first() {
                    let col_of = |names: &[&str]| names.iter().find_map(|n| hdr.iter().position(|h| h == *n));
                    let c_stand_fight = col_of(&["战斗站立", "FightStand"]);
                    let c_stand_norm = col_of(&["普通站立2", "NormalStand2", "普通站立1", "NormalStand1"]);
                    let c_walk = col_of(&["普通行走", "NormalWalk", "战斗行走", "FightWalk"]);
                    let c_run = col_of(&["普通跑步", "NormalRun", "战斗跑步", "FightRun"]);
                    let c_sit = col_of(&["打坐", "SitDown"]);
                    let c_jump = col_of(&["跳跃", "JunpFly", "JumpFly"]);
                    let c_attack = col_of(&["攻击1", "Attack1"]);
                    let c_attack2 = col_of(&["攻击2", "Attack2"]);
                    let c_magic = col_of(&["魔法", "Magic"]);
                    let c_hurt = col_of(&["受伤", "Wound"]);
                    let c_dead = col_of(&["死亡", "Die"]);
                    for (w_idx, row) in rel_rows.iter().skip(1).enumerate() {
                        let mut map = HashMap::new();
                        let get_cell = |c: Option<usize>| {
                            c.and_then(|i| row.get(i))
                                .map(|s| s.trim())
                                .filter(|s| !s.is_empty())
                                .map(String::from)
                        };
                        let stand_col = if w_idx == 0 { c_stand_norm } else { c_stand_fight.or(c_stand_norm) };
                        if let Some(v) = get_cell(stand_col) { map.insert(PlayerAction::Stand, v); }
                        if let Some(v) = get_cell(c_walk) { map.insert(PlayerAction::Walk, v); }
                        if let Some(v) = get_cell(c_run) { map.insert(PlayerAction::Run, v); }
                        if let Some(v) = get_cell(c_sit) { map.insert(PlayerAction::Sit, v); }
                        if let Some(v) = get_cell(c_jump) { map.insert(PlayerAction::Jump, v); }
                        if let Some(v) = get_cell(c_attack) { map.insert(PlayerAction::Attack, v); }
                        if let Some(v) = get_cell(c_attack2) { map.insert(PlayerAction::Attack2, v); }
                        if let Some(v) = get_cell(c_magic) { map.insert(PlayerAction::Magic, v); }
                        if let Some(v) = get_cell(c_hurt) { map.insert(PlayerAction::Hurt, v); }
                        if let Some(v) = get_cell(c_dead) { map.insert(PlayerAction::Dead, v); }
                        g.weapon_actions.push(map);
                    }
                }
            }
        }
    }

    // Load mounted weapon -> action table (`武器行为关联表2` / `WeaponActionTab2`)
    if let Some(rel_col) = types_hdr.iter().position(|h| h == "武器行为关联表2" || h == "WeaponActionTab2") {
        if let Some(rel_file) = type_row.get(rel_col).filter(|s| !s.is_empty()) {
            if let Some(rel_txt) = files.text(&format!("settings/npcres/{rel_file}")) {
                let rel_rows = rows(&rel_txt);
                if let Some(hdr) = rel_rows.first() {
                    let col_of = |names: &[&str]| names.iter().find_map(|n| hdr.iter().position(|h| h == *n));
                    let c_stand = col_of(&["战斗站立", "FightStand", "普通站立1", "NormalStand1"]);
                    let c_walk = col_of(&["普通行走", "NormalWalk", "战斗行走", "FightWalk"]);
                    let c_run = col_of(&["普通跑步", "NormalRun", "战斗跑步", "FightRun"]);
                    let c_attack = col_of(&["攻击1", "Attack1"]);
                    let c_attack2 = col_of(&["攻击2", "Attack2"]);
                    let c_magic = col_of(&["魔法", "Magic"]);
                    let c_hurt = col_of(&["受伤", "Wound"]);
                    let c_dead = col_of(&["死亡", "Die"]);
                    for row in rel_rows.iter().skip(1) {
                        let mut map = HashMap::new();
                        let get_cell = |c: Option<usize>| {
                            c.and_then(|i| row.get(i))
                                .map(|s| s.trim())
                                .filter(|s| !s.is_empty())
                                .map(|s| if s == "骑马走路" { "骑马走动".to_string() } else { s.to_string() })
                        };
                        if let Some(v) = get_cell(c_stand) { map.insert(PlayerAction::Stand, v); }
                        if let Some(v) = get_cell(c_walk) { map.insert(PlayerAction::Walk, v); }
                        if let Some(v) = get_cell(c_run) { map.insert(PlayerAction::Run, v); }
                        if let Some(v) = get_cell(c_attack) { map.insert(PlayerAction::Attack, v); }
                        if let Some(v) = get_cell(c_attack2) { map.insert(PlayerAction::Attack2, v); }
                        if let Some(v) = get_cell(c_magic) { map.insert(PlayerAction::Magic, v); }
                        if let Some(v) = get_cell(c_hurt) { map.insert(PlayerAction::Hurt, v); }
                        if let Some(v) = get_cell(c_dead) { map.insert(PlayerAction::Dead, v); }
                        g.horse_weapon_actions.push(map);
                    }
                }
            }
        }
    }

    let part_names: &[(u8, &[&str])] = &[
        (0u8, &["Head", "头部"]),
        (1u8, &["Hair", "发型"]),
        (4u8, &["Shoulder", "肩膀"]),
        (5u8, &["Body", "躯体"]),
        (6u8, &["LeftHand", "左手"]),
        (7u8, &["RightHead", "RightHand", "右手"]),
        (8u8, &["LeftWeapon", "左手武器"]),
        (9u8, &["RightWeapon", "右手武器"]),
        (12u8, &["HorseFront", "马前"]),
        (13u8, &["HorseMiddle", "马中"]),
        (14u8, &["HorseBack", "马后"]),
    ];

    let mut total_sprites = 0usize;
    for &(part_id, col_candidates) in part_names {
        let Some(col) = col_candidates
            .iter()
            .find_map(|c| types_hdr.iter().position(|h| h == *c))
        else {
            continue;
        };
        let Some(tbl_file) = type_row.get(col).filter(|s| !s.is_empty()) else { continue };
        let Some(tbl_txt) = files.text(&format!("settings/npcres/{tbl_file}")) else { continue };
        let tbl = rows(&tbl_txt);
        let Some(hdr) = tbl.first() else { continue };
        let mut equip_rows = Vec::with_capacity(tbl.len().saturating_sub(1));
        for row in tbl.iter().skip(1) {
            let mut act_map = HashMap::new();
            for (act_col, act_name) in hdr.iter().enumerate().skip(1) {
                if act_name.is_empty() {
                    continue;
                }
                let Some(spr_name) = row.get(act_col).filter(|s| !s.is_empty()) else { continue };
                let vpath = resolve_res_vpath(res_path, spr_name);
                if files.exists(&vpath) {
                    act_map.insert(act_name.clone(), vpath);
                    total_sprites += 1;
                }
            }
            equip_rows.push(act_map);
        }
        // Append extended horse rows 011..014 (shared in spr\npcres\man\)
        if matches!(part_id, 12 | 13 | 14) && equip_rows.len() == 10 {
            let prefix = match part_id {
                12 => "MA_HH",
                13 => "MA_HB",
                _ => "MA_HT",
            };
            let act_pairs = [
                ("骑马站立", "RD01"),
                ("RideStand", "RD01"),
                ("骑马走动", "HW01"),
                ("RideWalk", "HW01"),
                ("骑马跑步", "HR01"),
                ("RideRun", "HR01"),
                ("骑马攻击劈", "HA01"),
                ("RideCut", "HA01"),
                ("骑马攻击刺", "HA02"),
                ("RidePuncture", "HA02"),
                ("骑马魔法", "HM01"),
                ("RideMagic", "HM01"),
                ("骑马受伤", "HI01"),
                ("RideWound", "HI01"),
                ("骑马死亡", "HD01"),
                ("RideDie", "HD01"),
            ];
            for num in 11..=14 {
                let mut act_map = HashMap::new();
                for (act_name, code) in act_pairs {
                    let vpath = format!("spr\\npcres\\man\\{prefix}_{num:03}_{code}.spr");
                    if files.exists(&vpath) {
                        act_map.insert(act_name.to_string(), vpath);
                        total_sprites += 1;
                    }
                }
                equip_rows.push(act_map);
            }
        }
        g.part_tables.insert(part_id, equip_rows);
    }

    if let Some(sh_txt) = files.text("settings/npcres/主角动作阴影对应表.txt") {
        let sh_rows = rows(&sh_txt);
        if let (Some(hdr), Some(row)) = (
            sh_rows.first(),
            sh_rows.iter().skip(1).find(|r| r.first().map(|s| s.as_str()) == Some(shadow_role_name)),
        ) {
            for (col, act_name) in hdr.iter().enumerate().skip(1) {
                if act_name.is_empty() {
                    continue;
                }
                let Some(spr_name) = row.get(col).filter(|s| !s.is_empty()) else { continue };
                let vpath = resolve_res_vpath(res_path, spr_name);
                if files.exists(&vpath) {
                    g.shadows.insert(act_name.clone(), vpath);
                }
            }
        }
    }
    (g, total_sprites)
}

#[derive(Resource)]
pub struct PlayerRes {
    male: GenderRes,
    female: GenderRes,
    /// 1-based row -> 0-based part table row index (value - 2), matching `KItemChangeRes.cpp`
    helm_res_tbl: Vec<Option<usize>>,
    armor_res_tbl: Vec<Option<usize>>,
    melee_res_tbl: Vec<Option<usize>>,
    range_res_tbl: Vec<Option<usize>>,
    horse_res_tbl: Vec<Option<usize>>,
    /// `(part_pos, equip_id_1based)` -> 0-based part table row index (raw - 2), matching
    /// `KItemChangeRes::LoadGoldEquipRes` (`0x08071260`) & `LoadEquipRes` (`0x080710b0`).
    gold_equip_res_tbl: HashMap<(u16, u16), usize>,
    pub default_helm: usize,
    pub default_armor: usize,
    pub default_weapon: usize,
    pub stand_secs: f32,
    pub walk_secs: f32,
    pub run_secs: f32,
    pub attack_frame: i32,
    pub cast_frame: i32,
}

impl Default for PlayerRes {
    fn default() -> Self {
        Self {
            male: GenderRes::default(),
            female: GenderRes::default(),
            helm_res_tbl: Vec::new(),
            armor_res_tbl: Vec::new(),
            melee_res_tbl: Vec::new(),
            range_res_tbl: Vec::new(),
            horse_res_tbl: Vec::new(),
            gold_equip_res_tbl: HashMap::new(),
            default_helm: 18,
            default_armor: 18,
            default_weapon: 0,
            stand_secs: 25.0 / 18.0,
            walk_secs: 12.0 / 18.0,
            run_secs: 14.0 / 18.0,
            attack_frame: 18,
            cast_frame: 18,
        }
    }
}

fn load_change_res_table(files: &Files, vpath: &str) -> Vec<Option<usize>> {
    let Some(text) = files.text(vpath) else {
        return Vec::new();
    };
    text.lines()
        .map(|line| {
            line.trim_end_matches('\r')
                .split('\t')
                .nth(1)
                .and_then(|s| s.trim().parse::<isize>().ok())
                .map(|v| (v - 2).max(0) as usize)
        })
        .collect()
}

fn lookup_change_res(tbl: &[Option<usize>], row_1based: usize, fallback: usize) -> usize {
    if row_1based == 0 {
        return fallback;
    }
    tbl.get(row_1based - 1).copied().flatten().unwrap_or(fallback)
}

/// Parses `settings/item/GoldEquipRes.txt`, matching `KItemChangeRes::LoadEquipRes` (`0x080710b0`):
/// - Col 1: 1-based item index (`equip_id`)
/// - Col 2: raw res index (blank defaults to `2` via `GetInteger(row, 2, 2, &res)`), stored as `(raw - 2).max(0)`
/// - Col 3: part position (`part_pos`, default `0`)
fn parse_gold_equip_res(text: &str) -> HashMap<(u16, u16), usize> {
    let mut map = HashMap::new();
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
        let equip_id: u16 = match cols.first().and_then(|s| s.trim().parse().ok()) {
            Some(v) if v > 0 => v,
            _ => continue,
        };
        let raw_res: isize = cols
            .get(1)
            .and_then(|s| {
                let t = s.trim();
                if t.is_empty() { None } else { t.parse().ok() }
            })
            .unwrap_or(2);
        let part_pos: u16 = cols
            .get(2)
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);
        map.insert((part_pos, equip_id), (raw_res - 2).max(0) as usize);
    }
    map
}

fn load_gold_equip_res_table(files: &Files) -> HashMap<(u16, u16), usize> {
    files
        .text("settings/item/GoldEquipRes.txt")
        .or_else(|| files.text("settings/item/004/GoldEquipRes.txt"))
        .map(|text| parse_gold_equip_res(&text))
        .unwrap_or_default()
}

fn parse_sort_dirs(text: &str) -> Option<[Vec<u8>; 8]> {
    let mut in_default = false;
    let mut dirs: [Option<Vec<u8>>; 8] = Default::default();
    for line in text.lines() {
        let line = line.trim();
        if let Some(sec) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            in_default = sec.eq_ignore_ascii_case("DEFAULT");
            continue;
        }
        if !in_default {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim();
        if let Some(num) = k.strip_prefix("Dir").and_then(|n| n.parse::<usize>().ok()) {
            if (1..=8).contains(&num) {
                let order: Vec<u8> = v
                    .split(',')
                    .filter_map(|s| s.trim().parse::<i32>().ok())
                    .filter(|&id| id >= 0 && id < 16)
                    .map(|id| id as u8)
                    .collect();
                if !order.is_empty() {
                    dirs[num - 1] = Some(order);
                }
            }
        }
    }
    let fallback = vec![1, 4, 9, 7, 5, 6, 8, 0];
    Some(std::array::from_fn(|i| dirs[i].clone().unwrap_or_else(|| fallback.clone())))
}

impl PlayerRes {
    pub fn load(files: &Files) -> Self {
        let mut out = Self::default();

        if let Some(bv) = files.text("settings/npc/player/BaseValue.ini") {
            let sections = crate::ui::parse_ini(&bv);
            if let Some(common) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Common")) {
                out.attack_frame = (common.num("AttackFrame").unwrap_or(18.0).round() as i32).max(1);
                out.cast_frame = (common.num("CastFrame").unwrap_or(18.0).round() as i32).max(1);
            }
            if let Some(male) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Male")) {
                out.stand_secs = male.num("StandFrame").unwrap_or(25.0).max(1.0) / 18.0;
                out.walk_secs = male.num("WalkFrame").unwrap_or(12.0).max(1.0) / 18.0;
                out.run_secs = male.num("RunFrame").unwrap_or(14.0).max(1.0) / 18.0;
            }
        }

        out.helm_res_tbl = load_change_res_table(files, "settings/item/HelmRes.txt");
        out.armor_res_tbl = load_change_res_table(files, "settings/item/ArmorRes.txt");
        out.melee_res_tbl = load_change_res_table(files, "settings/item/MeleeRes.txt");
        out.range_res_tbl = load_change_res_table(files, "settings/item/RangeRes.txt");
        out.horse_res_tbl = load_change_res_table(files, "settings/item/HorseRes.txt");
        out.gold_equip_res_tbl = load_gold_equip_res_table(files);
        out.default_helm = lookup_change_res(&out.helm_res_tbl, 2, 18);
        out.default_armor = lookup_change_res(&out.armor_res_tbl, 2, 18);
        out.default_weapon = lookup_change_res(&out.melee_res_tbl, 2, 0);

        let Some(types_txt) = files.text("settings/npcres/人物类型.txt") else {
            return out;
        };
        let types_rows = rows(&types_txt);
        let Some(types_hdr) = types_rows.first() else {
            return out;
        };
        let mut male_sprites = 0usize;
        if let Some(man_row) = types_rows
            .iter()
            .skip(1)
            .find(|r| matches!(r.first().map(|s| s.as_str()), Some("男主角") | Some("MainMan")))
        {
            let key_name = man_row.first().map(|s| s.as_str()).unwrap_or("男主角");
            let (g, n) = load_gender_res(files, types_hdr, man_row, key_name, "spr\\npcres\\man");
            out.male = g;
            male_sprites = n;
        }
        let mut female_sprites = 0usize;
        if let Some(woman_row) = types_rows
            .iter()
            .skip(1)
            .find(|r| matches!(r.first().map(|s| s.as_str()), Some("女主角") | Some("MainLady")))
        {
            let key_name = woman_row.first().map(|s| s.as_str()).unwrap_or("女主角");
            let (g, n) = load_gender_res(files, types_hdr, woman_row, key_name, "spr\\npcres\\woman");
            out.female = g;
            female_sprites = n;
        }

        info!(
            "player res loaded: {} male + {} female part sprites, {} shadows, {} weapon action sets",
            male_sprites,
            female_sprites,
            out.male.shadows.len() + out.female.shadows.len(),
            out.male.weapon_actions.len()
        );
        out
    }

    fn gender(&self, sex: i32) -> &GenderRes {
        if sex != 0 { &self.female } else { &self.male }
    }

    pub fn default_appearance(&self) -> PlayerAppearance {
        PlayerAppearance {
            helm: self.default_helm,
            armor: self.default_armor,
            weapon: self.default_weapon,
            horse: None,
            sex: 0,
        }
    }

    /// Mirrors `KItemChangeRes::GetHelmRes(nParti, nLevel)`.
    pub fn helm_res(&self, particular: u8, level: i32) -> usize {
        if level <= 0 {
            return self.default_helm;
        }
        let row = particular as usize * 10 + level as usize + 2;
        lookup_change_res(&self.helm_res_tbl, row, self.default_helm)
    }

    /// Mirrors `KItemChangeRes::GetArmorRes(nParti, nLevel)`.
    pub fn armor_res(&self, particular: u8, level: i32) -> usize {
        if level <= 0 {
            return self.default_armor;
        }
        let row = particular as usize * 10 + level as usize + 2;
        lookup_change_res(&self.armor_res_tbl, row, self.default_armor)
    }

    /// Mirrors `KItemChangeRes::GetWeaponRes(nDetail, nParti, nLevel)`.
    pub fn weapon_res(&self, detail: u8, particular: u8, level: i32) -> usize {
        if level <= 0 {
            return self.default_weapon;
        }
        let row = particular as usize * 10 + level as usize + 2;
        match detail {
            0 => lookup_change_res(&self.melee_res_tbl, row, self.default_weapon),
            1 => lookup_change_res(&self.range_res_tbl, row.saturating_sub(1), self.default_weapon),
            _ => self.default_weapon,
        }
    }

    /// Mirrors `KItemChangeRes::GetGoldEquipRes(nItemIndex, nPartPos)` (`0x08070dc0`)
    /// and `GetEquipRes` (`0x08070cf0`): looks up `(part_pos, gold_id)` where `gold_id` is 1-based,
    /// falling back to `(0, gold_id)` when `part_pos != 0`.
    pub fn gold_equip_res(&self, gold_id: u16, part_pos: u16) -> Option<usize> {
        if gold_id == 0 {
            return None;
        }
        self.gold_equip_res_tbl
            .get(&(part_pos, gold_id))
            .or_else(|| (part_pos != 0).then(|| self.gold_equip_res_tbl.get(&(0, gold_id))).flatten())
            .copied()
    }

    /// Mirrors `KItemChangeRes::GetHorseRes(nParti, nLevel)` (`HorseRes.txt` value - 2).
    pub fn horse_res(&self, particular: u8, level: i32) -> Option<usize> {
        if level <= 0 {
            return None;
        }
        let row = particular as usize * 10 + level as usize + 2;
        self.horse_res_tbl.get(row.checked_sub(1)?).copied().flatten()
    }

    /// Resolve 0-based horse row index matching `KItemChangeRes::GetHorseRes` (`HorseRes.txt` value - 2):
    /// Uses `HorseRes.txt` (`particular`, `level`) first, falling back to icon/name for legacy stub horses
    /// (e.g. `level = 60/80` from `ItemCatalog::make_horse`).
    pub fn horse_res_from_item(&self, particular: u8, level: i32, icon: &str, name: &str) -> usize {
        if let Some(res) = self.horse_res(particular, level) {
            return res;
        }
        let ic = icon.to_ascii_lowercase();
        if ic.contains("horse012") || name.contains("照夜") || name.contains("Chiếu Dạ") {
            return 1; // Chiếu Dạ Ngọc Sư Tử (HorseRes=3 -> 1 -> MA_HH_002)
        }
        if ic.contains("horse011") || name.contains("赤兔") || name.contains("Xích Thố") {
            return 0; // Xích Thố (HorseRes=2 -> 0 -> MA_HH_001)
        }
        if ic.contains("horse008") || name.contains("的卢") || name.contains("Đích Lô") {
            return 2; // Đích Lô (HorseRes=4 -> 2 -> MA_HH_003)
        }
        if ic.contains("horse009") || name.contains("Hắc Mã") {
            return 3; // Hắc Mã (HorseRes=5 -> 3 -> MA_HH_004)
        }
        if ic.contains("horse001") || name.contains("Thanh Thông") || name.contains("Thanh Mã") {
            return 4; // Thanh Thông / Thanh Mã (HorseRes=6 -> 4 -> MA_HH_005)
        }
        if ic.contains("horse010") || name.contains("乌云") || name.contains("Ô Vân") {
            return 5; // Ô Vân Đạp Tuyết (HorseRes=7 -> 5 -> MA_HH_006)
        }
        if ic.contains("horse002") || name.contains("Hồng Mã") {
            return 6; // Hồng Mã (HorseRes=8 -> 6 -> MA_HH_007)
        }
        if ic.contains("horse007") || name.contains("Bạch Mã") {
            return 7; // Bạch Mã (HorseRes=9 -> 7 -> MA_HH_008)
        }
        if ic.contains("horse003") || name.contains("Hoàng Mã") {
            return 8; // Hoàng Mã (HorseRes=10 -> 8 -> MA_HH_009)
        }
        if ic.contains("horse005") || name.contains("绝影") || name.contains("Tuyệt") {
            return 9; // Tuyệt Ảnh (HorseRes=11 -> 9 -> MA_HH_010)
        }
        // Default fallback
        1
    }

    pub fn appearance_from_equipped(
        &self,
        helm: Option<(u8, i32)>,
        armor: Option<(u8, i32)>,
        weapon: Option<(u8, u8, i32)>,
        horse: Option<usize>,
        sex: i32,
    ) -> PlayerAppearance {
        self.appearance_from_equipped_with_gold(helm, armor, weapon, (0, 0, 0), horse, sex)
    }

    /// `KItemList::GetFeatureType` (`0x08077410`): a Hoàng Kim item has its own part, whatever
    /// its kind and level. `gold_ids` has the ids of the helm, the armour and the weapon.
    /// All rows of the table have part position 0.
    pub fn appearance_from_equipped_with_gold(
        &self,
        helm: Option<(u8, i32)>,
        armor: Option<(u8, i32)>,
        weapon: Option<(u8, u8, i32)>,
        gold_ids: (u16, u16, u16),
        horse: Option<usize>,
        sex: i32,
    ) -> PlayerAppearance {
        let (helm_gold, armor_gold, weapon_gold) = gold_ids;
        PlayerAppearance {
            helm: self
                .gold_equip_res(helm_gold, 0)
                .or_else(|| helm.map(|(p, lv)| self.helm_res(p, lv)))
                .unwrap_or(self.default_helm),
            armor: self
                .gold_equip_res(armor_gold, 0)
                .or_else(|| armor.map(|(p, lv)| self.armor_res(p, lv)))
                .unwrap_or(self.default_armor),
            weapon: self
                .gold_equip_res(weapon_gold, 0)
                .or_else(|| weapon.map(|(d, p, lv)| self.weapon_res(d, p, lv)))
                .unwrap_or(self.default_weapon),
            horse,
            sex,
        }
    }

    fn action_name(&self, sex: i32, weapon: usize, action: PlayerAction, mounted: bool) -> &str {
        let g = self.gender(sex);
        if mounted {
            if let Some(name) = g
                .horse_weapon_actions
                .get(weapon)
                .and_then(|m| m.get(&action))
            {
                return name.as_str();
            }
            return match action {
                PlayerAction::Stand | PlayerAction::Sit | PlayerAction::Jump => "骑马站立",
                PlayerAction::Walk => "骑马走动",
                PlayerAction::Run => "骑马跑步",
                PlayerAction::Attack => "骑马攻击劈",
                PlayerAction::Attack2 => "骑马攻击刺",
                PlayerAction::Magic => "骑马魔法",
                PlayerAction::Hurt => "骑马受伤",
                PlayerAction::Dead => "骑马死亡",
            };
        }
        if let Some(name) = g
            .weapon_actions
            .get(weapon)
            .and_then(|m| m.get(&action))
        {
            return name.as_str();
        }
        match action {
            PlayerAction::Stand => "空手站立1",
            PlayerAction::Walk => "空手走路",
            PlayerAction::Run => "空手跑步",
            PlayerAction::Sit => "打坐",
            PlayerAction::Jump => "跳跃",
            PlayerAction::Attack | PlayerAction::Attack2 => "空手攻击",
            PlayerAction::Magic => "空手魔法",
            PlayerAction::Hurt => "空手受伤",
            PlayerAction::Dead => "空手死亡",
        }
    }

    fn fallback_action(action: PlayerAction) -> Option<PlayerAction> {
        match action {
            PlayerAction::Jump => Some(PlayerAction::Run),
            PlayerAction::Attack2 => Some(PlayerAction::Attack),
            PlayerAction::Sit
            | PlayerAction::Attack
            | PlayerAction::Magic
            | PlayerAction::Hurt
            | PlayerAction::Dead => Some(PlayerAction::Stand),
            _ => None,
        }
    }

    /// Similar combat poses to try on the SAME `equip_idx` before ever falling back to `Stand`
    /// (prevents female armors lacking `AT04..07` / `MG04..05` loose SPRs from freezing in stand).
    fn combat_action_fallbacks(action_name: &str) -> &'static [&'static str] {
        match action_name {
            "长武器戳" => &["短武器刺", "空手攻击"],
            "长武器劈" => &["短武器砍", "空手攻击"],
            "双武器划" => &["短武器砍", "空手攻击"],
            "双武器砸" => &["短武器刺", "空手攻击"],
            "长武器魔法" | "双武器魔法" => &["短武器魔法", "空手魔法"],
            "骑马攻击刺" => &["骑马攻击劈"],
            "骑马攻击劈" => &["骑马攻击刺"],
            "暗器投掷" => &["空手魔法", "空手攻击"],
            "短武器砍" => &["短武器刺", "空手攻击"],
            "短武器刺" => &["短武器砍", "空手攻击"],
            "短武器魔法" => &["空手魔法"],
            "RangeWPuncture" => &["MeleeWPuncture", "FreeAttack"],
            "RangeWCut" => &["MeleeWCut", "FreeAttack"],
            "DoubleWPull" => &["MeleeWCut", "FreeAttack"],
            "DoubleWPound" => &["MeleeWPuncture", "FreeAttack"],
            "RangeWMagic" | "DoubleWMagic" => &["MeleeWMagic", "FreeMagic"],
            "RidePuncture" => &["RideCut"],
            "RideCut" => &["RidePuncture"],
            "DartThrow" => &["FreeMagic", "FreeAttack"],
            "MeleeWCut" => &["MeleeWPuncture", "FreeAttack"],
            "MeleeWPuncture" => &["MeleeWCut", "FreeAttack"],
            "MeleeWMagic" => &["FreeMagic"],
            _ => &[],
        }
    }

    fn lookup_part(&self, sex: i32, part_id: u8, equip_idx: usize, action_name: &str) -> Option<&str> {
        self.gender(sex)
            .part_tables
            .get(&part_id)?
            .get(equip_idx)?
            .get(action_name)
            .map(String::as_str)
    }

    pub fn part_path(&self, action: PlayerAction, part_id: u8, app: PlayerAppearance) -> Option<&str> {
        let mounted = app.horse.is_some();
        let sex = app.sex;
        let (equip_idx, default_idx, allow_default_fallback) = match part_id {
            0 | 1 => (app.helm, self.default_helm, true),
            4 => (app.armor, self.default_armor, false),
            5 | 6 | 7 => (app.armor, self.default_armor, true),
            8 | 9 => (app.weapon, self.default_weapon, false),
            12 | 13 | 14 => (app.horse?, 1, true),
            _ => return None,
        };

        let primary = self.action_name(sex, app.weapon, action, mounted);
        if let Some(p) = self.lookup_part(sex, part_id, equip_idx, primary) {
            return Some(p);
        }
        // Keep the player's exact equipped armor/weapon animating with a closely related combat pose
        // (e.g. female armor missing AT04..07 loose SPRs uses AT02/AT03 on the same dress) before Stand.
        for &alt in Self::combat_action_fallbacks(primary) {
            if let Some(p) = self.lookup_part(sex, part_id, equip_idx, alt) {
                return Some(p);
            }
        }
        if let Some(fb_act) = Self::fallback_action(action) {
            let fb_name = self.action_name(sex, app.weapon, fb_act, mounted);
            if let Some(p) = self.lookup_part(sex, part_id, equip_idx, fb_name) {
                return Some(p);
            }
            if let Some(fb2) = Self::fallback_action(fb_act) {
                let fb2_name = self.action_name(sex, app.weapon, fb2, mounted);
                if let Some(p) = self.lookup_part(sex, part_id, equip_idx, fb2_name) {
                    return Some(p);
                }
            }
        }
        if app.weapon != 0 && part_id < 8 {
            let unarmed = self.action_name(sex, 0, action, mounted);
            if let Some(p) = self.lookup_part(sex, part_id, equip_idx, unarmed) {
                return Some(p);
            }
            if let Some(fb_act) = Self::fallback_action(action) {
                let unarmed_fb = self.action_name(sex, 0, fb_act, mounted);
                if let Some(p) = self.lookup_part(sex, part_id, equip_idx, unarmed_fb) {
                    return Some(p);
                }
            }
        }
        if allow_default_fallback && equip_idx != default_idx {
            if let Some(p) = self.lookup_part(sex, part_id, default_idx, primary) {
                return Some(p);
            }
            let unarmed = self.action_name(sex, 0, action, mounted);
            if let Some(p) = self.lookup_part(sex, part_id, default_idx, unarmed) {
                return Some(p);
            }
            if let Some(fb_act) = Self::fallback_action(action) {
                let unarmed_fb = self.action_name(sex, 0, fb_act, mounted);
                if let Some(p) = self.lookup_part(sex, part_id, default_idx, unarmed_fb) {
                    return Some(p);
                }
            }
        }
        // Final mounted fallback: if a specific armor/helm lacks a riding action sprite, use row 0 (novice) riding sprite
        if mounted && part_id < 8 && equip_idx != 0 {
            if let Some(p) = self.lookup_part(sex, part_id, 0, primary) {
                return Some(p);
            }
        }
        None
    }

    pub fn shadow_path(&self, action: PlayerAction, weapon: usize, mounted: bool, sex: i32) -> Option<&str> {
        let g = self.gender(sex);
        let primary = self.action_name(sex, weapon, action, mounted);
        if let Some(p) = g.shadows.get(primary) {
            return Some(p.as_str());
        }
        if let Some(fb_act) = Self::fallback_action(action) {
            let fb_name = self.action_name(sex, weapon, fb_act, mounted);
            if let Some(p) = g.shadows.get(fb_name) {
                return Some(p.as_str());
            }
        }
        let unarmed = self.action_name(sex, 0, action, false);
        g.shadows
            .get(unarmed)
            .or_else(|| g.shadows.get("空手站立1"))
            .or_else(|| self.male.shadows.get("空手站立1"))
            .map(String::as_str)
    }

    pub fn cycle_secs(&self, action: PlayerAction) -> f32 {
        match action {
            PlayerAction::Stand => self.stand_secs,
            PlayerAction::Walk => self.walk_secs,
            PlayerAction::Run => self.run_secs,
            PlayerAction::Sit => 15.0 / 18.0,
            PlayerAction::Jump => 14.0 / 18.0,
            PlayerAction::Attack | PlayerAction::Attack2 | PlayerAction::Magic => 12.0 / 18.0,
            PlayerAction::Hurt => 10.0 / 18.0,
            PlayerAction::Dead => 14.0 / 18.0,
        }
    }

    /// True SPR-derived duration (at authentic 18 FPS) for combat/cast animations so every swing
    /// or spell pose plays smoothly from frame 0 to its final frame.
    pub fn action_cycle_secs(&self, action: PlayerAction, app: PlayerAppearance, files: &Files) -> f32 {
        if matches!(action, PlayerAction::Attack | PlayerAction::Attack2 | PlayerAction::Magic) {
            if let Some(path) = self.part_path(action, 5, app) {
                if let Some(spr) = files.spr(path) {
                    let dirs = (spr.directions as usize).max(1);
                    let fpd = (spr.frames.len() / dirs).max(1);
                    return (fpd as f32 / 18.0).clamp(0.42, 0.85);
                }
            }
        }
        self.cycle_secs(action)
    }

    pub fn layer_rank_for(&self, sex: i32, dir8: usize, part_id: u8) -> usize {
        let order = &self.gender(sex).sort_order[dir8 % 8];
        order.iter().position(|&id| id == part_id).unwrap_or(order.len())
    }

    pub fn layer_rank(&self, dir8: usize, part_id: u8) -> usize {
        self.layer_rank_for(0, dir8, part_id)
    }
}

/// Map screen-space movement vector `(vx, vy_screen)` (down positive) to 8 directions:
/// 0=S, 1=SW, 2=W, 3=NW, 4=N, 5=NE, 6=E, 7=SE.
pub fn dir8_from_screen(vx: f32, vy_screen: f32) -> usize {
    let angle = (-vx).atan2(vy_screen).rem_euclid(std::f32::consts::TAU);
    ((angle / std::f32::consts::TAU) * 8.0).round() as usize % 8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn dir8_maps_all_compass_directions() {
        assert_eq!(dir8_from_screen(0.0, 1.0), 0);   // S
        assert_eq!(dir8_from_screen(-1.0, 1.0), 1);  // SW
        assert_eq!(dir8_from_screen(-1.0, 0.0), 2);  // W
        assert_eq!(dir8_from_screen(-1.0, -1.0), 3); // NW
        assert_eq!(dir8_from_screen(0.0, -1.0), 4);  // N
        assert_eq!(dir8_from_screen(1.0, -1.0), 5);  // NE
        assert_eq!(dir8_from_screen(1.0, 0.0), 6);   // E
        assert_eq!(dir8_from_screen(1.0, 1.0), 7);   // SE
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn hoang_kim_items_have_their_own_parts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        let res = PlayerRes::load(&files);
        if res.gold_equip_res_tbl.is_empty() {
            return;
        }
        let worn = |ids, sex| res.appearance_from_equipped_with_gold(Some((0, 1)), Some((0, 1)), Some((0, 0, 1)), ids, None, sex);
        let plain = res.appearance_from_equipped(Some((0, 1)), Some((0, 1)), Some((0, 0, 1)), None, 0);
        // Rows 1, 2 and 6 of `GoldEquipRes.txt` are 4, 4 and 29; the parts start at 2.
        let gold = worn((1, 2, 6), 0);
        assert_eq!((gold.helm, gold.armor, gold.weapon), (2, 2, 27));
        assert_eq!(worn((0, 2, 0), 0), PlayerAppearance { armor: 2, ..plain });

        // Kind of each row of `goldequip.txt`: 0-1 weapon, 2 armour, 7 helm.
        let items = files
            .text("settings/item/goldequip.txt")
            .or_else(|| {
                let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../data/server/settings/item/004/goldequip.txt");
                std::fs::read(&p).ok().map(|b| jx_data::decode_text_utf8_first(&b))
            })
            .expect("goldequip.txt");
        for (id, line) in items.lines().enumerate().skip(1) {
            let (slot, part) = match line.split('\t').nth(2) {
                Some("0" | "1") => (2, 7),
                Some("2") => (1, 5),
                Some("7") => (0, 0),
                _ => continue,
            };
            let mut ids = [0u16; 3];
            ids[slot] = id as u16;
            for sex in [0, 1] {
                let path = res.part_path(PlayerAction::Stand, part, worn(ids.into(), sex));
                assert!(path.is_some(), "gold id {id}, sex {sex}: no part {part}");
            }
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn loads_novice_player_and_baling_npcs_from_client_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let player = PlayerRes::load(&files);
        let novice = player.default_appearance();
        for action in [PlayerAction::Stand, PlayerAction::Walk, PlayerAction::Run, PlayerAction::Sit] {
            assert!(player.shadow_path(action, novice.weapon, false, 0).is_some(), "missing shadow for {action:?}");
            for part_id in [0u8, 1, 5, 6, 7] {
                assert!(
                    player.part_path(action, part_id, novice).is_some(),
                    "missing part {part_id} for {action:?}"
                );
            }
            assert!(player.part_path(action, 4, novice).is_none(), "novice tunic has no shoulder sprite");
        }
        // Equipping helm (particular=0, lv=1), armor (particular=0, lv=1), and melee sword (detail=0, particular=0, lv=1)
        // changes body/head sprites away from novice and adds right-hand weapon sprite.
        let armed = player.appearance_from_equipped(Some((0, 1)), Some((0, 1)), Some((0, 0, 1)), None, 0);
        assert_ne!(armed.helm, novice.helm);
        assert_ne!(armed.armor, novice.armor);
        assert_ne!(armed.weapon, novice.weapon);
        assert_ne!(
            player.part_path(PlayerAction::Stand, 5, armed),
            player.part_path(PlayerAction::Stand, 5, novice)
        );
        assert_ne!(
            player.part_path(PlayerAction::Stand, 0, armed),
            player.part_path(PlayerAction::Stand, 0, novice)
        );
        assert!(
            player.part_path(PlayerAction::Stand, 9, armed).is_some(),
            "equipped sword should resolve right-hand weapon sprite"
        );
        // Mounted Chiếu Dạ Ngọc Sư Tử (row 1 = MA_HH_002/MA_HB_002/MA_HT_002)
        let mounted = player.appearance_from_equipped(Some((0, 1)), Some((0, 1)), Some((0, 0, 1)), Some(1), 0);
        for part_id in [12u8, 13, 14] {
            assert!(
                player.part_path(PlayerAction::Run, part_id, mounted).is_some(),
                "missing mounted horse layer {part_id} for Run"
            );
        }
        // Female character (sex=1): FM_* body parts + shared 3-layer horse riding
        let female_mounted = player.appearance_from_equipped(Some((0, 1)), Some((0, 1)), Some((0, 0, 1)), Some(1), 1);
        let f_body = player.part_path(PlayerAction::Run, 5, female_mounted).expect("female mounted body");
        assert!(f_body.contains("FM_BD"), "expected FM_BD female sprite, got {f_body}");
        for part_id in [12u8, 13, 14] {
            assert!(
                player.part_path(PlayerAction::Run, part_id, female_mounted).is_some(),
                "missing female mounted horse layer {part_id}"
            );
        }
        // Facing south (Dir1): hair (1) draws before head (0)
        assert!(player.layer_rank(0, 1) < player.layer_rank(0, 0));
        // Dir5 (index 4): left hand (6) draws before right hand (7)
        assert!(player.layer_rank(4, 6) < player.layer_rank(4, 7));

        let npcs = NpcTables::load(&files);
        let smith = npcs.stand_anim(198).expect("blacksmith template 198");
        assert_eq!(smith.dirs, 1);
        let child = npcs.stand_anim(360).expect("child template 360");
        assert_eq!(child.dirs, 8);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn combat_cast_animations_are_distinct_across_weapons_and_sects() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let player = PlayerRes::load(&files);
        let catalog = crate::hud_ui::SkillCatalog::load(&files);

        // Helper: resolve body SPR for a weapon (detail, particular, lv), sex, mount, and action.
        let body_spr = |weapon: Option<(u8, u8, i32)>, horse: Option<usize>, sex: i32, act: PlayerAction| -> String {
            let app = player.appearance_from_equipped(Some((0, 1)), Some((0, 1)), weapon, horse, sex);
            player
                .part_path(act, 5, app)
                .unwrap_or_else(|| panic!("missing body spr for weapon={weapon:?} horse={horse:?} sex={sex} act={act:?}"))
                .to_string()
        };

        // 1) Distinct weapon classes produce distinct authentic Attack (AT01..AT07/MG01) & Attack2 & Magic SPRs
        let sword_at1 = body_spr(Some((0, 0, 1)), None, 0, PlayerAction::Attack);   // AT02 (短武器刺)
        let sword_at2 = body_spr(Some((0, 0, 1)), None, 0, PlayerAction::Attack2);  // AT03 (短武器砍)
        let sword_mg = body_spr(Some((0, 0, 1)), None, 0, PlayerAction::Magic);     // MG03 (短武器魔法)
        let blade_at1 = body_spr(Some((0, 1, 1)), None, 0, PlayerAction::Attack);   // AT03 (短武器砍)
        let staff_at1 = body_spr(Some((0, 2, 1)), None, 0, PlayerAction::Attack);   // AT05 (长武器劈)
        let spear_at1 = body_spr(Some((0, 3, 1)), None, 0, PlayerAction::Attack);   // AT04 (长武器戳)
        let hammer_at1 = body_spr(Some((0, 4, 1)), None, 0, PlayerAction::Attack);  // AT07 (双武器砸)
        let dual_at1 = body_spr(Some((0, 5, 1)), None, 0, PlayerAction::Attack);    // AT06 (双武器划)
        let dart_at1 = body_spr(Some((1, 0, 1)), None, 0, PlayerAction::Attack);    // MG01 (暗器投掷)
        let unarmed_mg = body_spr(None, None, 0, PlayerAction::Magic);              // MG02 (空手魔法)

        assert!(sword_at1.contains("AT02"), "sword Attack1 should be AT02, got {sword_at1}");
        assert!(sword_at2.contains("AT03"), "sword Attack2 should be AT03, got {sword_at2}");
        assert!(sword_mg.contains("MG03"), "sword Magic should be MG03, got {sword_mg}");
        assert!(blade_at1.contains("AT03"), "blade Attack1 should be AT03, got {blade_at1}");
        assert!(staff_at1.contains("AT05"), "staff Attack1 should be AT05, got {staff_at1}");
        assert!(spear_at1.contains("AT04"), "spear Attack1 should be AT04, got {spear_at1}");
        assert!(hammer_at1.contains("AT07"), "hammer Attack1 should be AT07, got {hammer_at1}");
        assert!(dual_at1.contains("AT06"), "dual-blade Attack1 should be AT06, got {dual_at1}");
        assert!(dart_at1.contains("MG01"), "Tangmen ranged Attack1 should be MG01, got {dart_at1}");
        assert!(unarmed_mg.contains("MG02"), "unarmed Magic should be MG02, got {unarmed_mg}");

        // 2) Mounted combat distinguishes Attack (HA01 cleave), Attack2 (HA02 thrust), and Magic (HM01)
        let h_at1 = body_spr(Some((0, 1, 1)), Some(1), 0, PlayerAction::Attack);
        let h_at2 = body_spr(Some((0, 1, 1)), Some(1), 0, PlayerAction::Attack2);
        let h_mg = body_spr(Some((0, 1, 1)), Some(1), 0, PlayerAction::Magic);
        assert!(h_at1.contains("HA01"), "mounted Attack1 should be HA01, got {h_at1}");
        assert!(h_at2.contains("HA02"), "mounted Attack2 should be HA02, got {h_at2}");
        assert!(h_mg.contains("HM01"), "mounted Magic should be HM01, got {h_mg}");

        // 3) Female armor (even higher rows lacking loose AT04..07) must NEVER freeze in Stand pose
        let fm_dual_app = PlayerAppearance { helm: 10, armor: 10, weapon: 15, horse: None, sex: 1 };
        for act in [PlayerAction::Attack, PlayerAction::Attack2, PlayerAction::Magic] {
            let p = player.part_path(act, 5, fm_dual_app).expect("female combat body");
            assert!(
                !p.contains("_ST"),
                "female armor 10 should animate (not freeze in Stand) for {act:?}, got {p}"
            );
        }

        // 4) 10-sect signature skills map to distinct authentic actions
        let act_of = |sid: u16, ranged: bool| -> PlayerAction {
            catalog.0.get(&sid).unwrap_or_else(|| panic!("missing skill {sid}")).cast_action(ranged, 0)
        };
        assert_eq!(act_of(318, false), PlayerAction::Attack2, "Đạt Ma Độ Giang (318)");
        assert_eq!(act_of(319, false), PlayerAction::Attack, "Hoành Tảo Thiên Quân (319)");
        assert_eq!(act_of(321, false), PlayerAction::Attack, "Vô Tướng Trảm (321)");
        assert_eq!(act_of(322, false), PlayerAction::Attack, "Phá Thiên Trảm (322)");
        assert_eq!(act_of(323, false), PlayerAction::Attack, "Truy Tinh Trục Nguyệt (323)");
        assert_eq!(act_of(325, false), PlayerAction::Attack, "Truy Phong Quyết (325)");
        assert_eq!(act_of(339, true), PlayerAction::Attack, "Nhiếp Hồn Nguyệt Ảnh (339)");
        assert_eq!(act_of(342, true), PlayerAction::Attack, "Cửu Cung Phi Tinh (342)");
        assert_eq!(act_of(353, false), PlayerAction::Magic, "Âm Phong Thực Cốt (353)");
        assert_eq!(act_of(355, false), PlayerAction::Attack, "Huyền Âm Trảm (355)");
        assert_eq!(act_of(328, false), PlayerAction::Attack2, "Tam Nga Tề Tuyết (328)");
        assert_eq!(act_of(380, false), PlayerAction::Magic, "Phong Sương Toái Ảnh (380)");
        assert_eq!(act_of(336, false), PlayerAction::Attack2, "Băng Tung Vô Ảnh (336)");
        assert_eq!(act_of(357, false), PlayerAction::Magic, "Phi Long Tại Thiên (357)");
        assert_eq!(act_of(359, false), PlayerAction::Attack, "Thiên Hạ Vô Cẩu (359)");
        assert_eq!(act_of(361, false), PlayerAction::Attack2, "Vân Long Kích (361)");
        assert_eq!(act_of(362, false), PlayerAction::Magic, "Thiên Ngoại Lưu Tinh (362)");
        assert_eq!(act_of(365, false), PlayerAction::Magic, "Thiên Địa Vô Cực (365)");
        assert_eq!(act_of(368, false), PlayerAction::Attack2, "Nhân Kiếm Hợp Nhất (368)");
        assert_eq!(act_of(372, false), PlayerAction::Attack, "Ngạo Tuyết Tiêu Phong (372)");
        assert_eq!(act_of(375, false), PlayerAction::Magic, "Lôi Động Cửu Thiên (375)");
    }
}

#[cfg(test)]
mod shxt_tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn player_res_loads_shxt_english_headers_and_resolves_body_head() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.exists() {
            return;
        }
        let files = Files::scan(&root);
        let res = PlayerRes::load(&files);
        for sex in [0, 1] {
            let mut app = res.default_appearance();
            app.sex = sex;
            assert!(
                res.part_path(PlayerAction::Stand, 5, app).is_some(),
                "expected Stand body sprite for sex={sex}"
            );
            assert!(
                res.part_path(PlayerAction::Stand, 0, app).is_some(),
                "expected Stand head sprite for sex={sex}"
            );
            assert!(
                res.part_path(PlayerAction::Run, 5, app).is_some(),
                "expected Run body sprite for sex={sex}"
            );
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn horse_res_from_item_resolves_horse_res_txt_sprites() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.exists() {
            return;
        }
        let files = Files::scan(&root);
        let res = PlayerRes::load(&files);
        // 3x horses from horse.txt -> HorseRes.txt (value - 2)
        assert_eq!(res.horse_res_from_item(0, 3, r"\spr\item\equip\horse\horse003.spr", "Hoàng Mã"), 8);
        assert_eq!(res.horse_res_from_item(1, 3, r"\spr\item\equip\horse\horse001.spr", "Thanh Thông"), 4);
        assert_eq!(res.horse_res_from_item(2, 3, r"\spr\item\equip\horse\horse007.spr", "Bạch Mã"), 7);
        assert_eq!(res.horse_res_from_item(3, 3, r"\spr\item\equip\horse\horse009.spr", "Hắc Mã"), 3);
        assert_eq!(res.horse_res_from_item(4, 3, r"\spr\item\equip\horse\horse002.spr", "Hồng Mã"), 6);
        // 8x horses (particular = 5)
        assert_eq!(res.horse_res_from_item(5, 5, r"\spr\item\equip\horse\horse012.spr", "Chiếu Dạ Ngọc Sư Tử"), 1);
        // Verify Hồng Mã (horse_idx = 6) resolves to MA_HH_007 ride sprite
        let app = res.appearance_from_equipped(None, None, None, Some(6), 0);
        let path = res.part_path(PlayerAction::Stand, 12, app).expect("horse head spr");
        assert!(path.contains("MA_HH_007"), "expected MA_HH_007 for Hồng Mã, got {path}");
    }

    #[test]
    fn gold_equip_res_defaults_blank_to_2_and_falls_back_to_part_0() {
        let tsv = "\
装备编号\t部件编号\t部件位置
1\t4\t0
3\t\t0
6\t29\t0
6\t31\t2
";
        let mut res = PlayerRes::default();
        res.gold_equip_res_tbl = parse_gold_equip_res(tsv);
        assert_eq!(res.gold_equip_res(0, 0), None);
        assert_eq!(res.gold_equip_res(1, 0), Some(2));
        // Blank col 2 defaults to 2 -> 0-based index 0 (`KItemChangeRes::LoadEquipRes` `0x080710b0`).
        assert_eq!(res.gold_equip_res(3, 0), Some(0));
        // Exact part_pos match wins; missing part_pos falls back to part_pos = 0 (`0x08070cf0`).
        assert_eq!(res.gold_equip_res(6, 2), Some(29));
        assert_eq!(res.gold_equip_res(6, 1), Some(27));
        assert_eq!(res.gold_equip_res(999, 0), None);
        // Equipped appearance uses GoldEquipRes.txt when gold_id has a row.
        let app = res.appearance_from_equipped_with_gold(
            Some((0, 1)),
            Some((0, 1)),
            Some((0, 0, 1)),
            (1, 3, 6),
            None,
            0,
        );
        assert_eq!((app.helm, app.armor, app.weapon), (2, 0, 27));
    }
}
