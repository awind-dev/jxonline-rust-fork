//! Client character stats, skill metadata, original movement math, and modern Wuxia UI (`bevy::ui`).

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::dialog_ui::DialogState;
use crate::files::{full_frame_image, Files};
use crate::Form;
use crate::Player;

pub const GAME_FPS: f32 = 18.0;
const SKILL_ROWS: usize = 8;

pub const BG_PANEL: Color = Color::srgba(0.075, 0.068, 0.060, 0.94);
pub const BG_CARD: Color = Color::srgba(0.125, 0.110, 0.092, 0.96);
pub const BG_HEADER: Color = Color::srgb_u8(34, 28, 22);
const BG_TRACK: Color = Color::srgb_u8(20, 17, 14);
pub const BG_BTN: Color = Color::srgb_u8(48, 40, 31);
pub const BG_BTN_HOVER: Color = Color::srgb_u8(76, 62, 45);
pub const BG_BTN_PRESS: Color = Color::srgb_u8(32, 26, 20);
const BG_BTN_DIS: Color = Color::srgb_u8(34, 32, 30);
const BG_BTN_GOLD: Color = Color::srgb_u8(126, 92, 34);
const BG_BTN_GOLD_HI: Color = Color::srgb_u8(162, 120, 44);
const BG_RUN_ON: Color = Color::srgb_u8(30, 96, 55);
const BG_RUN_ON_HI: Color = Color::srgb_u8(42, 126, 72);
const BG_WALK_OFF: Color = Color::srgb_u8(44, 50, 62);
const BG_WALK_OFF_HI: Color = Color::srgb_u8(60, 68, 84);
pub const BG_CLOSE: Color = Color::srgb_u8(94, 36, 34);
pub const BG_CLOSE_HI: Color = Color::srgb_u8(138, 48, 44);

pub const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
pub const BORDER_GOLD_HI: Color = Color::srgb_u8(244, 210, 126);
pub const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);
const BORDER_RUN: Color = Color::srgb_u8(116, 224, 142);

pub const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
pub const TEXT_MUTED: Color = Color::srgb_u8(182, 166, 140);
pub const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);
pub const TEXT_JADE: Color = Color::srgb_u8(128, 228, 142);
pub const TEXT_RED: Color = Color::srgb_u8(240, 96, 88);

const BAR_HP: Color = Color::srgb_u8(212, 48, 48);
const BAR_MP: Color = Color::srgb_u8(46, 122, 232);
const BAR_SP: Color = Color::srgb_u8(60, 182, 98);
const BAR_SP_LOW: Color = Color::srgb_u8(224, 152, 42);
const BAR_EXP: Color = Color::srgb_u8(222, 174, 52);

/// Compute scene-space displacement for one frame (`BaseValue.ini` speed @ 18 FPS).
/// In JX Online, `ServeMove` steps `speed` units per tick in scene space `(MpsX, MpsY)`;
/// screen projection halves Y (`screen_y = scene_y / 2`).
pub fn scene_step(scene_dir: Vec2, speed_per_tick: i32, dt: f32) -> Vec2 {
    if scene_dir.length_squared() <= f32::EPSILON || speed_per_tick <= 0 || dt <= 0.0 {
        return Vec2::ZERO;
    }
    scene_dir.normalize() * (speed_per_tick as f32 * GAME_FPS * dt)
}

#[derive(Clone, Debug)]
pub struct SkillMeta {
    pub name: String,
    pub icon: String,
}

#[derive(Resource, Default)]
pub struct SkillCatalog(pub HashMap<u16, SkillMeta>);

impl SkillCatalog {
    pub fn load(files: &Files) -> Self {
        let mut map = HashMap::new();
        let Some(txt) = files.text("settings/Skills.txt") else {
            warn!("missing settings/Skills.txt");
            return Self(map);
        };
        let mut lines = txt.lines();
        let Some(hdr_line) = lines.next() else {
            return Self(map);
        };
        let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
        let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
        let (Some(c_name), Some(c_id), Some(c_icon)) = (col("SkillName"), col("SkillId"), col("SkillIcon")) else {
            return Self(map);
        };
        for line in lines {
            let cells: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            let Ok(id) = cells.get(c_id).map(|s| s.trim()).unwrap_or("").parse::<u16>() else {
                continue;
            };
            let raw_name = cells.get(c_name).map(|s| s.trim()).unwrap_or("");
            let name = crate::vi::skill_name(id, raw_name);
            let icon = cells.get(c_icon).map(|s| s.trim()).unwrap_or("").to_string();
            map.insert(id, SkillMeta { name, icon });
        }
        info!("loaded {} client skill definitions", map.len());
        Self(map)
    }
}

#[derive(Clone, Debug)]
pub struct SkillEntry {
    pub id: u16,
    pub level: i32,
    pub max_level: i32,
    pub req_level: i32,
}

#[derive(Resource)]
pub struct PlayerStats {
    pub series: u8,
    pub level: i32,
    pub exp: i32,
    pub next_exp: i32,
    pub hp: i32,
    pub hp_max: i32,
    pub mp: i32,
    pub mp_max: i32,
    pub sp: i32,
    pub sp_max: i32,
    pub sp_smooth: f32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_pts: i32,
    pub skill_pts: i32,
    pub walk_speed: i32,
    pub run_speed: i32,
    pub dmg: i32,
    pub dmg_max: i32,
    pub ar: i32,
    pub def: i32,
    pub rphy: i32,
    pub rcold: i32,
    pub rlight: i32,
    pub rfire: i32,
    pub rpois: i32,
    pub server_run: bool,
    pub server_sit: bool,
    pub fight_state: i32,
    pub sex: i32,
    pub synced: bool,
    pub faction: String,
    pub cash: i32,
    pub active_skill: u16,
    pub skills: Vec<SkillEntry>,
    pub horse: bool,
    pub potions: [i32; 3],
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            series: 1,
            level: 1,
            exp: 0,
            next_exp: 100,
            hp: 41,
            hp_max: 41,
            mp: 38,
            mp_max: 38,
            sp: 100,
            sp_max: 100,
            sp_smooth: 100.0,
            strength: 20,
            dexterity: 35,
            vitality: 20,
            energy: 25,
            attr_pts: 0,
            skill_pts: 0,
            walk_speed: 5,
            run_speed: 10,
            dmg: 5,
            dmg_max: 5,
            ar: 112,
            def: 8,
            rphy: -15,
            rcold: 0,
            rlight: 25,
            rfire: 0,
            rpois: 0,
            server_run: true,
            server_sit: false,
            fight_state: 0,
            sex: 0,
            synced: false,
            faction: String::new(),
            cash: 0,
            active_skill: 53,
            skills: Vec::new(),
            horse: false,
            potions: [5, 5, 2],
        }
    }
}

impl PlayerStats {
    /// Parse `stat k=v ...` from server. Returns `true` if the player leveled up after initial sync.
    pub fn apply_stat_line(&mut self, line: &str) -> bool {
        let prev_level = self.level;
        let was_synced = self.synced;
        for token in line.split_whitespace().skip(1) {
            let Some((k, v)) = token.split_once('=') else { continue };
            if k == "faction" {
                self.faction = if v == "none" || v.is_empty() {
                    String::new()
                } else {
                    v.replace('_', " ")
                };
                continue;
            }
            let Ok(val) = v.parse::<i32>() else { continue };
            match k {
                "series" => self.series = val.clamp(0, 4) as u8,
                "level" => self.level = val.max(1),
                "exp" => self.exp = val.max(0),
                "next" => self.next_exp = val.max(1),
                "hp" => self.hp = val.max(0),
                "hpmax" => self.hp_max = val.max(1),
                "mp" => self.mp = val.max(0),
                "mpmax" => self.mp_max = val.max(1),
                "sp" => {
                    if !was_synced
                        || val == 0
                        || val == self.sp_max
                        || (self.sp_smooth - val as f32).abs() > 4.0
                    {
                        self.sp_smooth = val.max(0) as f32;
                    }
                    self.sp = val.max(0);
                }
                "spmax" => self.sp_max = val.max(1),
                "str" => self.strength = val,
                "dex" => self.dexterity = val,
                "vit" => self.vitality = val,
                "eng" => self.energy = val,
                "attr" => self.attr_pts = val.max(0),
                "spoint" => self.skill_pts = val.max(0),
                "ws" => self.walk_speed = val.max(1),
                "rs" => self.run_speed = val.max(1),
                "dmg" => {
                    self.dmg = val;
                    self.dmg_max = val;
                }
                "dmgmax" => self.dmg_max = val.max(self.dmg),
                "ar" => self.ar = val,
                "def" => self.def = val,
                "rphy" => self.rphy = val,
                "rcold" => self.rcold = val,
                "rlight" => self.rlight = val,
                "rfire" => self.rfire = val,
                "rpois" => self.rpois = val,
                "run" => self.server_run = val != 0,
                "sit" => self.server_sit = val != 0,
                "fight" => self.fight_state = val,
                "sex" => self.sex = val,
                "cash" => self.cash = val.max(0),
                "horse" => self.horse = val != 0,
                "pot1" => self.potions[0] = val.max(0),
                "pot2" => self.potions[1] = val.max(0),
                "pot3" => self.potions[2] = val.max(0),
                _ => {}
            }
        }
        self.synced = true;
        was_synced && self.level > prev_level
    }

