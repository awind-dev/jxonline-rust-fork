//! P0 Core Gameplay UI & Systems inspired by `VoLam_Client`:
//! 1. **Auto-Play (`UiAutoPlayNew` / `vt_auto_plus.ini` / `vt_quay_quai.ini`)**:
//!    Integrated auto-combat, ComboLife HP/MP potion drinker, periodic auto-buff,
//!    auto-loot filter, QuaiKet anti-stuck blacklist, return-to-anchor, and emergency TownPortal.
//! 2. State of **Rương Chứa Đồ** (its window is `store_box_ui`) & **Thổ Địa Phù (`TownPortal`)**.
//! 3. **Dã Tẩu (`UiDaTau`, `Spr/datau/`)**: streak quest tracker & 5-reward selector.
//! 4. **Elite (Blue) & Boss Hoàng Kim (Gold) Ground Auras (`vongsangjackie*.spr`)**.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use jx_spr::Spr;

use crate::bitmap_font::{Align, BitmapText};
use crate::audio::{Audio, UiSound};
use crate::files::Files;
use crate::hud_ui::{HudActions, PlayerStats, SkillCatalog};
use crate::inv_ui::{ClientItem, HeldOrigin, InventoryState};
use crate::chat_ui::ChatState;
use crate::store_box_layout::{BoxBtn, MoneyPrompt};
use crate::ui::{load_spr_frame, load_spr_frames, Ini, Rect4};
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};

const PANEL_BG: Color = Color::srgba(0.08, 0.06, 0.04, 0.94);
const PANEL_BORDER: Color = Color::srgb(0.68, 0.54, 0.28);
const HEADER_BG: Color = Color::srgba(0.18, 0.12, 0.06, 0.96);
const BTN_BG: Color = Color::srgba(0.20, 0.15, 0.09, 0.95);
const BTN_ACTIVE: Color = Color::srgba(0.16, 0.44, 0.22, 0.96);
const BTN_GOLD: Color = Color::srgba(0.46, 0.34, 0.10, 0.96);
const BTN_DANGER: Color = Color::srgba(0.48, 0.14, 0.12, 0.96);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.92, 0.84);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.86, 0.32);
const TEXT_MUTED: Color = Color::srgb(0.72, 0.68, 0.60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickupFilter {
    All,
    GoldAndMoney,
    Off,
}

impl PickupFilter {
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::GoldAndMoney,
            Self::GoldAndMoney => Self::Off,
            Self::Off => Self::All,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::GoldAndMoney => "Hoàng Kim & Tiền",
            Self::Off => "Tắt",
        }
    }
}

#[derive(Clone, Debug)]
pub struct AutoPlayConfig {
    pub enabled: bool,
    pub settings_open: bool,
    pub radius: f32,
    pub hp_pct: i32,
    pub mp_pct: i32,
    pub auto_buff: bool,
    pub pickup: PickupFilter,
    pub return_to_anchor: bool,
    pub auto_portal: bool,
    pub anchor: Option<Vec2>,
    pub potion_cd: f32,
    pub buff_cd: f32,
    pub pickup_cd: f32,
    pub stuck_target: Option<u32>,
    pub stuck_hp: i32,
    pub stuck_t: f32,
    pub blacklist: HashMap<u32, f32>,
    pub warned_safe_zone: bool,
}

impl Default for AutoPlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            settings_open: false,
            radius: 750.0,
            hp_pct: 65,
            mp_pct: 40,
            auto_buff: true,
            pickup: PickupFilter::All,
            return_to_anchor: true,
            auto_portal: false,
            anchor: None,
            potion_cd: 0.0,
            buff_cd: 0.0,
            pickup_cd: 0.0,
            stuck_target: None,
            stuck_hp: 0,
            stuck_t: 0.0,
            blacklist: HashMap::new(),
            warned_safe_zone: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DaTauState {
    pub open: bool,
    pub streak: i32,
    pub kind: i32,
    pub target: i32,
    pub need: i32,
    pub done: i32,
    pub reward_ready: bool,
    pub prise_title: String,
    pub prise_options: Vec<(String, u8)>,
}

impl DaTauState {
    pub fn quest_desc(&self) -> String {
        let status = match self.kind {
            0 => "Chưa bắt đầu chuỗi nhiệm vụ Dã Tẩu. Hãy đối thoại với Dã Tẩu để nhận.",
            1 => "Đang thực hiện nhiệm vụ Dã Tẩu hiện tại. Gặp Dã Tẩu để kiểm tra và trả nhiệm vụ.",
            2 => "Đã hoàn thành nhiệm vụ! Hãy chọn phần thưởng tại Dã Tẩu.",
            3 => "Đã nhận thưởng nhiệm vụ gần nhất. Gặp Dã Tẩu để nhận nhiệm vụ tiếp theo.",
            _ => "Nhiệm vụ Dã Tẩu",
        };
        format!(
            "{status}\nTổng hoàn thành: {} · Chuỗi: {} · Vòng: {} · Lượt hủy còn: {}",
            self.streak, self.target, self.need, self.done
        )
    }

    pub fn is_completable(&self, _cash: i32) -> bool {
        false
    }
}

#[derive(Clone, Debug)]
pub struct SplitPrompt {
    pub origin: HeldOrigin,
    pub uid: u32,
    pub name: String,
    pub max_qty: u16,
    pub input: String,
}

