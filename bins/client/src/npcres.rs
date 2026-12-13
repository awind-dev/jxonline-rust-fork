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
    let mut parts = cell.split(',').filter_map(|s| s.trim().parse::<u32>().ok());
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
        if let Some(types) = files.text("settings/NpcRes/人物类型.txt") {
            for row in rows(&types).iter().skip(1) {
                if row.len() > 2 && row[1] == "普通npc" {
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
    Magic,
    Hurt,
    Dead,
}

/// Body part slot indices matching `男主角部件列表.txt` (`MAX_BODY_PART_SECT = 4`):
/// 0=头部, 1=发型, 4=肩膀, 5=躯体, 6=左手, 7=右手.
pub const PLAYER_PARTS: [u8; 6] = [0, 1, 4, 5, 6, 7];

#[derive(Resource)]
pub struct PlayerRes {
    parts: HashMap<(PlayerAction, u8), String>,
    shadows: HashMap<PlayerAction, String>,
    /// 8 directions (`Dir1`..`Dir8` from `男主角贴图顺序表.txt` `[DEFAULT]`), back-to-front.
    sort_order: [Vec<u8>; 8],
    pub stand_secs: f32,
    pub walk_secs: f32,
    pub run_secs: f32,
}

impl Default for PlayerRes {
    fn default() -> Self {
        let fallback = vec![1, 4, 7, 5, 6, 0];
        Self {
            parts: HashMap::new(),
            shadows: HashMap::new(),
            sort_order: std::array::from_fn(|_| fallback.clone()),
            stand_secs: 25.0 / 18.0,
            walk_secs: 12.0 / 18.0,
            run_secs: 14.0 / 18.0,
        }
    }
}

fn default_equip_idx(files: &Files, vpath: &str) -> usize {
    let Some(text) = files.text(vpath) else { return 18 };
    let Some(row2) = text.lines().nth(1) else { return 18 };
    let val = row2
        .trim_end_matches('\r')
        .split('\t')
        .nth(1)
        .and_then(|s| s.trim().parse::<isize>().ok())
        .unwrap_or(20);
    (val - 2).max(0) as usize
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
    let fallback = vec![1, 4, 7, 5, 6, 0];
    Some(std::array::from_fn(|i| dirs[i].clone().unwrap_or_else(|| fallback.clone())))
}

impl PlayerRes {
    pub fn load(files: &Files) -> Self {
        let mut out = Self::default();

        if let Some(bv) = files.text("settings/npc/player/BaseValue.ini") {
            let sections = crate::ui::parse_ini(&bv);
            if let Some(male) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Male")) {
                out.stand_secs = male.num("StandFrame").unwrap_or(25.0).max(1.0) / 18.0;
                out.walk_secs = male.num("WalkFrame").unwrap_or(12.0).max(1.0) / 18.0;
                out.run_secs = male.num("RunFrame").unwrap_or(14.0).max(1.0) / 18.0;
            }
        }

        let helm_equip = default_equip_idx(files, "settings/item/HelmRes.txt");
        let armor_equip = default_equip_idx(files, "settings/item/ArmorRes.txt");

        let Some(types_txt) = files.text("settings/NpcRes/人物类型.txt") else {
            return out;
        };
        let types_rows = rows(&types_txt);
        let Some(types_hdr) = types_rows.first() else {
            return out;
        };
        let Some(man_row) = types_rows.iter().skip(1).find(|r| r.first().map(|s| s.as_str()) == Some("男主角")) else {
            return out;
        };
        let res_path = man_row.get(2).map(|s| s.trim_matches('\\')).unwrap_or("spr\\npcres\\man");

        if let Some(sort_col) = types_hdr.iter().position(|h| h == "动作贴图顺序表") {
            if let Some(sort_file) = man_row.get(sort_col).filter(|s| !s.is_empty()) {
                if let Some(sort_txt) = files.text(&format!("settings/npcres/{sort_file}")) {
                    if let Some(parsed) = parse_sort_dirs(&sort_txt) {
                        out.sort_order = parsed;
                    }
                }
            }
        }

        let action_cols = [
            (PlayerAction::Stand, "空手站立1"),
            (PlayerAction::Walk, "空手走路"),
            (PlayerAction::Run, "空手跑步"),
            (PlayerAction::Sit, "打坐"),
            (PlayerAction::Jump, "跳跃"),
            (PlayerAction::Attack, "空手攻击"),
            (PlayerAction::Magic, "暗器投掷"),
            (PlayerAction::Hurt, "空手受伤"),
            (PlayerAction::Dead, "空手死亡"),
        ];
        let part_names = [
            (0u8, "头部", helm_equip),
            (1u8, "发型", helm_equip),
            (4u8, "肩膀", armor_equip),
            (5u8, "躯体", armor_equip),
            (6u8, "左手", armor_equip),
            (7u8, "右手", armor_equip),
        ];

        for (part_id, col_name, equip_idx) in part_names {
            let Some(col) = types_hdr.iter().position(|h| h == col_name) else { continue };
            let Some(tbl_file) = man_row.get(col).filter(|s| !s.is_empty()) else { continue };
            let Some(tbl_txt) = files.text(&format!("settings/npcres/{tbl_file}")) else { continue };
            let tbl = rows(&tbl_txt);
            let Some(hdr) = tbl.first() else { continue };
            let Some(row) = tbl.get(1 + equip_idx) else { continue };
            for (action, act_col_name) in action_cols {
                let Some(act_col) = hdr.iter().position(|h| h == act_col_name) else { continue };
                let Some(spr_name) = row.get(act_col).filter(|s| !s.is_empty()) else { continue };
                let vpath = format!("{res_path}\\{spr_name}");
                if files.find(&vpath).is_some() {
                    out.parts.insert((action, part_id), vpath);
                }
            }
        }

        if let Some(sh_txt) = files.text("settings/npcres/主角动作阴影对应表.txt") {
            let sh_rows = rows(&sh_txt);
            if let (Some(hdr), Some(row)) = (
                sh_rows.first(),
                sh_rows.iter().skip(1).find(|r| r.first().map(|s| s.as_str()) == Some("男主角")),
            ) {
                for (action, act_col_name) in action_cols {
                    let Some(act_col) = hdr.iter().position(|h| h == act_col_name) else { continue };
                    let Some(spr_name) = row.get(act_col).filter(|s| !s.is_empty()) else { continue };
                    let vpath = format!("{res_path}\\{spr_name}");
                    if files.find(&vpath).is_some() {
                        out.shadows.insert(action, vpath);
                    }
                }
            }
        }

        info!("player novice res loaded: {} part sprites, {} shadows", out.parts.len(), out.shadows.len());
        out
    }

    pub fn part_path(&self, action: PlayerAction, part_id: u8) -> Option<&str> {
        self.parts
            .get(&(action, part_id))
            .or_else(|| match action {
                PlayerAction::Jump => self.parts.get(&(PlayerAction::Run, part_id)),
                PlayerAction::Sit
                | PlayerAction::Attack
                | PlayerAction::Magic
                | PlayerAction::Hurt
                | PlayerAction::Dead => self.parts.get(&(PlayerAction::Stand, part_id)),
                _ => None,
            })
            .map(String::as_str)
    }

    pub fn shadow_path(&self, action: PlayerAction) -> Option<&str> {
        self.shadows
            .get(&action)
            .or_else(|| match action {
                PlayerAction::Jump => self.shadows.get(&PlayerAction::Run),
                PlayerAction::Sit
                | PlayerAction::Attack
                | PlayerAction::Magic
                | PlayerAction::Hurt
                | PlayerAction::Dead => self.shadows.get(&PlayerAction::Stand),
                _ => None,
            })
            .map(String::as_str)
    }

    pub fn cycle_secs(&self, action: PlayerAction) -> f32 {
        match action {
            PlayerAction::Stand => self.stand_secs,
            PlayerAction::Walk => self.walk_secs,
            PlayerAction::Run => self.run_secs,
            PlayerAction::Sit => 15.0 / 18.0,
            PlayerAction::Jump => 14.0 / 18.0,
            PlayerAction::Attack | PlayerAction::Magic => 12.0 / 18.0,
            PlayerAction::Hurt => 10.0 / 18.0,
            PlayerAction::Dead => 14.0 / 18.0,
        }
    }

    pub fn layer_rank(&self, dir8: usize, part_id: u8) -> usize {
        let order = &self.sort_order[dir8 % 8];
        order.iter().position(|&id| id == part_id).unwrap_or(order.len())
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
    fn loads_novice_player_and_baling_npcs_from_client_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let player = PlayerRes::load(&files);
        for action in [PlayerAction::Stand, PlayerAction::Walk, PlayerAction::Run, PlayerAction::Sit] {
            assert!(player.shadow_path(action).is_some(), "missing shadow for {action:?}");
            for part_id in [0u8, 1, 5, 6, 7] {
                assert!(player.part_path(action, part_id).is_some(), "missing part {part_id} for {action:?}");
            }
            assert!(player.part_path(action, 4).is_none(), "novice tunic has no shoulder sprite");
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
}