    pub fn series_name(&self) -> &'static str {
        match self.series {
            0 => "Kim",
            1 => "Mộc",
            2 => "Thủy",
            3 => "Hỏa",
            4 => "Thổ",
            _ => "Vô",
        }
    }

    pub fn title_name(&self) -> &str {
        if !self.faction.is_empty() {
            return match self.faction.as_str() {
                "唐门" => "Đường Môn",
                "天王帮" => "Thiên Vương Bang",
                "少林派" => "Thiếu Lâm",
                "五毒教" => "Ngũ Độc",
                "峨嵋派" => "Nga Mi",
                "翠烟门" => "Thúy Yên",
                "丐帮" => "Cái Bang",
                "天忍教" => "Thiên Nhẫn",
                "武当派" => "Võ Đang",
                "昆仑派" => "Côn Lôn",
                other => other,
            };
        }
        match self.series {
            0 => "Tân thủ hệ Kim",
            1 => "Tân thủ hệ Mộc",
            2 => "Tân thủ hệ Thủy",
            3 => "Tân thủ hệ Hỏa",
            4 => "Tân thủ hệ Thổ",
            _ => "Tân thủ giang hồ",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TargetInfo {
    pub name: String,
    pub level: i16,
    pub hp: i32,
    pub hp_max: i32,
}

#[derive(Resource, Default)]
pub struct InGameUiState {
    pub status_open: bool,
    pub skills_open: bool,
    pub inventory_open: bool,
    pub pointer_over_ui: bool,
    pub target: Option<TargetInfo>,
    pub map_name: String,
    pub player_coords: (i32, i32),
}

#[derive(Resource, Default)]
pub struct HudActions {
    pub toggle_run: bool,
    pub toggle_sit: bool,
    pub trigger_jump: bool,
    pub toggle_horse: bool,
    pub open_shop: bool,
    pub use_potion: Option<u8>,
    pub pending_missiles: Vec<(u16, Vec2, Vec2)>,
    pub add_stat: Option<&'static str>,
    pub add_skill: Option<u16>,
    pub add_exp: Option<i32>,
    pub vol_delta: f32,
    pub toggle_mute: bool,
}

#[derive(Component)]
pub struct UiBlocker;

#[derive(Component)]
pub struct TargetPanel;

#[derive(Component)]
pub struct StatusPanel;

#[derive(Component)]
pub struct SkillsPanel;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    Always,
    Status,
    Skills,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HudBtnAction {
    SelectSkillSlot(usize),
    ToggleRun,
    ToggleSit,
    ToggleStatus,
    ToggleInventory,
    ToggleSkills,
    CloseStatus,
    CloseSkills,
    AddExp,
    VolDown,
    ToggleMute,
    VolUp,
    ToggleHorse,
    OpenShop,
    UsePotion(u8),
    AddStat(&'static str),
    SkillRowAction(usize),
}

#[derive(Component)]
pub struct HudBtn {
    pub panel: PanelKind,
    pub action: HudBtnAction,
    pub disabled: bool,
    pub active: bool,
    pub highlight: bool,
    pub was_hot: bool,
}

#[derive(Component)]
pub struct SprBtnFrames {
    pub up: Handle<Image>,
    pub down: Handle<Image>,
    pub over: Handle<Image>,
}

impl SprBtnFrames {
    fn from_spr(files: &Files, images: &mut Assets<Image>, vpath: &str) -> Option<Self> {
        let frames = crate::ui::load_spr_frames(files, images, vpath);
        let up = frames.first()?.clone();
        let down = frames.get(1).cloned().unwrap_or_else(|| up.clone());
        let over = frames.get(2).cloned().unwrap_or_else(|| down.clone());
        Some(Self { up, down, over })
    }
}

impl HudBtn {
    fn new(panel: PanelKind, action: HudBtnAction) -> Self {
        Self {
            panel,
            action,
            disabled: false,
            active: false,
            highlight: false,
            was_hot: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BarKind {
    Life,
    Mana,
    Stamina,
    Exp,
    TargetLife,
}

#[derive(Component)]
pub struct BarFill {
    pub kind: BarKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HudTextKind {
    Level,
    Name,
    Title,
    HpText,
    MpText,
    SpText,
    ExpText,
    TargetTitle,
    TargetHp,
    MapLabel,
    VolLabel,
    RunTitle,
    SitTitle,
    StatusBadge,
    InventoryBadge,
    SkillsBadge,
    Slot2Fallback,
    Slot3Fallback,
    PotionCount(u8),
}

#[derive(Component)]
pub struct HudTextTag(pub HudTextKind);

#[derive(Component)]
pub struct HotbarSlotIcon(pub usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusField {
    SummaryTop,
    SummaryBot,
    AttrPts,
    Strength,
    Dexterity,
    Vitality,
    Energy,
    CombatLine,
    ResistLine,
}

#[derive(Component)]
pub struct StatusTextTag(pub StatusField);

#[derive(Component)]
pub struct SkillRow(pub usize);

#[derive(Component)]
pub struct SkillRowIcon(pub usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkillRowField {
    Title,
    Sub,
    BtnLabel,
}

#[derive(Component)]
pub struct SkillRowText(pub usize, pub SkillRowField);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkillPanelField {
    Points,
    FooterTip,
}

#[derive(Component)]
pub struct SkillPanelText(pub SkillPanelField);

pub(crate) fn txt_nowrap() -> TextLayout {
    TextLayout {
        linebreak: LineBreak::NoWrap,
        ..default()
    }
}

pub(crate) fn load_icon(
    files: &Files,
    images: &mut Assets<Image>,
    cache: &mut HashMap<String, Handle<Image>>,
    vpath: &str,
) -> Option<Handle<Image>> {
    if vpath.is_empty() {
        return None;
    }
    if let Some(h) = cache.get(vpath) {
        return Some(h.clone());
    }
    let spr = files.spr(vpath)?;
    let img = full_frame_image(&spr, 0)?;
    let h = images.add(img);
    cache.insert(vpath.to_string(), h.clone());
    Some(h)
}

fn spawn_bar_row(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    kind: BarKind,
    text_kind: HudTextKind,
    fill_color: Color,
    height: f32,
    font_size: f32,
    initial_text: &str,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(height),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                overflow: Overflow::clip(),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BG_TRACK),
            BorderColor::all(BORDER_DIM),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(fill_color),
                BarFill { kind },
            ));
            track.spawn((
                Text::new(initial_text),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(font_size), ..default() },
                TextColor(Color::WHITE),
                HudTextTag(text_kind),
            ));
        });
}

fn spawn_close_btn(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, panel: PanelKind, action: HudBtnAction) {
    parent
        .spawn((
            Node {
                width: Val::Px(34.0),
                height: Val::Px(30.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(7.0)),
                ..default()
            },
            BackgroundColor(BG_CLOSE),
            BorderColor::all(BORDER_GOLD),
            HudBtn::new(panel, action),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("×"),
                txt_nowrap(),
                TextFont { font: font.clone().into(), font_size: FontSize::Px(18.0), ..default() },
                TextColor(TEXT_MAIN),
            ));
        });
}

pub fn spawn_in_game_ui(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    font: Handle<Font>,
    role_name: &str,
    open_panels: bool,
    ui_state: &mut InGameUiState,
) {
    ui_state.status_open = open_panels;
    ui_state.skills_open = open_panels;

    // 1. Original Top Vitals Bar (`顶部控制条.ini` — 552x17 `新血条面板.spr`) + compact Vietnamese readout
    let top_bg = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\主界面\新血条面板.spr", 0);
    let sp_img = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\主界面\体力条.spr", 0);
    let hp_img = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\主界面\生命条.spr", 0);
    let mp_img = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\主界面\内力条.spr", 0);
    let exp_img = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\主界面\经验条.spr", 0);

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(2.0),
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|top_wrap| {
            // Original 552x17 top bar sprite
            let mut bar_ent = top_wrap.spawn((
                Node {
                    width: Val::Px(552.0),
                    height: Val::Px(17.0),
                    position_type: PositionType::Relative,
                    ..default()
                },
                UiBlocker,
            ));
            if let Some(h) = top_bg {
                bar_ent.insert(ImageNode::new(h));
            } else {
                bar_ent.insert(BackgroundColor(BG_PANEL));
            }
            bar_ent.with_children(|tb| {
                // Cover baked "等级" with Vietnamese "Cấp" badge
                tb.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(8.0),
                        top: Val::Px(1.0),
                        width: Val::Px(26.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.08, 0.07, 0.92)),
                ))
                .with_children(|c| {
                    c.spawn((
                        Text::new("Cấp"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                        TextColor(Color::WHITE),
                    ));
                });
                // Cover baked "排名" with Vietnamese "Hạng" badge
                tb.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(494.0),
                        top: Val::Px(1.0),
                        width: Val::Px(30.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.08, 0.07, 0.92)),
                ))
                .with_children(|c| {
                    c.spawn((
                        Text::new("Hạng"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                        TextColor(Color::WHITE),
                    ));
                });

                // Level text at (35, 2)
                tb.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(33.0),
                        top: Val::Px(1.0),
                        width: Val::Px(24.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|lv| {
                    lv.spawn((
                        Text::new("1"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.5), ..default() },
                        TextColor(Color::srgb_u8(55, 231, 63)),
                        HudTextTag(HudTextKind::Level),
                    ));
                });

                // 4 original sprite bars: Stamina(58), Life(168), Mana(278), Exp(388)
                for (left, kind, spr_h, fallback_col) in [
                    (58.0, BarKind::Stamina, sp_img, BAR_SP),
                    (168.0, BarKind::Life, hp_img, BAR_HP),
                    (278.0, BarKind::Mana, mp_img, BAR_MP),
                    (388.0, BarKind::Exp, exp_img, BAR_EXP),
                ] {
                    tb.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(3.0),
                            width: Val::Px(104.0),
                            height: Val::Px(10.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .with_children(|slot| {
                        let mut fill = slot.spawn((
                            Node {
                                width: Val::Percent(if matches!(kind, BarKind::Exp) { 0.0 } else { 100.0 }),
                                height: Val::Percent(100.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BarFill { kind },
                        ));
                        if let Some(h) = spr_h {
                            fill.insert(ImageNode::new(h));
                        } else {
                            fill.insert(BackgroundColor(fallback_col));
                        }
                    });
                }
            });

            // Transparent classic JX1 numeric values directly beneath each 104px bar
            top_wrap
                .spawn((
                    Node {
                        width: Val::Px(552.0),
                        height: Val::Px(14.0),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                ))
                .with_children(|nums| {
                    // Cấp label at left
                    nums.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(4.0),
                            top: Val::Px(0.0),
                            width: Val::Px(50.0),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .with_children(|n| {
                        n.spawn((
                            Text::new(role_name),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                            TextColor(TEXT_GOLD),
                            HudTextTag(HudTextKind::Name),
                        ));
                    });
                    // 4 values centered directly under Stamina(58), Life(168), Mana(278), Exp(388)
                    for (left, tag, init) in [
                        (58.0, HudTextKind::SpText, "100/100"),
                        (168.0, HudTextKind::HpText, "41/41"),
                        (278.0, HudTextKind::MpText, "38/38"),
                        (388.0, HudTextKind::ExpText, "0.00%"),
                    ] {
                        nums.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(left),
                                top: Val::Px(0.0),
                                width: Val::Px(104.0),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                        ))
                        .with_children(|cell| {
                            cell.spawn((
                                Text::new(init),
                                txt_nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                                TextColor(Color::WHITE),
                                HudTextTag(tag),
                            ));
                        });
                    }
                    // Title/faction at right
                    nums.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(494.0),
                            top: Val::Px(0.0),
                            width: Val::Px(58.0),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .with_children(|r| {
                        r.spawn((
                            Text::new("Mộc"),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                            TextColor(TEXT_JADE),
                            HudTextTag(HudTextKind::Title),
                        ));
                    });
                });
        });

    // 2. Top-Center Target Monster Plate (below the top bar)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(46.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    width: Val::Px(220.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(9.0)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor::all(TEXT_RED),
                UiBlocker,
                TargetPanel,
            ))
            .with_children(|tp| {
                tp.spawn((
                    Text::new(""),
                    txt_nowrap(),
                    TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                    TextColor(TEXT_MAIN),
                    HudTextTag(HudTextKind::TargetTitle),
                ));
                spawn_bar_row(tp, &font, BarKind::TargetLife, HudTextKind::TargetHp, BAR_HP, 15.0, 11.0, "");
            });
        });

    // 3. Top-Left GameWorld_DateTime Logo Strip (`玩家信息主界面.ini` [DateTime] 0,0,120,17)
    let top_left_bg = crate::ui::load_spr_crop(files, images, r"\Spr\Ui3\主界面\主界面新版.spr", 0, 0, 0, 120, 17);
    let mut tl_ent = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(120.0),
            height: Val::Px(17.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        GlobalZIndex(11),
        UiBlocker,
    ));
    if let Some(h) = top_left_bg {
        tl_ent.insert(ImageNode::new(h));
    } else {
        tl_ent.insert(BackgroundColor(Color::srgba(0.06, 0.05, 0.04, 0.85)));
    }
    tl_ent.with_children(|tl| {
        tl.spawn((
            Text::new("Võ Lâm Truyền Kỳ"),
            txt_nowrap(),
            TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
            TextColor(Color::srgb_u8(255, 217, 78)),
        ));
    });

    // 4. Authentic Minh Phụng Bottom HUD (`玩家信息主界面.ini` `主界面新版.spr` rows 535..600 + `工具控制条.ini`)
    let bottom_bg = crate::ui::load_spr_crop(files, images, r"\Spr\Ui3\主界面\主界面新版.spr", 0, 0, 535, 800, 65);
    let toolbar_bg = crate::ui::load_spr_frame(files, images, r"\Spr\Ui3\主界面\主界面按钮条.spr", 0);

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::End,
                ..default()
            },
            GlobalZIndex(15),
        ))
        .with_children(|wrap| {
            let mut bar_ent = wrap.spawn((
                Node {
                    width: Val::Px(800.0),
                    height: Val::Px(65.0),
                    position_type: PositionType::Relative,
                    ..default()
                },
                UiBlocker,
            ));
            if let Some(h) = bottom_bg {
                bar_ent.insert(ImageNode::new(h));
            } else {
                bar_ent.insert(BackgroundColor(BG_PANEL));
            }
            bar_ent.with_children(|bar| {
                // Quick-item potion slots 1/2/3 at exact INI positions (21, 55, 89, top 16) with real .spr icons
                for (slot_num, left, key_lbl, init_cnt, spr_path) in [
                    (1u8, 21.0, "Q", "5", r"\spr\item\medecine\obj-potion01.spr"),
                    (2u8, 55.0, "E", "5", r"\spr\item\medecine\obj-potion06.spr"),
                    (3u8, 89.0, "C", "2", r"\spr\item\medecine\obj-potion11.spr"),
                ] {
                    let pot_img = crate::ui::load_spr_frame(files, images, spr_path, 0);
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(16.0),
                            width: Val::Px(30.0),
                            height: Val::Px(30.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.07, 0.06, 0.80)),
                        BorderColor::all(BORDER_DIM),
                        HudBtn::new(PanelKind::Always, HudBtnAction::UsePotion(slot_num)),
                    ))
                    .with_children(|q| {
                        if let Some(h) = pot_img {
                            q.spawn((
                                ImageNode::new(h),
                                Node {
                                    width: Val::Px(24.0),
                                    height: Val::Px(24.0),
                                    ..default()
                                },
                            ));
                        }
                        q.spawn((
                            Text::new(key_lbl),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(8.5), ..default() },
                            TextColor(Color::srgba(1.0, 0.92, 0.65, 0.95)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(2.0),
                                top: Val::Px(0.0),
                                ..default()
                            },
                        ));
                        q.spawn((
                            Text::new(init_cnt),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(9.5), ..default() },
                            TextColor(Color::WHITE),
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(2.0),
                                bottom: Val::Px(0.0),
                                ..default()
                            },
                            HudTextTag(HudTextKind::PotionCount(slot_num)),
                        ));
                    });
                }

                // Compact +EXP [F9] helper button next to quick-item slots
                bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(128.0),
                        top: Val::Px(19.0),
                        width: Val::Px(46.0),
                        height: Val::Px(24.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(BG_BTN),
                    BorderColor::all(BORDER_DIM),
                    HudBtn::new(PanelKind::Always, HudBtnAction::AddExp),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("+EXP"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(10.0), ..default() },
                        TextColor(TEXT_GOLD),
                    ));
                });

                // Original JX1 Tools Control Bar (`工具控制条.ini` — Left=274, Top=538 -> y=3 in 535..600 crop)
                let mut tb_ent = bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(274.0),
                        top: Val::Px(3.0),
                        width: Val::Px(250.0),
                        height: Val::Px(28.0),
                        ..default()
                    },
                ));
                if let Some(h) = toolbar_bg {
                    tb_ent.insert(ImageNode::new(h));
                } else {
                    tb_ent.insert(BackgroundColor(BG_CARD));
                }
                tb_ent.with_children(|tb| {
                    for (left, spr_path, action) in [
                        (5.0, r"\Spr\Ui3\主界面\按钮条按钮\人物.spr", HudBtnAction::ToggleStatus),
                        (28.0, r"\Spr\Ui3\主界面\按钮条按钮\物品.spr", HudBtnAction::ToggleInventory),
                        (51.0, r"\Spr\Ui3\主界面\按钮条按钮\武功.spr", HudBtnAction::ToggleSkills),
                        (133.0, r"\Spr\Ui3\主界面\按钮条按钮\跑步.spr", HudBtnAction::ToggleRun),
                        (156.0, r"\Spr\Ui3\主界面\按钮条按钮\打坐.spr", HudBtnAction::ToggleSit),
                        (179.0, r"\Spr\Ui3\主界面\按钮条按钮\骑马.spr", HudBtnAction::ToggleHorse),
                        (202.0, r"\Spr\Ui3\主界面\按钮条按钮\交易.spr", HudBtnAction::OpenShop),
                    ] {
                        if let Some(frames) = SprBtnFrames::from_spr(files, images, spr_path) {
                            let init = frames.up.clone();
                            tb.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(left),
                                    top: Val::Px(4.0),
                                    width: Val::Px(20.0),
                                    height: Val::Px(20.0),
                                    ..default()
                                },
                                ImageNode::new(init),
                                BackgroundColor(Color::NONE),
                                BorderColor::all(Color::NONE),
                                frames,
                                HudBtn::new(PanelKind::Always, action),
                            ));
                        }
                    }
                    for (left, spr_path) in [
                        (74.0, r"\Spr\Ui3\主界面\按钮条按钮\组队.spr"),
                        (97.0, r"\Spr\Ui3\主界面\按钮条按钮\帮派.spr"),
                        (225.0, r"\Spr\Ui3\主界面\按钮条按钮\pk.spr"),
                    ] {
                        if let Some(h) = crate::ui::load_spr_frame(files, images, spr_path, 0) {
                            tb.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(left),
                                    top: Val::Px(4.0),
                                    width: Val::Px(20.0),
                                    height: Val::Px(20.0),
                                    ..default()
                                },
                                ImageNode::new(h),
                            ));
                        }
                    }
                });

                // Chat / Zone status line inside `[InputEdit]` (Left=210, Top=575 -> y=40, Width=300)
                bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(210.0),
                        top: Val::Px(40.0),
                        width: Val::Px(300.0),
                        height: Val::Px(16.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|inp| {
                    inp.spawn((
                        Text::new("Ba Lăng Huyện · Trong thành"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                        TextColor(Color::srgb_u8(254, 255, 160)),
                        HudTextTag(HudTextKind::MapLabel),
                    ));
                    inp.spawn((
                        Text::new("Âm lượng 80%"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(10.5), ..default() },
                        TextColor(TEXT_MUTED),
                        HudTextTag(HudTextKind::VolLabel),
                    ));
                });

                // Original bottom-bar utility buttons (`Face` 517, `SendBtn` 542, `Friend` 567, `Options` 592, y=38)
                for (left, spr_path) in [
                    (517.0, r"\Spr\Ui3\表情\01.spr"),
                    (542.0, r"\Spr\Ui3\主界面\主界面按钮-聊天发送.spr"),
                    (567.0, r"\Spr\Ui3\主界面\主界面按钮-好友.spr"),
                ] {
                    if let Some(h) = crate::ui::load_spr_frame(files, images, spr_path, 0) {
                        bar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(left),
                                top: Val::Px(38.0),
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                ..default()
                            },
                            ImageNode::new(h),
                        ));
                    }
                }
                // System Options button (592, 38) -> toggles mute
                if let Some(frames) = SprBtnFrames::from_spr(files, images, r"\Spr\Ui3\主界面\主界面按钮－系统选项.spr") {
                    let init = frames.up.clone();
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(592.0),
                            top: Val::Px(38.0),
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            ..default()
                        },
                        ImageNode::new(init),
                        BackgroundColor(Color::NONE),
                        BorderColor::all(Color::NONE),
                        frames,
                        HudBtn::new(PanelKind::Always, HudBtnAction::ToggleMute),
                    ));
                }
                // Compact -/+ volume buttons at (618, 38) and (638, 38)
                for (left, label, action) in [
                    (618.0, "-", HudBtnAction::VolDown),
                    (638.0, "+", HudBtnAction::VolUp),
                ] {
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(38.0),
                            width: Val::Px(18.0),
                            height: Val::Px(19.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(BG_BTN),
                        BorderColor::all(BORDER_DIM),
                        HudBtn::new(PanelKind::Always, action),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                            TextColor(TEXT_MAIN),
                        ));
                    });
                }

                // Active Skill Slots at exact INI positions:
                // [ImediaLeftSkill] (714, 547 -> y=12, 36x36), [ImediaRightSkill] (750, 547 -> y=12, 36x36), + Khinh Công (676, y=12)
                for (slot_idx, left, w, h) in [
                    (0usize, 714.0, 36.0, 36.0),
                    (1usize, 750.0, 36.0, 36.0),
                    (2usize, 676.0, 34.0, 36.0),
                ] {
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left),
                            top: Val::Px(12.0),
                            width: Val::Px(w),
                            height: Val::Px(h),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.04, 0.03, 0.72)),
                        BorderColor::all(if slot_idx == 0 { BORDER_GOLD_HI } else { BORDER_DIM }),
                        HudBtn::new(PanelKind::Always, HudBtnAction::SelectSkillSlot(slot_idx)),
                    ))
                    .with_children(|slot| {
                        slot.spawn((
                            ImageNode::default(),
                            Node {
                                width: Val::Px(w - 4.0),
                                height: Val::Px(h - 4.0),
                                ..default()
                            },
                            Visibility::Hidden,
                            HotbarSlotIcon(slot_idx),
                        ));
                        if slot_idx == 1 || slot_idx == 2 {
                            let (txt, tag) = if slot_idx == 1 {
                                ("Lv10", HudTextKind::Slot2Fallback)
                            } else {
                                ("Khinh", HudTextKind::Slot3Fallback)
                            };
                            slot.spawn((
                                Text::new(txt),
                                txt_nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(9.5), ..default() },
                                TextColor(TEXT_MUTED),
                                HudTextTag(tag),
                            ));
                        }
                        slot.spawn((
                            Text::new(match slot_idx {
                                0 => "1",
                                1 => "2",
                                _ => "3",
                            }),
                            txt_nowrap(),
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(9.5), ..default() },
                            TextColor(TEXT_GOLD),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(2.0),
                                top: Val::Px(0.0),
                                ..default()
                            },
                        ));
                    });
                }
            });
        });

    // 5. Status Window (F3)
    spawn_status_panel(commands, files, images, &font, role_name, open_panels);

    // 6. Skills Window (F5)
    spawn_skills_panel(commands, files, images, &font, open_panels);
}