impl SplitPrompt {
    fn command(&self, qty: u16) -> String {
        // Worn items do not stack, so the stack is in the chest or the bag.
        let room = if self.origin == HeldOrigin::StoreBox { "box" } else { "bag" };
        format!("{room}_split {} {qty}", self.uid)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoPlayTab {
    Recovery,
    Pick,
    #[default]
    Fight,
    Other,
}

impl AutoPlayTab {
    const ALL: [(Self, &'static str, &'static str); 4] = [
        (Self::Recovery, "RecoveryBtn", "Phục hồi"),
        (Self::Pick, "PickBtn", "Nhặt đồ"),
        (Self::Fight, "FightBtn", "Chiến đấu"),
        (Self::Other, "OtherBtn", "Hậu cần"),
    ];
}

#[derive(Resource, Default)]
pub struct P0State {
    pub auto: AutoPlayConfig,
    pub auto_tab: AutoPlayTab,
    pub box_open: bool,
    pub box_active_tab: u8,
    pub store_cash: i32,
    /// The open "Số tiền" box.
    pub money_box: Option<MoneyPrompt>,
    pub box_items: Vec<ClientItem>,
    pub incoming_box: Vec<ClientItem>,
    pub hovered_box_cell: Option<(u8, u8)>,
    pub hovered_box_uid: Option<u32>,
    pub hovered_box_btn: Option<BoxBtn>,
    pub split: Option<SplitPrompt>,
    pub datau: DaTauState,
    pub enchase: crate::enchase_ui::EnchaseState,
    pub trade: crate::trade_ui::TradeState,
    pub ktc: crate::ktc_ui::KtcState,
    pub ui_dirty: bool,
    pub bar_sig: (bool, bool),
}

impl P0State {
    pub fn blocks_keyboard(&self) -> bool {
        self.money_prompt().is_some() || self.split.is_some() || self.trade.has_keyboard() || self.ktc.has_keyboard()
    }

    /// The shown number box. The ones for money need the open chest.
    pub fn money_prompt(&self) -> Option<MoneyPrompt> {
        self.money_box.filter(|m| self.box_open || !m.kind.needs_chest())
    }

    pub fn any_modal_open(&self) -> bool {
        self.auto.settings_open || self.datau.open || self.split.is_some()
    }

    /// Closes the chest window with its "Số tiền" box. The caller tells the server.
    pub fn close_box(&mut self) {
        self.box_open = false;
        self.money_box = None;
        self.hovered_box_cell = None;
        self.hovered_box_uid = None;
        self.hovered_box_btn = None;
        self.ui_dirty = true;
    }

    pub fn close_modals(&mut self) {
        self.auto.settings_open = false;
        self.close_box();
        self.split = None;
        self.datau.open = false;
        self.ui_dirty = true;
    }

    pub fn handle_server_line(&mut self, msg: &str) -> bool {
        if self.enchase.handle_server_line(msg) {
            return true;
        }
        if msg == "box_open" {
            self.box_open = true;
            self.incoming_box.clear();
            self.ui_dirty = true;
            return true;
        }
        if let Some(rest) = msg.strip_prefix("box_cash ") {
            if let Ok(v) = rest.trim().parse::<i32>() {
                self.store_cash = v.max(0);
                self.ui_dirty = true;
            }
            return true;
        }
        if let Some(rest) = msg.strip_prefix("box_item ") {
            let fields: Vec<&str> = rest.split_whitespace().collect();
            if let Some(it) = ClientItem::parse_fields(&fields) {
                self.incoming_box.push(it);
            }
            return true;
        }
        if msg == "box_end" {
            self.box_items = std::mem::take(&mut self.incoming_box);
            self.ui_dirty = true;
            return true;
        }
        if let Some(rest) = msg.strip_prefix("prise_open ") {
            let mut parts = rest.split('|');
            self.datau.prise_title = parts.next().unwrap_or("Ngươi hãy chọn phần thưởng!").trim().to_string();
            self.datau.prise_options = parts
                .filter_map(|p| {
                    let (lbl, ic) = p.rsplit_once('~')?;
                    Some((lbl.trim().to_string(), ic.trim().parse::<u8>().unwrap_or(0)))
                })
                .collect();
            self.datau.reward_ready = true;
            self.datau.open = true;
            self.ui_dirty = true;
            return true;
        }
        if msg == "datau_open" {
            self.datau.open = true;
            self.ui_dirty = true;
            return true;
        }
        if let Some(rest) = msg.strip_prefix("datau ") {
            let nums: Vec<i32> = rest.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            if nums.len() >= 6 {
                self.datau.streak = nums[0];
                self.datau.kind = nums[1];
                self.datau.target = nums[2];
                self.datau.need = nums[3];
                self.datau.done = nums[4];
                self.datau.reward_ready = nums[5] != 0;
                self.ui_dirty = true;
            }
            return true;
        }
        false
    }
}

/// Animated ground aura sprite attached to `KNpcGold` (`elite >= 1`) monsters.
#[derive(Component)]
pub struct NpcEliteAura {
    pub npc_id: u32,
    pub elite: u8,
    pub t: f32,
}

#[derive(Resource, Default)]
pub struct EliteAuraAssets {
    pub loaded: bool,
    pub frames: Vec<(Handle<Image>, Vec2)>,
}

fn decode_spr_frames(
    spr: &Arc<Spr>,
    images: &mut Assets<Image>,
) -> Vec<(Handle<Image>, Vec2)> {
    let mut out = Vec::with_capacity(spr.frames.len());
    for i in 0..spr.frames.len() {
        let Some(f) = spr.frame(i) else { continue };
        if f.width == 0 || f.height == 0 {
            continue;
        }
        let img = Image::new(
            bevy::render::render_resource::Extent3d {
                width: f.width as u32,
                height: f.height as u32,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            f.rgba.clone(),
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        );
        out.push((images.add(img), Vec2::new(f.width as f32, f.height as f32)));
    }
    out
}

pub fn ensure_elite_aura_assets(
    files: &Files,
    images: &mut Assets<Image>,
    assets: &mut EliteAuraAssets,
) {
    if assets.loaded {
        return;
    }
    assets.loaded = true;
    for path in [
        r"\spr\vongsangjackie1_15frame.spr",
        r"\spr\vongsangjackie2_20frame.spr",
        r"\spr\vongsangjackie9_10frame.spr",
        r"\spr\vongsangjackie15_10frame.spr",
        r"\spr\vongsangjackie10_10frame.spr",
        r"\spr\vongsangjackie12_15frame.spr",
        r"\spr\skill\少林\sl_07_罗汉阵.spr",
    ] {
        if let Some(spr) = files.spr(path) {
            let frames = decode_spr_frames(&spr, images);
            if !frames.is_empty() {
                assets.frames = frames;
                break;
            }
        }
    }
}

pub fn animate_elite_auras(
    time: Res<Time>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut assets: ResMut<EliteAuraAssets>,
    npcs_q: Query<&crate::NpcMark>,
    mut q: Query<(&mut NpcEliteAura, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    if q.is_empty() {
        return;
    }
    ensure_elite_aura_assets(&files, &mut images, &mut assets);
    let dt = time.delta_secs();
    for (mut aura, mut sp, mut tf, mut vis) in &mut q {
        let alive = npcs_q
            .iter()
            .find(|n| n.id == aura.npc_id)
            .is_some_and(|n| n.action != crate::npcres::NpcAction::Dead);
        if !alive {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        aura.t += dt;
        let frames = &assets.frames;
        if !frames.is_empty() {
            let idx = ((aura.t * 11.0) as usize) % frames.len();
            let (ref h, _sz) = frames[idx];
            if sp.image != *h {
                sp.image = h.clone();
            }
            sp.color = Color::srgba(1.30, 1.10, 0.35, 0.90);
            sp.custom_size = None;
        } else {
            let pulse = 0.85 + 0.15 * (aura.t * 4.0).sin();
            sp.custom_size = Some(Vec2::new(64.0 * pulse, 32.0 * pulse));
            sp.color = Color::srgba(1.0, 0.82, 0.15, 0.42 * pulse);
            tf.scale = Vec3::ONE;
        }
    }
}

/// Detect gold/elite NPC (`1`) from `[Tinh Anh]` / `[Boss]` prefix; `0` for normal NPCs.
pub fn elite_rank_of(name: &str) -> u8 {
    if name.starts_with("[Boss]") || name.starts_with("[Tinh Anh]") {
        1
    } else {
        0
    }
}

// ============================================================================
// P0 Quick Action Bar + Interactive Panels (Auto-Play, Rương Chứa Đồ, Dã Tẩu)
// ============================================================================

#[derive(Component)]
pub struct P0BarRoot;

#[derive(Component)]
pub struct P0PanelRoot;

pub const AUTO_PANEL_SIZE: Vec2 = Vec2::new(312.0, 464.0);
pub const DATAU_PANEL_SIZE: Vec2 = Vec2::new(433.0, 286.0);

pub fn auto_is_bare_at(p: Vec2) -> bool {
    if p.x < 0.0 || p.y < 0.0 || p.x >= AUTO_PANEL_SIZE.x || p.y >= AUTO_PANEL_SIZE.y {
        return false;
    }
    let inside = |x: f32, y: f32, w: f32, h: f32| p.x >= x && p.x < x + w && p.y >= y && p.y < y + h;
    !(inside(9.0, 39.0, 294.0, 24.0)
        || inside(8.0, 68.0, 296.0, 358.0)
        || inside(12.0, 432.0, 288.0, 26.0))
}

pub fn datau_is_bare_at(p: Vec2) -> bool {
    if p.x < 0.0 || p.y < 0.0 || p.x >= DATAU_PANEL_SIZE.x || p.y >= DATAU_PANEL_SIZE.y {
        return false;
    }
    let inside = |x: f32, y: f32, w: f32, h: f32| p.x >= x && p.x < x + w && p.y >= y && p.y < y + h;
    !(inside(30.0, 40.0, 373.0, 140.0) || inside(20.0, 185.0, 393.0, 92.0))
}

#[derive(Component)]
pub struct AutoSettingsPanelRoot;

#[derive(Component)]
pub struct DaTauPanelRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum P0Btn {
    ToggleAuto,
    OpenAutoSettings,
    AutoTab(AutoPlayTab),
    CloseModals,
    // Auto settings
    AutoCycleRadius,
    AutoCycleHpPct,
    AutoCycleMpPct,
    AutoToggleBuff,
    AutoCyclePickup,
    AutoToggleReturn,
    AutoTogglePortal,
    // Dã Tẩu
    DaTauAccept,
    DaTauComplete,
    DaTauCancel,
    DaTauReward(u8),
    // Split stack modal
    SplitStep(i32),
    SplitHalf,
    SplitConfirm,
    SplitCancel,
}

fn spawn_btn(
    parent: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: P0Btn,
    bg: Color,
    text_color: Color,
    font_px: f32,
) {
    parent
        .spawn((
            action,
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(PANEL_BORDER),
        ))
        .with_children(|b| {
            b.spawn((
                BitmapText::label(label, font_px, text_color),
            ));
        });
}

pub fn rebuild_p0_bar(
    mut commands: Commands,
    mut p0: ResMut<P0State>,
    in_game: Query<(), With<crate::Player>>,
    existing: Query<Entity, With<P0BarRoot>>,
) {
    if in_game.is_empty() {
        for e in &existing {
            commands.entity(e).despawn();
        }
        return;
    }
    let sig = (p0.auto.enabled, p0.auto.settings_open);
    if !existing.is_empty() && p0.bar_sig == sig && !p0.ui_dirty {
        return;
    }
    p0.bar_sig = sig;
    for e in &existing {
        commands.entity(e).despawn();
    }

    let auto_bg = if p0.auto.enabled { BTN_ACTIVE } else { BTN_BG };
    let auto_lbl = if p0.auto.enabled {
        "[Z] Auto: BẬT"
    } else {
        "[Z] Auto: Tắt"
    };
    let cfg_bg = if p0.auto.settings_open { BTN_GOLD } else { BTN_BG };

    commands
        .spawn((
            P0BarRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(21.0),
                left: Val::Px(6.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                padding: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.05, 0.03, 0.86)),
            BorderColor::all(Color::srgba(0.62, 0.48, 0.24, 0.82)),
            GlobalZIndex(UiLayer::HUD_QUICKBAR),
            UiSurface::new(UiSurfaceKind::AutoBar, UiLayer::HUD_QUICKBAR),
        ))
        .with_children(|row| {
            spawn_btn(row, auto_lbl, P0Btn::ToggleAuto, auto_bg, TEXT_MAIN, 11.5);
            spawn_btn(row, "Cài đặt", P0Btn::OpenAutoSettings, cfg_bg, TEXT_GOLD, 11.5);
        });
}

#[derive(Clone, Debug)]
struct DaTauLayout {
    main: Rect4,
    main_img: String,
    notice: Rect4,
    notice_color: Color,
    reward_imgs: [String; 6],
    slot_rects: [Rect4; 3],
}

impl DaTauLayout {
    fn load(files: &Files) -> Self {
        let ini = Ini::load(files, "UiDaTau");
        let rect_or = |sec: &str, def: Rect4| {
            ini.find(sec)
                .map(|s| s.rect())
                .filter(|r| r.w > 0.0 && r.h > 0.0)
                .unwrap_or(def)
        };
        let main = rect_or("Main", Rect4 { x: 200.0, y: 150.0, w: 400.0, h: 400.0 });
        let main_img = ini
            .find("Main")
            .and_then(|s| s.str("Image"))
            .unwrap_or(r"\Spr\Ui\Custom\DaTau\Main.spr")
            .to_string();
        let notice = rect_or("Notice", Rect4 { x: 30.0, y: 40.0, w: 373.0, h: 140.0 });
        let notice_color = ini
            .find("Notice")
            .and_then(|s| s.color("Color"))
            .unwrap_or(Color::srgb_u8(255, 250, 196));
        let img = |sec: &str, def: &str| {
            ini.find(sec)
                .and_then(|s| s.str("Image"))
                .unwrap_or(def)
                .to_string()
        };
        Self {
            main,
            main_img,
            notice,
            notice_color,
            reward_imgs: [
                img("ExpBtn", r"\Spr\Ui\Custom\DaTau\ExpBtn.spr"),
                img("MoneyBtn", r"\Spr\Ui\Custom\DaTau\Money.spr"),
                img("ItemBtn", r"\Spr\Ui\Custom\DaTau\Item.spr"),
                img("PointBtn", r"\Spr\Ui\Custom\DaTau\PointBtn.spr"),
                img("LuckyBtn", r"\Spr\Ui\Custom\DaTau\Lucky.spr"),
                img("RandomBtn", r"\Spr\Ui\Custom\DaTau\Random.spr"),
            ],
            slot_rects: [
                rect_or("ExpBtn", Rect4 { x: 68.0, y: 192.0, w: 50.0, h: 50.0 }),
                rect_or("PointBtn", Rect4 { x: 188.0, y: 192.0, w: 50.0, h: 50.0 }),
                rect_or("LuckyBtn", Rect4 { x: 316.0, y: 192.0, w: 50.0, h: 50.0 }),
            ],
        }
    }
}

#[derive(Clone, Debug)]
struct AutoPlayLayout {
    main: Rect4,
    main_img: String,
    tab_img: String,
    tabs: [Rect4; 4],
    page: Rect4,
    start_rect: Rect4,
    start_img: String,
    stop_img: String,
    hide_rect: Rect4,
    hide_img: String,
}

impl AutoPlayLayout {
    fn load(files: &Files) -> Self {
        let ini = Ini::load(files, "UiAutoPlay");
        let rect_or = |sec: &str, def: Rect4| {
            ini.find(sec)
                .map(|s| s.rect())
                .filter(|r| r.w > 0.0 && r.h > 0.0)
                .unwrap_or(def)
        };
        let str_or = |sec: &str, def: &str| {
            ini.find(sec)
                .and_then(|s| s.str("Image"))
                .unwrap_or(def)
                .to_string()
        };
        let main = rect_or("Main", Rect4 { x: 244.0, y: 64.0, w: 320.0, h: 444.0 });
        let main_img = str_or("Main", r"\Spr\Ui\UiAutoPlay\bg.spr");
        let tab_img = str_or("RecoveryBtn", r"\Spr\Ui\UiAutoPlay\tab.spr");
        let tabs = [
            rect_or("RecoveryBtn", Rect4 { x: 9.0, y: 39.0, w: 72.0, h: 24.0 }),
            rect_or("PickBtn", Rect4 { x: 83.0, y: 39.0, w: 72.0, h: 24.0 }),
            rect_or("FightBtn", Rect4 { x: 157.0, y: 39.0, w: 72.0, h: 24.0 }),
            rect_or("OtherBtn", Rect4 { x: 231.0, y: 39.0, w: 72.0, h: 24.0 }),
        ];
        let page = rect_or("Page", Rect4 { x: 8.0, y: 68.0, w: 296.0, h: 358.0 });
        let start_rect = rect_or("UnActiveText", Rect4 { x: 12.0, y: 432.0, w: 130.0, h: 26.0 });
        let start_img = str_or("UnActiveText", r"\Spr\Ui\UiAutoPlay\btn_start.spr");
        let stop_img = str_or("ActiveText", r"\Spr\Ui\UiAutoPlay\btn_stop.spr");
        let hide_rect = rect_or("CloseText", Rect4 { x: 170.0, y: 432.0, w: 130.0, h: 26.0 });
        let hide_img = str_or("CloseText", r"\Spr\Ui\UiAutoPlay\btn_hide.spr");
        Self { main, main_img, tab_img, tabs, page, start_rect, start_img, stop_img, hide_rect, hide_img }
    }
}

#[derive(Clone, Debug)]
struct BreakItemLayout {
    main: Rect4,
    main_img: String,
    title: Rect4,
    title_color: Color,
    item_name: Rect4,
    item_color: Color,
    input: Rect4,
    input_color: Color,
    inc: Rect4,
    inc_img: String,
    dec: Rect4,
    dec_img: String,
    split: Rect4,
    split_img: String,
    ok: Rect4,
    ok_img: String,
    cancel: Rect4,
    cancel_img: String,
}

impl BreakItemLayout {
    fn load(files: &Files) -> Self {
        let ini = Ini::load(files, "UiBreakItem");
        let rect_or = |sec: &str, def: Rect4| {
            ini.find(sec)
                .map(|s| s.rect())
                .filter(|r| r.w > 0.0 && r.h > 0.0)
                .unwrap_or(def)
        };
        let str_or = |sec: &str, def: &str| {
            ini.find(sec)
                .and_then(|s| s.str("Image"))
                .unwrap_or(def)
                .to_string()
        };
        let main = rect_or("Main", Rect4 { x: 316.0, y: 231.0, w: 212.0, h: 148.0 });
        let main_img = str_or("Main", r"\spr\ui\dialog\dialog_input_bg3.spr");
        let title = rect_or("Title", Rect4 { x: 8.0, y: 10.0, w: 196.0, h: 14.0 });
        let title_color = ini.find("Title").and_then(|s| s.color("Color")).unwrap_or(TEXT_GOLD);
        let item_name = rect_or("ItemName", Rect4 { x: 14.0, y: 41.0, w: 184.0, h: 14.0 });
        let item_color = ini.find("ItemName").and_then(|s| s.color("Color")).unwrap_or(TEXT_GOLD);
        let input = rect_or("StringInput", Rect4 { x: 76.0, y: 65.0, w: 64.0, h: 15.0 });
        let input_color = ini.find("StringInput").and_then(|s| s.color("Color")).unwrap_or(TEXT_GOLD);
        let inc = rect_or("Increase", Rect4 { x: 146.0, y: 63.0, w: 18.0, h: 18.0 });
        let inc_img = str_or("Increase", r"\Spr\Ui\dialog\dialog_btn_inc.spr");
        let dec = rect_or("Decrease", Rect4 { x: 168.0, y: 63.0, w: 18.0, h: 18.0 });
        let dec_img = str_or("Decrease", r"\Spr\Ui\dialog\dialog_btn_dec.spr");
        let split = rect_or("CheckButton", Rect4 { x: 14.0, y: 89.0, w: 184.0, h: 20.0 });
        let split_img = str_or("CheckButton", r"\Spr\Ui\dialog\dialog_btn_split.spr");
        let ok = rect_or("OkBtn", Rect4 { x: 10.0, y: 119.0, w: 90.0, h: 24.0 });
        let ok_img = str_or("OkBtn", r"\spr\ui\dialog\dialog_btn_ok.spr");
        let cancel = rect_or("CancelBtn", Rect4 { x: 112.0, y: 119.0, w: 90.0, h: 24.0 });
        let cancel_img = str_or("CancelBtn", r"\spr\ui\dialog\dialog_btn_cancel.spr");
        Self {
            main,
            main_img,
            title,
            title_color,
            item_name,
            item_color,
            input,
            input_color,
            inc,
            inc_img,
            dec,
            dec_img,
            split,
            split_img,
            ok,
            ok_img,
            cancel,
            cancel_img,
        }
    }
}

#[derive(Default)]
pub struct P0UiArt {
    datau_layout: Option<DaTauLayout>,
    datau_bg: Option<Handle<Image>>,
    datau_reward_icons: [Option<Handle<Image>>; 6],
    auto_layout: Option<AutoPlayLayout>,
    auto_bg: Option<Handle<Image>>,
    auto_tab_frames: Vec<Handle<Image>>,
    auto_start: Option<Handle<Image>>,
    auto_stop: Option<Handle<Image>>,
    auto_hide: Option<Handle<Image>>,
    break_layout: Option<BreakItemLayout>,
    break_bg: Option<Handle<Image>>,
    break_inc: Option<Handle<Image>>,
    break_dec: Option<Handle<Image>>,
    break_split: Option<Handle<Image>>,
    break_ok: Option<Handle<Image>>,
    break_cancel: Option<Handle<Image>>,
}

impl P0UiArt {
    fn ensure_loaded(&mut self, files: &Files, images: &mut Assets<Image>) {
        if self.datau_layout.is_none() {
            let dt = DaTauLayout::load(files);
            self.datau_bg = load_spr_frame(files, images, &dt.main_img, 0);
            for (i, p) in dt.reward_imgs.iter().enumerate() {
                self.datau_reward_icons[i] = load_spr_frame(files, images, p, 0);
            }
            self.datau_layout = Some(dt);
        }
        if self.auto_layout.is_none() {
            let al = AutoPlayLayout::load(files);
            self.auto_bg = load_spr_frame(files, images, &al.main_img, 0);
            self.auto_tab_frames = load_spr_frames(files, images, &al.tab_img);
            self.auto_start = load_spr_frame(files, images, &al.start_img, 0);
            self.auto_stop = load_spr_frame(files, images, &al.stop_img, 0);
            self.auto_hide = load_spr_frame(files, images, &al.hide_img, 0);
            self.auto_layout = Some(al);
        }
        if self.break_layout.is_none() {
            let bl = BreakItemLayout::load(files);
            self.break_bg = load_spr_frame(files, images, &bl.main_img, 0);
            self.break_inc = load_spr_frame(files, images, &bl.inc_img, 0);
            self.break_dec = load_spr_frame(files, images, &bl.dec_img, 0);
            self.break_split = load_spr_frame(files, images, &bl.split_img, 0);
            self.break_ok = load_spr_frame(files, images, &bl.ok_img, 0);
            self.break_cancel = load_spr_frame(files, images, &bl.cancel_img, 0);
            self.break_layout = Some(bl);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rebuild_p0_panels(
    mut commands: Commands,
    stats: Res<PlayerStats>,
    layout: Res<UiLayoutMetrics>,
    mut p0: ResMut<P0State>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut art: Local<P0UiArt>,
    in_game: Query<(), With<crate::Player>>,
    existing: Query<Entity, With<P0PanelRoot>>,
) {
    if in_game.is_empty() {
        for e in &existing {
            commands.entity(e).despawn();
        }
        return;
    }
    if !p0.ui_dirty {
        return;
    }
    p0.ui_dirty = false;
    for e in &existing {
        commands.entity(e).despawn();
    }

    if !p0.any_modal_open() {
        return;
    }
    art.ensure_loaded(&files, &mut images);

    // 1. Auto-Play Settings Panel (UiAutoPlay.ini, fallback gọn nếu thiếu sprite)
    if p0.auto.settings_open {
        let a = p0.auto.clone();
        let active_tab = p0.auto_tab;
        let al = art.auto_layout.as_ref().expect("auto_layout loaded");
        let has_bg = art.auto_bg.is_some();
        let mut root = commands.spawn((
            P0PanelRoot,
            AutoSettingsPanelRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(layout.left_dock_top),
                left: Val::Px(layout.left_dock_left),
                width: Val::Px(al.main.w),
                height: Val::Px(al.main.h),
                border: if has_bg { UiRect::ZERO } else { UiRect::all(Val::Px(1.5)) },
                border_radius: if has_bg { BorderRadius::ZERO } else { BorderRadius::all(Val::Px(6.0)) },
                ..default()
            },
            GlobalZIndex(UiLayer::DOCK_LEFT),
            UiSurface::new(UiSurfaceKind::AutoSettingsPanel, UiLayer::DOCK_LEFT),
        ));
        if let Some(bg) = art.auto_bg.clone() {
            root.insert(ImageNode::new(bg));
        } else {
            root.insert((BackgroundColor(PANEL_BG), BorderColor::all(PANEL_BORDER)));
        }
        root.with_children(|col| {
            // Title centered in top bar
            col.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(10.0),
                width: Val::Px(al.main.w),
                height: Val::Px(18.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|h| {
                h.spawn(BitmapText {
                    align: Align::Center,
                    ..BitmapText::label("Tự Động Luyện Công [Z]", 13.0, TEXT_GOLD)
                });
            });

            // 4 tabs at exact UiAutoPlay.ini coordinates
            for ((tab, _, label), rect) in AutoPlayTab::ALL.into_iter().zip(al.tabs) {
                let is_active = active_tab == tab;
                let frame = if is_active { 1 } else { 0 };
                let tab_img = art.auto_tab_frames.get(frame).or_else(|| art.auto_tab_frames.first()).cloned();
                let fg = if is_active { Color::srgb_u8(255, 248, 178) } else { Color::srgb_u8(218, 224, 186) };
                let mut b = col.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(rect.x),
                        top: Val::Px(rect.y),
                        width: Val::Px(rect.w),
                        height: Val::Px(rect.h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    P0Btn::AutoTab(tab),
                ));
                if let Some(img) = tab_img {
                    b.insert(ImageNode::new(img));
                } else {
                    b.insert(BackgroundColor(if is_active { BTN_GOLD } else { BTN_BG }));
                }
                b.with_children(|c| {
                    c.spawn(BitmapText {
                        align: Align::Center,
                        ..BitmapText::label(label, 12.0, fg)
                    });
                });
            }

            // Page container at exact [Page] rect
            col.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(al.page.x),
                top: Val::Px(al.page.y),
                width: Val::Px(al.page.w),
                height: Val::Px(al.page.h),
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|page| {
                let row_item = |parent: &mut ChildSpawnerCommands, label: &str, btn_lbl: String, act: P0Btn, active: bool| {
                    parent
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|r| {
                            r.spawn(BitmapText::label(label, 12.0, Color::srgb_u8(232, 230, 214)));
                            spawn_btn(r, btn_lbl, act, if active { BTN_ACTIVE } else { BTN_BG }, TEXT_MAIN, 11.5);
                        });
                };

                match active_tab {
                    AutoPlayTab::Recovery => {
                        page.spawn(BitmapText::label("Tự dùng dược phẩm & thoát hiểm", 12.0, Color::srgb_u8(245, 232, 164)));
                        row_item(page, "Tự bơm Sinh lực (Ô 1 & 3):", format!("< {}%", a.hp_pct), P0Btn::AutoCycleHpPct, true);
                        row_item(page, "Tự bơm Nội lực (Ô 2):", format!("< {}%", a.mp_pct), P0Btn::AutoCycleMpPct, true);
                        row_item(page, "Tự Thổ Địa Phù (HP<18%):", if a.auto_portal { "Bật".into() } else { "Tắt".into() }, P0Btn::AutoTogglePortal, a.auto_portal);
                    }
                    AutoPlayTab::Pick => {
                        page.spawn(BitmapText::label("Thiết lập nhặt vật phẩm", 12.0, Color::srgb_u8(245, 232, 164)));
                        row_item(page, "Tự Nhặt vật phẩm & bạc:", a.pickup.label().into(), P0Btn::AutoCyclePickup, a.pickup != PickupFilter::Off);
                    }
                    AutoPlayTab::Fight => {
                        page.spawn(BitmapText::label("Thiết lập chiến đấu", 12.0, Color::srgb_u8(245, 232, 164)));
                        row_item(page, "Trạng thái Auto:", if a.enabled { "ĐANG CHẠY".into() } else { "Đang tắt".into() }, P0Btn::ToggleAuto, a.enabled);
                        row_item(page, "Bán kính đánh quanh bãi:", format!("{} px", a.radius as i32), P0Btn::AutoCycleRadius, false);
                        row_item(page, "Tự Buff phụ trợ (24s):", if a.auto_buff { "Bật".into() } else { "Tắt".into() }, P0Btn::AutoToggleBuff, a.auto_buff);
                    }
                    AutoPlayTab::Other => {
                        page.spawn(BitmapText::label("Thiết lập hậu cần", 12.0, Color::srgb_u8(245, 232, 164)));
                        row_item(page, "Tự quay về tâm bãi:", if a.return_to_anchor { "Bật".into() } else { "Tắt".into() }, P0Btn::AutoToggleReturn, a.return_to_anchor);
                    }
                }

                page.spawn((
                    BitmapText::label(
                        "Mẹo: Gán chiêu đánh vào ô Phải hoặc F2–F8, bật [Z] ngoài thành để Auto tự đánh, tự buff, tự bơm thuốc.",
                        11.0,
                        TEXT_MUTED,
                    )
                    .wrapped(al.page.w - 24.0),
                ));
            });

            // Bottom Start/Stop button at exact [ActiveText]/[UnActiveText] rect
            let toggle_img = if a.enabled { art.auto_stop.clone() } else { art.auto_start.clone() };
            let mut start_btn = col.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(al.start_rect.x),
                    top: Val::Px(al.start_rect.y),
                    width: Val::Px(al.start_rect.w),
                    height: Val::Px(al.start_rect.h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                P0Btn::ToggleAuto,
            ));
            if let Some(img) = toggle_img {
                start_btn.insert(ImageNode::new(img));
            } else {
                start_btn.insert(BackgroundColor(if a.enabled { BTN_DANGER } else { BTN_ACTIVE }));
                start_btn.with_children(|c| {
                    c.spawn(BitmapText::label(if a.enabled { "Dừng Auto" } else { "Bắt đầu" }, 12.0, TEXT_MAIN));
                });
            }

            // Bottom Hide button at exact [CloseText] rect
            let mut hide_btn = col.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(al.hide_rect.x),
                    top: Val::Px(al.hide_rect.y),
                    width: Val::Px(al.hide_rect.w),
                    height: Val::Px(al.hide_rect.h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                P0Btn::CloseModals,
            ));
            if let Some(img) = art.auto_hide.clone() {
                hide_btn.insert(ImageNode::new(img));
            } else {
                hide_btn.insert(BackgroundColor(BTN_BG));
                hide_btn.with_children(|c| {
                    c.spawn(BitmapText::label("Ẩn", 12.0, TEXT_MAIN));
                });
            }
        });
    }

    // 2. Dã Tẩu Panel (UiDaTau.ini + Prise 3-choice reward sprites, fallback 5 nút legacy khi chưa có prise_open)
    if p0.datau.open {
        let dt = p0.datau.clone();
        let can_complete = dt.is_completable(stats.cash);
        let dt_layout = art.datau_layout.as_ref().expect("datau_layout loaded");
        let has_bg = art.datau_bg.is_some();
        let spare_x = ((layout.win_w - crate::ui::W) * 0.5).max(0.0);
        let spare_y = ((layout.win_h - crate::ui::H) * 0.5).max(0.0);
        let left_px = (dt_layout.main.x + spare_x).floor();
        let top_px = (dt_layout.main.y + spare_y).floor();
        let mut root = commands.spawn((
            P0PanelRoot,
            DaTauPanelRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(top_px),
                left: Val::Px(left_px),
                width: Val::Px(dt_layout.main.w),
                height: Val::Px(dt_layout.main.h),
                border: if has_bg { UiRect::ZERO } else { UiRect::all(Val::Px(1.5)) },
                border_radius: if has_bg { BorderRadius::ZERO } else { BorderRadius::all(Val::Px(6.0)) },
                ..default()
            },
            GlobalZIndex(UiLayer::DOCK_LEFT),
            UiSurface::new(UiSurfaceKind::DaTauPanel, UiLayer::DOCK_LEFT),
        ));
        if let Some(bg) = art.datau_bg.clone() {
            root.insert(ImageNode::new(bg));
        } else {
            root.insert((BackgroundColor(PANEL_BG), BorderColor::all(PANEL_BORDER)));
        }
        root.with_children(|col| {
            if !dt.prise_options.is_empty() {
                // [Notice] area (30, 40, 373×140, HAlign=1)
                col.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(dt_layout.notice.x),
                    top: Val::Px(dt_layout.notice.y),
                    width: Val::Px(dt_layout.notice.w),
                    height: Val::Px(dt_layout.notice.h),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|notice| {
                    let heading = if !dt.prise_title.is_empty() {
                        dt.prise_title.clone()
                    } else {
                        dt.quest_desc()
                    };
                    notice.spawn(
                        BitmapText {
                            align: Align::Center,
                            ..BitmapText::label(heading, 13.5, dt_layout.notice_color)
                        }
                        .wrapped(dt_layout.notice.w),
                    );
                    for (idx, (lbl, _)) in dt.prise_options.iter().take(3).enumerate() {
                        notice.spawn(
                            BitmapText {
                                align: Align::Center,
                                ..BitmapText::label(format!("{}. {lbl}", idx + 1), 12.0, TEXT_GOLD)
                            }
                            .wrapped(dt_layout.notice.w),
                        );
                    }
                });

                // 3 Prise reward buttons at exact UiDaTau.ini coordinates (68, 192), (188, 192), (316, 192)
                for (idx, (lbl, icon_id)) in dt.prise_options.iter().take(3).enumerate() {
                    let r = dt_layout.slot_rects[idx];
                    let (spr_idx, short_lbl) = match icon_id {
                        3 => (1, "Ngân lượng"),
                        4 => (0, "Kinh nghiệm"),
                        5 => (2, "Vật phẩm"),
                        6 => (5, "Ngẫu nhiên"),
                        7 => (3, "Danh vọng"),
                        _ => (4, "May mắn"),
                    };
                    let mut btn = col.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(r.x),
                            top: Val::Px(r.y),
                            width: Val::Px(r.w),
                            height: Val::Px(r.h),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        P0Btn::DaTauReward(idx as u8),
                    ));
                    if let Some(icon) = art.datau_reward_icons[spr_idx].clone() {
                        btn.insert(ImageNode::new(icon));
                    } else {
                        btn.insert(BackgroundColor(BTN_GOLD));
                        btn.with_children(|c| {
                            c.spawn(BitmapText {
                                align: Align::Center,
                                ..BitmapText::label(lbl.as_str(), 11.0, TEXT_MAIN)
                            });
                        });
                    }
                    col.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(r.x + r.w * 0.5 - 58.0),
                        top: Val::Px(r.y + r.h + 4.0),
                        width: Val::Px(116.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|c| {
                        c.spawn(BitmapText {
                            align: Align::Center,
                            ..BitmapText::label(short_lbl, 11.0, TEXT_MAIN)
                        });
                    });
                }
            } else {
                // Title centered at top + close button at top-right (legacy flow before #407)
                col.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(28.0),
                    top: Val::Px(8.0),
                    width: Val::Px(dt_layout.main.w - 56.0),
                    height: Val::Px(20.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(BitmapText {
                        align: Align::Center,
                        ..BitmapText::label(format!("Dã Tẩu — Chuỗi {}", dt.streak), 13.0, TEXT_GOLD)
                    });
                });