fn spawn_status_panel(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    font: &Handle<Font>,
    role_name: &str,
    open: bool,
) {
    let top_scroll = crate::ui::load_spr_crop(files, images, r"\Spr\Ui3\状态与装备\装备和属性-男.spr", 0, 0, 0, 428, 22);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            top: Val::Px(56.0),
            width: Val::Px(392.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(8.0)),
            border: UiRect::all(Val::Px(2.0)),
            display: if open { Display::Flex } else { Display::None },
            ..default()
        },
        BackgroundColor(Color::srgba(0.24, 0.23, 0.21, 0.96)),
        BorderColor::all(Color::srgb(0.08, 0.08, 0.07)),
        GlobalZIndex(20),
        UiBlocker,
        StatusPanel,
    ))
    .with_children(|panel| {
            if let Some(h) = top_scroll {
                panel.spawn((
                    ImageNode::new(h),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(20.0),
                        ..default()
                    },
                ));
            }
            // Header
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(7.0)),
                        ..default()
                    },
                    BackgroundColor(BG_HEADER),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("Thuộc tính nhân vật"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(16.0), ..default() },
                        TextColor(TEXT_GOLD),
                    ));
                    spawn_close_btn(hdr, font, PanelKind::Status, HudBtnAction::CloseStatus);
                });

            // Identity summary card
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        padding: UiRect::all(Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(BORDER_DIM),
                ))
                .with_children(|sum| {
                    sum.spawn((
                        Text::new(format!("{role_name} · Tân thủ hệ Mộc · 0 lượng")),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(13.5), ..default() },
                        TextColor(TEXT_JADE),
                        StatusTextTag(StatusField::SummaryTop),
                    ));
                    sum.spawn((
                        Text::new("Ngũ hành: Mộc · Lv.1 · KN 0/100"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                        TextColor(TEXT_MUTED),
                        StatusTextTag(StatusField::SummaryBot),
                    ));
                });

            // Potential points + 4 attribute rows (2x2 grid)
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(7.0),
                        padding: UiRect::all(Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(BORDER_DIM),
                ))
                .with_children(|attr_card| {
                    attr_card
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Text::new("Tiềm năng cơ bản"),
                                txt_nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                                TextColor(TEXT_GOLD),
                            ));
                            top.spawn((
                                Text::new("Điểm tiềm năng: 0"),
                                txt_nowrap(),
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                                TextColor(TEXT_MUTED),
                                StatusTextTag(StatusField::AttrPts),
                            ));
                        });

                    for pair in [
                        [("Sức mạnh", "20", "str", StatusField::Strength), ("Thân pháp", "35", "dex", StatusField::Dexterity)],
                        [("Sinh khí", "20", "vit", StatusField::Vitality), ("Nội công", "25", "eng", StatusField::Energy)],
                    ] {
                        attr_card
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|row| {
                                for (lbl, val, stat_key, field) in pair {
                                    row.spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(6.0)),
                                            ..default()
                                        },
                                        BackgroundColor(BG_PANEL),
                                        BorderColor::all(BORDER_DIM),
                                    ))
                                    .with_children(|cell| {
                                        cell.spawn((
                                            Text::new(format!("{lbl} {val}")),
                                            txt_nowrap(),
                                            TextFont { font: font.clone().into(), font_size: FontSize::Px(13.5), ..default() },
                                            TextColor(TEXT_MAIN),
                                            StatusTextTag(field),
                                        ));
                                        cell.spawn((
                                            Node {
                                                width: Val::Px(34.0),
                                                height: Val::Px(28.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                                ..default()
                                            },
                                            BackgroundColor(BG_BTN_DIS),
                                            BorderColor::all(BORDER_DIM),
                                            HudBtn::new(PanelKind::Status, HudBtnAction::AddStat(stat_key)),
                                        ))
                                        .with_children(|plus| {
                                            plus.spawn((
                                                Text::new("+"),
                                                txt_nowrap(),
                                                TextFont { font: font.clone().into(), font_size: FontSize::Px(17.0), ..default() },
                                                TextColor(TEXT_GOLD),
                                            ));
                                        });
                                    });
                                }
                            });
                    }
                });

            // Combat & Resists card
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        padding: UiRect::all(Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(BORDER_DIM),
                ))
                .with_children(|c| {
                    c.spawn((
                        Text::new("Công 5-5 · Chính xác 112 · Né 8 · Tốc độ 10"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                        TextColor(TEXT_MAIN),
                        StatusTextTag(StatusField::CombatLine),
                    ));
                    c.spawn((
                        Text::new("PT -15% · Băng 0% · Lôi 25% · Hỏa 0% · Độc 0%"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                        TextColor(TEXT_GOLD),
                        StatusTextTag(StatusField::ResistLine),
                    ));
                });
        });
}

fn spawn_skills_panel(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
    font: &Handle<Font>,
    open: bool,
) {
    let top_scroll = crate::ui::load_spr_crop(files, images, r"\Spr\Ui3\状态与装备\装备和属性-男.spr", 0, 0, 0, 428, 22);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(10.0),
            top: Val::Px(56.0),
            width: Val::Px(396.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(8.0)),
            border: UiRect::all(Val::Px(2.0)),
            display: if open { Display::Flex } else { Display::None },
            ..default()
        },
        BackgroundColor(Color::srgba(0.24, 0.23, 0.21, 0.96)),
        BorderColor::all(Color::srgb(0.08, 0.08, 0.07)),
        GlobalZIndex(20),
        UiBlocker,
        SkillsPanel,
    ))
    .with_children(|panel| {
            if let Some(h) = top_scroll {
                panel.spawn((
                    ImageNode::new(h),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(20.0),
                        ..default()
                    },
                ));
            }
            // Header
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(7.0)),
                        ..default()
                    },
                    BackgroundColor(BG_HEADER),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("Võ công kỹ năng"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(16.0), ..default() },
                        TextColor(TEXT_GOLD),
                    ));
                    hdr.spawn((
                        Text::new("Điểm KN: 0"),
                        txt_nowrap(),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                        TextColor(TEXT_MUTED),
                        SkillPanelText(SkillPanelField::Points),
                    ));
                    spawn_close_btn(hdr, font, PanelKind::Skills, HudBtnAction::CloseSkills);
                });

            // Skill cards list
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|list| {
                    for i in 0..SKILL_ROWS {
                        list.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(54.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(BG_CARD),
                            BorderColor::all(BORDER_DIM),
                            SkillRow(i),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Node {
                                    width: Val::Px(42.0),
                                    height: Val::Px(42.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(BG_TRACK),
                                BorderColor::all(BORDER_DIM),
                            ))
                            .with_children(|ic| {
                                ic.spawn((
                                    ImageNode::default(),
                                    Node {
                                        width: Val::Px(38.0),
                                        height: Val::Px(38.0),
                                        ..default()
                                    },
                                    SkillRowIcon(i),
                                ));
                            });

                            row.spawn(Node {
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                ..default()
                            })
                            .with_children(|info| {
                                info.spawn((
                                    Text::new(""),
                                    txt_nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(14.0), ..default() },
                                    TextColor(TEXT_MAIN),
                                    SkillRowText(i, SkillRowField::Title),
                                ));
                                info.spawn((
                                    Text::new(""),
                                    txt_nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                                    TextColor(TEXT_MUTED),
                                    SkillRowText(i, SkillRowField::Sub),
                                ));
                            });

                            row.spawn((
                                Node {
                                    width: Val::Px(92.0),
                                    height: Val::Px(34.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(7.0)),
                                    ..default()
                                },
                                BackgroundColor(BG_BTN),
                                BorderColor::all(BORDER_DIM),
                                HudBtn::new(PanelKind::Skills, HudBtnAction::SkillRowAction(i)),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new(""),
                                    txt_nowrap(),
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(12.5), ..default() },
                                    TextColor(TEXT_MAIN),
                                    SkillRowText(i, SkillRowField::BtnLabel),
                                ));
                            });
                        });
                    }
                });

            // Footer tip
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(9.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(7.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor::all(BORDER_DIM),
                ))
                .with_children(|ft| {
                    ft.spawn((
                        Text::new("Đạt Lv.10 tìm NPC「Đường Môn Thị Vệ」ở Ba Lăng Huyện để nhập phái học võ công."),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(12.0), ..default() },
                        TextColor(TEXT_JADE),
                        SkillPanelText(SkillPanelField::FooterTip),
                    ));
                });
        });
}