                col.spawn(Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(8.0),
                    top: Val::Px(8.0),
                    ..default()
                })
                .with_children(|h| {
                    spawn_btn(h, "X", P0Btn::CloseModals, BTN_DANGER, TEXT_MAIN, 11.5);
                });

                // [Notice] area: quest description + streak note
                col.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(dt_layout.notice.x),
                    top: Val::Px(dt_layout.notice.y),
                    width: Val::Px(dt_layout.notice.w),
                    height: Val::Px(dt_layout.notice.h),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|notice| {
                    notice.spawn(
                        BitmapText::label(dt.quest_desc(), 13.0, dt_layout.notice_color)
                            .wrapped(dt_layout.notice.w),
                    );
                    if dt.reward_ready {
                        notice.spawn(
                            BitmapText::label("Hoàn thành nhiệm vụ! Hãy chọn 1 trong 5 phần thưởng bên dưới:", 12.5, TEXT_GOLD)
                                .wrapped(dt_layout.notice.w),
                        );
                    } else {
                        notice.spawn(
                            BitmapText::label("Mốc chuỗi 5, 10, 15... chắc chắn thưởng Trang bị Hoàng Kim ở ô Trang bị.", 11.5, TEXT_MUTED)
                                .wrapped(dt_layout.notice.w),
                        );
                    }
                });

                // Bottom action/reward area (y=192)
                if dt.reward_ready {
                    let labels = ["Kinh nghiệm", "Ngân lượng", "Trang bị", "Tiềm năng", "May mắn"];
                    let xs = [34.0, 112.0, 190.0, 268.0, 346.0];
                    for idx in 0..5 {
                        let x = xs[idx];
                        let mut btn = col.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(x),
                                top: Val::Px(192.0),
                                width: Val::Px(50.0),
                                height: Val::Px(50.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            P0Btn::DaTauReward(idx as u8),
                        ));
                        if let Some(icon) = art.datau_reward_icons[idx].clone() {
                            btn.insert(ImageNode::new(icon));
                        } else {
                            btn.insert(BackgroundColor(BTN_GOLD));
                            btn.with_children(|c| {
                                c.spawn(BitmapText {
                                    align: Align::Center,
                                    ..BitmapText::label(format!("{}", idx + 1), 13.0, TEXT_MAIN)
                                });
                            });
                        }
                        col.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x - 10.0),
                            top: Val::Px(246.0),
                            width: Val::Px(70.0),
                            height: Val::Px(16.0),
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|l| {
                            l.spawn(BitmapText {
                                align: Align::Center,
                                ..BitmapText::label(labels[idx], 10.5, TEXT_MAIN)
                            });
                        });
                    }
                } else {
                    col.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(dt_layout.notice.x),
                        top: Val::Px(204.0),
                        width: Val::Px(dt_layout.notice.w),
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|r| {
                        if dt.kind == 0 {
                            spawn_btn(r, "Nhận Nhiệm Vụ Mới", P0Btn::DaTauAccept, BTN_ACTIVE, TEXT_MAIN, 12.5);
                        } else {
                            if can_complete {
                                spawn_btn(r, "Hoàn Thành & Nhận Thưởng", P0Btn::DaTauComplete, BTN_GOLD, TEXT_MAIN, 12.5);
                            }
                            spawn_btn(r, "Hủy Nhiệm Vụ", P0Btn::DaTauCancel, BTN_DANGER, TEXT_MAIN, 12.0);
                        }
                    });
                }
            }
        });
    }
    // 3. Tách Vật Phẩm Popup (Shift + Click chuột trái lên vật phẩm xếp chồng)
    if let Some(sp) = p0.split.clone() {
        let total = sp.max_qty.saturating_add(1);
        let display_val = if sp.input.is_empty() {
            "|".to_string()
        } else {
            format!("{}|", sp.input)
        };
        commands
            .spawn((
                P0PanelRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.48)),
                GlobalZIndex(UiLayer::MODAL_DIALOG - 1),
                UiSurface::new(UiSurfaceKind::SplitModal, UiLayer::MODAL_DIALOG - 1),
            ))
            .with_children(|root| {
                let bl = art.break_layout.as_ref().expect("break_layout loaded");
                let has_bg = art.break_bg.is_some();
                let mut dialog = root.spawn((
                    Node {
                        width: Val::Px(bl.main.w),
                        height: Val::Px(bl.main.h),
                        border: if has_bg { UiRect::ZERO } else { UiRect::all(Val::Px(1.5)) },
                        border_radius: if has_bg { BorderRadius::ZERO } else { BorderRadius::all(Val::Px(6.0)) },
                        ..default()
                    },
                ));
                if let Some(bg) = art.break_bg.clone() {
                    dialog.insert(ImageNode::new(bg));
                } else {
                    dialog.insert((BackgroundColor(PANEL_BG), BorderColor::all(PANEL_BORDER)));
                }
                dialog.with_children(|col| {
                    let abs = |r: Rect4| Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(r.x),
                        top: Val::Px(r.y),
                        width: Val::Px(r.w),
                        height: Val::Px(r.h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    // [Title]
                    col.spawn(abs(bl.title)).with_children(|c| {
                        c.spawn(BitmapText {
                            align: Align::Center,
                            ..BitmapText::label("Tách vật phẩm", 12.0, bl.title_color)
                        });
                    });
                    // [ItemName]
                    col.spawn(abs(bl.item_name)).with_children(|c| {
                        c.spawn(BitmapText {
                            align: Align::Center,
                            ..BitmapText::label(format!("{} (x{total})", sp.name), 12.0, bl.item_color)
                        });
                    });
                    // [StringInput]
                    col.spawn(abs(bl.input)).with_children(|c| {
                        c.spawn(BitmapText {
                            align: Align::Center,
                            ..BitmapText::label(display_val, 12.0, bl.input_color)
                        });
                    });

                    let mut spr_btn = |r: Rect4, img: Option<Handle<Image>>, act: P0Btn, fallback_lbl: &str, fallback_bg: Color| {
                        let mut b = col.spawn((abs(r), act));
                        if let Some(h) = img {
                            b.insert(ImageNode::new(h));
                        } else {
                            b.insert(BackgroundColor(fallback_bg));
                            b.with_children(|c| {
                                c.spawn(BitmapText {
                                    align: Align::Center,
                                    ..BitmapText::label(fallback_lbl, 11.0, TEXT_MAIN)
                                });
                            });
                        }
                    };
                    spr_btn(bl.inc, art.break_inc.clone(), P0Btn::SplitStep(1), "+", BTN_BG);
                    spr_btn(bl.dec, art.break_dec.clone(), P0Btn::SplitStep(-1), "-", BTN_BG);
                    spr_btn(bl.split, art.break_split.clone(), P0Btn::SplitHalf, "Chia đôi (1/2)", BTN_BG);
                    spr_btn(bl.ok, art.break_ok.clone(), P0Btn::SplitConfirm, "Đồng ý", BTN_ACTIVE);
                    spr_btn(bl.cancel, art.break_cancel.clone(), P0Btn::SplitCancel, "Hủy", BTN_DANGER);
                });
            });
    }
}