/// Sync button enabled/active/highlight flags from latest stats & player state.
pub fn sync_button_states(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    player: Query<&Player>,
    mut btns: Query<&mut HudBtn>,
) {
    if !f.in_game {
        return;
    }
    let (is_running, is_sitting) = player.single().map(|p| (p.running, p.sitting)).unwrap_or((true, false));
    let faction_skill = stats
        .skills
        .iter()
        .find(|s| !matches!(s.id, 1 | 2 | 53 | 210) && s.level >= 1);
    let has_jump = stats.skills.iter().any(|s| s.id == 210 && s.level >= 1);

    for mut b in &mut btns {
        match b.action {
            HudBtnAction::SelectSkillSlot(0) => {
                b.disabled = false;
                b.active = stats.active_skill == 53;
                b.highlight = b.active;
            }
            HudBtnAction::SelectSkillSlot(1) => {
                b.disabled = false;
                b.active = faction_skill.is_some_and(|s| stats.active_skill == s.id);
                b.highlight = b.active;
            }
            HudBtnAction::SelectSkillSlot(2) => {
                b.disabled = false;
                b.active = has_jump;
                b.highlight = has_jump;
            }
            HudBtnAction::ToggleRun => {
                b.disabled = !is_running && (stats.sp <= 0 || stats.sp_smooth < 1.0);
                b.active = is_running;
                b.highlight = is_running;
            }
            HudBtnAction::ToggleSit => {
                b.disabled = false;
                b.active = is_sitting;
                b.highlight = is_sitting;
            }
            HudBtnAction::ToggleStatus => {
                b.disabled = false;
                b.active = ui_state.status_open;
                b.highlight = stats.attr_pts > 0 || ui_state.status_open;
            }
            HudBtnAction::ToggleInventory => {
                b.disabled = false;
                b.active = ui_state.inventory_open;
                b.highlight = ui_state.inventory_open;
            }
            HudBtnAction::ToggleSkills => {
                b.disabled = false;
                b.active = ui_state.skills_open;
                b.highlight = stats.skill_pts > 0 || ui_state.skills_open;
            }
            HudBtnAction::AddStat(_) => {
                b.disabled = stats.attr_pts <= 0;
                b.active = false;
                b.highlight = stats.attr_pts > 0;
            }
            HudBtnAction::SkillRowAction(idx) => {
                if let Some(entry) = stats.skills.get(idx) {
                    if matches!(entry.id, 1 | 2 | 53) {
                        b.disabled = false;
                        b.active = stats.active_skill == 53;
                        b.highlight = b.active;
                    } else if entry.id == 210 {
                        b.disabled = false;
                        b.active = entry.level >= 1;
                        b.highlight = entry.level >= 1;
                    } else {
                        let can_up = stats.skill_pts > 0
                            && entry.level < entry.max_level
                            && stats.level >= entry.req_level + entry.level;
                        b.disabled = !can_up && entry.level <= 0;
                        b.active = entry.level >= 1 && stats.active_skill == entry.id;
                        b.highlight = can_up || b.active;
                    }
                } else {
                    b.disabled = true;
                    b.active = false;
                    b.highlight = false;
                }
            }
            _ => {
                b.disabled = false;
                b.active = false;
                b.highlight = false;
            }
        }
    }
}

/// Processes hotkeys (`F3`, `F5`, `Esc`, `F9`), blocks clicks over UI panels, and dispatches button actions.
pub fn update_ui_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    mut stats: ResMut<PlayerStats>,
    dialog: Res<DialogState>,
    mut ui_state: ResMut<InGameUiState>,
    mut actions: ResMut<HudActions>,
    audio: Res<Audio>,
    blockers: Query<(&ComputedNode, &UiGlobalTransform), (With<UiBlocker>, Without<HudBtn>)>,
    mut btns: Query<
        (
            &mut HudBtn,
            &ComputedNode,
            &UiGlobalTransform,
            &mut BackgroundColor,
            &mut BorderColor,
            Option<(&SprBtnFrames, &mut ImageNode)>,
        ),
        Without<UiBlocker>,
    >,
) {
    if !f.in_game {
        ui_state.pointer_over_ui = false;
        return;
    }

    if dialog.open {
        ui_state.pointer_over_ui = true;
        for (mut b, _, _, _, _, _) in &mut btns {
            b.was_hot = false;
        }
        return;
    }

    if keys.just_pressed(KeyCode::F3) {
        ui_state.status_open = !ui_state.status_open;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::F4) {
        ui_state.inventory_open = !ui_state.inventory_open;
        if ui_state.inventory_open {
            ui_state.skills_open = false;
        }
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::F5) {
        ui_state.skills_open = !ui_state.skills_open;
        if ui_state.skills_open {
            ui_state.inventory_open = false;
        }
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::Escape)
        && (ui_state.status_open || ui_state.skills_open || ui_state.inventory_open)
    {
        ui_state.status_open = false;
        ui_state.skills_open = false;
        ui_state.inventory_open = false;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if keys.just_pressed(KeyCode::F9) {
        actions.add_exp = Some(((stats.next_exp + 1) / 2).max(50));
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    ui_state.pointer_over_ui = phys_cursor.is_some_and(|pt| {
        blockers
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt))
    });

    let pressed = mouse.pressed(MouseButton::Left);
    let released = mouse.just_released(MouseButton::Left);

    for (mut btn, cn, tf, mut bg, mut border, spr_opt) in &mut btns {
        let panel_visible = match btn.panel {
            PanelKind::Always => true,
            PanelKind::Status => ui_state.status_open,
            PanelKind::Skills => ui_state.skills_open,
        };
        let hot = panel_visible
            && !btn.disabled
            && cn.size.x > 0.0
            && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt));

        if hot && !btn.was_hot {
            audio.play_ui(UiSound::OverOutgameBtn);
        }
        btn.was_hot = hot;

        if hot && released {
            audio.play_ui(UiSound::WndOpenClose);
            match btn.action {
                HudBtnAction::SelectSkillSlot(0) => {
                    stats.active_skill = 53;
                }
                HudBtnAction::SelectSkillSlot(1) => {
                    if let Some(sk) = stats
                        .skills
                        .iter()
                        .find(|s| !matches!(s.id, 1 | 2 | 53 | 210) && s.level >= 1)
                    {
                        stats.active_skill = sk.id;
                    } else {
                        ui_state.skills_open = true;
                    }
                }
                HudBtnAction::SelectSkillSlot(2) => actions.trigger_jump = true,
                HudBtnAction::SelectSkillSlot(_) => {}
                HudBtnAction::ToggleRun => actions.toggle_run = true,
                HudBtnAction::ToggleSit => actions.toggle_sit = true,
                HudBtnAction::ToggleStatus => ui_state.status_open = !ui_state.status_open,
                HudBtnAction::ToggleInventory => {
                    ui_state.inventory_open = !ui_state.inventory_open;
                    if ui_state.inventory_open {
                        ui_state.skills_open = false;
                    }
                }
                HudBtnAction::ToggleSkills => {
                    ui_state.skills_open = !ui_state.skills_open;
                    if ui_state.skills_open {
                        ui_state.inventory_open = false;
                    }
                }
                HudBtnAction::CloseStatus => ui_state.status_open = false,
                HudBtnAction::CloseSkills => ui_state.skills_open = false,
                HudBtnAction::AddExp => actions.add_exp = Some(((stats.next_exp + 1) / 2).max(50)),
                HudBtnAction::VolDown => actions.vol_delta -= 0.1,
                HudBtnAction::ToggleMute => actions.toggle_mute = true,
                HudBtnAction::VolUp => actions.vol_delta += 0.1,
                HudBtnAction::ToggleHorse => actions.toggle_horse = true,
                HudBtnAction::OpenShop => actions.open_shop = true,
                HudBtnAction::UsePotion(slot) => actions.use_potion = Some(slot),
                HudBtnAction::AddStat(stat) => actions.add_stat = Some(stat),
                HudBtnAction::SkillRowAction(idx) => {
                    if let Some(entry) = stats.skills.get(idx).cloned() {
                        if matches!(entry.id, 1 | 2 | 53) {
                            stats.active_skill = 53;
                        } else if entry.id == 210 {
                            actions.trigger_jump = true;
                        } else if stats.skill_pts > 0
                            && entry.level < entry.max_level
                            && stats.level >= entry.req_level + entry.level
                        {
                            actions.add_skill = Some(entry.id);
                        } else if entry.level >= 1 {
                            stats.active_skill = entry.id;
                        }
                    }
                }
            }
        }

        if let Some((frames, mut img)) = spr_opt {
            let want = if btn.active || (hot && pressed) {
                &frames.down
            } else if hot {
                &frames.over
            } else {
                &frames.up
            };
            if img.image != *want {
                img.image = want.clone();
            }
            bg.0 = Color::NONE;
            *border = BorderColor::all(Color::NONE);
            continue;
        }

        let (fill, edge) = match btn.action {
            HudBtnAction::CloseStatus | HudBtnAction::CloseSkills => (
                if hot { BG_CLOSE_HI } else { BG_CLOSE },
                if hot { BORDER_GOLD_HI } else { BORDER_GOLD },
            ),
            HudBtnAction::ToggleRun | HudBtnAction::ToggleSit => {
                if btn.active {
                    (if hot { BG_RUN_ON_HI } else { BG_RUN_ON }, BORDER_RUN)
                } else {
                    (
                        if hot { BG_WALK_OFF_HI } else { BG_WALK_OFF },
                        if hot { BORDER_GOLD_HI } else { BORDER_DIM },
                    )
                }
            }
            _ if btn.disabled => (BG_BTN_DIS, BORDER_DIM),
            _ if btn.highlight && !btn.active && matches!(btn.action, HudBtnAction::AddStat(_) | HudBtnAction::SkillRowAction(_)) => (
                if hot { BG_BTN_GOLD_HI } else { BG_BTN_GOLD },
                if hot { BORDER_GOLD_HI } else { BORDER_GOLD },
            ),
            _ => (
                if hot && pressed {
                    BG_BTN_PRESS
                } else if hot {
                    BG_BTN_HOVER
                } else {
                    BG_BTN
                },
                if btn.active || hot || btn.highlight {
                    BORDER_GOLD_HI
                } else {
                    BORDER_DIM
                },
            ),
        };
        bg.0 = fill;
        *border = BorderColor::all(edge);
    }
}