fn surface_for_p0_btn(btn: P0Btn, top: Option<UiSurfaceKind>) -> Option<UiSurfaceKind> {
    match btn {
        P0Btn::ToggleAuto | P0Btn::OpenAutoSettings => {
            // ToggleAuto appears both on AutoBar and inside AutoSettingsPanel.
            if btn == P0Btn::ToggleAuto && top == Some(UiSurfaceKind::AutoSettingsPanel) {
                Some(UiSurfaceKind::AutoSettingsPanel)
            } else {
                Some(UiSurfaceKind::AutoBar)
            }
        }
        P0Btn::CloseModals => match top {
            Some(UiSurfaceKind::AutoSettingsPanel)
            | Some(UiSurfaceKind::DaTauPanel) => top,
            _ => None,
        },
        P0Btn::AutoTab(_)
        | P0Btn::AutoCycleRadius
        | P0Btn::AutoCycleHpPct
        | P0Btn::AutoCycleMpPct
        | P0Btn::AutoToggleBuff
        | P0Btn::AutoCyclePickup
        | P0Btn::AutoToggleReturn
        | P0Btn::AutoTogglePortal => Some(UiSurfaceKind::AutoSettingsPanel),
        P0Btn::DaTauAccept
        | P0Btn::DaTauComplete
        | P0Btn::DaTauCancel
        | P0Btn::DaTauReward(_) => Some(UiSurfaceKind::DaTauPanel),
        P0Btn::SplitStep(_)
        | P0Btn::SplitHalf
        | P0Btn::SplitConfirm
        | P0Btn::SplitCancel => Some(UiSurfaceKind::SplitModal),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_p0_buttons_and_keys(
    hotkeys: crate::hotkeys::Hotkeys,
    mut kb: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    audio: Res<Audio>,
    mut p0: ResMut<P0State>,
    mut inv: ResMut<InventoryState>,
    mut chat: ResMut<ChatState>,
    mut ui_pointer: ResMut<UiPointerState>,
    net: Res<crate::Net>,
    player_q: Query<&crate::Player>,
    btn_q: Query<(&P0Btn, &ComputedNode, &UiGlobalTransform)>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };

    if p0.split.is_some() {
        let mut confirm_split = false;
        for ev in kb.read() {
            if !ev.state.is_pressed() {
                continue;
            }
            match &ev.logical_key {
                Key::Enter => {
                    confirm_split = true;
                }
                Key::Backspace => {
                    if let Some(sp) = p0.split.as_mut() {
                        if sp.input.pop().is_some() {
                            p0.ui_dirty = true;
                        }
                    }
                }
                _ => {
                    if let (Some(t), Some(sp)) = (&ev.text, p0.split.as_mut()) {
                        let mut changed = false;
                        for ch in t.chars().filter(|c| c.is_ascii_digit()) {
                            if sp.input.len() < 2 {
                                if sp.input == "0" {
                                    sp.input.clear();
                                }
                                sp.input.push(ch);
                                changed = true;
                            }
                        }
                        if changed {
                            p0.ui_dirty = true;
                        }
                    }
                }
            }
        }
        if confirm_split {
            if let Some(sp) = p0.split.take() {
                let qty = sp.input.parse::<u16>().unwrap_or(0);
                if qty >= 1 && qty <= sp.max_qty {
                    let _ = net.tx.send(sp.command(qty));
                    audio.play_ui(UiSound::PickPutItem);
                } else {
                    chat.push_sys(&format!("Số lượng tách phải từ 1 đến {}!", sp.max_qty));
                    p0.split = Some(sp);
                }
                p0.ui_dirty = true;
            }
        }
    } else {
        kb.clear();
    }

    // Hotkeys (disabled while typing in chat or the money box, or when a modal is active)
    if !chat.typing && !p0.blocks_keyboard() && ui_pointer.active_modal.is_none() {
        if hotkeys.pressed(crate::hotkeys::HotkeyAction::ToggleAuto) {
            toggle_auto(&mut p0, player.pos, &mut chat);
        }
    }

    let Some(cursor) = ui_pointer.cursor_phys else {
        return;
    };

    // Track hovered buttons strictly within the top-most UiSurface under the cursor.
    let mut hovered: Option<(P0Btn, UiSurfaceKind)> = None;
    for (btn, node, gt) in &btn_q {
        let Some(surf) = surface_for_p0_btn(*btn, ui_pointer.top_surface) else {
            continue;
        };
        if ui_pointer.allows(surf) && node.size.x > 0.0 && node.contains_point(*gt, cursor) {
            hovered = Some((*btn, surf));
        }
    }

    let left_click = mouse.just_released(MouseButton::Left);
    let right_click = mouse.just_released(MouseButton::Right);
    if (!left_click && !right_click) || inv.click_consumed {
        return;
    }

    if right_click {
        if inv.held.is_some() && !ui_pointer.right_consumed {
            inv.held = None;
            ui_pointer.consume_right();
            audio.play_ui(UiSound::PickPutItem);
        }
        return;
    }

    if let Some((btn, surf)) = hovered {
        if !ui_pointer.allows_left(surf) {
            return;
        }
        ui_pointer.consume_left();
        match btn {
            P0Btn::ToggleAuto => toggle_auto(&mut p0, player.pos, &mut chat),
            P0Btn::OpenAutoSettings => {
                p0.auto.settings_open = !p0.auto.settings_open;
                p0.ui_dirty = true;
            }
            P0Btn::CloseModals => {
                if surf == UiSurfaceKind::AutoSettingsPanel {
                    p0.auto.settings_open = false;
                } else if surf == UiSurfaceKind::DaTauPanel {
                    p0.datau.open = false;
                    let _ = net.tx.send("dialog_close".into());
                }
                p0.ui_dirty = true;
            }
            P0Btn::AutoTab(tab) => {
                p0.auto_tab = tab;
                p0.ui_dirty = true;
            }
            P0Btn::AutoCycleRadius => {
                p0.auto.radius = match p0.auto.radius as i32 {
                    0..=500 => 750.0,
                    501..=900 => 1100.0,
                    _ => 450.0,
                };
                p0.ui_dirty = true;
            }
            P0Btn::AutoCycleHpPct => {
                p0.auto.hp_pct = match p0.auto.hp_pct {
                    0..=55 => 65,
                    56..=72 => 80,
                    _ => 50,
                };
                p0.ui_dirty = true;
            }
            P0Btn::AutoCycleMpPct => {
                p0.auto.mp_pct = match p0.auto.mp_pct {
                    0..=35 => 45,
                    36..=52 => 60,
                    _ => 30,
                };
                p0.ui_dirty = true;
            }
            P0Btn::AutoToggleBuff => {
                p0.auto.auto_buff = !p0.auto.auto_buff;
                p0.ui_dirty = true;
            }
            P0Btn::AutoCyclePickup => {
                p0.auto.pickup = p0.auto.pickup.next();
                p0.ui_dirty = true;
            }
            P0Btn::AutoToggleReturn => {
                p0.auto.return_to_anchor = !p0.auto.return_to_anchor;
                p0.ui_dirty = true;
            }
            P0Btn::AutoTogglePortal => {
                p0.auto.auto_portal = !p0.auto.auto_portal;
                p0.ui_dirty = true;
            }
            P0Btn::DaTauAccept => {
                let _ = net.tx.send("datau_accept".into());
            }
            P0Btn::DaTauComplete => {
                let _ = net.tx.send("datau_complete".into());
            }
            P0Btn::DaTauCancel => {
                let _ = net.tx.send("datau_cancel".into());
            }
            P0Btn::DaTauReward(choice) => {
                if !p0.datau.prise_options.is_empty() {
                    p0.datau.open = false;
                    p0.datau.prise_options.clear();
                    p0.ui_dirty = true;
                    let _ = net.tx.send(format!("choose {choice}"));
                } else {
                    let _ = net.tx.send(format!("datau_reward {choice}"));
                }
            }
            P0Btn::SplitStep(delta) => {
                if let Some(sp) = p0.split.as_mut() {
                    let cur = sp.input.parse::<i32>().unwrap_or(1);
                    let next = (cur + delta).clamp(1, sp.max_qty as i32);
                    sp.input = next.to_string();
                    p0.ui_dirty = true;
                }
            }
            P0Btn::SplitHalf => {
                if let Some(sp) = p0.split.as_mut() {
                    let total = sp.max_qty.saturating_add(1);
                    let half = (total / 2).clamp(1, sp.max_qty);
                    sp.input = half.to_string();
                    p0.ui_dirty = true;
                }
            }
            P0Btn::SplitConfirm => {
                if let Some(sp) = p0.split.take() {
                    let qty = sp.input.parse::<u16>().unwrap_or(0);
                    if qty >= 1 && qty <= sp.max_qty {
                        let _ = net.tx.send(sp.command(qty));
                        audio.play_ui(UiSound::PickPutItem);
                    } else {
                        chat.push_sys(&format!("Số lượng tách phải từ 1 đến {}!", sp.max_qty));
                        p0.split = Some(sp);
                    }
                    p0.ui_dirty = true;
                }
            }
            P0Btn::SplitCancel => {
                p0.split = None;
                p0.ui_dirty = true;
                audio.play_ui(UiSound::WndOpenClose);
            }
        }
    }
}

fn toggle_auto(p0: &mut P0State, pos: Vec2, chat: &mut ChatState) {
    p0.auto.enabled = !p0.auto.enabled;
    p0.auto.warned_safe_zone = false;
    p0.auto.stuck_target = None;
    p0.auto.stuck_t = 0.0;
    p0.auto.blacklist.clear();
    if p0.auto.enabled {
        p0.auto.anchor = Some(pos);
        chat.push_sys(format!(
            "Auto Luyện Công: ĐÃ BẬT (bán kính {}px, bơm HP<{}%, MP<{}%). Bấm [Z] để tắt.",
            p0.auto.radius as i32, p0.auto.hp_pct, p0.auto.mp_pct
        ));
    } else {
        chat.push_sys("Auto Luyện Công: ĐÃ TẮT.");
    }
    p0.ui_dirty = true;
}

/// Core Auto-Play tick (runs inside `walk` or right before movement so player moves/attacks seamlessly).
pub fn tick_auto_play(
    time: Res<Time>,
    mut p0: ResMut<P0State>,
    stats: Res<PlayerStats>,
    dialog: Res<crate::dialog_ui::DialogState>,
    shop: Res<crate::jx_features::ShopState>,
    inv: Res<InventoryState>,
    catalog: Res<SkillCatalog>,
    loot: Res<crate::GroundLoot>,
    mut chat: ResMut<ChatState>,
    mut actions: ResMut<HudActions>,
    net: Res<crate::Net>,
    mut player_q: Query<&mut crate::Player>,
    npcs_q: Query<&crate::NpcMark>,
) {
    if !p0.auto.enabled || dialog.dead || dialog.open || p0.box_open || shop.open {
        return;
    }
    let Ok(mut p) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.1);
    p0.auto.potion_cd = (p0.auto.potion_cd - dt).max(0.0);
    p0.auto.buff_cd = (p0.auto.buff_cd - dt).max(0.0);
    p0.auto.pickup_cd = (p0.auto.pickup_cd - dt).max(0.0);
    p0.auto.blacklist.retain(|_, ttl| {
        *ttl -= dt;
        *ttl > 0.0
    });

    // 1. ComboLife auto HP/MP potion drinker + emergency TownPortal
    let hp_pct = (stats.hp * 100) / stats.hp_max.max(1);
    let mp_pct = (stats.mp * 100) / stats.mp_max.max(1);
    if p0.auto.auto_portal && hp_pct > 0 && hp_pct <= 18 && stats.potions[0] == 0 && stats.potions[2] == 0 {
        p0.auto.enabled = false;
        let _ = net.tx.send("use_portal".into());
        chat.push_sys("Auto: Sinh lực nguy kịch & hết thuốc — tự dùng Thổ Địa Phù hồi thành!");
        p0.ui_dirty = true;
        return;
    }
    if p0.auto.potion_cd <= 0.0 {
        if hp_pct <= 35 && stats.potions[2] > 0 {
            let _ = net.tx.send("usepotion 3".into());
            p0.auto.potion_cd = 0.85;
        } else if hp_pct <= p0.auto.hp_pct && stats.potions[0] > 0 {
            let _ = net.tx.send("usepotion 1".into());
            p0.auto.potion_cd = 0.85;
        } else if mp_pct <= p0.auto.mp_pct && stats.potions[1] > 0 {
            let _ = net.tx.send("usepotion 2".into());
            p0.auto.potion_cd = 0.85;
        }
    }

    // 2. Periodic Auto-Buff (respects HorseLimit & EqtLimit)
    if p0.auto.auto_buff && p0.auto.buff_cd <= 0.0 && p.jump.is_none() {
        let weapon_code = inv.equipped_weapon_code();
        for sk in &stats.skills {
            if sk.level < 1 {
                continue;
            }
            let Some(meta) = catalog.0.get(&sk.id) else { continue };
            let is_buff = meta.skill_style == 2 || meta.is_aura;
            if is_buff
                && meta.check_horse(stats.horse).is_ok()
                && meta.check_weapon(weapon_code).is_ok()
            {
                actions.pending_buffs.push(sk.id);
                let _ = net.tx.send(format!("cast {}", sk.id));
                p0.auto.buff_cd = 24.0;
                break;
            }
        }
    }

    // 3. Auto-Pickup nearby drops (All / GoldAndMoney)
    if p0.auto.pickup != PickupFilter::Off && p.pickup_target.is_none() && p0.auto.pickup_cd <= 0.0 {
        let anchor = p0.auto.anchor.unwrap_or(p.pos);
        let best_drop = loot
            .positions
            .iter()
            .filter_map(|(&id, &pos)| {
                let d_anchor = pos.distance(anchor);
                if d_anchor > p0.auto.radius.max(550.0) {
                    return None;
                }
                let ok = match p0.auto.pickup {
                    PickupFilter::All => true,
                    PickupFilter::GoldAndMoney => {
                        loot.meta.get(&id).is_some_and(|&(is_money, q)| is_money || q >= 1)
                    }
                    PickupFilter::Off => false,
                };
                ok.then_some((id, pos.distance(p.pos)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((did, dist)) = best_drop {
            if dist <= 520.0 {
                p.pickup_target = Some(did);
                p.attack_target = None;
                p0.auto.pickup_cd = 0.6;
                return;
            }
        }
    }
    if p.pickup_target.is_some() {
        return;
    }

    // 4. Safe-zone check
    if stats.fight_state == 0 {
        if !p0.auto.warned_safe_zone {
            p0.auto.warned_safe_zone = true;
            chat.push_sys("Auto: Bạn đang trong khu an toàn — hãy ra ngoài thành hoặc đi Xa Phu tới bản đồ luyện công.");
        }
        return;
    }
    p0.auto.warned_safe_zone = false;

    // 5. Anti-stuck monitor (QuaiKet: if target HP doesn't change for 4.0s, blacklist for 12s)
    if let Some(cur_id) = p.attack_target {
        if let Some(npc) = npcs_q
            .iter()
            .find(|n| n.id == cur_id && n.kind == 0 && n.action != crate::npcres::NpcAction::Dead)
        {
            if p0.auto.stuck_target == Some(cur_id) && npc.hp == p0.auto.stuck_hp {
                p0.auto.stuck_t += dt;
                // VT120: if mob HP <= 10%, keep finishing it rather than blacklisting
                let mob_hp_pct = (npc.hp * 100) / npc.hp_max.max(1);
                if p0.auto.stuck_t >= 4.0 && mob_hp_pct > 10 {
                    p0.auto.blacklist.insert(cur_id, 12.0);
                    p.attack_target = None;
                    p0.auto.stuck_target = None;
                    p0.auto.stuck_t = 0.0;
                }
            } else {
                p0.auto.stuck_target = Some(cur_id);
                p0.auto.stuck_hp = npc.hp;
                p0.auto.stuck_t = 0.0;
            }
        } else {
            p.attack_target = None;
            p0.auto.stuck_target = None;
            p0.auto.stuck_t = 0.0;
        }
    }

    // 6. Pick best combat skill (prefer Right-click skill if valid for current weapon/horse, else F2..F8, else basic)
    let weapon_code = inv.equipped_weapon_code();
    let pick_skill = || -> u16 {
        let mut cands: Vec<u16> = Vec::new();
        if let Some(rs) = stats.right_skill {
            cands.push(rs);
        }
        for q in stats.quick_keys.iter().flatten() {
            cands.push(*q);
        }
        cands.push(stats.left_skill);
        for sid in cands {
            if matches!(sid, 210 | 710 | 40 | 713) {
                continue;
            }
            if let Some(meta) = catalog.0.get(&sid) {
                if meta.skill_style == 2 || meta.skill_style == 3 || meta.is_aura {
                    continue;
                }
                if meta.check_weapon(weapon_code).is_ok() && meta.check_horse(stats.horse).is_ok() {
                    return sid;
                }
            } else if matches!(sid, 1 | 2 | 53) {
                return sid;
            }
        }
        stats.basic_skill_id()
    };

    // 7. Acquire nearest alive monster within anchor radius (or return to anchor)
    let anchor = *p0.auto.anchor.get_or_insert(p.pos);
    if p.attack_target.is_none() {
        let radius = p0.auto.radius;
        let next_mob = npcs_q
            .iter()
            .filter(|n| {
                n.kind == 0
                    && n.action != crate::npcres::NpcAction::Dead
                    && !p0.auto.blacklist.contains_key(&n.id)
                    && n.render_pos.distance(anchor) <= radius
            })
            .min_by(|a, b| {
                // Prioritize already-injured monsters (<= 20% HP), then nearest
                let a_low = (a.hp * 100) / a.hp_max.max(1) <= 20;
                let b_low = (b.hp * 100) / b.hp_max.max(1) <= 20;
                b_low
                    .cmp(&a_low)
                    .then_with(|| a.render_pos.distance(p.pos).total_cmp(&b.render_pos.distance(p.pos)))
            })
            .map(|n| n.id);

        if let Some(nid) = next_mob {
            p.sitting = false;
            p.attack_target = Some(nid);
            p.attack_skill = pick_skill();
            p.talk_target = None;
        } else if p0.auto.return_to_anchor && p.pos.distance(anchor) > 180.0 && p.target.is_none() {
            p.sitting = false;
            p.target = Some(anchor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn datau_layout_falls_back_when_missing_ini() {
        let empty = Files::scan(PathBuf::from("__nonexistent_data_dir__").as_path());
        let dt = DaTauLayout::load(&empty);
        assert_eq!((dt.main.w, dt.main.h), (400.0, 400.0));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn datau_layout_reads_ui_datau_ini() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        let has_ini = Ini::load(&files, "UiDaTau").find("Main").is_some();
        let dt = DaTauLayout::load(&files);
        if has_ini {
            assert_eq!((dt.main.w, dt.main.h), (433.0, 286.0));
            assert!(dt.main_img.ends_with("Main.spr"));
        } else {
            assert_eq!((dt.main.w, dt.main.h), (400.0, 400.0));
        }
    }

    #[test]
    fn autoplay_layout_falls_back_when_missing_ini() {
        let empty = Files::scan(PathBuf::from("__nonexistent_data_dir__").as_path());
        let al = AutoPlayLayout::load(&empty);
        assert_eq!((al.main.w, al.main.h), (320.0, 444.0));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn autoplay_layout_reads_ui_autoplay_ini() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        let has_ini = Ini::load(&files, "UiAutoPlay").find("Main").is_some();
        let al = AutoPlayLayout::load(&files);
        if has_ini {
            assert_eq!((al.main.w, al.main.h), (312.0, 464.0));
            assert!(al.main_img.ends_with("bg.spr"));
        } else {
            assert_eq!((al.main.w, al.main.h), (320.0, 444.0));
        }
    }

    #[test]
    fn break_item_layout_falls_back_when_missing_ini() {
        let empty = Files::scan(PathBuf::from("__nonexistent_data_dir__").as_path());
        let bl = BreakItemLayout::load(&empty);
        assert_eq!((bl.main.w, bl.main.h), (212.0, 148.0));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn break_item_layout_reads_ui_breakitem_ini() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        let has_ini = Ini::load(&files, "UiBreakItem").find("Main").is_some();
        let bl = BreakItemLayout::load(&files);
        assert!(bl.main.w > 0.0 && bl.main.h > 0.0);
        if has_ini {
            assert!(!bl.main_img.is_empty());
            assert!(bl.title.x + bl.title.w <= bl.main.w);
            assert!(bl.ok.x + bl.ok.w <= bl.main.w && bl.ok.y + bl.ok.h <= bl.main.h);
            assert!(bl.cancel.x + bl.cancel.w <= bl.main.w && bl.cancel.y + bl.cancel.h <= bl.main.h);
        } else {
            assert_eq!((bl.main.w, bl.main.h), (212.0, 148.0));
        }
    }
}