pub fn sync_top_and_bars(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    catalog: Res<SkillCatalog>,
    files: Res<Files>,
    audio: Res<Audio>,
    player: Query<&Player>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut bars: Query<
        (&BarFill, &mut Node, Option<&mut BackgroundColor>),
        (Without<TargetPanel>, Without<StatusPanel>, Without<SkillsPanel>, Without<HudTextTag>),
    >,
    mut texts: Query<(&HudTextTag, &mut Text, &mut TextColor), Without<BarFill>>,
    mut panels: Query<
        (&mut Node, Option<&TargetPanel>, Option<&StatusPanel>, Option<&SkillsPanel>),
        (Without<BarFill>, Or<(With<TargetPanel>, With<StatusPanel>, With<SkillsPanel>)>),
    >,
    mut slot_icons: Query<(&HotbarSlotIcon, &mut ImageNode, &mut Visibility)>,
) {
    if !f.in_game {
        return;
    }

    for (mut node, tp, sp, sk) in &mut panels {
        node.display = if tp.is_some() {
            if ui_state.target.is_some() { Display::Flex } else { Display::None }
        } else if sp.is_some() {
            if ui_state.status_open { Display::Flex } else { Display::None }
        } else if sk.is_some() {
            if ui_state.skills_open { Display::Flex } else { Display::None }
        } else {
            node.display
        };
    }

    let pct = |cur: f32, max: f32| (cur / max.max(1.0) * 100.0).clamp(0.0, 100.0);
    let sp_pct = pct(stats.sp_smooth, stats.sp_max as f32);
    for (bar, mut node, bg_opt) in &mut bars {
        let p = match bar.kind {
            BarKind::Life => pct(stats.hp as f32, stats.hp_max as f32),
            BarKind::Mana => pct(stats.mp as f32, stats.mp_max as f32),
            BarKind::Stamina => sp_pct,
            BarKind::Exp => pct(stats.exp as f32, stats.next_exp as f32),
            BarKind::TargetLife => ui_state
                .target
                .as_ref()
                .map(|t| pct(t.hp as f32, t.hp_max as f32))
                .unwrap_or(0.0),
        };
        node.width = Val::Percent(p);
        if bar.kind == BarKind::Stamina {
            if let Some(mut bg) = bg_opt {
                bg.0 = if sp_pct < 30.0 { BAR_SP_LOW } else { BAR_SP };
            }
        }
    }

    let (is_running, is_sitting) = player.single().map(|p| (p.running, p.sitting)).unwrap_or((true, false));
    let faction_skill = stats.skills.iter().find(|s| !matches!(s.id, 1 | 2 | 53 | 210));
    let jump_skill = stats.skills.iter().find(|s| s.id == 210 && s.level >= 1);
    let vol_text = if audio.is_muted() {
        "Tắt tiếng".to_string()
    } else {
        format!("Âm lượng {}%", audio.volume_pct())
    };
    let map_display = crate::vi::map_name(&ui_state.map_name);
    let zone_str = if stats.fight_state != 0 {
        "Chiến đấu"
    } else {
        "Trong thành"
    };
    let map_label = format!(
        "{} · {}  {}, {}",
        map_display,
        zone_str,
        ui_state.player_coords.0 / 100,
        ui_state.player_coords.1 / 100
    );

    for (tag, mut t, mut color) in &mut texts {
        match tag.0 {
            HudTextKind::Level => t.0 = stats.level.to_string(),
            HudTextKind::Name => t.0 = f.role.clone(),
            HudTextKind::Title => t.0 = stats.title_name().to_string(),
            HudTextKind::HpText => t.0 = format!("{}/{}", stats.hp, stats.hp_max),
            HudTextKind::MpText => t.0 = format!("{}/{}", stats.mp, stats.mp_max),
            HudTextKind::SpText => t.0 = format!("{}/{}", stats.sp_smooth.round() as i32, stats.sp_max),
            HudTextKind::ExpText => {
                let pct = (stats.exp as f32 / stats.next_exp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
                t.0 = format!("{pct:.2}%");
            }
            HudTextKind::TargetTitle => {
                if let Some(ref tg) = ui_state.target {
                    t.0 = format!("{}  Lv.{}", tg.name, tg.level);
                }
            }
            HudTextKind::TargetHp => {
                if let Some(ref tg) = ui_state.target {
                    t.0 = format!("{}/{}", tg.hp.max(0), tg.hp_max);
                }
            }
            HudTextKind::MapLabel => {
                t.0 = map_label.clone();
                color.0 = if stats.fight_state != 0 { TEXT_RED } else { TEXT_JADE };
            }
            HudTextKind::VolLabel => t.0 = vol_text.clone(),
            HudTextKind::RunTitle => {
                t.0 = if is_running { "Chạy ON" } else { "Đi bộ OFF" }.to_string();
                color.0 = if is_running { TEXT_JADE } else { TEXT_MAIN };
            }
            HudTextKind::SitTitle => {
                t.0 = if is_sitting { "Đang thiền" } else { "Thiền" }.to_string();
                color.0 = if is_sitting { TEXT_JADE } else { TEXT_MAIN };
            }
            HudTextKind::StatusBadge => {
                t.0 = if stats.attr_pts > 0 {
                    format!("Nhân vật +{}", stats.attr_pts)
                } else {
                    "Nhân vật".to_string()
                };
                color.0 = if stats.attr_pts > 0 { TEXT_GOLD } else { TEXT_MAIN };
            }
            HudTextKind::InventoryBadge => {
                t.0 = "Hành trang".to_string();
                color.0 = if ui_state.inventory_open { TEXT_GOLD } else { TEXT_MAIN };
            }
            HudTextKind::SkillsBadge => {
                t.0 = if stats.skill_pts > 0 {
                    format!("Võ công +{}", stats.skill_pts)
                } else {
                    "Võ công".to_string()
                };
                color.0 = if stats.skill_pts > 0 { TEXT_GOLD } else { TEXT_MAIN };
            }
            HudTextKind::Slot2Fallback => {
                t.0 = if faction_skill.is_some() { String::new() } else { "Lv10".to_string() };
            }
            HudTextKind::Slot3Fallback => {
                t.0 = if jump_skill.is_some() { String::new() } else { "Khinh".to_string() };
            }
            HudTextKind::PotionCount(slot) => {
                let idx = (slot.saturating_sub(1) as usize).min(2);
                t.0 = stats.potions[idx].to_string();
            }
        }
    }

    for (icon, mut img, mut vis) in &mut slot_icons {
        let skill = match icon.0 {
            0 => Some((53u16, 1)),
            1 => faction_skill.map(|s| (s.id, s.level)),
            2 => jump_skill.map(|s| (s.id, s.level)),
            _ => None,
        };
        if let Some((sid, lv)) = skill {
            if let Some(meta) = catalog.0.get(&sid) {
                if let Some(h) = load_icon(&files, &mut images, &mut icon_cache, &meta.icon) {
                    if img.image != h {
                        img.image = h;
                    }
                    img.color = if lv <= 0 {
                        Color::srgba(0.55, 0.55, 0.55, 0.9)
                    } else {
                        Color::WHITE
                    };
                    *vis = Visibility::Inherited;
                    continue;
                }
            }
        }
        *vis = Visibility::Hidden;
    }
}

pub fn sync_status_panel(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    mut texts: Query<(&StatusTextTag, &mut Text, &mut TextColor)>,
) {
    if !f.in_game || !ui_state.status_open {
        return;
    }
    for (tag, mut t, mut color) in &mut texts {
        match tag.0 {
            StatusField::SummaryTop => {
                t.0 = format!("{} · {} · {} lượng", f.role, stats.title_name(), stats.cash);
            }
            StatusField::SummaryBot => {
                t.0 = format!("Ngũ hành: {} · Lv.{} · KN {}/{}", stats.series_name(), stats.level, stats.exp, stats.next_exp);
            }
            StatusField::AttrPts => {
                t.0 = format!("Điểm tiềm năng: {}", stats.attr_pts);
                color.0 = if stats.attr_pts > 0 { TEXT_GOLD } else { TEXT_MUTED };
            }
            StatusField::Strength => t.0 = format!("Sức mạnh {}", stats.strength),
            StatusField::Dexterity => t.0 = format!("Thân pháp {}", stats.dexterity),
            StatusField::Vitality => t.0 = format!("Sinh khí {}", stats.vitality),
            StatusField::Energy => t.0 = format!("Nội công {}", stats.energy),
            StatusField::CombatLine => {
                t.0 = format!("Công {}-{} · Chính xác {} · Né {} · Tốc độ {}", stats.dmg, stats.dmg_max.max(stats.dmg), stats.ar, stats.def, stats.run_speed);
            }
            StatusField::ResistLine => {
                t.0 = format!("PT {}% · Băng {}% · Lôi {}% · Hỏa {}% · Độc {}%", stats.rphy, stats.rcold, stats.rlight, stats.rfire, stats.rpois);
            }
        }
    }
}

pub fn sync_skills_panel(
    f: Res<Form>,
    stats: Res<PlayerStats>,
    ui_state: Res<InGameUiState>,
    catalog: Res<SkillCatalog>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut rows: Query<(&SkillRow, &mut Node)>,
    mut row_icons: Query<(&SkillRowIcon, &mut ImageNode), Without<SkillRow>>,
    mut row_texts: Query<(&SkillRowText, &mut Text, &mut TextColor), Without<SkillRow>>,
    mut panel_texts: Query<(&SkillPanelText, &mut Text), (Without<SkillRow>, Without<SkillRowText>)>,
) {
    if !f.in_game || !ui_state.skills_open {
        return;
    }

    for (row, mut node) in &mut rows {
        node.display = if row.0 < stats.skills.len() {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (icon, mut img) in &mut row_icons {
        let Some(entry) = stats.skills.get(icon.0) else { continue };
        let Some(meta) = catalog.0.get(&entry.id) else { continue };
        if let Some(h) = load_icon(&files, &mut images, &mut icon_cache, &meta.icon) {
            if img.image != h {
                img.image = h;
            }
        }
        img.color = if entry.level <= 0 {
            Color::srgba(0.55, 0.55, 0.55, 0.9)
        } else {
            Color::WHITE
        };
    }

    for (rt, mut t, mut color) in &mut row_texts {
        let Some(entry) = stats.skills.get(rt.0) else { continue };
        let name = catalog
            .0
            .get(&entry.id)
            .map(|m| m.name.as_str())
            .unwrap_or("Võ công");
        let is_basic = matches!(entry.id, 1 | 2 | 53);
        let is_selected = if is_basic {
            entry.id == 53 && stats.active_skill == 53
        } else {
            entry.level >= 1 && stats.active_skill == entry.id
        };
        let can_up = !is_basic
            && stats.skill_pts > 0
            && entry.level < entry.max_level
            && stats.level >= entry.req_level + entry.level;

        match rt.1 {
            SkillRowField::Title => {
                t.0 = format!("{name}  Lv.{}/{}", entry.level, entry.max_level);
                color.0 = if is_selected { TEXT_GOLD } else { TEXT_MAIN };
            }
            SkillRowField::Sub => {
                t.0 = if is_basic {
                    "Chiêu cơ bản · Không thể cộng điểm".to_string()
                } else if entry.id == 210 {
                    "Khinh công · Tốn nội 1 · Chuột phải / Space để nhảy".to_string()
                } else if entry.id == 45 {
                    format!("Tuyệt học Đường Môn · Tốn nội 4 · Cần Lv.{}", entry.req_level)
                } else {
                    format!("Võ công môn phái · Cần Lv.{}", entry.req_level)
                };
                color.0 = TEXT_MUTED;
            }
            SkillRowField::BtnLabel => {
                t.0 = if is_basic {
                    if is_selected { "Đang dùng".into() } else { "Dùng".into() }
                } else if entry.id == 210 {
                    "Nhảy [Space]".into()
                } else if can_up {
                    "+ Nâng cấp".into()
                } else if entry.level >= 1 {
                    if is_selected { "Đang dùng".into() } else { "Dùng".into() }
                } else if stats.level < entry.req_level {
                    format!("Cần Lv.{}", entry.req_level)
                } else {
                    "Thiếu điểm".into()
                };
                color.0 = if can_up || is_selected || entry.id == 210 { TEXT_GOLD } else { TEXT_MAIN };
            }
        }
    }

    let has_faction = stats.skills.iter().any(|s| !matches!(s.id, 1 | 2 | 53 | 210));
    for (pt, mut t) in &mut panel_texts {
        match pt.0 {
            SkillPanelField::Points => t.0 = format!("Điểm KN: {}", stats.skill_pts),
            SkillPanelField::FooterTip => {
                t.0 = if !has_faction {
                    "Đạt Lv.10 tìm NPC「Đường Môn Thị Vệ」ở Ba Lăng Huyện để nhập phái học võ công.".into()
                } else {
                    "Nhấn 1 / 2 để đổi chiêu, bấm「+ Nâng cấp」để tăng cấp võ công.".into()
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn scene_step_matches_original_walk_and_run_speeds() {
        // WalkSpeed = 5 @ 18 FPS => 90 scene/s (90 px/s E/W, 45 px/s screen N/S)
        let east_walk = scene_step(Vec2::new(1.0, 0.0), 5, 1.0);
        assert!((east_walk.x - 90.0).abs() < 0.01 && east_walk.y.abs() < 0.01);

        let south_walk = scene_step(Vec2::new(0.0, 2.0), 5, 1.0);
        assert!((south_walk.y - 90.0).abs() < 0.01 && south_walk.x.abs() < 0.01);
        assert!((south_walk.y * 0.5 - 45.0).abs() < 0.01);

        // RunSpeed = 10 @ 18 FPS => 180 scene/s
        let east_run = scene_step(Vec2::new(1.0, 0.0), 10, 1.0);
        assert!((east_run.x - 180.0).abs() < 0.01);
        let south_run = scene_step(Vec2::new(0.0, 2.0), 10, 1.0);
        assert!((south_run.y * 0.5 - 90.0).abs() < 0.01);
    }

    #[test]
    fn player_stats_parses_server_stat_line_and_loads_skills() {
        let mut st = PlayerStats::default();
        let lvl_first = st.apply_stat_line(
            "stat series=1 level=1 exp=0 next=100 hp=41 hpmax=41 mp=38 mpmax=38 sp=100 spmax=100 str=20 dex=35 vit=20 eng=25 attr=0 spoint=0 ws=5 rs=10 dmg=5 ar=112 def=8 rphy=-15 rcold=0 rlight=25 rfire=0 rpois=0 run=0 faction=none cash=0",
        );
        assert!(!lvl_first);
        assert_eq!(st.series_name(), "Mộc");
        assert_eq!(st.title_name(), "Tân thủ hệ Mộc");
        assert_eq!(st.hp_max, 41);
        assert_eq!(st.mp_max, 38);
        assert_eq!(st.dexterity, 35);

        let lvl_up = st.apply_stat_line(
            "stat series=1 level=2 exp=20 next=500 hp=44 hpmax=44 mp=40 mpmax=40 sp=101 spmax=101 str=20 dex=35 vit=20 eng=25 attr=5 spoint=1 ws=5 rs=10 dmg=5 ar=112 def=8 rphy=-15 rcold=0 rlight=25 rfire=0 rpois=0 run=0 faction=唐门 cash=10",
        );
        assert!(lvl_up);
        assert_eq!(st.level, 2);
        assert_eq!(st.attr_pts, 5);
        assert_eq!(st.skill_pts, 1);
        assert_eq!(st.title_name(), "Đường Môn");
        assert_eq!(st.cash, 10);

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let cat = SkillCatalog::load(&files);
        for id in [53u16, 1, 2, 210, 45, 63] {
            let meta = cat.0.get(&id).expect("skill meta present");
            assert!(files.find(&meta.icon).is_some(), "missing skill icon {}", meta.icon);
        }
    }
}
