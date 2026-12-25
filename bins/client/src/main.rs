//! JX client (Bevy). Connects to Bishop (`127.0.0.1:5622`) by default, or directly to GameServer.
//! Usage: client [data/client] [host:port]
//! Env: JX_AUTOLOGIN=acct:pass, JX_SHOT=file.png (screenshot then exit),
//! JX_WINDOW=800x600 (window instead of full screen),
//! JX_PHASE=start|server|login|select (screen to photograph).

mod audio;
mod bag_layout;
mod bitmap_font;
mod char_ui;
mod chat_ui;
mod nearby_ui;
mod cursor;
mod dialog_ui;
mod esc_menu;
mod team_ui;
mod files;
mod hotkeys;
mod hud_ui;
mod inv_ui;
mod item_face;
mod item_hover;
mod jx_features;
mod ktc_ui;
mod minimap;
mod options;
mod options_ui;
mod npcres;
mod p0_ui;
mod pathfind;
mod pregame_ui;
mod quest_ui;
mod rank_ui;
mod rich_text;
mod skill_layout;
mod skill_tooltip;
mod skill_ui;
mod status_ui;
mod shop_layout;
#[cfg(test)]
mod shop_confirm_tests;
mod store_box_layout;
mod enchase_ui;
mod trade_ui;
mod store_box_ui;
mod ui;
mod server_missile;
mod ui_manager;
mod window_drag;
mod vi;
mod world;

use bitmap_font::{recolor, WorldText};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use files::Files;
use npcres::{dir8_from_screen, NpcAction, PlayerAction, PlayerRes, PLAYER_PARTS};
use pregame_ui::Notice;
use store_box_layout::{MoneyMove, MoneyPrompt};
use ui::{H, W};

#[derive(Resource)]
pub(crate) struct Net {
    pub(crate) tx: Sender<String>,
    rx: Mutex<Receiver<String>>,
}

#[derive(Resource, Default)]
struct Form {
    account: String,
    password: String,
    bishop_addr: String,
    phase: char_ui::LoginPhase,
    /// Message plate shown instead of the current screen.
    notice: Option<Notice>,
    in_game: bool,
    started: bool,
    mouse_armed: bool,
    /// True while a left-button hold started on open ground (not on HUD/entities).
    hold_walking: bool,
    spawn: Option<(i32, i32, i32)>,
    role: String,
    auto: Option<(String, String)>,
    auto_enter: bool,
    handoff_in_flight: bool,
    reauth_after_handoff_fail: bool,
    incoming_roles: Vec<char_ui::RoleEntry>,
    shot_at: Option<u32>,
    shot_taken: bool,
    frame: u32,
    /// Drop replies until this many [`SKIP_ECHO`] marks have arrived.
    skip_echoes: u32,
}

/// Marker the net thread echoes back once every command queued before it has been sent.
const SKIP_ECHO: &str = "::echo skip";

/// Ignore the replies to every command sent so far, after the player gave up on them.
fn skip_pending_replies(f: &mut Form, net: &Net) {
    let _ = net.tx.send(SKIP_ECHO.into());
    f.skip_echoes += 1;
}

/// Gateway address from the command line or the environment, if there is one.
fn given_address() -> Option<String> {
    std::env::args().nth(2).or_else(|| std::env::var("JX_SERVER_ADDR").ok())
}

pub(crate) fn launch_address_given() -> bool {
    given_address().is_some()
}

/// Entities that existed before entering the game; `return_to_login` keeps these.
#[derive(Resource, Default)]
struct PreGameEntities(HashSet<Entity>);

#[derive(Resource)]
pub(crate) struct CjkFont(pub(crate) Handle<Font>);

#[derive(Clone, Debug)]
pub(crate) struct JumpMotion {
    start: Vec2,
    end: Vec2,
    elapsed: f32,
    duration: f32,
    peak_height: f32,
}

impl JumpMotion {
    fn height(&self) -> f32 {
        let u = (self.elapsed / self.duration.max(0.01)).clamp(0.0, 1.0);
        4.0 * self.peak_height * u * (1.0 - u)
    }
}

/// The local player, in scene coordinates (x, y); screen y = y / 2.
#[derive(Component)]
pub(crate) struct Player {
    pub(crate) pos: Vec2,
    pub(crate) target: Option<Vec2>,
    path: VecDeque<Vec2>,
    path_goal: Option<Vec2>,
    path_retries: u8,
    hold_replan_cd: f32,
    last_click_cell: Option<(i32, i32)>,
    pub(crate) jump: Option<JumpMotion>,
    jump_cd: f32,
    dir: usize,
    moving: bool,
    running: bool,
    pub(crate) sitting: bool,
    anim_t: f32,
    prev_action: Option<PlayerAction>,
    pub(crate) attack_target: Option<u32>,
    pub(crate) pvp_target: Option<(u32, Vec2)>,
    pub(crate) attack_skill: u16,
    attack_once: bool,
    last_attack_skill: u16,
    pub(crate) talk_target: Option<u32>,
    pub(crate) pickup_target: Option<u32>,
    pub(crate) obj_target: Option<u32>,
    attack_cd: f32,
    skill_cds: HashMap<u16, f32>,
    attack_anim_t: f32,
    attack_anim_dur: f32,
    attack_anim_init: bool,
    attack_anim_action: Option<PlayerAction>,
    attack_swing_seq: u32,
    melee_combo_left: u8,
    melee_combo_timer: f32,
    melee_combo_interval: f32,
    hurt_flash_t: f32,
    stealth_t: f32,
    pending_oneshot_sfx: Option<PlayerAction>,
    hovered_npc: Option<u32>,
}

#[derive(Component)]
struct PlayerShadow;

#[derive(Component)]
struct PlayerPart(u8);

#[derive(Component)]
struct PlayerHpBg;

#[derive(Component)]
struct PlayerHpFill {
    max_w: f32,
}

#[derive(Component)]
struct PlayerNameTag;

#[derive(Component)]
pub(crate) struct NpcMark {
    pub(crate) id: u32,
    template: usize,
    pub(crate) kind: i16,
    level: i16,
    pub(crate) elite: u8,
    pub(crate) hp: i32,
    pub(crate) hp_max: i32,
    pub(crate) action: NpcAction,
    x: i32,
    y: i32,
    pub(crate) render_pos: Vec2,
    move_speed: f32,
    pub(crate) curse_state_ids: Vec<u16>,
    name: String,
}

#[derive(Component)]
struct GroundDropRoot;

#[derive(Clone, Debug)]
struct NetDrop {
    id: u32,
    x: i32,
    y: i32,
    is_money: bool,
    obj_idx: i32,
    quality: u8,
    name: String,
}

#[derive(Clone, Debug)]
struct NetMapObj {
    id: u32,
    x: i32,
    y: i32,
    data_id: i32,
    dir: i16,
    name: String,
}

#[derive(Component)]
struct MapObjRoot;

#[derive(Component)]
struct MapObjLabel {
    id: u32,
}

#[derive(Resource, Default)]
struct MapObjs {
    incoming: Vec<NetMapObj>,
    fresh: Option<Vec<NetMapObj>>,
    active: HashMap<u32, Entity>,
    positions: HashMap<u32, Vec2>,
    cursors: HashMap<u32, cursor::CursorMode>,
    hovered_obj: Option<u32>,
}

#[derive(Resource, Default)]
struct ObjCatalog {
    images: HashMap<i32, String>,
    heights: HashMap<i32, f32>,
    cursors: HashMap<i32, cursor::CursorMode>,
}

impl ObjCatalog {
    fn load(files: &Files) -> Self {
        let mut images = HashMap::new();
        let mut heights = HashMap::new();
        let mut cursors = HashMap::new();
        if let Some(txt) = files.text("settings/obj/ObjData.txt") {
            let mut lines = txt.lines();
            if let Some(hdr_line) = lines.next() {
                let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(str::trim).collect();
                let col = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
                let c_height = col("Height");
                let c_kind = col("Kind");
                if let (Some(c_id), Some(c_img)) = (col("DataID"), col("ImageName")) {
                    for line in lines {
                        let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                        let Ok(id) = cols.get(c_id).map(|s| s.trim()).unwrap_or("").parse::<i32>() else {
                            continue;
                        };
                        let img = cols.get(c_img).map(|s| s.trim()).unwrap_or("");
                        if !img.is_empty() {
                            images.insert(id, img.to_string());
                        }
                        if let Some(mode) = c_kind
                            .and_then(|ci| cols.get(ci))
                            .and_then(|kind| cursor::CursorMode::for_object(kind.trim()))
                        {
                            cursors.insert(id, mode);
                        }
                        if let Some(h) = c_height
                            .and_then(|ci| cols.get(ci))
                            .and_then(|s| s.trim().parse::<f32>().ok())
                            .filter(|&v| v > 0.0)
                        {
                            heights.insert(id, h);
                        }
                    }
                }
            }
        }
        info!("loaded {} ground object definitions", images.len());
        Self { images, heights, cursors }
    }
}

#[derive(Resource, Default)]
pub(crate) struct GroundLoot {
    incoming: Vec<NetDrop>,
    fresh: Option<Vec<NetDrop>>,
    active: HashMap<u32, Entity>,
    pub(crate) positions: HashMap<u32, Vec2>,
    pub(crate) meta: HashMap<u32, (bool, u8)>,
    hovered_drop: Option<u32>,
}

#[derive(Component)]
struct NpcAnim {
    id: u32,
    template: usize,
    action: NpcAction,
    status_flags: u8,
    path: String,
    cur_frame: i16,
    facing_dir: Option<usize>,
    dirs: usize,
    frame_secs: f32,
    phase: f32,
    anim_t: f32,
}

#[derive(Component)]
struct NpcLabel {
    id: u32,
}

#[derive(Component)]
struct NpcHpBg(u32);

#[derive(Component)]
struct NpcHpFill {
    id: u32,
    max_w: f32,
}

#[derive(Component)]
struct FloatingText {
    ttl: f32,
    max_ttl: f32,
}

#[derive(Resource, Default)]
struct NpcRegistry {
    active: HashMap<u32, Entity>,
}

#[derive(Clone, Debug)]
struct NetRemotePlayer {
    id: u32,
    x: i32,
    y: i32,
    hp: i32,
    hp_max: i32,
    level: i32,
    horse: bool,
    mstate: String,
    run_speed: i32,
    helm: Option<(u8, i32)>,
    armor: Option<(u8, i32)>,
    weapon: Option<(u8, u8, i32)>,
    name: String,
    sex: i32,
    camp: i32,
    curse_state_ids: Vec<u16>,
    dir: usize,
    pk_mode: u8,
    status_flags: u8,
    helm_gold: u16,
    armor_gold: u16,
    weapon_gold: u16,
}

#[derive(Resource, Default)]
pub(crate) struct RemotePlayers {
    incoming: Vec<NetRemotePlayer>,
    fresh: Option<Vec<NetRemotePlayer>>,
    active: HashMap<u32, Entity>,
    pub(crate) names: HashMap<u32, String>,
    pub(crate) positions: HashMap<u32, Vec2>,
    pub(crate) render_positions: HashMap<u32, Vec2>,
    pub(crate) camps: HashMap<u32, i32>,
    pub(crate) pk_modes: HashMap<u32, u8>,
    pub(crate) status_flags: HashMap<u32, u8>,
    /// The person of my active revenge (cừu sát).
    pub(crate) revenge: Option<u32>,
    pub(crate) hps: HashMap<u32, (i32, i32)>,
    pub(crate) curses: HashMap<u32, Vec<u16>>,
    pub(crate) dead: std::collections::HashSet<u32>,
    pending_moves: Vec<(u32, Vec2, String, i32, usize)>,
    pending_jumps: Vec<(u32, JumpMotion, usize)>,
    /// The last field is true when the server sends the missiles of the cast (`srv`).
    pending_casts: Vec<(u32, String, usize, u16, f32, Vec2, Vec2, bool)>,
    pub(crate) missile_ops: Vec<server_missile::MissileOp>,
    pending_mhit: Vec<(u16, Vec2)>,
    pending_leaves: Vec<u32>,
}

#[derive(Component)]
struct RemotePlayerMark {
    id: u32,
    target_pos: Vec2,
    render_pos: Vec2,
    horse: bool,
    mstate: String,
    run_speed: i32,
    helm: Option<(u8, i32)>,
    armor: Option<(u8, i32)>,
    weapon: Option<(u8, u8, i32)>,
    helm_gold: u16,
    armor_gold: u16,
    weapon_gold: u16,
    sex: i32,
    dir: usize,
    anim_t: f32,
    move_grace: f32,
    jump: Option<JumpMotion>,
    action_anim: Option<(PlayerAction, f32, f32)>,
    swing_seq: u8,
}

#[derive(Component)]
struct RemotePlayerShadow(u32);

#[derive(Component)]
struct RemotePlayerName(u32);

#[derive(Component)]
struct RemotePlayerHpBg(u32);

#[derive(Component)]
struct RemotePlayerHpFill(u32);

#[derive(Component)]
struct RemotePlayerPart(u32, u8);

#[derive(Clone, Debug)]
struct NetNpc {
    id: u32,
    x: i32,
    y: i32,
    template: usize,
    cur_frame: i16,
    kind: i16,
    level: i16,
    hp: i32,
    hp_max: i32,
    action: NpcAction,
    status_flags: u8,
    curse_state_ids: Vec<u16>,
    name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DmgElem {
    #[default]
    Phys,
    Fire,
    Cold,
    Light,
    Poison,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct HitStyle {
    elem: DmgElem,
    crit: bool,
    fatal: bool,
}

fn parse_hit_style(parts: &[&str]) -> HitStyle {
    let mut style = HitStyle::default();
    for &tok in parts {
        match tok {
            "elem=fire" => style.elem = DmgElem::Fire,
            "elem=cold" => style.elem = DmgElem::Cold,
            "elem=light" => style.elem = DmgElem::Light,
            "elem=poison" => style.elem = DmgElem::Poison,
            "elem=phys" => style.elem = DmgElem::Phys,
            "crit" => style.crit = true,
            "fatal" => style.fatal = true,
            _ => {}
        }
    }
    style
}

fn format_hit_float(dmg: i32, style: HitStyle) -> (String, Color, u32) {
    let col = match style.elem {
        DmgElem::Phys => Color::srgb_u8(0xFF, 0xF2, 0xB2),
        DmgElem::Fire => Color::srgb_u8(0xFF, 0x8C, 0x32),
        DmgElem::Cold => Color::srgb_u8(0x66, 0xD9, 0xFF),
        DmgElem::Light => Color::srgb_u8(0xFF, 0xE6, 0x4D),
        DmgElem::Poison => Color::srgb_u8(0x66, 0xE6, 0x66),
    };
    let (msg, px) = match (style.fatal, style.crit) {
        (false, false) => (format!("-{dmg}"), 14),
        (false, true) => (format!("-{dmg}!"), 16),
        (true, false) => (format!("Chí tử -{dmg}"), 17),
        (true, true) => (format!("Chí tử -{dmg}!"), 17),
    };
    (msg, col, px)
}

#[derive(Clone, Debug)]
enum CombatEvent {
    /// `srv`: the missile that hit draws the effect itself.
    Hit { id: u32, dmg: i32, style: HitStyle, srv: bool },
    Miss { id: u32 },
    Kill { id: u32, exp: i32, levels: i32 },
    PlayerHit { npc_id: u32, dmg: i32 },
    PlayerMiss { npc_id: u32 },
}

#[derive(Resource, Default)]
pub(crate) struct AnimCache {
    /// Cached GPU image handles keyed by `(lowercase vpath, frame_idx)` to avoid per-frame allocations.
    images: HashMap<(String, usize), Handle<Image>>,
}

impl AnimCache {
    pub(crate) fn get_or_insert(
        &mut self,
        images: &mut Assets<Image>,
        path: &str,
        spr: &jx_spr::Spr,
        frame: usize,
    ) -> Option<Handle<Image>> {
        let key = (files::key(path), frame);
        if let Some(h) = self.images.get(&key) {
            return Some(h.clone());
        }
        let img = files::frame_image(spr, frame)?;
        let h = images.add(img);
        self.images.insert(key, h.clone());
        Some(h)
    }
}

#[derive(Resource, Default)]
struct Sync {
    since_report: f32,
    since_move: f32,
    last_sent_moving: bool,
    last_sent_running: bool,
    last_sent_sitting: bool,
    last_sent_dir: usize,
    last_npcs_pos: Vec2,
    last_npcs_rx: i32,
    last_npcs_ry: i32,
    incoming: Vec<NetNpc>,
    fresh: Option<Vec<NetNpc>>,
    incoming_skills: Vec<hud_ui::SkillEntry>,
    incoming_dlg_text: Option<String>,
    incoming_dlg_opts: Vec<String>,
    combat_events: Vec<CombatEvent>,
    pending_warp: Option<(i32, i32, i32)>,
    pending_jump_land: Option<Vec2>,
    force_stand: bool,
    /// server rejected our position; go back here
    snap: Option<Snap>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Snap {
    pos: Vec2,
    /// The place we asked for may be an obstacle, so a new path must avoid it.
    obstacle: bool,
}

impl Sync {
    /// Takes the replies that say where the server has the player.
    /// The last reply wins: an older correction must not undo a later warp.
    fn take_position_reply(&mut self, parts: &[&str]) {
        let pos = |x: &str, y: &str| Vec2::new(x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0));
        match *parts {
            ["warp", w, x, y, ..] => {
                let n = |v: &str| v.parse::<i32>().unwrap_or(0);
                self.pending_warp = Some((n(w), n(x), n(y)));
                self.pending_jump_land = None;
                self.snap = None;
            }
            ["fail", reason @ ("blocked" | "speed_hack"), x, y] => {
                self.snap = Some(Snap { pos: pos(x, y), obstacle: reason == "blocked" });
            }
            ["ok", "move", _, _] => self.snap = None,
            ["ok", "jump", x, y] => {
                self.pending_jump_land = Some(pos(x, y));
                self.snap = None;
            }
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("data/client"));
    let addr = given_address().unwrap_or_else(|| "127.0.0.1:5622".into());

    let files = Files::scan(&root);
    vi::load_dict(&files);
    let (cmd_tx, cmd_rx) = channel::<String>();
    let (rep_tx, rep_rx) = channel::<String>();
    let thread_addr = addr.clone();
    std::thread::spawn(move || net_thread(thread_addr, cmd_rx, rep_tx));

    let mut form = Form {
        bishop_addr: addr,
        ..default()
    };
    if let Ok(v) = std::env::var("JX_AUTOLOGIN") {
        if let Some((a, p)) = v.split_once(':') {
            form.auto = Some((a.into(), p.into()));
            form.phase = char_ui::LoginPhase::Login;
        }
    }
    match std::env::var("JX_PHASE").as_deref() {
        Ok("server") => form.phase = char_ui::LoginPhase::SelServer,
        Ok("login") => form.phase = char_ui::LoginPhase::Login,
        _ => {}
    }

    let options = options::Options::load();
    let forced_size = std::env::var("JX_WINDOW").ok().and_then(|v| options::parse_size(&v));
    let (window_mode, window_size) = options.start_window(forced_size);

    let (moved_windows, saved_chat) = window_drag::load_saved_layout();
    let mut initial_chat = chat_ui::ChatState::default();
    initial_chat.apply_saved(saved_chat.moved, saved_chat.height);
    App::new()
        .add_plugins(DefaultPlugins.set(bevy::log::LogPlugin {
            // the text shaper warns once per Chinese string; it is harmless
            filter: "info,wgpu=error,naga=warn,icu_provider=off,symphonia_core=error,symphonia_bundle_mp3=error".into(),
            ..default()
        }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "JX Online".into(),
                resolution: window_size.into(),
                mode: window_mode,
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(files)
        .insert_resource(form)
        .insert_resource(options)
        .init_resource::<options::PendingSize>()
        .init_resource::<options_ui::OptionsUi>()
        .insert_resource(char_ui::CharSelectState::default())
        .insert_resource(char_ui::CharUiAssets::default())
        .init_resource::<pregame_ui::PreGame>()
        .insert_resource(Sync::default())
        .insert_resource(AnimCache::default())
        .insert_resource(NpcRegistry::default())
        .insert_resource(RemotePlayers::default())
        .insert_resource(npcres::NpcTables::default())
        .insert_resource(PlayerRes::default())
        .insert_resource(hud_ui::SkillCatalog::default())
        .insert_resource(hud_ui::PotionCatalog::default())
        .insert_resource(hud_ui::MagicItemCatalog::default())
        .insert_resource(jx_features::ShopCatalog::default())
        .insert_resource(jx_features::MissleCatalog::default())
        .insert_resource(jx_features::StateGraphicCatalog::default())
        .insert_resource(skill_tooltip::SkillLevelCache::default())
        .insert_resource(hud_ui::PlayerStats::default())
        .insert_resource(hud_ui::InGameUiState::default())
        .insert_resource(hud_ui::HudActions::default())
        .insert_resource(hud_ui::NetHealth::default())
        .insert_resource(hud_ui::DateTimeState::default())
        .insert_resource(minimap::MinimapState::default())
        .insert_resource(pathfind::PathGrid::default())
        .insert_resource(inv_ui::InventoryState::default())
        .insert_resource(ObjCatalog::default())
        .insert_resource(MapObjs::default())
        .insert_resource(GroundLoot::default())
        .insert_resource(dialog_ui::DialogState::default())
        .insert_resource(esc_menu::EscMenuState::default())
        .insert_resource(team_ui::TeamState::default())
        .insert_resource(PreGameEntities::default())
        .insert_resource(quest_ui::QuestJournalState::default())
        .init_resource::<rank_ui::RankState>()
        .insert_resource(jx_features::WorldMapState::default())
        .insert_resource(jx_features::ShopState::default())
        .insert_resource(initial_chat)
        .insert_resource(p0_ui::P0State::default())
        .insert_resource(p0_ui::EliteAuraAssets::default())
        .insert_resource(ui_manager::UiPointerState::default())
        .insert_resource(ui_manager::UiLayoutMetrics::default())
        .insert_resource(moved_windows)
        .insert_resource(world::MapView::default())
        .init_resource::<bitmap_font::FontSet>()
        .insert_resource(Net { tx: cmd_tx, rx: Mutex::new(rep_rx) })
        .add_systems(Startup, setup)
        .add_systems(Startup, cursor::load)
        .add_systems(
            Last,
            (cursor::apply, cursor::hide_behind_item).before(bevy::window::CursorSystems::Update),
        )
        .add_systems(PostUpdate, item_face::draw_item_faces.before(bevy::ui::UiSystems::Content))
        .init_resource::<bitmap_font::WorldTextImages>()
        .add_systems(PostUpdate, bitmap_font::sync_bitmap_texts.before(bevy::ui::UiSystems::Content))
        .add_systems(PostUpdate, bitmap_font::sync_world_texts.before(bevy::camera::visibility::VisibilitySystems::CalculateBounds))
        .add_systems(PreUpdate, esc_menu::block_keys_under_esc_menu.after(bevy::input::InputSystems))
        // First, so that no system has a command waiting for an entity that this removes.
        .add_systems(
            PostUpdate,
            return_to_login
                .before(options_ui::sync_options_window)
                .before(bitmap_font::sync_bitmap_texts)
                .before(bitmap_font::sync_world_texts),
        )
        .add_systems(
            PostUpdate,
            (options_ui::sync_options_window, options_ui::sync_options_parts)
                .chain()
                .before(bevy::ui::UiSystems::Prepare)
                .before(bitmap_font::sync_bitmap_texts),
        )
        .add_systems(
            Update,
            (
                (
                    char_ui::sync_cover_bg_images,
                    options_ui::update_options,
                    options::resize_window,
                    pregame_ui::update_input,
                    network,
                    char_ui::sync_char_screen_lifecycle,
                    char_ui::update_char_select_input,
                    char_ui::animate_char_portraits,
                    char_ui::sync_char_panes,
                    char_ui::sync_char_texts,
                    pregame_ui::sync_screen,
                    pregame_ui::sync_widgets,
                    pregame_ui::hide_menu_under_options,
                )
                    .chain(),
                enter_game,
                (
                    (ui_manager::resolve_ui_pointer, window_drag::drag_windows).chain(),
                    (
                        handle_warp,
                        minimap::sync_minimap_asset,
                        pathfind::sync_path_grid,
                        dialog_ui::update_dialog_ui.run_if(resource_exists::<dialog_ui::DialogLayout>),
                        jx_features::update_shop_ui,
                        jx_features::update_shop_confirm_ui,
                        jx_features::update_world_map,
                        p0_ui::handle_p0_buttons_and_keys,
                        (store_box_ui::update_store_box, enchase_ui::update_enchase.run_if(resource_exists::<enchase_ui::EnchaseLayout>), trade_ui::update_trade, ktc_ui::update_ktc).chain(),
                        quest_ui::update_quest_input,
                        inv_ui::update_inventory_ui,
                        (skill_ui::update_skill_ui, hud_ui::sync_button_states).chain(),
                        hud_ui::update_ui_input,
                        minimap::update_minimap_input,
                        chat_ui::update_chat_ui.run_if(resource_exists::<chat_ui::ChatLayout>),
                        team_ui::update_team_ui,
                        (team_ui::update_team_panel, nearby_ui::update).chain(),
                        rank_ui::update_rank_ui.run_if(resource_exists::<rank_ui::RankLayout>),
                        esc_menu::update_esc_menu,
                        ui_manager::handle_escape_key,
                    )
                        .chain(),
                    (
                        ui_manager::enforce_window_exclusivity,
                        item_hover::release_held_item,
                        p0_ui::tick_auto_play,
                        walk,
                        send_actions,
                        audio_hotkeys,
                    )
                        .chain(),
                    (
                        p0_ui::rebuild_p0_bar,
                        p0_ui::rebuild_p0_panels,
                        p0_ui::animate_elite_auras,
                    ),
                    (ui_manager::sync_responsive_dock_layout, window_drag::place_windows),
                    (
                        hud_ui::sync_top_and_bars,
                        hud_ui::sync_buff_hud,
                        hud_ui::sync_status_panel,
                        status_ui::sync_status_window,
                        skill_ui::sync_skill_ui,
                        inv_ui::sync_inventory_ui,
                        store_box_ui::sync_store_box,
                        enchase_ui::sync_enchase.run_if(resource_exists::<enchase_ui::EnchaseLayout>),
                        (trade_ui::sync_trade, ktc_ui::sync_ktc),
                        item_hover::sync_carried_item,
                        item_hover::sync_item_hover,
                    )
                        .chain(),
                    (
                        minimap::sync_minimap_ui,
                        minimap::sync_minimap_coord_ui,
                        minimap::sync_minimap_path_dots,
                        dialog_ui::sync_dialog_ui.run_if(resource_exists::<dialog_ui::DialogLayout>),
                        chat_ui::sync_chat_ui.run_if(resource_exists::<chat_ui::ChatLayout>),
                        quest_ui::sync_quest_ui,
                        esc_menu::sync_esc_menu,
                        team_ui::sync_team_ui,
                        team_ui::sync_team_panel,
                        team_ui::sync_team_hp,
                        nearby_ui::sync.run_if(resource_exists::<nearby_ui::NearbyLayout>),
                        rank_ui::sync_rank_ui.run_if(resource_exists::<rank_ui::RankLayout>),
                    )
                        .chain(),
                )
                    .chain(),
                (
                    jx_features::handle_horse_and_potions,
                    jx_features::tick_skill_missiles,
                    server_missile::tick_server_missiles,
                    jx_features::tick_player_buff_effects,
                    jx_features::tick_npc_curse_effects,
                )
                    .chain(),
                animate_player,
                sync_player_hp_bar,
                toggle_player_overhead_keys,
                hud_ui::update_datetime_strip,
                report,
                (show_npcs, interpolate_npcs, animate_npcs, sync_map_objs, sync_ground_drops, sync_remote_players, sync_remote_player_name_colors, animate_remote_players).chain(),
                animate_floating_text,
                world::stream,
                world::animate_world_sprites,
                (autologin, shot).chain(),
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    f: Res<Form>,
    options: Res<options::Options>,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
    files: Res<Files>,
) {
    commands.spawn(Camera2d);
    let (pak_n, pak_entries, pak_loose) = files.pak_summary();
    if pak_n > 0 || pak_loose > 0 {
        info!("JX_PAK_ROOT mounted: {pak_n} .pak archives ({pak_entries} unique entries) + {pak_loose} loose overlay files");
    }
    commands.insert_resource(bitmap_font::FontSet::load(&files));
    commands.insert_resource(npcres::NpcTables::load(&files));
    commands.insert_resource(PlayerRes::load(&files));
    let skill_catalog = hud_ui::SkillCatalog::load(&files);
    commands.insert_resource(skill_catalog);
    let potion_catalog = hud_ui::PotionCatalog::load(&files);
    let shop_catalog = jx_features::ShopCatalog::load(&files, &potion_catalog);
    commands.insert_resource(potion_catalog);
    commands.insert_resource(hud_ui::MagicItemCatalog::load(&files));
    commands.insert_resource(item_hover::ItemStories::load(&files));
    commands.insert_resource(skill_tooltip::SkillTexts::load(&files));
    commands.insert_resource(shop_catalog);
    commands.insert_resource(jx_features::MissleCatalog::load(&files));
    commands.insert_resource(jx_features::StateGraphicCatalog::load(&files));
    commands.insert_resource(ObjCatalog::load(&files));
    commands.insert_resource(char_ui::CharUiAssets::load(&files, &mut images));
    let mut audio = audio::Audio::start(files.clone());
    audio.set_levels(options.music, options.sound);
    audio.play_title_music();
    audio.play_ui(audio::UiSound::PopupOutgameWnd);
    commands.insert_resource(audio);
    let cjk_font = match files.read("font/NotoSansSC-Regular.otf").map(Font::from_bytes) {
        Some(f) => fonts.add(f),
        None => {
            warn!("no CJK font in data/client/font; Vietnamese/CJK text may not render");
            Handle::default()
        }
    };
    commands.insert_resource(CjkFont(cjk_font));
    commands.insert_resource(pregame_ui::PreGame::load(&files, &f.bishop_addr));
}

fn open_connection(addr: &str) -> std::io::Result<(TcpStream, BufReader<TcpStream>)> {
    use std::net::ToSocketAddrs;
    // "localhost" may resolve to IPv6 first while the gateway listens on IPv4 only.
    let mut result = Err(std::io::ErrorKind::AddrNotAvailable.into());
    for target in addr.to_socket_addrs()? {
        result = TcpStream::connect_timeout(&target, std::time::Duration::from_secs(5));
        if result.is_ok() {
            break;
        }
    }
    let s = result?;
    let _ = s.set_nodelay(true);
    s.set_read_timeout(None)?;
    let r = s.try_clone()?;
    Ok((s, BufReader::new(r)))
}

fn spawn_net_reader(
    mut r: BufReader<TcpStream>,
    replies: Sender<String>,
    alive: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    std::thread::spawn(move || {
        loop {
            if !alive.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            let mut line = String::new();
            match r.read_line(&mut line) {
                Ok(0) | Err(_) => {
                    if alive.swap(false, std::sync::atomic::Ordering::Relaxed) {
                        let _ = replies.send("fail no reply".into());
                    }
                    break;
                }
                Ok(_) => {
                    let l = line.trim();
                    let forward = l.starts_with("npc ")
                        || l.starts_with("drop ")
                        || l == "drops_end"
                        || l.starts_with("mapobj ")
                        || l == "mapobjs_end"
                        || l.starts_with("eq ")
                        || l.starts_with("bag ")
                        || l == "inv_end"
                        || l.starts_with("skill_bonus ")
                        || l.starts_with("stat ")
                        || l.starts_with("skill ")
                        || l == "skills_end"
                        || l.starts_with("quest ")
                        || l.starts_with("note ")
                        || l == "quests_end"
                        || l.starts_with("ladder")
                        || l.starts_with("hit ")
                        || l.starts_with("miss ")
                        || l.starts_with("kill ")
                        || l.starts_with("phit ")
                        || l.starts_with("pmiss ")
                        || l.starts_with("pdead ")
                        || l.starts_with("msg ")
                        || l.starts_with("dlg_text ")
                        || l.starts_with("dlg_opt ")
                        || l == "dlg_end"
                        || l == "dlg_close"
                        || l.starts_with("num_input ")
                        || l.starts_with("give_item_ui ")
                        || l.starts_with("warp ")
                        || l.starts_with("shop_open ")
                        || l == "box_open"
                        || l.starts_with("box_cash ")
                        || l.starts_with("box_item ")
                        || l == "box_end"
                        || l.starts_with("enchase_")
                        || l.starts_with("itemdesc ")
                        || l == "datau_open"
                        || l.starts_with("datau ")
                        || l.starts_with("prise_open ")
                        || l.starts_with("chat ")
                        || l.starts_with("player ")
                        || l == "players_end"
                        || l.starts_with("pmove ")
                        || l.starts_with("pjump ")
                        || l.starts_with("pcurse ")
                        || l.starts_with("pcast ")
                        || l.starts_with("ncast ")
                        || l.starts_with("mhit ")
                        || l.starts_with("mnew ")
                        || l.starts_with("mend ")
                        || l.starts_with("ppk ")
                        || l.starts_with("pstatus ")
                        || l.starts_with("pk_revenge ")
                        || l.starts_with("pleave ")
                        || l.starts_with("trade_")
                        || l.starts_with("team_")
                        || l.starts_with("lead ")
                        || l.starts_with("role ")
                        || l.starts_with("server ")
                        || l.starts_with("handoff ");
                    if forward {
                        let _ = replies.send(l.to_string());
                    } else if l == "bye" {
                        alive.store(false, std::sync::atomic::Ordering::Relaxed);
                        let _ = replies.send(l.to_string());
                        break;
                    } else if l.starts_with("ok") || l.starts_with("fail") {
                        let _ = replies.send(l.to_string());
                    }
                }
            }
        }
    });
}

fn net_thread(addr: String, cmds: Receiver<String>, replies: Sender<String>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let mut current_addr = addr;
    let mut conn: Option<(TcpStream, Arc<AtomicBool>)> = None;
    let close_conn = |c: &mut Option<(TcpStream, Arc<AtomicBool>)>| {
        if let Some((s, alive)) = c.take() {
            alive.store(false, Ordering::Relaxed);
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    };
    while let Ok(cmd) = cmds.recv() {
        if let Some(mark) = cmd.strip_prefix("::echo ") {
            let _ = replies.send(format!("::echo {mark}"));
            continue;
        }
        if let Some(new_addr) = cmd.strip_prefix("::connect ") {
            close_conn(&mut conn);
            current_addr = new_addr.trim().to_string();
            match open_connection(&current_addr) {
                Ok((s, r)) => {
                    let alive = Arc::new(AtomicBool::new(true));
                    spawn_net_reader(r, replies.clone(), Arc::clone(&alive));
                    conn = Some((s, alive));
                    let _ = replies.send("::connected".into());
                }
                Err(e) => {
                    let _ = replies.send(format!("fail connect {e}"));
                }
            }
            continue;
        }
        if conn
            .as_ref()
            .is_some_and(|(_, alive)| !alive.load(Ordering::Relaxed))
        {
            close_conn(&mut conn);
        }
        if conn.is_none() {
            match open_connection(&current_addr) {
                Ok((s, r)) => {
                    let alive = Arc::new(AtomicBool::new(true));
                    spawn_net_reader(r, replies.clone(), Arc::clone(&alive));
                    conn = Some((s, alive));
                }
                Err(e) => {
                    let _ = replies.send(format!("fail connect {e}"));
                    continue;
                }
            }
        }
        let (s, _) = conn.as_mut().unwrap();
        if writeln!(s, "{cmd}").and_then(|_| s.flush()).is_err() {
            close_conn(&mut conn);
            let _ = replies.send("fail connection lost".into());
        }
    }
    close_conn(&mut conn);
}


#[derive(bevy::ecs::system::SystemParam)]
struct NetExtras<'w> {
    remote_players: ResMut<'w, RemotePlayers>,
    audio: Res<'w, audio::Audio>,
    skill_catalog: Res<'w, hud_ui::SkillCatalog>,
    team: ResMut<'w, team_ui::TeamState>,
    pregame: ResMut<'w, pregame_ui::PreGame>,
    rank: ResMut<'w, rank_ui::RankState>,
    net_health: ResMut<'w, hud_ui::NetHealth>,
}

fn network(
    net: Res<Net>,
    mut f: ResMut<Form>,
    mut char_ui: ResMut<char_ui::CharSelectState>,
    mut sync: ResMut<Sync>,
    mut stats: ResMut<hud_ui::PlayerStats>,
    mut inv: ResMut<inv_ui::InventoryState>,
    mut loot: ResMut<GroundLoot>,
    mut map_objs: ResMut<MapObjs>,
    mut dialog: ResMut<dialog_ui::DialogState>,
    mut quests: ResMut<quest_ui::QuestJournalState>,
    mut shop: ResMut<jx_features::ShopState>,
    mut chat: ResMut<chat_ui::ChatState>,
    mut p0: ResMut<p0_ui::P0State>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    extras: NetExtras,
) {
    let NetExtras {
        mut remote_players,
        audio,
        skill_catalog,
        mut team,
        mut pregame,
        mut rank,
        mut net_health,
    } = extras;
    let rx = net.rx.lock().unwrap();
    while let Ok(msg) = rx.try_recv() {
        if msg == "fail no reply" || msg == "bye" {
            net_health.disconnected = true;
            net_health.ping_ms = None;
            net_health.pending_probe_at = None;
        } else if msg.starts_with("ok npcs ") {
            let now = std::time::Instant::now();
            if let Some(sent) = net_health.pending_probe_at.take() {
                net_health.ping_ms = Some(now.duration_since(sent).as_millis() as u32);
            }
            net_health.last_reply_at = Some(now);
            net_health.disconnected = false;
        } else if msg == "::connected" {
            net_health.reset();
        } else {
            net_health.last_reply_at = Some(std::time::Instant::now());
            net_health.disconnected = false;
        }
        if f.skip_echoes > 0 {
            if msg == SKIP_ECHO {
                f.skip_echoes -= 1;
            }
            continue;
        }
        if msg == "::connected" {
            // Other reconnects (entering a GameServer, logging out) do not wait for this.
            if f.phase == char_ui::LoginPhase::SelServer && f.notice.as_ref().is_some_and(Notice::is_connecting) {
                f.notice = None;
                f.phase = char_ui::LoginPhase::Login;
            }
            continue;
        }
        if team.handle_line(&msg) {
            if msg.starts_with("team_invited ") {
                audio.play_ui(audio::UiSound::PopupOutgameWnd);
            }
            continue;
        }
        if rank.handle_line(&msg) {
            continue;
        }
        if p0.handle_server_line(&msg) {
            if msg == "box_open" {
                ui_state.inventory_open = true;
                ui_state.skills_open = false;
            } else if msg.starts_with("prise_open ") {
                dialog.open = false;
                dialog.give_item_uids = None;
                dialog.options.clear();
                dialog.hovered = None;
            }
            continue;
        }
        if let Some(rest) = msg.strip_prefix("quest ") {
            quests.push_incoming_quest(rest);
            continue;
        }
        if let Some(rest) = msg.strip_prefix("note ") {
            quests.push_incoming_note(rest);
            continue;
        }
        if msg == "quests_end" {
            quests.commit_incoming();
            continue;
        }
        let parts: Vec<&str> = msg.split_whitespace().collect();
        if parts.first().is_some_and(|k| k.starts_with("trade_")) {
            team.trade_invite = match parts[..] {
                ["trade_request", _, from, ..] => {
                    audio.play_ui(audio::UiSound::PopupOutgameWnd);
                    Some(from.replace('_', " "))
                }
                ["trade_open" | "trade_closed", ..] => None,
                _ => team.trade_invite.take(),
            };
            if let Some(text) = p0.trade.handle_line(&parts) {
                chat.push_sys(text);
            }
            continue;
        }
        if parts.first() == Some(&"stat") {
            let first_sync = !stats.synced;
            let (synced, pk_value) = (stats.synced, stats.pk_value);
            let leveled = stats.apply_stat_line(&msg);
            // `KPlayerPK::SetPKValue` (`MSG_PK_VALUE`).
            if synced && stats.pk_value != pk_value {
                chat.push_sys(&format!("Điểm PK hiện tại của bạn là {}!", stats.pk_value));
            }
            if stats.hp <= 0 {
                dialog.dead = true;
                dialog.open = false;
            } else if dialog.dead {
                dialog.dead = false;
                dialog.pending_revive = false;
            }
            if first_sync || leveled {
                info!("server: {msg}");
            }
            if leveled {
                audio.play_game(audio::GameSound::LevelUp);
            }
            continue;
        }
        if parts.first() == Some(&"eq") && parts.len() >= 18 {
            if let Ok(slot) = parts[1].parse::<usize>() {
                if slot < inv_ui::EQUIP_SLOT_COUNT {
                    inv.incoming_eq[slot] = inv_ui::ClientItem::parse_fields(&parts[2..]);
                }
            }
            continue;
        }
        if parts.first() == Some(&"bag") && parts.len() >= 18 {
            if let Some(it) = inv_ui::ClientItem::parse_fields(&parts[2..]) {
                inv.incoming_bag.push(it);
            }
            continue;
        }
        if parts.first() == Some(&"skill_bonus") {
            stats.skill_bonus = hud_ui::SkillBonus::parse(&parts[1..]).unwrap_or_default();
            continue;
        }
        if msg == "inv_end" {
            inv.equipped = std::mem::take(&mut inv.incoming_eq);
            inv.bag = std::mem::take(&mut inv.incoming_bag);
            let ranged = inv.equipped[2].as_ref().is_some_and(|it| it.detail == 1);
            let long_melee = inv.equipped[2]
                .as_ref()
                .is_some_and(|it| it.detail == 0 && matches!(it.particular, 2 | 3));
            stats.set_weapon_mode(ranged, long_melee);
            continue;
        }
        if parts.first() == Some(&"player") && parts.len() >= 18 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            let helm = (n(10) >= 0).then(|| (n(10) as u8, n(11)));
            let armor = (n(12) >= 0).then(|| (n(12) as u8, n(13)));
            let weapon = (n(14) >= 0 && n(15) >= 0).then(|| (n(14) as u8, n(15) as u8, n(16)));
            remote_players.incoming.push(NetRemotePlayer {
                id: parts[1].parse::<u32>().unwrap_or(0),
                x: n(2),
                y: n(3),
                hp: n(4),
                hp_max: n(5).max(1),
                level: n(6),
                horse: n(7) != 0,
                mstate: parts[8].to_string(),
                run_speed: n(9).max(5),
                helm,
                armor,
                weapon,
                name: parts[17].replace('_', " "),
                sex: if parts.len() >= 19 { n(18) } else { 0 },
                camp: if parts.len() >= 21 { n(20) } else { 0 },
                curse_state_ids: if parts.len() >= 22 && parts[21] != "none" {
                    parts[21]
                        .split(',')
                        .filter_map(|s| s.parse::<u16>().ok())
                        .filter(|&id| id > 0)
                        .collect()
                } else {
                    Vec::new()
                },
                dir: if parts.len() >= 23 { (n(22).clamp(0, 7)) as usize } else { 0 },
                pk_mode: if parts.len() >= 24 { n(23).clamp(0, 2) as u8 } else { 0 },
                status_flags: if parts.len() >= 25 { n(24).clamp(0, 255) as u8 } else { 0 },
                helm_gold: if parts.len() >= 26 { n(25).max(0) as u16 } else { 0 },
                armor_gold: if parts.len() >= 27 { n(26).max(0) as u16 } else { 0 },
                weapon_gold: if parts.len() >= 28 { n(27).max(0) as u16 } else { 0 },
            });
            continue;
        }
        if parts.first() == Some(&"pstatus") && parts.len() >= 3 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            let flags = parts[2].parse::<u8>().unwrap_or(0);
            if flags == 0 {
                remote_players.status_flags.remove(&id);
            } else {
                remote_players.status_flags.insert(id, flags);
            }
            continue;
        }
        if parts.first() == Some(&"ppk") && parts.len() >= 3 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            let mode = parts[2].parse::<i32>().unwrap_or(0).clamp(0, 2) as u8;
            remote_players.pk_modes.insert(id, mode);
            continue;
        }
        // `pk_revenge <state> <player_id> <name>`: 0 closed, 1 countdown, 2 active.
        if parts.first() == Some(&"pk_revenge") && parts.len() >= 3 {
            remote_players.revenge = if parts[1] == "2" { parts[2].parse().ok() } else { None };
            continue;
        }
        if parts.first() == Some(&"pmove") && parts.len() >= 7 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            let x = parts[2].parse::<i32>().unwrap_or(0) as f32;
            let y = parts[3].parse::<i32>().unwrap_or(0) as f32;
            let mstate = parts[4].to_string();
            let rs = parts[5].parse::<i32>().unwrap_or(10).max(5);
            let dir = parts[6].parse::<i32>().unwrap_or(0).clamp(0, 7) as usize;
            remote_players.pending_moves.push((id, Vec2::new(x, y), mstate, rs, dir));
            continue;
        }
        if parts.first() == Some(&"pjump") && parts.len() >= 9 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            let sx = parts[2].parse::<i32>().unwrap_or(0) as f32;
            let sy = parts[3].parse::<i32>().unwrap_or(0) as f32;
            let ex = parts[4].parse::<i32>().unwrap_or(0) as f32;
            let ey = parts[5].parse::<i32>().unwrap_or(0) as f32;
            let dur_ms = parts[6].parse::<u32>().unwrap_or(350).clamp(80, 1200);
            let peak_h = parts[7].parse::<i32>().unwrap_or(0).clamp(0, 120) as f32;
            let dir = parts[8].parse::<i32>().unwrap_or(0).clamp(0, 7) as usize;
            remote_players.pending_jumps.push((
                id,
                JumpMotion {
                    start: Vec2::new(sx, sy),
                    end: Vec2::new(ex, ey),
                    elapsed: 0.0,
                    duration: dur_ms as f32 / 1000.0,
                    peak_height: peak_h,
                },
                dir,
            ));
            continue;
        }
        if parts.first() == Some(&"pcurse") && parts.len() >= 3 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            if parts[2] == "none" {
                remote_players.curses.remove(&id);
            } else {
                let ids: Vec<u16> = parts[2]
                    .split(',')
                    .filter_map(|s| s.parse::<u16>().ok())
                    .filter(|&cid| cid > 0)
                    .collect();
                if ids.is_empty() {
                    remote_players.curses.remove(&id);
                } else {
                    remote_players.curses.insert(id, ids);
                }
            }
            continue;
        }
        if let Some(op) = server_missile::MissileOp::parse(&parts) {
            remote_players.missile_ops.push(op);
            continue;
        }
        if parts.first() == Some(&"mhit") && parts.len() >= 4 {
            let sid = parts[1].parse::<u16>().unwrap_or(0);
            let hx = parts[2].parse::<i32>().unwrap_or(0) as f32;
            let hy = parts[3].parse::<i32>().unwrap_or(0) as f32;
            if sid > 0 {
                remote_players.pending_mhit.push((sid, Vec2::new(hx, hy)));
            }
            continue;
        }
        if parts.first() == Some(&"pcast") && parts.len() >= 10 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            let act = parts[2].to_string();
            let dir = parts[3].parse::<i32>().unwrap_or(0).clamp(0, 7) as usize;
            let skill_id = parts[4].parse::<u16>().unwrap_or(0);
            let dur_ms = parts[5].parse::<u32>().unwrap_or(400).clamp(120, 1500);
            let sx = parts[6].parse::<i32>().unwrap_or(0) as f32;
            let sy = parts[7].parse::<i32>().unwrap_or(0) as f32;
            let tx = parts[8].parse::<i32>().unwrap_or(0) as f32;
            let ty = parts[9].parse::<i32>().unwrap_or(0) as f32;
            remote_players.pending_casts.push((
                id,
                act,
                dir,
                skill_id,
                dur_ms as f32 / 1000.0,
                Vec2::new(sx, sy),
                Vec2::new(tx, ty),
                parts.get(10) == Some(&"srv"),
            ));
            continue;
        }
        if parts.first() == Some(&"ncast") && parts.len() >= 8 {
            let skill_id = parts[2].parse::<u16>().unwrap_or(0);
            let dir = parts[3].parse::<i32>().unwrap_or(0).clamp(0, 7) as usize;
            let sx = parts[4].parse::<i32>().unwrap_or(0) as f32;
            let sy = parts[5].parse::<i32>().unwrap_or(0) as f32;
            let tx = parts[6].parse::<i32>().unwrap_or(0) as f32;
            let ty = parts[7].parse::<i32>().unwrap_or(0) as f32;
            if skill_id > 0 {
                // `id = 0` skips player animation while reusing `spawn_skill_visuals` identically.
                remote_players.pending_casts.push((
                    0,
                    "magic".to_string(),
                    dir,
                    skill_id,
                    0.4,
                    Vec2::new(sx, sy),
                    Vec2::new(tx, ty),
                    false,
                ));
            }
            continue;
        }
        if parts.first() == Some(&"pleave") && parts.len() >= 2 {
            let id = parts[1].parse::<u32>().unwrap_or(0);
            remote_players.pending_leaves.push(id);
            continue;
        }
        if msg == "players_end" {
            let list = std::mem::take(&mut remote_players.incoming);
            remote_players.names = list.iter().map(|r| (r.id, r.name.clone())).collect();
            remote_players.camps = list.iter().map(|r| (r.id, r.camp)).collect();
            remote_players.pk_modes = list.iter().map(|r| (r.id, r.pk_mode)).collect();
            for r in &list {
                if r.status_flags == 0 {
                    remote_players.status_flags.remove(&r.id);
                } else {
                    remote_players.status_flags.insert(r.id, r.status_flags);
                }
            }
            remote_players.hps = list.iter().map(|r| (r.id, (r.hp, r.hp_max))).collect();
            remote_players.curses = list
                .iter()
                .filter(|r| r.mstate != "dead" && !r.curse_state_ids.is_empty())
                .map(|r| (r.id, r.curse_state_ids.clone()))
                .collect();
            remote_players.dead = list
                .iter()
                .filter(|r| r.mstate == "dead")
                .map(|r| r.id)
                .collect();
            remote_players.fresh = Some(list);
            continue;
        }
        if parts.first() == Some(&"drop") && parts.len() >= 9 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            loot.incoming.push(NetDrop {
                id: parts[1].parse::<u32>().unwrap_or(0),
                x: n(2),
                y: n(3),
                is_money: parts[4] == "money",
                obj_idx: n(5),
                quality: n(6).clamp(0, 3) as u8,
                name: vi::item_name(&parts[8..].join(" ").replace('_', " ")),
            });
            continue;
        }
        if msg == "drops_end" {
            loot.fresh = Some(std::mem::take(&mut loot.incoming));
            continue;
        }
        if parts.first() == Some(&"mapobj") && parts.len() >= 7 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            map_objs.incoming.push(NetMapObj {
                id: parts[1].parse::<u32>().unwrap_or(0),
                x: n(2),
                y: n(3),
                data_id: n(4),
                dir: n(5) as i16,
                name: parts[6..].join(" ").replace('_', " "),
            });
            continue;
        }
        if msg == "mapobjs_end" {
            map_objs.fresh = Some(std::mem::take(&mut map_objs.incoming));
            continue;
        }
        if parts.first() == Some(&"skill") && parts.len() >= 5 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            let sid = n(1) as u16;
            let (sstyle, is_aura) = skill_catalog
                .0
                .get(&sid)
                .map(|m| (m.skill_style, m.is_aura))
                .unwrap_or((0, false));
            sync.incoming_skills.push(hud_ui::SkillEntry {
                id: sid,
                level: n(2),
                max_level: n(3),
                req_level: n(4),
                skill_style: sstyle,
                is_aura,
            });
            continue;
        }
        if msg == "skills_end" {
            stats.skills = std::mem::take(&mut sync.incoming_skills);
            stats.on_skills_synced();
            audio.play_game(audio::GameSound::LearnSkill);
            continue;
        }
        if let Some(rest) = msg.strip_prefix("msg ") {
            let vi_msg = vi::sys_msg(rest);
            chat.push_sys(&vi_msg);
            continue;
        }
        if let Some(rest) = msg.strip_prefix("shop_open ") {
            shop.apply_open(rest);
            dialog.open = false;
            continue;
        }
        if let Some(rest) = msg.strip_prefix("chat ") {
            let mut it = rest.splitn(3, ' ');
            let ch = it.next().unwrap_or("all");
            let sender = it.next().unwrap_or("Người chơi");
            let body = it.next().unwrap_or("");
            chat.push(ch, sender, body);
            audio.play_ui(audio::UiSound::ChatMsg);
            continue;
        }
        if let Some(rest) = msg.strip_prefix("dlg_text ") {
            sync.incoming_dlg_text = Some(vi::dialog_text(rest));
            sync.incoming_dlg_opts.clear();
            continue;
        }
        if let Some(rest) = msg.strip_prefix("dlg_opt ") {
            if let Some((_, label)) = rest.split_once(' ') {
                sync.incoming_dlg_opts.push(vi::dialog_option(label));
            }
            continue;
        }
        if let Some(max) = msg.strip_prefix("num_input ").and_then(|n| n.parse().ok()) {
            p0.money_box = Some(MoneyPrompt::new(MoneyMove::Ask, max));
            continue;
        }
        if let Some(rest) = msg.strip_prefix("give_item_ui ") {
            let mut ps = rest.splitn(3, '|');
            let title = ps.next().unwrap_or("Giao vật phẩm").trim();
            let prompt = ps.next().unwrap_or("").trim();
            p0.datau.open = false;
            p0.ui_dirty = true;
            let uids: Vec<u32> = inv.bag.iter().map(|it| it.uid).collect();
            let mut opts: Vec<String> = inv
                .bag
                .iter()
                .map(|it| format!("Giao: {} (x{})", it.name, it.count))
                .collect();
            opts.push("Hủy bỏ".to_string());
            dialog.give_item_uids = Some(uids);
            let mut body = if prompt.is_empty() {
                title.to_string()
            } else {
                format!("{title}<enter>{prompt}")
            };
            if inv.bag.is_empty() {
                body.push_str("<enter>(Hành trang hiện chưa có vật phẩm nào để giao)");
            }
            dialog.text = body;
            dialog.options = opts;
            dialog.open = true;
            dialog.hovered = None;
            dialog.page_serial = dialog.page_serial.wrapping_add(1);
            continue;
        }
        if msg == "dlg_end" {
            // The server has forgotten the number it asked for before this page.
            p0.money_box = p0.money_box.filter(|m| m.kind != MoneyMove::Ask);
            dialog.give_item_uids = None;
            dialog.open = true;
            dialog.text = sync.incoming_dlg_text.take().unwrap_or_default();
            dialog.options = std::mem::take(&mut sync.incoming_dlg_opts);
            dialog.hovered = None;
            dialog.page_serial = dialog.page_serial.wrapping_add(1);
            continue;
        }
        if msg == "dlg_close" {
            dialog.open = false;
            dialog.give_item_uids = None;
            dialog.options.clear();
            dialog.hovered = None;
            continue;
        }
        if parts.first() == Some(&"warp") && parts.len() >= 4 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.take_position_reply(&parts);
            remote_players.missile_ops.push(server_missile::MissileOp::Warp(n(1)));
            p0.auto.anchor = Some(Vec2::new(n(2) as f32, n(3) as f32));
            p0.auto.blacklist.clear();
            p0.auto.stuck_target = None;
            continue;
        }
        if parts.first() == Some(&"hit") && parts.len() >= 3 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.combat_events.push(CombatEvent::Hit {
                id: parts[1].parse::<u32>().unwrap_or(0),
                dmg: n(2),
                style: parse_hit_style(&parts[3..]),
                srv: parts.last() == Some(&"srv"),
            });
            continue;
        }
        if parts.first() == Some(&"miss") && parts.len() >= 2 {
            if let Ok(id) = parts[1].parse::<u32>() {
                sync.combat_events.push(CombatEvent::Miss { id });
            }
            continue;
        }
        if parts.first() == Some(&"kill") && parts.len() >= 4 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.combat_events.push(CombatEvent::Kill {
                id: parts[1].parse::<u32>().unwrap_or(0),
                exp: n(2),
                levels: n(3),
            });
            continue;
        }
        if parts.first() == Some(&"phit") && parts.len() >= 3 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            sync.combat_events.push(CombatEvent::PlayerHit {
                npc_id: parts[1].parse::<u32>().unwrap_or(0),
                dmg: n(2),
            });
            continue;
        }
        if parts.first() == Some(&"pmiss") && parts.len() >= 2 {
            if let Ok(npc_id) = parts[1].parse::<u32>() {
                sync.combat_events.push(CombatEvent::PlayerMiss { npc_id });
            }
            continue;
        }
        if parts.first() == Some(&"pdead") && parts.len() >= 4 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            dialog.dead = true;
            dialog.open = false;
            dialog.pending_revive = false;
            dialog.death_lost_exp = n(1);
            dialog.death_lost_money = n(2);
            dialog.death_dropped_money = n(3);
            audio.play_player_oneshot(PlayerAction::Dead);
            continue;
        }
        if parts.first() == Some(&"role") && parts.len() >= 7 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            f.incoming_roles.push(char_ui::RoleEntry {
                name: parts[1].to_string(),
                series: n(2).clamp(0, 4) as u8,
                sex: n(3),
                level: n(4).max(1),
            });
            continue;
        }
        if parts.first() == Some(&"server") {
            continue;
        }
        if parts.first() == Some(&"handoff") && parts.len() >= 4 {
            let gs_addr = parts[1];
            let token = parts[2];
            let role_name = parts[3];
            f.handoff_in_flight = true;
            f.notice = Some(Notice::busy(format!("Đang vào trò chơi với nhân vật {role_name}...")));
            let _ = net.tx.send(format!("::connect {gs_addr}"));
            let _ = net.tx.send(format!("token {token}"));
            continue;
        }
        if msg == "bye" || msg.starts_with("ok aura ") {
            continue;
        }
        if !msg.starts_with("ok move ")
            && !msg.starts_with("ok jump ")
            && !msg.starts_with("npc ")
            && !msg.starts_with("mapobj ")
            && msg != "mapobjs_end"
            && !msg.starts_with("ok npcs ")
            && !msg.starts_with("ok useobj")
            && !msg.starts_with("ok attack ")
            && !msg.starts_with("ok pickup ")
            && !msg.starts_with("ok equip ")
            && !msg.starts_with("ok unequip ")
            && !msg.starts_with("ok dropitem ")
            && !msg.starts_with("ok usepotion ")
            && !msg.starts_with("ok useitem ")
            && !msg.starts_with("ok bindpotion ")
            && !msg.starts_with("ok swapqpot ")
            && !msg.starts_with("ok clearqpot ")
            && !msg.starts_with("ok box_")
            && !msg.starts_with("ok datau_")
            && !msg.starts_with("ok use_portal")
            && !msg.starts_with("ok cast ")
            && !msg.starts_with("ok aura ")
            && !msg.starts_with("pmove ")
            && !msg.starts_with("pjump ")
            && !msg.starts_with("pcurse ")
            && !msg.starts_with("pcast ")
            && !msg.starts_with("mhit ")
            && !msg.starts_with("mnew ")
            && !msg.starts_with("mend ")
            && !msg.starts_with("ppk ")
            && !msg.starts_with("pstatus ")
            && !msg.starts_with("pleave ")
            && msg != "ok inv"
            && msg != "ok quests"
        {
            info!("server: {msg}");
        }
        if parts.first() == Some(&"npc") && parts.len() >= 11 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            let (status_flags, curse_state_ids, name_start) = if parts.len() >= 12 {
                let raw = parts[11];
                if let Some((f_str, ids_str)) = raw.split_once(':') {
                    if let Ok(flags) = f_str.parse::<u8>() {
                        let ids = ids_str
                            .split(',')
                            .filter_map(|s| s.parse::<u16>().ok())
                            .filter(|&id| id > 0)
                            .collect();
                        (flags, ids, 12)
                    } else {
                        (0, Vec::new(), 11)
                    }
                } else if let Ok(flags) = raw.parse::<u8>() {
                    (flags, Vec::new(), 12)
                } else {
                    (0, Vec::new(), 11)
                }
            } else {
                (0, Vec::new(), 11)
            };
            sync.incoming.push(NetNpc {
                id: parts[1].parse::<u32>().unwrap_or(0),
                x: n(2),
                y: n(3),
                template: n(4) as usize,
                cur_frame: n(5) as i16,
                kind: n(6) as i16,
                level: n(7) as i16,
                hp: n(8),
                hp_max: n(9).max(1),
                action: NpcAction::parse(parts[10]),
                status_flags,
                curse_state_ids,
                name: vi::npc_name(&parts[name_start..].join(" ").replace('_', " ")),
            });
        } else if parts.len() == 3 && parts[..2] == ["ok", "npcs"] {
            sync.fresh = Some(std::mem::take(&mut sync.incoming));
        } else if parts.len() == 2 && parts[..2] == ["ok", "skills"] {
            stats.skills = std::mem::take(&mut sync.incoming_skills);
            if !stats.binds_loaded && !f.role.is_empty() {
                stats.load_skill_binds(&f.account, &f.role);
            }
            stats.on_skills_synced();
        } else if parts.len() == 3 && parts[..2] == ["ok", "addskill"] {
            stats.skills = std::mem::take(&mut sync.incoming_skills);
            stats.on_skills_synced();
            audio.play_game(audio::GameSound::LearnSkill);
        } else if parts.len() >= 2 && parts[..2] == ["ok", "pickup"] {
            audio.play_ui(audio::UiSound::PickPutItem);
        } else if (parts.len() == 3 && parts[..2] == ["ok", "usepotion"] && parts[2] != "0")
            || (parts.len() == 3 && parts[..2] == ["ok", "useitem"])
        {
            audio.play_game(audio::GameSound::UseItem);
            sync.force_stand = true;
        } else if (parts.len() == 3 && parts[..2] == ["ok", "bindpotion"])
            || (parts.len() == 4 && parts[..2] == ["ok", "swapqpot"])
            || (parts.len() == 3 && parts[..2] == ["ok", "clearqpot"])
            || (parts.len() >= 3 && parts[..2] == ["ok", "buy"] && parts[2] != "fail")
        {
            audio.play_ui(audio::UiSound::PickPutItem);
        } else if parts.len() >= 2
            && matches!(
                parts[..2],
                ["ok", "addexp"]
                    | ["ok", "addstat"]
                    | ["ok", "stats"]
                    | ["ok", "talk"]
                    | ["ok", "choose"]
                    | ["ok", "attack"]
                    | ["ok", "inv"]
                    | ["ok", "quests"]
                    | ["ok", "ladder"]
                    | ["ok", "equip"]
                    | ["ok", "unequip"]
                    | ["ok", "dropitem"]
                    | ["ok", "revive"]
                    | ["ok", "cast"]
                    | ["ok", "box_open"]
                    | ["ok", "box_close"]
                    | ["ok", "enchase" | "enchase_preview" | "itemdesc"]
                    | ["ok", "box_put"]
                    | ["ok", "box_take"]
                    | ["ok", "box_move"]
                    | ["ok", "box_equip"]
                    | ["ok", "bag_move"]
                    | ["ok", "bag_split"]
                    | ["ok", "sell"]
                    | ["ok", "sell_white"]
                    | ["ok", "box_split"]
                    | ["ok", "box_deposit"]
                    | ["ok", "box_withdraw"]
                    | ["ok", "shop_close"]
                    | ["ok", "dialog_close"]
                    | ["ok", "dlg_give"]
                    | ["ok", "dlg_give_cancel"]
                    | ["ok" | "fail", "dlg_number"]
                    | ["ok", "ktc_open"]
                    | ["ok", "use_portal"]
                    | ["ok", "datau_open"]
                    | ["ok", "datau_accept"]
                    | ["ok", "datau_complete"]
                    | ["ok", "datau_reward"]
                    | ["ok", "datau_cancel"]
                    | ["ok", "say"]
                    | ["ok", "trade" | "trade_accept" | "trade_decline" | "trade_cancel" | "trade_offer" | "trade_move"]
                    | ["ok", "trade_remove" | "trade_cash" | "trade_lock" | "trade_unlock" | "trade_confirm" | "trade_unconfirm"]
            )
        {
            if parts[..2] == ["ok", "revive"] {
                dialog.dead = false;
                dialog.pending_revive = false;
            }
            // The item that made room goes to the mouse, as `KItemList::ExchangeItem` does.
            let room = match parts[1] {
                "bag_move" | "box_put" => Some(inv_ui::HeldOrigin::Bag),
                "box_move" | "box_take" => Some(inv_ui::HeldOrigin::StoreBox),
                _ => None,
            };
            let other = parts.get(3).and_then(|uid| uid.parse().ok());
            if let (Some(origin), Some(uid), None) = (room, other, inv.held) {
                inv.held = Some(inv_ui::HeldItem { origin, uid });
            }
            // already reflected in preceding lines
        } else if matches!(parts[..], ["fail", "blocked" | "speed_hack", _, _] | ["ok", "move" | "jump", _, _]) {
            sync.take_position_reply(&parts);
        } else if parts.len() >= 4 && parts[..2] == ["ok", "login"] && !f.in_game {
            char_ui.roles = std::mem::take(&mut f.incoming_roles);
            char_ui.clamp_selected();
            char_ui.busy = false;
            char_ui.input_cooldown = 3;
            char_ui.slot_click_anim = [None; jx_role::MAX_ROLES_PER_ACCOUNT];
            char_ui.last_voice_key = None;
            let reauth = std::mem::take(&mut f.reauth_after_handoff_fail);
            if std::env::var_os("JX_AUTOLOGIN").is_none() {
                pregame.save_choice(&f.account);
            }
            if reauth {
                // The notice still says why the game could not be entered.
                f.phase = char_ui::LoginPhase::CharSelect;
            } else if f.auto_enter {
                if let Some(first) = char_ui.roles.first().cloned() {
                    f.notice = Some(Notice::busy(format!("Tự động vào nhân vật {}...", first.name)));
                    char_ui.busy = true;
                    let _ = net.tx.send(format!("select {}", first.name));
                } else {
                    let rname = char_ui::default_role_name(&f.account);
                    f.notice = Some(Notice::busy(format!("Tự động tạo nhân vật {rname}...")));
                    char_ui.busy = true;
                    let _ = net.tx.send(format!("create {rname} 1 0 53"));
                }
            } else {
                if char_ui.roles.is_empty() {
                    char_ui.set_status("Tài khoản chưa có nhân vật, hãy bấm \"Tạo nhân vật\"!", false);
                } else {
                    char_ui.status.clear();
                }
                f.notice = None;
                f.phase = char_ui::LoginPhase::CharSelect;
            }
        } else if parts.len() >= 3 && parts[..2] == ["ok", "roles"] && !f.in_game {
            char_ui.roles = std::mem::take(&mut f.incoming_roles);
            char_ui.clamp_selected();
            char_ui.busy = false;
        } else if parts.len() >= 3 && parts[..2] == ["ok", "create"] && !f.in_game {
            let created_name = parts[2].to_string();
            char_ui.roles = std::mem::take(&mut f.incoming_roles);
            if let Some(pos) = char_ui.roles.iter().position(|r| r.name == created_name) {
                char_ui.selected = pos;
            } else {
                char_ui.clamp_selected();
            }
            char_ui.new_name.clear();
            if f.auto_enter {
                char_ui.busy = true;
                let _ = net.tx.send(format!("select {created_name}"));
            } else {
                char_ui.busy = false;
                char_ui.input_cooldown = 3;
                char_ui.slot_click_anim = [None; jx_role::MAX_ROLES_PER_ACCOUNT];
                char_ui.set_status(format!("Đã tạo nhân vật {created_name}!"), false);
                f.notice = None;
                f.phase = char_ui::LoginPhase::CharSelect;
            }
        } else if parts.len() >= 3 && parts[..2] == ["ok", "delete"] && !f.in_game {
            let del_name = parts[2];
            char_ui.roles = std::mem::take(&mut f.incoming_roles);
            char_ui.clamp_selected();
            char_ui.busy = false;
            char_ui.set_status(format!("Đã xóa nhân vật {del_name}."), false);
            f.notice = None;
        } else if parts.len() >= 3 && parts[..2] == ["ok", "select"] && !f.in_game {
            // Handoff line already triggered ::connect + token
        } else if parts.first() == Some(&"ok") && parts.len() <= 2 && !f.in_game {
            // Direct GameServer login compatibility
            let mut role = f.account.clone();
            if let Some(c) = role.get_mut(0..1) {
                c.make_ascii_uppercase();
            }
            f.notice = Some(Notice::busy(format!("Đang vào trò chơi với nhân vật {role}...")));
            let _ = net.tx.send(format!("enter {role}"));
        } else if parts.first() == Some(&"ok") && parts.len() >= 5 {
            let n = |i: usize| parts[i].parse::<i32>().unwrap_or(0);
            f.handoff_in_flight = false;
            f.reauth_after_handoff_fail = false;
            f.role = parts[1].to_string();
            f.spawn = Some((n(2), n(3), n(4)));
            f.phase = char_ui::LoginPhase::InGame;
            f.in_game = true;
            char_ui.busy = false;
            let _ = net.tx.send("stats".into());
            let _ = net.tx.send("skills".into());
            let _ = net.tx.send("inv".into());
            let _ = net.tx.send("quests".into());
        } else if f.in_game {
            let hint = match msg.as_str() {
                "fail cannot_upgrade_basic" => "Đánh thường không thể cộng điểm nâng cấp!",
                "fail is_exp_skill" => "Kỹ năng này phải luyện độ thông thạo bằng cách sử dụng, không thể cộng điểm trực tiếp!",
                "fail not_learned" => "Chưa học võ công này, đạt cấp 10 hãy tìm đệ tử môn phái để nhập phái học!",
                "fail req_level" => "Cấp độ nhân vật chưa đủ để sử dụng hoặc nâng cấp!",
                "fail req_sex" => "Giới tính nhân vật không phù hợp để mặc trang bị này!",
                "fail wrong_slot" => "Loại trang bị không khớp với ô đã chọn!",
                "fail is_medicine" => "Dược phẩm không thể mặc lên ô trang bị!",
                "fail not_equip" => "Vật phẩm này không thể trang bị!",
                "fail not_consumable" => "Vật phẩm này không thể sử dụng trực tiếp!",
                "fail box_full" => "Rương chứa đồ không đủ chỗ trống!",
                "fail no_skill_point" => "Không đủ điểm kỹ năng!",
                "fail max_level" => "Kỹ năng này đã đạt cấp tối đa!",
                "fail no_mana" => "Không đủ nội lực!",
                "fail too_far" => "Khoảng cách quá xa, hãy tiến lại gần hơn!",
                "fail safe_zone" => "Khu vực an toàn trong thành không thể chiến đấu!",
                "fail skill_not_learned" => "Chưa học võ công này!",
                // The server says why in a message of its own.
                "fail no_team" | "fail no_faction" | "fail channel_closed" | "fail no_space" | "fail bag_no_space"
                | "fail box_no_space" => "",
                "fail enchase_script" | "fail enchase_changed" => "",
                "fail trade_locked" | "fail offer_full" | "fail quest_item" | "fail not_locked" => "",
                "fail trade_too_far" => "Khoảng cách quá xa, hãy tiến lại gần hơn!",
                "fail not_enough_cash" => "Không đủ ngân lượng!",
                m if m.starts_with("fail trade_pending ") => "Đã gửi lời mời giao dịch, hãy chờ trả lời!",
                m if m.starts_with("fail trade_busy ") => "Bạn đang có giao dịch khác!",
                m if m.starts_with("fail target_busy ") => "Đối phương đang có giao dịch khác!",
                "fail wrong_weapon" | "fail horse_limit" | "fail no_horse" | "fail aura_skill" => "",
                "fail not_attack_skill" => "Khinh công không dùng để tấn công — hãy nhấn Chuột phải hoặc Space để nhảy!",
                "fail bag_full" => "Hành trang đã đầy (30/30), hãy vứt bớt vật phẩm!",
                "fail no_drop" => "Vật phẩm trên đất không còn tồn tại!",
                "fail player_dead" => "Bạn đang trọng thương — hãy bấm Về thành dưỡng sức!",
                "fail role_locked" => "Nhân vật đang đăng nhập ở máy chủ khác hoặc chưa lưu xong!",
                "fail role_taken" => "Tên nhân vật đã thuộc tài khoản khác!",
                "fail role_limit" => "Tài khoản đã đạt tối đa 3 nhân vật!",
                _ => msg.as_str(),
            };
            if !hint.is_empty() {
                chat.push_sys(hint);
            }
        } else {
            f.incoming_roles.clear();
            f.auto_enter = false;
            let err_vi = match msg.as_str() {
                "fail password" => "Sai mật khẩu!".to_string(),
                "fail invalid_account" => "Tên tài khoản không hợp lệ!".to_string(),
                "fail invalid_role" => "Tên nhân vật không hợp lệ (1-20 ký tự, không khoảng trắng)!".to_string(),
                "fail invalid_series" => "Ngũ hành không hợp lệ!".to_string(),
                "fail invalid_sex" => "Giới tính không hợp lệ!".to_string(),
                "fail role_locked" => "Nhân vật đang đăng nhập ở máy chủ khác hoặc chưa mở khóa!".to_string(),
                "fail role_taken" => "Tên nhân vật đã thuộc tài khoản khác!".to_string(),
                "fail role_exists" => "Tên nhân vật đã tồn tại!".to_string(),
                "fail role_limit" => "Tài khoản đã đạt tối đa 3 nhân vật!".to_string(),
                "fail not_found" => "Không tìm thấy nhân vật!".to_string(),
                "fail no_gameserver" => "Chưa có GameServer nào kết nối với Bishop!".to_string(),
                "fail gs_full" => "Tất cả GameServer đã đầy!".to_string(),
                "fail gs_timeout" | "fail gs_disconnected" => "GameServer không phản hồi, vui lòng thử lại!".to_string(),
                "fail invalid_token" => "Vé đăng nhập không hợp lệ hoặc đã hết hạn!".to_string(),
                "fail goddess_offline" => "Dịch vụ lưu nhân vật (Goddess) đang ngoại tuyến!".to_string(),
                _ => vi::login_status(&msg),
            };
            char_ui.busy = false;
            if f.handoff_in_flight {
                // The gateway session ended with the handoff; open it again behind the notice.
                f.handoff_in_flight = false;
                f.reauth_after_handoff_fail = true;
                f.phase = char_ui::LoginPhase::CharSelect;
                f.notice = Some(Notice::back(err_vi, f.phase));
                skip_pending_replies(&mut f, &net);
                let _ = net.tx.send(format!("::connect {}", f.bishop_addr));
                let _ = net.tx.send(format!("login {} {}", f.account, f.password));
            } else if matches!(f.phase, char_ui::LoginPhase::NativePlace | char_ui::LoginPhase::CharCreate) {
                char_ui.set_status(err_vi, true);
            } else {
                f.notice = Some(Notice::back(err_vi, pregame_ui::screen_after_error(f.phase, &msg)));
            }
        }
    }
}

/// Start streaming the spawn map.
fn enter_game(
    mut commands: Commands,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    win: Query<&Window>,
    files: Res<Files>,
    mut view: ResMut<world::MapView>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<audio::Audio>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut wm: ResMut<jx_features::WorldMapState>,
    _potions: Res<hud_ui::PotionCatalog>,
    (all_entities, mut pregame): (Query<Entity>, ResMut<PreGameEntities>),
) {
    if !f.in_game || f.started {
        return;
    }
    f.started = true;
    pregame.0 = all_entities.iter().collect();
    sync.since_report = 10.0;
    sync.since_move = 0.25;
    let Some((wid, x, y)) = f.spawn else { return };
    audio.play_ui(audio::UiSound::WndOpenClose);
    audio.play_map_music(wid);
    let cam_x = x as f32;
    let cam_y = -(y as f32) / 2.0;
    if let Ok(mut t) = cam.single_mut() {
        t.translation = Vec3::new(cam_x, cam_y, 0.0);
    }
    view.dir = world::map_dir(&files, wid);
    if view.dir.is_none() {
        warn!("no map directory for world {wid}");
    }
    let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
    world::prime_viewport(&mut commands, &files, &mut images, &mut view, cam_x, cam_y, win_w, win_h);
    ui_state.map_name = view
        .dir
        .as_ref()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    ui_state.player_coords = (x, y);
    let open_panels = std::env::var_os("JX_OPEN_PANELS").is_some();
    let open_inv = std::env::var_os("JX_OPEN_INV").is_some();
    let show_tip = std::env::var_os("JX_SHOW_TIP").is_some();
    hud_ui::spawn_in_game_ui(
        &mut commands,
        &files,
        &mut images,
        &f.role,
        open_panels,
        &mut ui_state,
    );
    if open_inv {
        ui_state.status_open = true;
        ui_state.inventory_open = true;
    } else if show_tip {
        ui_state.inventory_open = true;
    }
    inv_ui::spawn_inventory_panel(&mut commands, &files, &mut images, open_inv || show_tip);
    store_box_ui::spawn_store_box(&mut commands, &files, &mut images);
    enchase_ui::spawn_enchase_ui(&mut commands, &files, &mut images);
    trade_ui::spawn_trade_ui(&mut commands, &files, &mut images);
    ktc_ui::spawn_ktc_ui(&mut commands, &files, &mut images);
    item_hover::spawn_item_hover(&mut commands);
    minimap::spawn_minimap_ui(&mut commands, &files, &mut images);
    dialog_ui::spawn_dialog_ui(&mut commands, &files, &mut images);
    quest_ui::spawn_quest_panel(&mut commands, &files, &mut images);
    rank_ui::spawn_rank_ui(&mut commands, &files, &mut images);
    jx_features::spawn_world_map_ui(&mut commands, &files, &mut images, &mut wm);
    jx_features::spawn_shop_ui(&mut commands, &files, &mut images);
    chat_ui::spawn_chat_ui(&mut commands, &files, &mut images);
    esc_menu::spawn_esc_menu(&mut commands, &files, &mut images);
    team_ui::spawn_team_ui(&mut commands);
    team_ui::spawn_team_panel(&mut commands, &files, &mut images);
    nearby_ui::spawn(&mut commands, &files, &mut images);
    team_ui::spawn_team_hp(&mut commands);
    wm.current_world = wid;
    commands.spawn((
        Sprite::from_color(Color::srgba(0.98, 0.80, 0.25, 0.45), Vec2::new(42.0, 22.0)),
        Transform::from_xyz(x as f32, -(y as f32) / 2.0 - 6.0, world::depth(y as f32 / 2.0) - 0.0002),
        Visibility::Hidden,
        jx_features::HorseAura,
    ));
    commands
        .spawn((
            Transform::from_xyz(x as f32, -(y as f32) / 2.0, world::depth(y as f32 / 2.0) + 0.0001),
            Visibility::Visible,
            Player {
                pos: Vec2::new(x as f32, y as f32),
                target: std::env::var_os("JX_MOVE_TEST").map(|_| Vec2::new(x as f32 + 320.0, y as f32 + 240.0)),
                path: VecDeque::new(),
                path_goal: None,
                path_retries: 0,
                hold_replan_cd: 0.0,
                last_click_cell: None,
                jump: None,
                jump_cd: 0.0,
                dir: 0,
                moving: false,
                running: true,
                sitting: false,
                anim_t: 0.0,
                prev_action: None,
                attack_target: None,
                pvp_target: None,
                attack_skill: 53,
                attack_once: false,
                last_attack_skill: 53,
                talk_target: None,
                pickup_target: None,
                obj_target: None,
                attack_cd: 0.0,
                skill_cds: HashMap::new(),
                attack_anim_t: 0.0,
                attack_anim_dur: 1.0,
                attack_anim_init: false,
                attack_anim_action: None,
                attack_swing_seq: 0,
                melee_combo_left: 0,
                melee_combo_timer: 0.0,
                melee_combo_interval: 0.2,
                hurt_flash_t: 0.0,
                stealth_t: 0.0,
                pending_oneshot_sfx: None,
                hovered_npc: None,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::default(),
                Visibility::Hidden,
                PlayerShadow,
            ));
            for part_id in PLAYER_PARTS {
                parent.spawn((
                    Sprite::default(),
                    bevy::sprite::Anchor::TOP_LEFT,
                    Transform::default(),
                    Visibility::Hidden,
                    PlayerPart(part_id),
                ));
            }
            parent.spawn((
                Sprite::from_color(LIFE_EMPTY_COLOR, Vec2::new(SHOW_LIFE_WIDTH, SHOW_LIFE_HEIGHT)),
                bevy::sprite::Anchor::CENTER,
                Transform::from_xyz(0.0, 71.0, 148.0),
                PlayerHpBg,
            ));
            parent.spawn((
                Sprite::from_color(Color::srgb(0.0, 1.0, 0.0), Vec2::new(SHOW_LIFE_WIDTH, SHOW_LIFE_HEIGHT)),
                bevy::sprite::Anchor::CENTER_LEFT,
                Transform::from_xyz(-SHOW_LIFE_WIDTH * 0.5, 71.0, 149.0),
                PlayerHpFill { max_w: SHOW_LIFE_WIDTH },
            ));
            parent.spawn((
                WorldText::new(f.role.clone(), 12, hud_ui::camp_name_color(0)),
                bevy::sprite::Anchor::CENTER,
                Transform::from_xyz(0.0, 82.0, 150.0),
                PlayerNameTag,
            ));
        });
}

#[derive(bevy::ecs::system::SystemParam)]
struct WarpQueries<'w, 's> {
    win: Query<'w, 's, &'static Window>,
    npcs_q: Query<'w, 's, Entity, (With<NpcMark>, Without<GroundDropRoot>, Without<MapObjRoot>)>,
    drops_q: Query<'w, 's, Entity, (With<GroundDropRoot>, Without<NpcMark>, Without<MapObjRoot>)>,
    objs_q: Query<'w, 's, Entity, (With<MapObjRoot>, Without<NpcMark>, Without<GroundDropRoot>)>,
    player: Query<'w, 's, (&'static mut Player, &'static mut Transform), (Without<Camera2d>, Without<NpcMark>, Without<GroundDropRoot>, Without<MapObjRoot>)>,
    cam: Query<'w, 's, &'static mut Transform, (With<Camera2d>, Without<Player>, Without<NpcMark>, Without<GroundDropRoot>, Without<MapObjRoot>)>,
}

fn handle_warp(
    mut commands: Commands,
    net: Res<Net>,
    mut sync: ResMut<Sync>,
    mut f: ResMut<Form>,
    files: Res<Files>,
    mut view: ResMut<world::MapView>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<audio::Audio>,
    mut registry: ResMut<NpcRegistry>,
    mut loot: ResMut<GroundLoot>,
    mut map_objs: ResMut<MapObjs>,
    mut minimap_state: ResMut<minimap::MinimapState>,
    mut q: WarpQueries,
) {
    let Some((wid, x, y)) = sync.pending_warp.take() else { return };
    if !f.in_game {
        return;
    }
    let world_changed = f.spawn.map(|s| s.0) != Some(wid);
    f.spawn = Some((wid, x, y));
    let new_pos = Vec2::new(x as f32, y as f32);
    let cam_x = x as f32;
    let cam_y = -(y as f32) / 2.0;
    if let Ok((mut p, mut pt)) = q.player.single_mut() {
        let prev_pos = p.pos;
        let old_goal = p.path_goal;
        p.pos = new_pos;
        p.target = None;
        p.path.clear();
        p.path_goal = None;
        p.last_click_cell = None;
        p.jump = None;
        p.attack_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.moving = false;
        p.sitting = false;
        if !world_changed && (new_pos - prev_pos).length() <= 512.0 {
            if let Some(goal) = old_goal {
                minimap_state.pending_move_target = Some(goal);
            }
        }
        pt.translation = Vec3::new(cam_x, cam_y, world::depth(-cam_y) + 0.0001);
    }
    if let Ok(mut ct) = q.cam.single_mut() {
        ct.translation.x = cam_x;
        ct.translation.y = cam_y;
    }
    if world_changed {
        for e in &q.npcs_q {
            commands.entity(e).despawn();
        }
        registry.active.clear();
        for e in &q.drops_q {
            commands.entity(e).despawn();
        }
        loot.active.clear();
        loot.positions.clear();
        loot.hovered_drop = None;
        loot.fresh = None;
        loot.incoming.clear();
        for e in &q.objs_q {
            commands.entity(e).despawn();
        }
        map_objs.active.clear();
        map_objs.positions.clear();
        map_objs.cursors.clear();
        map_objs.hovered_obj = None;
        map_objs.fresh = None;
        map_objs.incoming.clear();
        view.reset_for_warp(&mut commands);
        view.dir = world::map_dir(&files, wid);
        let (win_w, win_h) = q.win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
        world::prime_viewport(&mut commands, &files, &mut images, &mut view, cam_x, cam_y, win_w, win_h);
        audio.play_map_music(wid);
        let _ = net.tx.send("quests".into());
    }
    sync.last_npcs_rx = 0;
    sync.since_report = 10.0;
}

fn send_actions(
    time: Res<Time>,
    f: Res<Form>,
    mut stats: ResMut<hud_ui::PlayerStats>,
    catalog: Res<hud_ui::SkillCatalog>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut chat: ResMut<chat_ui::ChatState>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut inv: ResMut<inv_ui::InventoryState>,
    mut dialog: ResMut<dialog_ui::DialogState>,
    net: Res<Net>,
    mut synced_aura: Local<Option<u16>>,
) {
    if !f.in_game {
        *synced_aura = None;
        ui_state.auto_buff = false;
        ui_state.auto_buff_timer = 0.0;
        return;
    }
    if std::mem::take(&mut actions.toggle_auto_buff) {
        ui_state.auto_buff = !ui_state.auto_buff;
        ui_state.auto_buff_timer = 0.0;
        if ui_state.auto_buff {
            chat.push_sys("Auto buff bật.");
        } else {
            chat.push_sys("Auto buff tắt.");
        }
    }
    if stats.hp <= 0 {
        *synced_aura = None;
        ui_state.auto_buff = false;
    } else {
        if ui_state.auto_buff {
            ui_state.auto_buff_timer -= time.delta_secs();
            if ui_state.auto_buff_timer <= 0.0 {
                ui_state.auto_buff_timer = 0.19;
                let mut auras: Vec<u16> = stats
                    .skills
                    .iter()
                    .filter(|s| s.level >= 1 && catalog.0.get(&s.id).is_some_and(|m| m.is_aura))
                    .map(|s| s.id)
                    .collect();
                auras.sort_unstable();
                auras.dedup();
                if !auras.is_empty() {
                    let next_idx = stats
                        .right_skill
                        .and_then(|cur| auras.iter().position(|&id| id == cur))
                        .map(|i| (i + 1) % auras.len())
                        .unwrap_or(0);
                    stats.right_skill = Some(auras[next_idx]);
                }
            }
        }
        let want_aura = stats.right_skill.filter(|sid| {
            catalog.0.get(sid).is_some_and(|m| m.is_aura)
                && stats.skills.iter().any(|s| s.id == *sid && s.level >= 1)
        });
        if want_aura != *synced_aura {
            *synced_aura = want_aura;
            let _ = net.tx.send(format!("aura {}", want_aura.unwrap_or(0)));
        }
    }
    if let Some(stat) = actions.add_stat.take() {
        let _ = net.tx.send(format!("addstat {stat} 1"));
    }
    if let Some(sid) = actions.add_skill.take() {
        let _ = net.tx.send(format!("addskill {sid}"));
    }
    if std::mem::take(&mut actions.toggle_pk) {
        let _ = net.tx.send("pk".to_string());
    }
    if let Some(m) = actions.set_pk_mode.take() {
        let _ = net.tx.send(format!("pk {m}"));
    }
    if let Some(amt) = actions.add_exp.take() {
        let _ = net.tx.send(format!("addexp {amt}"));
    }
    if let Some((uid, slot)) = inv.pending_equip.take() {
        match slot {
            Some(s) => {
                let _ = net.tx.send(format!("equip {uid} {s}"));
            }
            None => {
                let _ = net.tx.send(format!("equip {uid}"));
            }
        }
    }
    if let Some((uid, slot)) = inv.pending_box_equip.take() {
        match slot {
            Some(s) => {
                let _ = net.tx.send(format!("box_equip {uid} {s}"));
            }
            None => {
                let _ = net.tx.send(format!("box_equip {uid}"));
            }
        }
    }
    if let Some((slot, place)) = inv.pending_unequip.take() {
        let place = place.map(|(tab, gx, gy)| format!(" {tab} {gx} {gy}")).unwrap_or_default();
        let _ = net.tx.send(format!("unequip {slot}{place}"));
    }
    if let Some(uid) = inv.pending_drop.take() {
        let _ = net.tx.send(format!("dropitem {uid}"));
    }
    if let Some(uid) = inv.pending_sell.take() {
        let _ = net.tx.send(format!("sell {uid}"));
    }
    if let Some(uid) = inv.pending_repair.take() {
        let _ = net.tx.send(format!("repair {uid}"));
    }
    if let Some(uid) = inv.pending_use_item.take() {
        let _ = net.tx.send(format!("useitem {uid}"));
    }
    if let Some((uid, tab, gx, gy)) = inv.pending_bag_move.take() {
        let _ = net.tx.send(format!("bag_move {uid} {tab} {gx} {gy}"));
    }
    if let Some((uid, pos)) = inv.pending_box_put.take() {
        match pos {
            Some((tab, gx, gy)) => {
                let _ = net.tx.send(format!("box_put {uid} {tab} {gx} {gy}"));
            }
            None => {
                let _ = net.tx.send(format!("box_put {uid}"));
            }
        }
    }
    if let Some((uid, pos)) = inv.pending_box_take.take() {
        match pos {
            Some((tab, gx, gy)) => {
                let _ = net.tx.send(format!("box_take {uid} {tab} {gx} {gy}"));
            }
            None => {
                let _ = net.tx.send(format!("box_take {uid}"));
            }
        }
    }
    if let Some((slot, genre, detail, particular, level)) = inv.pending_bind_potion.take() {
        let _ = net.tx.send(format!("bindpotion {slot} {detail} {level} {genre} {particular}"));
    }
    if let Some((src, dst)) = inv.pending_swap_qpot.take() {
        let _ = net.tx.send(format!("swapqpot {src} {dst}"));
    }
    if let Some(slot) = inv.pending_clear_qpot.take() {
        let _ = net.tx.send(format!("clearqpot {slot}"));
    }
    if let Some(idx) = dialog.pending_choose.take() {
        if let Some(uids) = dialog.give_item_uids.take() {
            if let Some(&uid) = uids.get(idx) {
                let _ = net.tx.send(format!("dlg_give {uid}"));
            } else {
                let _ = net.tx.send("dlg_give_cancel".into());
            }
        } else {
            let _ = net.tx.send(format!("choose {idx}"));
        }
    }
    if std::mem::take(&mut dialog.pending_close) {
        if dialog.give_item_uids.take().is_some() {
            let _ = net.tx.send("dlg_give_cancel".into());
        } else {
            let _ = net.tx.send("dialog_close".into());
        }
    }
    if std::mem::take(&mut dialog.pending_revive) {
        let _ = net.tx.send("revive".into());
    }
}

fn audio_hotkeys(
    f: Res<Form>,
    hotkeys: hotkeys::Hotkeys,
    minimap: Res<minimap::MinimapState>,
    chat: Res<chat_ui::ChatState>,
    p0: Res<p0_ui::P0State>,
    mut audio: ResMut<audio::Audio>,
) {
    if !f.in_game {
        return;
    }
    let allow_keys = !chat.typing && !minimap.blocks_keyboard() && !p0.blocks_keyboard();
    if allow_keys && hotkeys.pressed(hotkeys::HotkeyAction::ToggleMute) {
        audio.toggle_mute();
    }
    if allow_keys && (hotkeys.keys.just_pressed(KeyCode::Minus) || hotkeys.keys.just_pressed(KeyCode::NumpadSubtract)) {
        audio.adjust_volume(-0.1);
    }
    if allow_keys && (hotkeys.keys.just_pressed(KeyCode::Equal) || hotkeys.keys.just_pressed(KeyCode::NumpadAdd)) {
        audio.adjust_volume(0.1);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct NavParams<'w, 's> {
    minimap_state: ResMut<'w, minimap::MinimapState>,
    path_grid: ResMut<'w, pathfind::PathGrid>,
    dialog: Res<'w, dialog_ui::DialogState>,
    loot: ResMut<'w, GroundLoot>,
    map_objs: ResMut<'w, MapObjs>,
    chat: ResMut<'w, chat_ui::ChatState>,
    p0: Res<'w, p0_ui::P0State>,
    shop: Res<'w, jx_features::ShopState>,
    catalog: Res<'w, hud_ui::SkillCatalog>,
    inv: Res<'w, inv_ui::InventoryState>,
    windows: Res<'w, window_drag::MovedWindows>,
    remote: Res<'w, RemotePlayers>,
    team: ResMut<'w, team_ui::TeamState>,
    cursor: ResMut<'w, cursor::GameCursor>,
    files: Res<'w, Files>,
    skill_tip_cache: Local<'s, skill_tooltip::SkillLevelCache>,
}

fn resolve_hud_coord_target(
    hx: i32,
    hy: i32,
    path_grid: &pathfind::PathGrid,
    view: &world::MapView,
) -> Vec2 {
    let center = Vec2::new(hx as f32 * 256.0 + 128.0, hy as f32 * 512.0 + 256.0);
    let min_gx = (hx * 256).div_euclid(32);
    let max_gx = (hx * 256 + 255).div_euclid(32);
    let min_gy = (hy * 512).div_euclid(32);
    let max_gy = (hy * 512 + 511).div_euclid(32);
    let mut best: Option<(f32, Vec2)> = None;
    for gx in min_gx..=max_gx {
        for gy in min_gy..=max_gy {
            if !path_grid.map.is_walkable_cell(gx, gy, Some(&view.obstacles)) {
                continue;
            }
            let pt = path_grid.map.cell_anchor((gx, gy), Some(&view.obstacles));
            if (pt.x.floor() as i32).div_euclid(256) != hx
                || (pt.y.floor() as i32).div_euclid(512) != hy
            {
                continue;
            }
            let dist2 = pt.distance_squared(center);
            if best.is_none_or(|(bd, _)| dist2 < bd) {
                best = Some((dist2, pt));
            }
        }
    }
    best.map(|(_, pt)| pt).unwrap_or(center)
}

fn apply_path_result(
    p: &mut Player,
    pts: Option<Vec<Vec2>>,
    chat: &mut chat_ui::ChatState,
    notify_on_fail: bool,
) -> bool {
    if let Some(pts) = pts {
        p.path = VecDeque::from(pts);
        p.path_goal = p.path.back().copied();
        p.target = p.path.pop_front();
        true
    } else {
        p.path.clear();
        p.path_goal = None;
        p.target = None;
        if notify_on_fail {
            chat.push_sys("Không tìm thấy đường đi tới vị trí này.");
        }
        false
    }
}

fn plan_path_to(
    p: &mut Player,
    goal: Vec2,
    path_grid: &pathfind::PathGrid,
    view: &world::MapView,
    chat: &mut chat_ui::ChatState,
    notify_on_fail: bool,
) -> bool {
    let dist = p.pos.distance(goal);
    let (budget, weight) = if dist > pathfind::LONG_PATH_DIST {
        (pathfind::LONG_PATH_BUDGET, pathfind::LONG_PATH_H_WEIGHT_X10)
    } else {
        (pathfind::SHORT_PATH_BUDGET, 10)
    };
    let pts = path_grid
        .map
        .find_path_with_options(p.pos, goal, Some(&view.obstacles), budget, weight, notify_on_fail);
    apply_path_result(p, pts, chat, notify_on_fail)
}

fn step_along_target(p: &mut Player, cur_speed: i32, dt: f32) -> Vec2 {
    let Some(t) = p.target else {
        return Vec2::ZERO;
    };
    let to_scene = t - p.pos;
    let max_step = cur_speed as f32 * hud_ui::GAME_FPS * dt;
    if to_scene.length() <= max_step {
        p.target = p.path.pop_front();
        if p.target.is_none() {
            p.path_goal = None;
        }
        to_scene
    } else {
        hud_ui::scene_step(to_scene, cur_speed, dt)
    }
}

fn scene_dir_from_dir8(dir8: usize) -> Vec2 {
    let angle = (dir8 % 8) as f32 * std::f32::consts::FRAC_PI_4;
    Vec2::new(-angle.sin(), angle.cos() * 2.0).normalize_or_zero()
}

/// Whether a held left-mouse walk that started on open ground should keep steering the player
/// even if the cursor passes over non-modal HUD windows or the chat box.
#[allow(clippy::too_many_arguments)]
fn can_continue_hold_walk(
    hold_walking: bool,
    mouse_armed: bool,
    left_pressed: bool,
    has_modal: bool,
    dialog_or_dead: bool,
    dragging_ui: bool,
    holding_item: bool,
    jumping: bool,
) -> bool {
    hold_walking
        && mouse_armed
        && left_pressed
        && !has_modal
        && !dialog_or_dead
        && !dragging_ui
        && !holding_item
        && !jumping
}

/// Hold or click left mouse to walk (pathfinding around obstacles) or interact with NPCs/monsters; Right-click/Space leaps with Khinh Công; `R` toggles run/walk; `1/2/3` selects skills.
fn walk(
    hotkeys: hotkeys::Hotkeys,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    time: Res<Time>,
    mut f: ResMut<Form>,
    mut sync: ResMut<Sync>,
    ui_pointer: Res<crate::ui_manager::UiPointerState>,
    mut player: Query<
        (&mut Player, &mut Transform),
        (Without<Camera2d>, Without<NpcMark>),
    >,
    mut cam: Query<
        &mut Transform,
        (With<Camera2d>, Without<Player>, Without<NpcMark>),
    >,
    view: Res<world::MapView>,
    mut stats: ResMut<hud_ui::PlayerStats>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut nav: NavParams,
    npcs_q: Query<&NpcMark, (Without<Player>, Without<Camera2d>)>,
    net: Res<Net>,
) {
    nav.cursor.mode = cursor::CursorMode::Normal;
    if !f.in_game || nav.chat.typing {
        f.hold_walking = false;
        return;
    }
    let keys = &hotkeys.keys;
    if ui_pointer.pointer_over_ui && mouse.just_pressed(MouseButton::Left) {
        f.mouse_armed = false;
        f.hold_walking = false;
    } else if !f.mouse_armed && !mouse.pressed(MouseButton::Left) {
        f.mouse_armed = true;
    }
    if !mouse.pressed(MouseButton::Left) {
        f.hold_walking = false;
    }

    let (Ok((mut p, mut pt)), Ok(mut ct)) = (player.single_mut(), cam.single_mut()) else { return };
    let dt = time.delta_secs().min(0.05);
    p.hold_replan_cd = (p.hold_replan_cd - dt).max(0.0);
    p.jump_cd = (p.jump_cd - dt).max(0.0);

    if nav.dialog.dead || stats.hp <= 0 || nav.p0.box_open || nav.shop.open || nav.dialog.open {
        f.hold_walking = false;
        p.moving = false;
        p.sitting = false;
        p.target = None;
        p.path.clear();
        p.path_goal = None;
        p.last_click_cell = None;
        p.jump = None;
        p.attack_target = None;
        p.pvp_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.attack_anim_t = 0.0;
        p.attack_anim_init = false;
        p.attack_anim_action = None;
        p.melee_combo_left = 0;
        p.hovered_npc = None;
        nav.loot.hovered_drop = None;
        p.anim_t += dt;
        // The server refuses every other position while a window is open.
        if let Some(Snap { pos, .. }) = sync.snap.take() {
            p.pos = pos;
            pt.translation = Vec3::new(pos.x, -pos.y / 2.0, world::depth(pos.y / 2.0) + 0.0001);
            ct.translation.x = pos.x;
            ct.translation.y = -pos.y / 2.0;
        }
        return;
    }

    let allow_keys = !nav.minimap_state.blocks_keyboard() && !nav.p0.blocks_keyboard();

    if (allow_keys && hotkeys.pressed(hotkeys::HotkeyAction::ToggleRun)) || std::mem::take(&mut actions.toggle_run) {
        if p.running {
            p.running = false;
        } else if stats.fight_state == 0 || (stats.sp > 0 && stats.sp_smooth >= 1.0) {
            p.running = true;
        }
    }
    if stats.fight_state != 0 && (stats.sp <= 0 || stats.sp_smooth <= 0.0) {
        p.running = false;
    }

    if std::mem::take(&mut sync.force_stand) && p.sitting {
        p.sitting = false;
        p.anim_t = 0.0;
    }

    if !nav.dialog.open
        && p.jump.is_none()
        && ((allow_keys && hotkeys.pressed(hotkeys::HotkeyAction::ToggleSit)) || std::mem::take(&mut actions.toggle_sit))
    {
        if p.sitting {
            p.sitting = false;
            p.anim_t = 0.0;
        } else if p.attack_anim_t <= 0.0 {
            p.sitting = true;
            p.moving = false;
            p.target = None;
            p.path.clear();
            p.path_goal = None;
            p.last_click_cell = None;
            p.attack_target = None;
            p.talk_target = None;
            p.pickup_target = None;
            p.anim_t = 0.0;
        }
    }

    if let Some(land) = sync.pending_jump_land.take() {
        if let Some(ref mut jm) = p.jump {
            jm.end = land;
        } else {
            p.pos = land;
        }
    }

    if let Some(Snap { pos: s, obstacle }) = sync.snap.take() {
        let rejected = p.pos;
        p.pos = s;
        p.jump = None;
        p.attack_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.last_click_cell = None;
        if let Some(goal) = p.path_goal {
            let rc = pathfind::scene_to_cell(rejected);
            if p.path_retries < 2 {
                p.path_retries += 1;
                if obstacle && rc != pathfind::scene_to_cell(s) && (rejected - s).length() < 400.0 {
                    nav.path_grid.map.blocked_overrides.insert(rc);
                }
                plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
            } else {
                p.target = None;
                p.path.clear();
                p.path_goal = None;
            }
        } else {
            p.target = None;
            p.path.clear();
            p.path_goal = None;
        }
    }

    if let Some((notify, pts)) = nav.path_grid.poll_path_task() {
        apply_path_result(&mut p, pts, &mut nav.chat, notify);
    }

    if let Some((hx, hy)) = nav.minimap_state.pending_move_coord.take() {
        let mt = resolve_hud_coord_target(hx, hy, &nav.path_grid, &view);
        nav.minimap_state.pending_move_target = Some(mt);
    }

    if let Some(mt) = nav.minimap_state.pending_move_target.take() {
        p.sitting = false;
        p.attack_target = None;
        p.talk_target = None;
        p.pickup_target = None;
        p.obj_target = None;
        p.last_click_cell = None;
        p.path_retries = 0;
        if p.pos.distance(mt) > pathfind::LONG_PATH_DIST {
            nav.path_grid
                .spawn_long_path(p.pos, mt, view.obstacles.clone(), true);
        } else {
            nav.path_grid.cancel_path_task();
            plan_path_to(&mut p, mt, &nav.path_grid, &view, &mut nav.chat, true);
        }
    }

    let cursor_screen = win
        .iter()
        .next()
        .and_then(|w| w.cursor_position().map(|c| {
            let sx = ct.translation.x + c.x - w.width() / 2.0;
            let sy = -(ct.translation.y) + c.y - w.height() / 2.0;
            Vec2::new(sx, sy)
        }));

    p.hovered_npc = if ui_pointer.pointer_over_ui {
        None
    } else {
        cursor_screen.and_then(|sc| {
            let mut best: Option<(u32, i32, f32)> = None;
            for n in &npcs_q {
                if n.action == NpcAction::Dead {
                    continue;
                }
                let nx = n.render_pos.x;
                let nsy = n.render_pos.y * 0.5;
                let ny = n.render_pos.y as i32;
                let dx = (sc.x - nx).abs();
                let dy = sc.y - nsy;
                if dx <= 40.0 && (-86.0..=20.0).contains(&dy) {
                    let dist2 = dx * dx + (dy + 28.0) * (dy + 28.0);
                    let replace = match best {
                        None => true,
                        Some((_, by, bdist)) => ny > by || (ny == by && dist2 < bdist),
                    };
                    if replace {
                        best = Some((n.id, ny, dist2));
                    }
                }
            }
            best.map(|(id, _, _)| id)
        })
    };

    let hovered_remote: Option<(u32, Vec2)> = if ui_pointer.pointer_over_ui || p.hovered_npc.is_some() {
        None
    } else {
        cursor_screen.and_then(|sc| {
            let mut best: Option<(u32, Vec2, i32, f32)> = None;
            for (&mid, &pos) in &nav.remote.positions {
                let dx = (sc.x - pos.x).abs();
                let dy = sc.y - pos.y * 0.5;
                if dx <= 42.0 && (-88.0..=22.0).contains(&dy) {
                    let dist2 = dx * dx + (dy + 30.0) * (dy + 30.0);
                    let ykey = pos.y as i32;
                    let replace = match best {
                        None => true,
                        Some((_, _, by, bd)) => ykey > by || (ykey == by && dist2 < bd),
                    };
                    if replace { best = Some((mid, pos, ykey, dist2)); }
                }
            }
            best.map(|(id, pos, _, _)| (id, pos))
        })
    };

    nav.map_objs.hovered_obj = if ui_pointer.pointer_over_ui || p.hovered_npc.is_some() {
        None
    } else {
        cursor_screen.and_then(|sc| {
            let mut best: Option<(u32, i32, f32)> = None;
            for (&id, &pos) in &nav.map_objs.positions {
                let oy = pos.y as i32;
                let dx = (sc.x - pos.x).abs();
                let dy = sc.y - pos.y * 0.5;
                if dx <= 44.0 && (-92.0..=24.0).contains(&dy) {
                    let dist2 = dx * dx + (dy + 24.0) * (dy + 24.0);
                    let replace = match best {
                        None => true,
                        Some((_, by, bdist)) => oy > by || (oy == by && dist2 < bdist),
                    };
                    if replace {
                        best = Some((id, oy, dist2));
                    }
                }
            }
            best.map(|(id, _, _)| id)
        })
    };

    nav.loot.hovered_drop =
        if ui_pointer.pointer_over_ui || p.hovered_npc.is_some() || nav.map_objs.hovered_obj.is_some() {
            None
        } else {
        cursor_screen.and_then(|sc| {
            let mut best: Option<(u32, f32)> = None;
            for (&id, &pos) in &nav.loot.positions {
                let dx = (sc.x - pos.x).abs();
                let dy = sc.y - pos.y * 0.5;
                if dx <= 28.0 && (-34.0..=18.0).contains(&dy) {
                    let dist2 = dx * dx + (dy + 8.0) * (dy + 8.0);
                    if best.is_none_or(|(_, bdist)| dist2 < bdist) {
                        best = Some((id, dist2));
                    }
                }
            }
            best.map(|(id, _)| id)
        })
    };

    if let Some(nid) = p.hovered_npc {
        nav.cursor.mode = match npcs_q.iter().find(|npc| npc.id == nid).map(|npc| npc.kind) {
            Some(0) => cursor::CursorMode::Attack,
            Some(3) => cursor::CursorMode::Talk,
            _ => cursor::CursorMode::Normal,
        };
    } else if let Some(id) = nav.map_objs.hovered_obj {
        nav.cursor.mode = nav.map_objs.cursors.get(&id).copied().unwrap_or_default();
    } else if nav.loot.hovered_drop.is_some() {
        nav.cursor.mode = cursor::CursorMode::PickUp;
    }

    if !nav.dialog.open && p.jump.is_none() {
        // With an item on the mouse the right button only lets go of it.
        let right_click = !ui_pointer.pointer_over_ui
            && nav.inv.held.is_none()
            && mouse.just_pressed(MouseButton::Right);
        // Ctrl+right-click on another player opens the player menu instead of casting.
        let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
        let people_click = right_click && ctrl && hovered_remote.is_some();
        if people_click {
            if let (Some((rid, _)), Some(pos)) = (hovered_remote, ui_pointer.cursor_logical) {
                nav.team.menu = Some(team_ui::PeopleMenu { target: rid, pos, invite: nav.team.can_invite(&f.role) });
            }
        }
        let right_click = right_click && !people_click;
        let quick_cast = actions.cast_skill.take();
        let space_jump = (allow_keys && keys.just_pressed(KeyCode::Space))
            || std::mem::take(&mut actions.trigger_jump);

        // Resolve which skill (if any) is triggered by Right-click, F2..F8 quick-cast, or Space.
        let trigger_skill: Option<(u16, bool)> = if let Some(sid) = quick_cast {
            Some((sid, false))
        } else if right_click {
            stats.right_skill.map(|sid| (sid, true))
        } else if space_jump {
            Some((210, false))
        } else {
            None
        };

        if let Some((sid, from_right_click)) = trigger_skill {
            if sid == 210 || sid == 710 {
                let is_blink = sid == 710;
                let has_skill = stats.skills.iter().any(|s| s.id == sid && s.level >= 1);
                let mana_need = if is_blink { 18 } else { 1 };
                if !has_skill {
                    nav.chat.push_sys(if is_blink {
                        "Chưa học Mê Ảnh Tung!"
                    } else {
                        "Chưa học Khinh Công! Hãy gặp Võ Sư ở Đông Bắc cổng Bắc Ba Lăng Huyện (208, 186) để học."
                    });
                } else if p.jump_cd <= 0.0 {
                    if let Some(Err(horse_msg)) = nav
                        .catalog
                        .0
                        .get(&sid)
                        .map(|m| m.check_horse(stats.horse))
                    {
                        p.jump_cd = 0.6;
                        nav.chat.push_sys(horse_msg);
                    } else if stats.mp < mana_need {
                        nav.chat.push_sys(if is_blink {
                            "Không đủ nội lực để thi triển Mê Ảnh Tung!"
                        } else {
                            "Không đủ nội lực để thi triển Khinh Công!"
                        });
                    } else {
                        let fallback_dist = if is_blink { 360.0 } else { 320.0 };
                        let target_scene = if from_right_click
                            || keys.just_pressed(KeyCode::Space)
                            || quick_cast.is_some()
                        {
                            if let Some(sc) = cursor_screen
                            .filter(|_| !ui_pointer.pointer_over_ui)
                        {
                            Vec2::new(sc.x, sc.y * 2.0)
                        } else {
                            p.pos + scene_dir_from_dir8(p.dir) * fallback_dist
                        }
                        } else {
                            p.pos + scene_dir_from_dir8(p.dir) * fallback_dist
                        };
                        if let Some(end) = nav.path_grid.map.compute_jump_landing(
                            p.pos,
                            target_scene,
                            Some(&view.obstacles),
                        ) {
                            let dist = end.distance(p.pos);
                            let (duration, peak_height, cd) = if is_blink {
                                // Authentic Mê Ảnh Tung: instant flat shadow-blink!
                                ((dist / 2600.0).clamp(0.08, 0.14), 0.0, 0.75)
                            } else {
                                (
                                    (dist / (12.0 * hud_ui::GAME_FPS)).clamp(0.28, 0.72),
                                    (dist * 0.24).clamp(26.0, 92.0),
                                    0.35,
                                )
                            };
                            let start = p.pos;
                            p.sitting = false;
                            p.moving = false;
                            p.target = None;
                            p.path.clear();
                            p.path_goal = None;
                            p.last_click_cell = None;
                            p.talk_target = None;
                            p.attack_target = None;
                            p.pickup_target = None;
                            p.obj_target = None;
                            p.dir = dir8_from_screen(end.x - start.x, (end.y - start.y) * 0.5);
                            p.anim_t = 0.0;
                            p.jump_cd = cd;
                            p.jump = Some(JumpMotion {
                                start,
                                end,
                                elapsed: 0.0,
                                duration,
                                peak_height,
                            });
                            if is_blink {
                                actions.pending_missiles.push((710, start, end));
                                let _ = net.tx.send(format!(
                                    "jump {} {} 710",
                                    target_scene.x as i32, target_scene.y as i32
                                ));
                            } else {
                                let _ = net.tx.send(format!(
                                    "jump {} {}",
                                    target_scene.x as i32, target_scene.y as i32
                                ));
                            }
                        } else {
                            nav.chat.push_sys(if is_blink {
                                "Không thể dịch chuyển tới vị trí này!"
                            } else {
                                "Không thể nhảy tới vị trí này!"
                            });
                        }
                    }
                }
            } else if nav
                .catalog
                .0
                .get(&sid)
                .is_some_and(|m| m.is_self_cast())
            {
                let rem_cd = p.skill_cds.get(&sid).copied().unwrap_or(0.0);
                if rem_cd > 0.05 {
                    nav.chat.push_sys(format!("Kỹ năng đang hồi chiêu ({rem_cd:.1}s)."));
                } else if p.attack_cd > 0.0 {
                    // Match server's `last_attack_at` cadence to avoid `fail too_fast`.
                } else if let Some(Err(horse_msg)) = nav
                    .catalog
                    .0
                    .get(&sid)
                    .map(|m| m.check_horse(stats.horse))
                {
                    nav.chat.push_sys(horse_msg);
                } else if let Some(Err(req_wp)) = nav
                    .catalog
                    .0
                    .get(&sid)
                    .map(|m| m.check_weapon(nav.inv.equipped_weapon_code()))
                {
                    nav.chat.push_sys(format!(
                        "Kỹ năng này yêu cầu vũ khí: {req_wp}! Hãy mở Hành trang [I] để đổi vũ khí."
                    ));
                } else {
                    if sid == 713 {
                        p.stealth_t = 15.0;
                    }
                    let (cd_s, is_ring_attack) = nav
                        .catalog
                        .0
                        .get(&sid)
                        .map(|m| {
                            (
                                m.cooldown_secs(stats.horse),
                                (m.missles_form == 3 && m.target_enemy) || m.is_trap(),
                            )
                        })
                        .unwrap_or((0.0, false));
                    if cd_s > 0.0 {
                        p.skill_cds.insert(sid, cd_s);
                    }
                    if is_ring_attack {
                        let is_phys = nav
                            .catalog
                            .0
                            .get(&sid)
                            .map(|m| m.is_physical)
                            .unwrap_or(false);
                        p.attack_cd = stats.attack_cycle_secs(is_phys);
                        p.sitting = false;
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                        p.pickup_target = None;
                        p.talk_target = None;
                        p.obj_target = None;
                        p.moving = false;
                    } else {
                        actions.pending_buffs.push(sid);
                    }
                    let _ = net.tx.send(format!("cast {sid}"));
                }
            } else {
                // Target priority for Right-click / F2..F8:
                // 1) hovered player, 2) hovered alive monster, 3) locked player (`pvp_target`),
                // 4) locked alive monster (`attack_target`), 5) nearest alive monster within 420px.
                let hovered_monster = p.hovered_npc.filter(|&nid| {
                    npcs_q
                        .iter()
                        .any(|n| n.id == nid && n.kind == 0 && n.action != NpcAction::Dead)
                });
                let locked_monster = p.attack_target.filter(|&aid| {
                    npcs_q
                        .iter()
                        .any(|n| n.id == aid && n.kind == 0 && n.action != NpcAction::Dead)
                });
                let locked_player = p
                    .pvp_target
                    .filter(|(rid, _)| nav.remote.positions.contains_key(rid));
                let nearest_monster = || {
                    let ref_scene = cursor_screen
                        .filter(|_| !ui_pointer.pointer_over_ui)
                        .map(|sc| Vec2::new(sc.x, sc.y * 2.0))
                        .unwrap_or(p.pos);
                    npcs_q
                        .iter()
                        .filter(|n| n.kind == 0 && n.action != NpcAction::Dead)
                        .filter_map(|n| {
                            let d = n.render_pos.distance(ref_scene);
                            (d <= 420.0).then_some((n.id, d))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(id, _)| id)
                };
                enum SkillTarget {
                    Player(u32, Vec2),
                    Npc(u32),
                }
                let can_ground_cast = skill_allows_ground_cast(nav.catalog.0.get(&sid));
                let allow_auto_target = should_auto_target_on_empty_ground(
                    from_right_click,
                    quick_cast.is_some(),
                    can_ground_cast,
                );
                let chosen = hovered_remote
                    .filter(|(rid, _)| nav.remote.positions.contains_key(rid))
                    .map(|(rid, rpos)| SkillTarget::Player(rid, rpos))
                    .or_else(|| hovered_monster.map(SkillTarget::Npc))
                    .or_else(|| {
                        if !allow_auto_target {
                            None
                        } else {
                            locked_player
                                .map(|(rid, rpos)| SkillTarget::Player(rid, rpos))
                                .or_else(|| locked_monster.map(SkillTarget::Npc))
                                .or_else(|| nearest_monster().map(SkillTarget::Npc))
                        }
                    });
                match chosen {
                    Some(SkillTarget::Npc(nid)) => {
                        p.sitting = false;
                        p.attack_target = Some(nid);
                        p.pvp_target = None;
                        p.attack_skill = sid;
                        p.attack_once = quick_cast.is_some();
                        p.talk_target = None;
                        p.pickup_target = None;
                        p.obj_target = None;
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                        p.hold_replan_cd = 0.0;
                    }
                    Some(SkillTarget::Player(rid, rpos)) => {
                        let goal = nav.remote.positions.get(&rid).copied().unwrap_or(rpos);
                        p.sitting = false;
                        p.pvp_target = Some((rid, goal));
                        p.attack_target = None;
                        p.attack_skill = sid;
                        p.attack_once = quick_cast.is_some();
                        p.talk_target = None;
                        p.pickup_target = None;
                        p.obj_target = None;
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                        p.hold_replan_cd = 0.0;
                    }
                    None => {
                        // Free ground cast on F2..F8 and Right-click (`KSkill::CanCastSkill` `0x08101010`):
                        // `TargetOnly == 0` casts at cursor ground position; `TargetOnly == 1` is ignored.
                        if (quick_cast.is_some() || from_right_click) && can_ground_cast {
                            if let Some(meta) = nav.catalog.0.get(&sid) {
                                let rem_cd = p.skill_cds.get(&sid).copied().unwrap_or(0.0);
                                if rem_cd > 0.05 {
                                    nav.chat.push_sys(format!("Kỹ năng đang hồi chiêu ({rem_cd:.1}s)."));
                                } else if p.attack_cd > 0.0 {
                                    // Match server's `last_attack_at` cadence to avoid `fail too_fast`.
                                } else if let Err(horse_msg) = meta.check_horse(stats.horse) {
                                    nav.chat.push_sys(horse_msg);
                                } else if let Err(req_wp) = meta.check_weapon(nav.inv.equipped_weapon_code()) {
                                    nav.chat.push_sys(format!(
                                        "Kỹ năng này yêu cầu vũ khí: {req_wp}! Hãy mở Hành trang [I] để đổi vũ khí."
                                    ));
                                } else {
                                    let target_scene = cursor_screen
                                        .filter(|_| !ui_pointer.pointer_over_ui)
                                        .map(|sc| Vec2::new(sc.x, sc.y * 2.0))
                                        .unwrap_or_else(|| {
                                            p.pos + scene_dir_from_dir8(p.dir) * 240.0
                                        });
                                    let (tx, ty) = (
                                        target_scene.x.round() as i32,
                                        target_scene.y.round() as i32,
                                    );
                                    let cd_s = meta.cooldown_secs(stats.horse);
                                    if cd_s > 0.0 {
                                        p.skill_cds.insert(sid, cd_s);
                                    }
                                    p.attack_cd = stats.attack_cycle_secs(meta.is_physical);
                                    p.sitting = false;
                                    let _ = net.tx.send(format!("cast {sid} {tx} {ty}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let can_start_world_click = !ui_pointer.pointer_over_ui
        && f.mouse_armed
        && !nav.dialog.open
        && ui_pointer.active_modal.is_none()
        && p.jump.is_none()
        && nav.inv.held.is_none();
    let continuing_hold = can_continue_hold_walk(
        f.hold_walking,
        f.mouse_armed,
        mouse.pressed(MouseButton::Left),
        ui_pointer.active_modal.is_some(),
        nav.dialog.open || nav.dialog.dead,
        nav.windows.is_dragging() || nav.chat.is_dragging(),
        nav.inv.held.is_some(),
        p.jump.is_some(),
    );

    if can_start_world_click && mouse.just_pressed(MouseButton::Left) {
            f.hold_walking = false;
            ui_state.skill_picker = None;
            let mut picked_npc = false;
            if let Some(nid) = p.hovered_npc {
                if let Some(npc) = npcs_q.iter().find(|n| n.id == nid) {
                    if npc.kind == 3 {
                        p.sitting = false;
                        p.talk_target = Some(nid);
                        p.attack_target = None;
                        p.pickup_target = None;
                        p.obj_target = None;
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                        p.hold_replan_cd = 0.0;
                        f.mouse_armed = false;
                        picked_npc = true;
                    } else if npc.kind == 0 {
                        let left_is_aura = nav
                            .catalog
                            .0
                            .get(&stats.left_skill)
                            .is_some_and(|m| m.is_aura);
                        if !left_is_aura {
                            p.sitting = false;
                            p.attack_target = Some(nid);
                            p.attack_once = false;
                            p.attack_skill = if stats.left_skill == 210 {
                                stats.basic_skill_id()
                            } else {
                                stats.left_skill
                            };
                            p.talk_target = None;
                            p.pickup_target = None;
                            p.obj_target = None;
                            p.target = None;
                            p.path.clear();
                            p.path_goal = None;
                            p.last_click_cell = None;
                            p.hold_replan_cd = 0.0;
                            f.mouse_armed = false;
                            picked_npc = true;
                        }
                    }
                }
            }
            let mut picked_entity = picked_npc;
            if !picked_entity {
                if let Some(oid) = nav.map_objs.hovered_obj {
                    p.sitting = false;
                    p.obj_target = Some(oid);
                    p.talk_target = None;
                    p.attack_target = None;
                    p.pickup_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.hold_replan_cd = 0.0;
                    f.mouse_armed = false;
                    picked_entity = true;
                }
            }
            if !picked_entity {
                if let Some(did) = nav.loot.hovered_drop {
                    p.sitting = false;
                    p.pickup_target = Some(did);
                    p.attack_target = None;
                    p.talk_target = None;
                    p.obj_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.hold_replan_cd = 0.0;
                    f.mouse_armed = false;
                    picked_entity = true;
                }
            }
            if !picked_entity {
                if let Some((rid, rpos)) = hovered_remote {
                    p.sitting = false;
                    p.pvp_target = Some((rid, rpos));
                    p.attack_target = None;
                    p.attack_once = false;
                    p.attack_skill = if stats.left_skill == 210 {
                        stats.basic_skill_id()
                    } else {
                        stats.left_skill
                    };
                    p.talk_target = None;
                    p.pickup_target = None;
                    p.obj_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.hold_replan_cd = 0.0;
                    f.mouse_armed = false;
                    picked_entity = true;
                }
            }
            if !picked_entity {
                if let Some(sc) = cursor_screen {
                    f.hold_walking = true;
                    p.pickup_target = None;
                    p.attack_target = None;
                    p.pvp_target = None;
                    p.talk_target = None;
                    p.obj_target = None;
                    p.path_retries = 0;
                    let goal = Vec2::new(sc.x, sc.y * 2.0);
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let screen_delta = Vec2::new(sc.x - p.pos.x, sc.y - p.pos.y * 0.5);
                    if screen_delta.length() < 6.0 {
                        p.target = None;
                        p.path.clear();
                        p.path_goal = None;
                        p.last_click_cell = None;
                    } else {
                        p.sitting = false;
                        p.last_click_cell = Some(goal_cell);
                        p.hold_replan_cd = 0.15;
                        nav.path_grid.cancel_path_task();
                        if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                            p.path.clear();
                            p.path_goal = Some(goal);
                            p.target = Some(goal);
                        } else {
                            plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, true);
                        }
                    }
                }
            }
    } else if continuing_hold {
        if let Some(sc) = cursor_screen {
            let goal = Vec2::new(sc.x, sc.y * 2.0);
            let goal_cell = pathfind::scene_to_cell(goal);
            let screen_delta = Vec2::new(sc.x - p.pos.x, sc.y - p.pos.y * 0.5);
            if screen_delta.length() < 6.0 {
                p.pickup_target = None;
                p.attack_target = None;
                p.talk_target = None;
                p.obj_target = None;
                p.target = None;
                p.path.clear();
                p.path_goal = None;
                p.last_click_cell = None;
            } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                p.pickup_target = None;
                p.attack_target = None;
                p.talk_target = None;
                p.obj_target = None;
                p.sitting = false;
                p.path.clear();
                p.path_goal = Some(goal);
                p.target = Some(goal);
                p.last_click_cell = Some(goal_cell);
            } else if (p.last_click_cell != Some(goal_cell) || (p.target.is_none() && p.path.is_empty()))
                && p.hold_replan_cd <= 0.0
            {
                p.pickup_target = None;
                p.attack_target = None;
                p.talk_target = None;
                p.obj_target = None;
                p.sitting = false;
                p.hold_replan_cd = 0.15;
                p.last_click_cell = Some(goal_cell);
                p.path_retries = 0;
                plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
            }
        }
    }

    let mut d = Vec2::ZERO;
    if !nav.dialog.open && allow_keys {
        if keys.pressed(KeyCode::ArrowUp) { d.y -= 1.0 }
        if keys.pressed(KeyCode::ArrowDown) { d.y += 1.0 }
        if keys.pressed(KeyCode::ArrowLeft) { d.x -= 1.0 }
        if keys.pressed(KeyCode::ArrowRight) { d.x += 1.0 }
    }

    p.attack_cd = (p.attack_cd - dt).max(0.0);
    p.skill_cds.retain(|_, cd| {
        *cd -= dt;
        *cd > 0.0
    });
    if p.melee_combo_left > 0 {
        p.melee_combo_timer -= dt;
        if p.melee_combo_timer <= 0.0 {
            p.melee_combo_left -= 1;
            p.melee_combo_timer = p.melee_combo_interval;
            let next_act = match p.attack_anim_action {
                Some(PlayerAction::Attack) => PlayerAction::Attack2,
                _ => PlayerAction::Attack,
            };
            let swing_dur = (p.melee_combo_interval * 1.15).clamp(0.20, 0.42);
            p.attack_anim_action = Some(next_act);
            p.attack_anim_t = swing_dur;
            p.attack_anim_dur = swing_dur;
            p.attack_anim_init = false;
            p.pending_oneshot_sfx = Some(next_act);
            p.anim_t = 0.0;
        }
    }
    p.attack_anim_t = (p.attack_anim_t - dt).max(0.0);
    if p.attack_anim_t <= 0.0 && p.melee_combo_left == 0 {
        p.attack_anim_action = None;
    }

    if let Some(mut jm) = p.jump.take() {
        jm.elapsed += dt;
        let u = (jm.elapsed / jm.duration.max(0.01)).clamp(0.0, 1.0);
        p.pos = jm.start.lerp(jm.end, u);
        p.moving = false;
        if u < 1.0 {
            p.jump = Some(jm);
        } else {
            p.anim_t = 0.0;
            let _ = net.tx.send(format!("move {} {} stand", p.pos.x as i32, p.pos.y as i32));
        }
    } else if p.attack_anim_t > 0.0 {
        // Authentic JX1 behavior (`KNpc::OnSkill` / `m_ProcessAI`): lock movement
        // across all sects while an attack/magic/hurt animation is playing.
        p.moving = false;
    } else {
        let cur_speed = if p.running { stats.run_speed } else { stats.walk_speed };
        let mut delta = Vec2::ZERO; // scene units
        if d != Vec2::ZERO {
            p.sitting = false;
            p.target = None;
            p.path.clear();
            p.path_goal = None;
            p.last_click_cell = None;
            p.attack_target = None;
            p.talk_target = None;
            p.pickup_target = None;
            p.obj_target = None;
            let scene_dir = Vec2::new(d.x, d.y * 2.0);
            delta = hud_ui::scene_step(scene_dir, cur_speed, dt);
        } else if let Some(oid) = p.obj_target {
            if let Some(goal) = nav.map_objs.positions.get(&oid).copied() {
                let to = goal - p.pos;
                if to.length() <= 220.0 {
                    p.obj_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    if to.length_squared() > 1.0 {
                        p.dir = dir8_from_screen(to.x, to.y * 0.5);
                    }
                    let _ = net.tx.send(format!("useobj {oid}"));
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
                        if !ok {
                            p.obj_target = None;
                            p.last_click_cell = None;
                            if to.length() <= 360.0 {
                                if to.length_squared() > 1.0 {
                                    p.dir = dir8_from_screen(to.x, to.y * 0.5);
                                }
                                let _ = net.tx.send(format!("useobj {oid}"));
                            } else {
                                nav.chat.push_sys("Không tìm thấy đường đi tới vật thể này.");
                            }
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.obj_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some(tid) = p.talk_target {
            if let Some(npc) = npcs_q.iter().find(|n| n.id == tid) {
                let goal = npc.render_pos;
                let to = goal - p.pos;
                if to.length() <= 220.0 {
                    p.talk_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.dir = dir8_from_screen(to.x, to.y * 0.5);
                    let _ = net.tx.send(format!("talk {tid}"));
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
                        if !ok {
                            p.talk_target = None;
                            p.last_click_cell = None;
                            if to.length() <= 360.0 {
                                p.dir = dir8_from_screen(to.x, to.y * 0.5);
                                let _ = net.tx.send(format!("talk {tid}"));
                            } else {
                                nav.chat.push_sys("Không tìm thấy đường đi tới mục tiêu này.");
                            }
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.talk_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some(aid) = p.attack_target {
            if let Some(npc) = npcs_q.iter().find(|n| n.id == aid && n.action != NpcAction::Dead) {
                let goal = npc.render_pos;
                let to = goal - p.pos;
                let basic = stats.basic_skill_id();
                let use_skill = if matches!(p.attack_skill, 1 | 2 | 53) {
                    basic
                } else if p.attack_skill != 210 && stats.mp >= 4 {
                    p.attack_skill
                } else {
                    basic
                };
                let use_lv = stats
                    .skills
                    .iter()
                    .find(|s| s.id == use_skill)
                    .map(|s| s.level)
                    .unwrap_or(1);
                let range = nav
                    .catalog
                    .0
                    .get(&use_skill)
                    .map(|m| {
                        skill_tooltip::effective_attack_radius(
                            &mut nav.skill_tip_cache,
                            &nav.files,
                            m,
                            use_lv,
                        )
                        .max(84) as f32
                    })
                    .unwrap_or(88.0);
                if to.length() <= range {
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    if stats.fight_state == 0 {
                        if p.attack_cd <= 0.0 {
                            p.attack_cd = 1.0;
                            nav.chat.push_sys("Khu vực an toàn trong thành không thể chiến đấu!");
                        }
                        p.attack_target = None;
                    } else {
                        if to.length_squared() > 1.0 {
                            p.dir = dir8_from_screen(to.x, to.y * 0.5);
                        }
                        if p.attack_cd <= 0.0
                            && p.skill_cds.get(&use_skill).copied().unwrap_or(0.0) <= 0.0
                        {
                            if let Some(Err(horse_msg)) = nav
                                .catalog
                                .0
                                .get(&use_skill)
                                .map(|m| m.check_horse(stats.horse))
                            {
                                p.attack_cd = 0.9;
                                p.attack_target = None;
                                nav.chat.push_sys(horse_msg);
                            } else if let Some(Err(req_wp)) = nav
                                .catalog
                                .0
                                .get(&use_skill)
                                .map(|m| m.check_weapon(nav.inv.equipped_weapon_code()))
                            {
                                p.attack_cd = 0.9;
                                p.attack_target = None;
                                nav.chat.push_sys(format!(
                                    "Kỹ năng này yêu cầu vũ khí: {req_wp}! Hãy mở Hành trang [I] để đổi vũ khí."
                                ));
                            } else {
                                p.stealth_t = 0.0;
                                let meta_opt = nav.catalog.0.get(&use_skill);
                                let skill_cd = meta_opt
                                    .map(|m| m.cooldown_secs(stats.horse))
                                    .unwrap_or(0.0);
                                if skill_cd > 0.0 {
                                    p.skill_cds.insert(use_skill, skill_cd);
                                }
                                let is_many = meta_opt.is_some_and(|m| m.is_melee_many_attack());
                                let combo_hits = if is_many {
                                    meta_opt.map(|m| m.child_skill_num.clamp(2, 6) as u8).unwrap_or(1)
                                } else {
                                    1
                                };
                                let is_phys = meta_opt.map(|m| m.is_physical).unwrap_or(true);
                                let cycle_secs = stats.attack_cycle_secs(is_phys);
                                let base_combo_step = meta_opt
                                    .map(|m| m.melee_combo_interval_secs())
                                    .unwrap_or(0.20);
                                let combo_step = (base_combo_step * 100.0
                                    / (100 + stats.attack_speed).max(10) as f32)
                                    .clamp(0.10, 0.45);
                                // Authentic JX1 cadence: nTotalFrame = base * 100 / (100 + speed) at 18 FPS;
                                // multi-hit melee finishes its combo before next cast.
                                p.attack_cd = if combo_hits > 1 {
                                    (combo_hits as f32 * combo_step + 0.16)
                                        .max(cycle_secs)
                                        .clamp(0.50, 1.80)
                                } else {
                                    cycle_secs
                                };
                                p.last_attack_skill = use_skill;
                                if combo_hits > 1 {
                                    p.melee_combo_left = combo_hits - 1;
                                    p.melee_combo_interval = combo_step;
                                    p.melee_combo_timer = combo_step;
                                } else {
                                    p.melee_combo_left = 0;
                                }
                                let _ = net.tx.send(format!("attack {aid} {use_skill}"));
                                if p.attack_once {
                                    p.attack_once = false;
                                    p.attack_target = None;
                                }
                            }
                        }
                    }
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
                        if !ok {
                            p.attack_target = None;
                            p.last_click_cell = None;
                            nav.chat.push_sys("Không tìm thấy đường đi tới mục tiêu này.");
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.attack_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some(did) = p.pickup_target {
            if let Some(goal) = nav.loot.positions.get(&did).copied() {
                let to = goal - p.pos;
                if to.length() <= 110.0 {
                    p.pickup_target = None;
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    if to.length_squared() > 1.0 {
                        p.dir = dir8_from_screen(to.x, to.y * 0.5);
                    }
                    let _ = net.tx.send(format!("pickup {did}"));
                } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                    p.path.clear();
                    p.path_goal = None;
                    p.target = None;
                    delta = hud_ui::scene_step(to, cur_speed, dt);
                } else {
                    let goal_cell = pathfind::scene_to_cell(goal);
                    let mut ok = true;
                    if (p.target.is_none() && p.path.is_empty())
                        || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                    {
                        p.hold_replan_cd = 0.25;
                        p.last_click_cell = Some(goal_cell);
                        p.path_retries = 0;
                        ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
                        if !ok {
                            p.pickup_target = None;
                            p.last_click_cell = None;
                            nav.chat.push_sys("Không tìm thấy đường đi tới vật phẩm này.");
                        }
                    }
                    if ok {
                        delta = step_along_target(&mut p, cur_speed, dt);
                    }
                }
            } else {
                p.pickup_target = None;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
            }
        } else if let Some((pid, _cached_pos)) = p.pvp_target {
            let Some(&goal) = nav.remote.positions.get(&pid) else {
                p.pvp_target = None;
                p.attack_once = false;
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                p.last_click_cell = None;
                return;
            };
            let to = goal - p.pos;
            let basic = stats.basic_skill_id();
            let use_skill = if matches!(p.attack_skill, 1 | 2 | 53) {
                basic
            } else if p.attack_skill != 210 && stats.mp >= 4 {
                p.attack_skill
            } else {
                basic
            };
            let use_lv = stats
                .skills
                .iter()
                .find(|s| s.id == use_skill)
                .map(|s| s.level)
                .unwrap_or(1);
            let range = nav
                .catalog
                .0
                .get(&use_skill)
                .map(|m| {
                    skill_tooltip::effective_attack_radius(
                        &mut nav.skill_tip_cache,
                        &nav.files,
                        m,
                        use_lv,
                    )
                    .max(84) as f32
                })
                .unwrap_or(100.0);
            if to.length() <= range {
                p.target = None;
                p.path.clear();
                p.path_goal = None;
                p.last_click_cell = None;
                if to.length_squared() > 1.0 {
                    p.dir = dir8_from_screen(to.x, to.y * 0.5);
                }
                if stats.fight_state == 0 {
                    if p.attack_cd <= 0.0 {
                        p.attack_cd = 1.0;
                        nav.chat.push_sys("Khu vực an toàn không thể tấn công người chơi khác!");
                    }
                    p.pvp_target = None;
                } else if p.attack_cd <= 0.0 {
                    let target_camp = nav.remote.camps.get(&pid).copied().unwrap_or(0);
                    let target_pk = nav.remote.pk_modes.get(&pid).copied().unwrap_or(0);
                    let revenge = nav.remote.revenge == Some(pid);
                    let pk_err = pvp_block(&stats, target_camp, target_pk, revenge, nav.team.has_member(pid));
                    if let Some(msg) = pk_err {
                        p.attack_cd = 0.6;
                        nav.chat.push_sys(msg);
                        p.pvp_target = None;
                        p.attack_once = false;
                    } else {
                        let meta_opt = nav.catalog.0.get(&use_skill);
                        let is_phys = meta_opt.map(|m| m.is_physical).unwrap_or(true);
                        let cycle_secs = stats.attack_cycle_secs(is_phys);
                        p.last_attack_skill = use_skill;
                        p.attack_cd = cycle_secs;
                        p.pvp_target = Some((pid, goal));
                        let _ = net.tx.send(format!("attack {pid} {use_skill}"));
                        if p.attack_once {
                            p.attack_once = false;
                            p.pvp_target = None;
                        }
                    }
                }
            } else if nav.path_grid.map.scene_line_clear(p.pos, goal, Some(&view.obstacles)) {
                p.path.clear();
                p.path_goal = None;
                p.target = None;
                delta = hud_ui::scene_step(to, cur_speed, dt);
            } else {
                let goal_cell = pathfind::scene_to_cell(goal);
                let mut ok = true;
                if (p.target.is_none() && p.path.is_empty())
                    || (p.last_click_cell != Some(goal_cell) && p.hold_replan_cd <= 0.0)
                {
                    p.hold_replan_cd = 0.25;
                    p.last_click_cell = Some(goal_cell);
                    p.path_retries = 0;
                    ok = plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
                    if !ok {
                        p.pvp_target = None;
                        p.last_click_cell = None;
                    }
                }
                if ok {
                    delta = step_along_target(&mut p, cur_speed, dt);
                }
            }
        } else if p.target.is_some() {
            delta = step_along_target(&mut p, cur_speed, dt);
        }

        let prev_pos = p.pos;
        if delta != Vec2::ZERO {
            let pos = p.pos;
            // try the full step, then slide along one axis, otherwise stop
            if view.walkable(pos.x + delta.x, pos.y + delta.y) {
                p.pos += delta;
            } else if view.walkable(pos.x + delta.x, pos.y) {
                p.pos.x += delta.x;
            } else if view.walkable(pos.x, pos.y + delta.y) {
                p.pos.y += delta.y;
            } else if let Some(goal) = p.path_goal {
                let rc = pathfind::scene_to_cell(pos + delta);
                if p.path_retries < 2 {
                    p.path_retries += 1;
                    if rc != pathfind::scene_to_cell(pos) {
                        nav.path_grid.map.blocked_overrides.insert(rc);
                    }
                    plan_path_to(&mut p, goal, &nav.path_grid, &view, &mut nav.chat, false);
                } else {
                    p.target = None;
                    p.path.clear();
                    p.path_goal = None;
                    p.last_click_cell = None;
                    p.talk_target = None;
                    p.attack_target = None;
                    p.pickup_target = None;
                }
            } else {
                p.target = None;
            }
            p.dir = dir8_from_screen(delta.x, delta.y * 0.5);
        }
        let now_moving = (p.pos - prev_pos).length_squared() > 0.01;
        if now_moving != p.moving {
            p.moving = now_moving;
            p.anim_t = 0.0;
        }
    }
    p.anim_t += dt;

    // Mirror server stamina rate (per 10/18s = 0.556s: run in-combat -3, run in-town/walk +1, stand/sit +2)
    let sp_rate = if p.moving && p.running && stats.fight_state != 0 {
        -5.4
    } else if p.moving {
        1.8
    } else {
        3.6
    };
    stats.sp_smooth = (stats.sp_smooth + sp_rate * dt).clamp(0.0, stats.sp_max as f32);
    if stats.fight_state != 0 && stats.sp_smooth <= 0.0 && p.running {
        p.running = false;
    }

    pt.translation = Vec3::new(p.pos.x, -p.pos.y / 2.0, world::depth(p.pos.y / 2.0) + 0.0001);
    ct.translation.x = p.pos.x;
    ct.translation.y = -p.pos.y / 2.0;

    ui_state.player_coords = (p.pos.x as i32, p.pos.y as i32);
    ui_state.map_name = view
        .dir
        .as_ref()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
}

fn apply_spr_frame(
    spr: &jx_spr::Spr,
    path: &str,
    frame_idx: usize,
    local_z: f32,
    cache: &mut AnimCache,
    images: &mut Assets<Image>,
    sprite: &mut Sprite,
    tf: &mut Transform,
    vis: &mut Visibility,
) {
    let (Some(f), Some(img)) = (spr.frame(frame_idx), cache.get_or_insert(images, path, spr, frame_idx)) else {
        *vis = Visibility::Hidden;
        return;
    };
    if sprite.image != img {
        sprite.image = img;
    }
    let (cx, cy) = spr.ref_spot();
    tf.translation = Vec3::new(
        (f.offset_x as i32 - cx) as f32,
        -((f.offset_y as i32 - cy) as f32),
        local_z,
    );
    *vis = Visibility::Inherited;
}

fn animate_player(
    time: Res<Time>,
    f: Res<Form>,
    files: Res<Files>,
    player_res: Res<PlayerRes>,
    stats: Res<hud_ui::PlayerStats>,
    inv: Res<inv_ui::InventoryState>,
    dialog: Res<dialog_ui::DialogState>,
    audio: Res<audio::Audio>,
    remote: Res<RemotePlayers>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut player: Query<&mut Player>,
    mut shadow_q: Query<(&mut Sprite, &mut Transform, &mut Visibility), (With<PlayerShadow>, Without<PlayerPart>)>,
    mut part_q: Query<(&PlayerPart, &mut Sprite, &mut Transform, &mut Visibility), Without<PlayerShadow>>,
) {
    if !f.in_game {
        return;
    }
    let Ok(mut p) = player.single_mut() else { return };
    p.hurt_flash_t = (p.hurt_flash_t - time.delta_secs()).max(0.0);
    p.stealth_t = (p.stealth_t - time.delta_secs()).max(0.0);
    if let Some(sfx) = p.pending_oneshot_sfx.take() {
        audio.play_player_oneshot_for(sfx, stats.sex, stats.horse);
    }
    let my_sflags = remote.status_flags.get(&fnv1a_acct(&f.account)).copied().unwrap_or(0);
    let my_stunned = (my_sflags & 4) != 0 && !dialog.dead && stats.hp > 0;
    if my_stunned {
        p.moving = false;
        p.path_goal = None;
        p.attack_anim_t = 0.0;
    }
    let hurt_tint = if p.hurt_flash_t > 0.0 {
        Color::srgb(1.0, 0.42, 0.42)
    } else if p.stealth_t > 0.0 {
        Color::srgba(0.84, 0.94, 1.0, 0.38)
    } else if (my_sflags & 1) != 0 {
        Color::srgb(0.18, 0.24, 0.18)
    } else if (my_sflags & 2) != 0 {
        Color::srgb(0.65, 0.85, 1.0)
    } else {
        Color::WHITE
    };
    let jump_h = p.jump.as_ref().map(JumpMotion::height).unwrap_or(0.0);
    let action = if dialog.dead || stats.hp <= 0 {
        PlayerAction::Dead
    } else if my_stunned {
        PlayerAction::Stand
    } else if let Some(ref jm) = p.jump {
        if jm.peak_height > 1.0 {
            PlayerAction::Jump
        } else {
            PlayerAction::Run
        }
    } else if p.attack_anim_t > 0.0 {
        p.attack_anim_action.unwrap_or(PlayerAction::Attack)
    } else if p.moving {
        if p.running {
            PlayerAction::Run
        } else {
            PlayerAction::Walk
        }
    } else if p.sitting {
        PlayerAction::Sit
    } else {
        PlayerAction::Stand
    };
    if p.prev_action != Some(action) {
        audio.stop_player_action();
        if action == PlayerAction::Dead {
            p.anim_t = 0.0;
        }
        p.prev_action = Some(action);
    }
    let horse_idx = if stats.horse {
        inv.equipped[10]
            .as_ref()
            .map(|i| player_res.horse_res_from_item(i.particular as u8, i.level, &i.icon, &i.name))
    } else {
        None
    };
    let appearance = player_res.appearance_from_equipped_with_gold(
        inv.equipped[0].as_ref().map(|i| (i.particular as u8, i.level)),
        inv.equipped[3].as_ref().map(|i| (i.particular as u8, i.level)),
        inv.equipped[2].as_ref().map(|i| (i.detail as u8, i.particular as u8, i.level)),
        (
            inv.equipped[0].as_ref().map(|i| i.gold_id).unwrap_or(0),
            inv.equipped[3].as_ref().map(|i| i.gold_id).unwrap_or(0),
            inv.equipped[2].as_ref().map(|i| i.gold_id).unwrap_or(0),
        ),
        horse_idx,
        stats.sex,
    );
    if p.attack_anim_init && p.attack_anim_t > 0.0 {
        p.attack_anim_init = false;
        let spr_dur = player_res.action_cycle_secs(action, appearance, &files);
        p.attack_anim_dur = spr_dur;
        p.attack_anim_t = spr_dur;
    }

    let (base_speed, cur_speed) = match action {
        PlayerAction::Walk => (5.0, stats.walk_speed.max(1) as f32),
        PlayerAction::Run => (10.0, stats.run_speed.max(1) as f32),
        PlayerAction::Stand
        | PlayerAction::Sit
        | PlayerAction::Jump
        | PlayerAction::Attack
        | PlayerAction::Attack2
        | PlayerAction::Magic
        | PlayerAction::Hurt
        | PlayerAction::Dead => (1.0, 1.0),
    };
    let cycle = (player_res.cycle_secs(action) * base_speed / cur_speed).max(0.1);
    let frac = if action == PlayerAction::Dead {
        // KNpc::OnDeath holds the final frame once fallen
        (p.anim_t / cycle).clamp(0.0, 0.999)
    } else if let Some(ref jm) = p.jump {
        (jm.elapsed / jm.duration.max(0.01)).clamp(0.0, 0.999)
    } else if p.attack_anim_t > 0.0 {
        (1.0 - p.attack_anim_t / p.attack_anim_dur.max(0.1)).clamp(0.0, 0.999)
    } else if action == PlayerAction::Sit {
        // KNpc::OnSit holds the final frame once seated
        (p.anim_t / cycle).clamp(0.0, 0.999)
    } else {
        (p.anim_t / cycle).rem_euclid(1.0)
    };
    if p.jump.is_none() && p.moving && matches!(action, PlayerAction::Walk | PlayerAction::Run) && frac < 0.25 {
        if stats.horse {
            audio.play_horse_action(action == PlayerAction::Run, stats.sex);
        } else {
            audio.play_player_action(action);
        }
    }
    let dir = p.dir;

    let set_part = |path: Option<&str>,
                    local_z: f32,
                    lift_y: f32,
                    cache: &mut AnimCache,
                    images: &mut Assets<Image>,
                    sprite: &mut Sprite,
                    tf: &mut Transform,
                    vis: &mut Visibility| {
        let Some(path) = path else {
            *vis = Visibility::Hidden;
            return;
        };
        let Some(spr) = files.spr(path) else {
            *vis = Visibility::Hidden;
            return;
        };
        let dirs = (spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let frame_idx = (dir % dirs) * fpd + (((frac * fpd as f32) as usize) % fpd);
        apply_spr_frame(&spr, path, frame_idx, local_z, cache, images, sprite, tf, vis);
        tf.translation.y += lift_y;
    };

    for (mut sp, mut tf, mut vis) in &mut shadow_q {
        set_part(
            player_res.shadow_path(action, appearance.weapon, stats.horse, stats.sex),
            -0.00004,
            0.0,
            &mut cache,
            &mut images,
            &mut sp,
            &mut tf,
            &mut vis,
        );
    }
    for (part, mut sp, mut tf, mut vis) in &mut part_q {
        sp.color = hurt_tint;
        let rank = player_res.layer_rank_for(stats.sex, dir, part.0);
        let z = -0.00003 + rank as f32 * 0.000005;
        set_part(
            player_res.part_path(action, part.0, appearance),
            z,
            jump_h,
            &mut cache,
            &mut images,
            &mut sp,
            &mut tf,
            &mut vis,
        );
    }
}

/// Tell the server where we are, our movement state (for stamina), and ask nearby NPCs across the full viewport.
fn report(
    time: Res<Time>,
    win: Query<&Window>,
    f: Res<Form>,
    stats: Res<hud_ui::PlayerStats>,
    dialog: Res<dialog_ui::DialogState>,
    net: Res<Net>,
    mut sync: ResMut<Sync>,
    mut net_health: ResMut<hud_ui::NetHealth>,
    player: Query<&Player>,
) {
    if !f.in_game {
        return;
    }
    let Ok(p) = player.single() else { return };
    let dt = time.delta_secs();
    sync.since_move += dt;
    sync.since_report += dt;

    let state_changed = p.moving != sync.last_sent_moving
        || p.running != sync.last_sent_running
        || p.sitting != sync.last_sent_sitting
        || p.dir != sync.last_sent_dir;
    let move_interval = if p.moving { 0.05 } else { 0.25 };
    if !dialog.dead && stats.hp > 0 && p.jump.is_none() && (state_changed || sync.since_move >= move_interval) {
        sync.since_move = 0.0;
        sync.last_sent_moving = p.moving;
        sync.last_sent_running = p.running;
        sync.last_sent_sitting = p.sitting;
        sync.last_sent_dir = p.dir;
        let state_str = if p.moving {
            if p.running { "run" } else { "walk" }
        } else if p.sitting {
            "sit"
        } else {
            "stand"
        };
        let _ = net.tx.send(format!("move {} {} {state_str} {}", p.pos.x as i32, p.pos.y as i32, p.dir));
    }

    let (win_w, win_h) = win.iter().next().map(|w| (w.width(), w.height())).unwrap_or((W, H));
    let rx = ((win_w * 0.5) as i32 + 320).clamp(800, 4000);
    let ry = (((win_h * 0.5) as i32 + 320) * 2).clamp(1600, 8000);
    let need_npcs = sync.last_npcs_rx != rx
        || sync.last_npcs_ry != ry
        || (p.pos - sync.last_npcs_pos).length() >= 96.0
        || sync.since_report >= 0.10;

    if need_npcs {
        sync.since_report = 0.0;
        sync.last_npcs_rx = rx;
        sync.last_npcs_ry = ry;
        sync.last_npcs_pos = p.pos;
        if net_health.pending_probe_at.is_none() {
            net_health.pending_probe_at = Some(std::time::Instant::now());
        }
        let _ = net.tx.send(format!("npcs {} {} {rx} {ry}", p.pos.x as i32, p.pos.y as i32));
    }
}

fn npc_anim_for(files: &Files, tables: &npcres::NpcTables, template: usize, action: NpcAction) -> Option<npcres::NpcStandAnim> {
    tables
        .action_anim(template, action)
        .filter(|a| files.spr(&a.path).is_some())
        .or_else(|| tables.stand_anim(template).filter(|a| files.spr(&a.path).is_some()))
}

fn show_npcs(
    mut commands: Commands,
    mut sync: ResMut<Sync>,
    mut registry: ResMut<NpcRegistry>,
    files: Res<Files>,
    tables: Res<npcres::NpcTables>,
    audio: Res<audio::Audio>,
    remote: Res<RemotePlayers>,
    mut ui_state: ResMut<hud_ui::InGameUiState>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut player_q: Query<&mut Player>,
    mut root_q: Query<
        (&mut NpcMark, &mut Transform),
        (Without<NpcAnim>, Without<NpcLabel>, Without<NpcHpBg>, Without<NpcHpFill>, Without<Player>),
    >,
    mut anim_q: Query<
        &mut NpcAnim,
        (Without<NpcMark>, Without<NpcLabel>, Without<NpcHpBg>, Without<NpcHpFill>, Without<Player>),
    >,
    mut label_q: Query<
        (&NpcLabel, &mut WorldText),
        (Without<NpcMark>, Without<NpcAnim>, Without<NpcHpBg>, Without<NpcHpFill>, Without<Player>),
    >,
    mut hp_bg_q: Query<
        (&NpcHpBg, &mut Visibility),
        (Without<NpcMark>, Without<NpcAnim>, Without<NpcLabel>, Without<NpcHpFill>, Without<Player>),
    >,
    mut hp_fill_q: Query<
        (&NpcHpFill, &mut Sprite, &mut Visibility),
        (Without<NpcMark>, Without<NpcAnim>, Without<NpcLabel>, Without<NpcHpBg>, Without<Player>),
    >,
) {
    let (hovered_id, targeted_id, player_pos, last_attack_skill) = match player_q.single() {
        Ok(p) => (p.hovered_npc, p.attack_target.or(p.talk_target), p.pos, p.last_attack_skill),
        Err(_) => (None, None, Vec2::ZERO, 53),
    };

    if let Some(list) = sync.fresh.take() {
        let by_id: HashMap<u32, &NetNpc> = list.iter().map(|n| (n.id, n)).collect();
        let mut mutated_ids: HashSet<u32> = HashSet::new();
        for (mark, _) in &root_q {
            if let Some(n) = by_id.get(&mark.id) {
                if mark.name != n.name || mark.elite != p0_ui::elite_rank_of(&n.name) {
                    mutated_ids.insert(mark.id);
                }
            }
        }
        registry.active.retain(|id, e| {
            if by_id.contains_key(id) && !mutated_ids.contains(id) {
                true
            } else {
                commands.entity(*e).despawn();
                false
            }
        });

        let mut moved_dir: HashMap<u32, usize> = HashMap::new();

        for (mut mark, mut tf) in &mut root_q {
            if let Some(n) = by_id.get(&mark.id) {
                let dx = n.x - mark.x;
                let dy = n.y - mark.y;
                if dx != 0 || dy != 0 {
                    moved_dir.insert(n.id, dir8_from_screen(dx as f32, dy as f32 * 0.5));
                }
                mark.x = n.x;
                mark.y = n.y;
                let target = Vec2::new(n.x as f32, n.y as f32);
                let move_dist = (target - mark.render_pos).length();
                if move_dist > 384.0 {
                    mark.render_pos = target;
                    tf.translation = Vec3::new(target.x, -target.y * 0.5, world::depth(target.y * 0.5));
                } else if dx != 0 || dy != 0 {
                    // Estimate constant travel speed (scene px/s) to match `KNpc::ServeMove`
                    // over the 0.10s sync cadence without exponential "dash-then-brake" jitter.
                    let est = ((dx as f32).hypot(dy as f32) / 0.10).clamp(50.0, 320.0);
                    mark.move_speed = mark.move_speed * 0.5 + est * 0.5;
                }
                mark.level = n.level;
                mark.hp = n.hp;
                mark.hp_max = n.hp_max;
                mark.action = n.action;
                mark.curse_state_ids = n.curse_state_ids.clone();
            }
        }
        for mut anim in &mut anim_q {
            if let Some(n) = by_id.get(&anim.id) {
                anim.cur_frame = n.cur_frame;
                anim.status_flags = n.status_flags;
                if n.action == NpcAction::Attack {
                    let dx = player_pos.x - n.x as f32;
                    let dy = (player_pos.y - n.y as f32) * 0.5;
                    if dx * dx + dy * dy > 1.0 {
                        anim.facing_dir = Some(dir8_from_screen(dx, dy));
                    }
                } else if let Some(&d) = moved_dir.get(&n.id) {
                    anim.facing_dir = Some(d);
                }
                if anim.action != n.action {
                    anim.action = n.action;
                    anim.anim_t = 0.0;
                    if n.action == NpcAction::Attack {
                        if let Some(res) = tables.res_type(anim.template) {
                            audio.play_npc_action(res, NpcAction::Attack);
                        }
                    }
                    if let Some(a) = npc_anim_for(&files, &tables, anim.template, n.action) {
                        anim.path = a.path;
                        anim.dirs = a.dirs;
                        anim.frame_secs = a.frame_secs;
                    }
                }
            }
        }

        for n in &list {
            if registry.active.contains_key(&n.id) {
                continue;
            }
            let anim = npc_anim_for(&files, &tables, n.template, n.action);
            let label_y = anim
                .as_ref()
                .and_then(|a| {
                    let spr = files.spr(&a.path)?;
                    let (_, cy) = spr.ref_spot();
                    let f0 = spr.frame((n.cur_frame.max(0) as usize) % spr.frames.len().max(1))?;
                    Some(((cy - f0.offset_y as i32) as f32 + 12.0).clamp(55.0, 95.0))
                })
                .unwrap_or(75.0);
            let phase = ((n.x.wrapping_mul(31) ^ n.y.wrapping_mul(17)) as u32 % 100) as f32 * 0.02;
            let elite = p0_ui::elite_rank_of(&n.name);
            let label_str = if n.kind == 0 {
                format!("{} Lv.{}", n.name, n.level)
            } else {
                n.name.clone()
            };
            let base_color = if n.kind == 0 {
                if elite > 0 {
                    Color::srgb(1.0, 0.86, 0.22)
                } else {
                    Color::srgb(1.0, 0.72, 0.72)
                }
            } else {
                Color::srgb(1.0, 1.0, 0.6)
            };

            let e = commands
                .spawn((
                    Transform::from_xyz(n.x as f32, -(n.y as f32) / 2.0, world::depth(n.y as f32 / 2.0)),
                    Visibility::Visible,
                    NpcMark {
                        id: n.id,
                        template: n.template,
                        kind: n.kind,
                        level: n.level,
                        elite,
                        hp: n.hp,
                        hp_max: n.hp_max,
                        action: n.action,
                        x: n.x,
                        y: n.y,
                        render_pos: Vec2::new(n.x as f32, n.y as f32),
                        move_speed: 110.0,
                        curse_state_ids: n.curse_state_ids.clone(),
                        name: n.name.clone(),
                    },
                ))
                .with_children(|parent| {
                    if n.kind == 0 && elite > 0 {
                        parent.spawn((
                            Sprite::default(),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, -4.0, -0.000038),
                            Visibility::Hidden,
                            p0_ui::NpcEliteAura {
                                npc_id: n.id,
                                elite,
                                t: phase,
                            },
                        ));
                    }
                    if let Some(a) = anim {
                        parent.spawn((
                            Sprite::default(),
                            bevy::sprite::Anchor::TOP_LEFT,
                            Transform::default(),
                            Visibility::Hidden,
                            NpcAnim {
                                id: n.id,
                                template: n.template,
                                action: n.action,
                                status_flags: n.status_flags,
                                path: a.path,
                                cur_frame: n.cur_frame,
                                facing_dir: None,
                                dirs: a.dirs,
                                frame_secs: a.frame_secs,
                                phase,
                                anim_t: 0.0,
                            },
                        ));
                    } else {
                        parent.spawn((
                            Sprite::from_color(Color::srgb(0.95, 0.8, 0.2), Vec2::new(10.0, 20.0)),
                            bevy::sprite::Anchor::BOTTOM_CENTER,
                        ));
                    }
                    if n.kind == 0 {
                        let init_ratio = (n.hp as f32 / n.hp_max.max(1) as f32).clamp(0.0, 1.0);
                        parent.spawn((
                            Sprite::from_color(LIFE_EMPTY_COLOR, Vec2::new(SHOW_LIFE_WIDTH, SHOW_LIFE_HEIGHT)),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, label_y - 11.0, 148.0),
                            Visibility::Hidden,
                            NpcHpBg(n.id),
                        ));
                        parent.spawn((
                            Sprite::from_color(
                                paint_life_color(init_ratio),
                                Vec2::new((SHOW_LIFE_WIDTH * init_ratio).max(1.0), SHOW_LIFE_HEIGHT),
                            ),
                            bevy::sprite::Anchor::CENTER_LEFT,
                            Transform::from_xyz(-SHOW_LIFE_WIDTH * 0.5, label_y - 11.0, 149.0),
                            Visibility::Hidden,
                            NpcHpFill { id: n.id, max_w: SHOW_LIFE_WIDTH },
                        ));
                    }
                    parent.spawn((
                        WorldText::new(label_str, 12, base_color),
                        Transform::from_xyz(0.0, label_y, 150.0),
                        NpcLabel { id: n.id },
                    ));
                })
                .id();
            registry.active.insert(n.id, e);
        }
    }

    let state_by_id: HashMap<u32, (i32, i32, NpcAction, i16, i32, i32, usize, u8)> = root_q
        .iter()
        .map(|(m, _)| (m.id, (m.hp, m.hp_max, m.action, m.kind, m.render_pos.x as i32, m.render_pos.y as i32, m.template, m.elite)))
        .collect();

    ui_state.target = targeted_id.or(hovered_id).and_then(|tid| {
        root_q
            .iter()
            .find(|(m, _)| m.id == tid && m.kind == 0 && m.action != NpcAction::Dead)
            .map(|(m, _)| hud_ui::TargetInfo {
                name: m.name.clone(),
                level: m.level,
                hp: m.hp,
                hp_max: m.hp_max,
            })
    });

    for (lbl, mut label) in &mut label_q {
        let Some(&(_, _, action, kind, _, _, _, elite)) = state_by_id.get(&lbl.id) else { continue };
        let color = if action == NpcAction::Dead {
            Color::srgba(0.65, 0.65, 0.65, 0.7)
        } else if targeted_id == Some(lbl.id) || hovered_id == Some(lbl.id) {
            if kind == 0 {
                Color::srgb(1.0, 0.35, 0.25)
            } else {
                Color::srgb(0.55, 1.0, 0.55)
            }
        } else if kind == 0 {
            if elite > 0 {
                Color::srgb(1.0, 0.86, 0.22)
            } else {
                Color::srgb(1.0, 0.72, 0.72)
            }
        } else {
            Color::srgb(1.0, 1.0, 0.6)
        };
        recolor(&mut label, color);
    }

    let selected_id = targeted_id.or(hovered_id);
    for (bg, mut vis) in &mut hp_bg_q {
        if let Some(&(_, _, action, kind, _, _, _, _)) = state_by_id.get(&bg.0) {
            let show = action != NpcAction::Dead && (kind == 0 || selected_id == Some(bg.0));
            *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
    for (fill, mut sp, mut vis) in &mut hp_fill_q {
        if let Some(&(hp, hp_max, action, kind, _, _, _, _)) = state_by_id.get(&fill.id) {
            let show = action != NpcAction::Dead && (kind == 0 || selected_id == Some(fill.id));
            let ratio = (hp as f32 / hp_max.max(1) as f32).clamp(0.0, 1.0);
            *vis = if show && hp > 0 { Visibility::Inherited } else { Visibility::Hidden };
            sp.color = paint_life_color(ratio);
            sp.custom_size = Some(Vec2::new((fill.max_w * ratio).max(1.0), SHOW_LIFE_HEIGHT));
        }
    }

    // Authentic `vt_blood.ini` floating damage/Miss popups (outlined text, rises ~80px over 1.6s).
    let mut spawn_float = |wx: f32, wy: f32, msg: String, color: Color, px: u32| {
        commands.spawn((
            WorldText::new(msg, px, color),
            bevy::sprite::Anchor::CENTER,
            Transform::from_xyz(wx, wy, 210.0),
            FloatingText { ttl: 1.6, max_ttl: 1.6 },
        ));
    };

    for ev in sync.combat_events.drain(..) {
        match ev {
            CombatEvent::Hit { id, dmg, style, srv } => {
                if let Some(&(_, _, _, _, nx, ny, tpl, _)) = state_by_id.get(&id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Hurt);
                    }
                    if !srv {
                        actions
                            .pending_hit_impacts
                            .push((last_attack_skill, Vec2::new(nx as f32, ny as f32)));
                    }
                    let (msg, col, px) = format_hit_float(dmg, style);
                    spawn_float(nx as f32, -(ny as f32) * 0.5 + 68.0, msg, col, px);
                } else if dmg > 0 {
                    if let Some(&rpos) = remote.render_positions.get(&id).or_else(|| remote.positions.get(&id)) {
                        if !srv {
                            actions
                                .pending_hit_impacts
                                .push((last_attack_skill, rpos));
                        }
                        let (msg, col, px) = format_hit_float(dmg, style);
                        spawn_float(rpos.x, -rpos.y * 0.5 + 68.0, msg, col, px);
                    }
                }
            }
            CombatEvent::Miss { id } => {
                if let Some(&(_, _, _, _, nx, ny, _, _)) = state_by_id.get(&id) {
                    spawn_float(nx as f32, -(ny as f32) * 0.5 + 68.0, "Miss".into(), Color::srgb(0.92, 0.92, 0.92), 16);
                } else if let Some(&rpos) = remote.render_positions.get(&id).or_else(|| remote.positions.get(&id)) {
                    spawn_float(rpos.x, -rpos.y * 0.5 + 68.0, "Miss".into(), Color::srgb(0.92, 0.92, 0.92), 16);
                }
            }
            CombatEvent::Kill { id, exp, levels } => {
                let npc = state_by_id.get(&id).copied();
                if let Some((_, _, _, _, _, _, tpl, _)) = npc {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Dead);
                    }
                }
                // Same column, stacked: level-up sits above EXP so the two lines stay centered.
                let player_wy = -player_pos.y * 0.5;
                if exp > 0 {
                    let (fx, fy) = if levels > 0 {
                        (player_pos.x, player_wy)
                    } else if let Some((_, _, _, _, nx, ny, _, _)) = npc {
                        (nx as f32, -(ny as f32) * 0.5)
                    } else {
                        (player_pos.x, player_wy)
                    };
                    spawn_float(fx, fy + 88.0, format!("+{exp} EXP"), Color::srgb(0.45, 1.0, 0.45), 16);
                }
                if levels > 0 {
                    spawn_float(player_pos.x, player_wy + 108.0, "THĂNG CẤP!".into(), Color::srgb(1.0, 0.88, 0.2), 16);
                }
            }
            CombatEvent::PlayerHit { npc_id, dmg } => {
                if let Ok(mut p) = player_q.single_mut() {
                    p.hurt_flash_t = 0.22;
                    p.sitting = false;
                }
                audio.play_player_oneshot(PlayerAction::Hurt);
                if let Some(&(_, _, _, _, _, _, tpl, _)) = state_by_id.get(&npc_id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Attack);
                    }
                }
                if dmg > 0 && state_by_id.contains_key(&npc_id) {
                    spawn_float(player_pos.x, -player_pos.y * 0.5 + 84.0, format!("-{dmg}"), Color::srgb(1.0, 0.22, 0.22), 14);
                }
            }
            CombatEvent::PlayerMiss { npc_id } => {
                if let Some(&(_, _, _, _, _, _, tpl, _)) = state_by_id.get(&npc_id) {
                    if let Some(res) = tables.res_type(tpl) {
                        audio.play_npc_action(res, NpcAction::Attack);
                    }
                }
                spawn_float(player_pos.x, -player_pos.y * 0.5 + 84.0, "Miss".into(), Color::srgb(0.80, 0.90, 1.0), 16);
            }
        }
    }
}

fn interpolate_npcs(time: Res<Time>, mut q: Query<(&mut NpcMark, &mut Transform)>) {
    let dt = time.delta_secs().min(0.05);
    for (mut mark, mut tf) in &mut q {
        let target = Vec2::new(mark.x as f32, mark.y as f32);
        let delta = target - mark.render_pos;
        let dist = delta.length();
        if dist <= 0.5 {
            mark.render_pos = target;
        } else {
            // Mirror `KNpc::ServeMove`: steady constant-velocity step toward destination
            // (with gentle catch-up only if far behind), eliminating rubbery ease-out stops.
            let catchup = if dist > 48.0 { (dist / 48.0).min(2.5) } else { 1.0 };
            let max_step = mark.move_speed.max(50.0) * catchup * dt;
            if max_step >= dist {
                mark.render_pos = target;
            } else {
                mark.render_pos += (delta / dist) * max_step;
            }
        }
        tf.translation = Vec3::new(
            mark.render_pos.x,
            -mark.render_pos.y * 0.5,
            world::depth(mark.render_pos.y * 0.5),
        );
    }
}

fn map_obj_label_color(hovered: bool) -> Color {
    if hovered {
        Color::srgb(0.55, 1.0, 0.55)
    } else {
        Color::srgb(1.0, 0.94, 0.55)
    }
}

fn sync_map_objs(
    mut commands: Commands,
    mut map_objs: ResMut<MapObjs>,
    obj_cat: Res<ObjCatalog>,
    files: Res<Files>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut label_q: Query<(&MapObjLabel, &mut WorldText)>,
) {
    if let Some(list) = map_objs.fresh.take() {
        let wanted: HashSet<u32> = list.iter().map(|o| o.id).collect();
        map_objs.active.retain(|id, e| {
            if wanted.contains(id) {
                true
            } else {
                commands.entity(*e).despawn();
                false
            }
        });
        map_objs.positions.clear();
        map_objs.cursors.clear();
        for o in &list {
            map_objs.positions.insert(o.id, Vec2::new(o.x as f32, o.y as f32));
            if let Some(&mode) = obj_cat.cursors.get(&o.data_id) {
                map_objs.cursors.insert(o.id, mode);
            }
        }

        for o in &list {
            if map_objs.active.contains_key(&o.id) {
                continue;
            }
            let base_color = map_obj_label_color(map_objs.hovered_obj == Some(o.id));
            let spr_info = obj_cat
                .images
                .get(&o.data_id)
                .and_then(|p| files.spr(p).map(|spr| (p.clone(), spr)));
            let label_y = spr_info
                .as_ref()
                .and_then(|(_, spr)| {
                    let dirs = (spr.directions as usize).max(1);
                    let fpd = (spr.frames.len() / dirs).max(1);
                    let dir_idx = (o.dir.max(0) as usize) % dirs;
                    let frame_idx = (dir_idx * fpd).min(spr.frames.len().saturating_sub(1));
                    let (_, cy) = spr.ref_spot();
                    let f = spr.frame(frame_idx)?;
                    Some(((cy - f.offset_y as i32) as f32 + 12.0).clamp(55.0, 120.0))
                })
                .or_else(|| obj_cat.heights.get(&o.data_id).copied())
                .unwrap_or(75.0);
            let e = commands
                .spawn((
                    Transform::from_xyz(
                        o.x as f32,
                        -(o.y as f32) * 0.5,
                        world::depth(o.y as f32 * 0.5) - 0.0001,
                    ),
                    Visibility::Visible,
                    MapObjRoot,
                ))
                .with_children(|parent| {
                    if let Some((ref path, spr)) = spr_info {
                        let dirs = (spr.directions as usize).max(1);
                        let fpd = (spr.frames.len() / dirs).max(1);
                        let dir_idx = (o.dir.max(0) as usize) % dirs;
                        let frame_idx = (dir_idx * fpd).min(spr.frames.len().saturating_sub(1));
                        let mut sp = Sprite::default();
                        let mut tf = Transform::default();
                        let mut vis = Visibility::Hidden;
                        apply_spr_frame(
                            &spr,
                            path,
                            frame_idx,
                            0.0,
                            &mut cache,
                            &mut images,
                            &mut sp,
                            &mut tf,
                            &mut vis,
                        );
                        parent.spawn((sp, bevy::sprite::Anchor::TOP_LEFT, tf, vis));
                    } else {
                        parent.spawn((
                            Sprite::from_color(base_color, Vec2::new(16.0, 16.0)),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, 8.0, 0.0),
                        ));
                    }
                    parent.spawn((
                        WorldText::new(o.name.clone(), 12, base_color),
                        Transform::from_xyz(0.0, label_y, 148.0),
                        MapObjLabel { id: o.id },
                    ));
                })
                .id();
            map_objs.active.insert(o.id, e);
        }
    }

    for (lbl, mut label) in &mut label_q {
        recolor(&mut label, map_obj_label_color(map_objs.hovered_obj == Some(lbl.id)));
    }
}

/// `KObjSet::MakeObjItemInfo` (`0x080be550`) picks the entry of `ObjNameColor.ini`; money has
/// entry 0. The mouse does not change the colour.
fn drop_label_color(is_money: bool, quality: u8) -> Color {
    match quality {
        _ if is_money => Color::WHITE,
        0 => Color::WHITE,
        1 => Color::srgb_u8(100, 100, 255),
        3 => Color::srgb_u8(188, 64, 255),
        _ => Color::srgb_u8(234, 189, 11),
    }
}

fn sync_ground_drops(
    mut commands: Commands,
    mut loot: ResMut<GroundLoot>,
    obj_cat: Res<ObjCatalog>,
    files: Res<Files>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
) {
    if let Some(list) = loot.fresh.take() {
        let wanted: HashSet<u32> = list.iter().map(|d| d.id).collect();
        loot.active.retain(|id, e| {
            if wanted.contains(id) {
                true
            } else {
                commands.entity(*e).despawn();
                false
            }
        });
        loot.positions.clear();
        loot.meta.clear();
        for d in &list {
            loot.positions.insert(d.id, Vec2::new(d.x as f32, d.y as f32));
            loot.meta.insert(d.id, (d.is_money, d.quality));
        }

        for d in &list {
            if loot.active.contains_key(&d.id) {
                continue;
            }
            let img_opt = obj_cat
                .images
                .get(&d.obj_idx)
                .and_then(|p| files.spr(p).and_then(|spr| cache.get_or_insert(&mut images, p, &spr, 0)));
            let base_color = drop_label_color(d.is_money, d.quality);
            let e = commands
                .spawn((
                    Transform::from_xyz(
                        d.x as f32,
                        -(d.y as f32) * 0.5,
                        world::depth(d.y as f32 * 0.5) - 0.0002,
                    ),
                    Visibility::Visible,
                    GroundDropRoot,
                ))
                .with_children(|parent| {
                    if let Some(img) = img_opt {
                        parent.spawn((
                            Sprite::from_image(img),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, 6.0, 0.0),
                        ));
                    } else {
                        parent.spawn((
                            Sprite::from_color(base_color, Vec2::new(12.0, 12.0)),
                            bevy::sprite::Anchor::CENTER,
                            Transform::from_xyz(0.0, 6.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                        ));
                    }
                    parent.spawn((
                        WorldText::new(d.name.clone(), 12, base_color),
                        Transform::from_xyz(0.0, 24.0, 145.0),
                    ));
                })
                .id();
            loot.active.insert(d.id, e);
        }
    }
}

/// `KNpc::PaintLife` (KNpc.cpp:57-58, 3758-3813):
/// kích thước 38x3, màu xanh >= 50%, vàng >= 25%, đỏ < 25%, phần trống xám rgb(128, 128, 128).
const SHOW_LIFE_WIDTH: f32 = 38.0;
const SHOW_LIFE_HEIGHT: f32 = 3.0;
const LIFE_EMPTY_COLOR: Color = Color::srgb(128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0);

fn paint_life_color(ratio: f32) -> Color {
    if ratio >= 0.5 {
        Color::srgb(0.0, 1.0, 0.0)
    } else if ratio >= 0.25 {
        Color::srgb(1.0, 1.0, 0.0)
    } else {
        Color::srgb(1.0, 0.0, 0.0)
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct OverheadToggleParams<'w> {
    f: Res<'w, Form>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    chat: ResMut<'w, chat_ui::ChatState>,
    minimap: Res<'w, minimap::MinimapState>,
    p0: Res<'w, p0_ui::P0State>,
    dialog: Res<'w, dialog_ui::DialogState>,
    options_ui: Res<'w, options_ui::OptionsUi>,
    esc: Res<'w, esc_menu::EscMenuState>,
    options: ResMut<'w, options::Options>,
}

fn apply_overhead_toggle_keys(
    keys: &ButtonInput<KeyCode>,
    typing: bool,
    blocked: bool,
    options: &mut options::Options,
) -> (bool, bool) {
    if typing || blocked {
        return (false, false);
    }
    let set = options.shortcut_set;
    let toggled_name = hotkeys::is_action_pressed(keys, set, hotkeys::HotkeyAction::TogglePlayerName);
    let toggled_life = hotkeys::is_action_pressed(keys, set, hotkeys::HotkeyAction::TogglePlayerLife);
    if toggled_name {
        options.show_player_name = !options.show_player_name;
    }
    if toggled_life {
        options.show_player_life = !options.show_player_life;
    }
    (toggled_name, toggled_life)
}

fn toggle_player_overhead_keys(mut p: OverheadToggleParams) {
    if !p.f.in_game {
        return;
    }
    let blocked = p.minimap.blocks_keyboard()
        || p.p0.blocks_keyboard()
        || p.dialog.open
        || p.dialog.dead
        || p.options_ui.open
        || p.esc.open;
    let (tn, tl) = apply_overhead_toggle_keys(&p.keys, p.chat.typing, blocked, &mut p.options);
    if tn || tl {
        p.options.save();
    }
    let (name_key, life_key) = hotkeys::overhead_key_labels(p.options.shortcut_set);
    if tn {
        p.chat.push_sys(if p.options.show_player_name {
            format!("Đã bật hiển thị tên người chơi ({name_key}).")
        } else {
            format!("Đã tắt hiển thị tên người chơi ({name_key}).")
        });
    }
    if tl {
        p.chat.push_sys(if p.options.show_player_life {
            format!("Đã bật hiển thị thanh máu người chơi ({life_key}).")
        } else {
            format!("Đã tắt hiển thị thanh máu người chơi ({life_key}).")
        });
    }
}

/// Base heights above feet (`KNpc::PaintLife`) and head-top lift measured from SHXT 2006
/// sprites (`MA_HD_*_ST01`/`FM_HD_*_ST01` vs `MA_HD_*_RD01`/`FM_HD_*_RD01`: +20..22 px).
const PLAYER_HP_BASE_Y: f32 = 71.0;
const PLAYER_NAME_BASE_Y: f32 = 82.0;
const PLAYER_HORSE_LIFT: f32 = 22.0;
const PLAYER_SIT_DROP: f32 = 26.0;

/// Computes local `(hp_y, name_y)` above a player's feet for `(horse, sit_drop, jump_h)`.
/// Sitting cannot apply while mounted, so `sit_drop` is ignored when `horse == true`.
fn player_overhead_y(horse: bool, sit_drop: f32, jump_h: f32) -> (f32, f32) {
    let lift = if horse { PLAYER_HORSE_LIFT } else { 0.0 };
    let drop = if horse { 0.0 } else { sit_drop.max(0.0) };
    let delta = lift - drop + jump_h;
    (PLAYER_HP_BASE_Y + delta, PLAYER_NAME_BASE_Y + delta)
}

fn sync_player_hp_bar(
    f: Res<Form>,
    stats: Res<hud_ui::PlayerStats>,
    options: Res<options::Options>,
    player_res: Res<PlayerRes>,
    player_q: Query<&Player>,
    mut bg_q: Query<(&mut Transform, &mut Visibility), (With<PlayerHpBg>, Without<PlayerHpFill>, Without<PlayerNameTag>)>,
    mut fill_q: Query<(&PlayerHpFill, &mut Sprite, &mut Transform, &mut Visibility), (Without<PlayerHpBg>, Without<PlayerNameTag>)>,
    mut name_q: Query<(&mut Transform, &mut WorldText, &mut Visibility), (With<PlayerNameTag>, Without<PlayerHpBg>, Without<PlayerHpFill>)>,
) {
    if !f.in_game {
        return;
    }
    let (sit_drop, jump_h) = player_q
        .single()
        .map(|p| {
            let sit = if p.sitting && !p.moving && p.attack_anim_t <= 0.0 && p.jump.is_none() {
                let frac = (p.anim_t / player_res.cycle_secs(PlayerAction::Sit).max(0.1)).clamp(0.0, 1.0);
                if frac >= 0.8 { PLAYER_SIT_DROP } else { 0.0 }
            } else {
                0.0
            };
            let jh = p.jump.as_ref().map(JumpMotion::height).unwrap_or(0.0);
            (sit, jh)
        })
        .unwrap_or((0.0, 0.0));
    let (hp_y, name_y) = player_overhead_y(stats.horse, sit_drop, jump_h);
    for (mut tf, mut vis) in &mut bg_q {
        tf.translation.y = hp_y;
        *vis = if options.show_player_life {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let name_color = hud_ui::camp_name_color(stats.cur_camp);
    for (mut tf, mut tc, mut vis) in &mut name_q {
        tf.translation.y = name_y;
        recolor(&mut tc, name_color);
        *vis = if options.show_player_name {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let ratio = (stats.hp as f32 / stats.hp_max.max(1) as f32).clamp(0.0, 1.0);
    let color = paint_life_color(ratio);
    for (fill, mut sp, mut tf, mut vis) in &mut fill_q {
        tf.translation.y = hp_y;
        *vis = if options.show_player_life && stats.hp > 0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        sp.custom_size = Some(Vec2::new((fill.max_w * ratio).max(1.0), SHOW_LIFE_HEIGHT));
        sp.color = color;
    }
}

fn animate_npcs(
    time: Res<Time>,
    files: Res<Files>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut q: Query<(&mut NpcAnim, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut anim, mut sp, mut tf, mut vis) in &mut q {
        // Mirrors `KNpc::ProcessState` (`0x0809f6f0`):
        // - Stun (bit 4): stop all action/animation.
        // - Cold/Freeze (bit 2): skip every odd frame -> 1/2 animation speed.
        let eff_dt = if anim.action != NpcAction::Dead && (anim.status_flags & 4) != 0 {
            0.0
        } else if anim.action != NpcAction::Dead && (anim.status_flags & 2) != 0 {
            dt * 0.5
        } else {
            dt
        };
        anim.anim_t += eff_dt;
        let Some(spr) = files.spr(&anim.path) else { continue };
        let dirs = anim.dirs.max(spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let dir = if let Some(d) = anim.facing_dir {
            d % dirs
        } else if anim.cur_frame >= 0 {
            (anim.cur_frame as usize / fpd) % dirs
        } else {
            0
        };
        let local_frame = if anim.action == NpcAction::Dead {
            ((anim.anim_t / anim.frame_secs) as usize).min(fpd - 1)
        } else {
            (((anim.anim_t + anim.phase) / anim.frame_secs) as usize) % fpd
        };
        let frame_idx = dir * fpd + local_frame;
        apply_spr_frame(&spr, &anim.path, frame_idx, 0.0, &mut cache, &mut images, &mut sp, &mut tf, &mut vis);
        // Apply elemental status tint (bit 0 = Poison dark tint, bit 1 = Cold blue tint)
        if (anim.status_flags & 1) != 0 {
            sp.color = Color::srgb(0.18, 0.24, 0.18);
        } else if (anim.status_flags & 2) != 0 {
            sp.color = Color::srgb(0.65, 0.85, 1.0);
        } else {
            sp.color = Color::WHITE;
        }
    }
}

fn animate_floating_text(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut FloatingText, &mut Transform, &mut WorldText)>,
) {
    let dt = time.delta_secs();
    for (e, mut ft, mut tf, mut label) in &mut q {
        ft.ttl -= dt;
        if ft.ttl <= 0.0 {
            commands.entity(e).despawn();
        } else {
            tf.translation.y += 50.0 * dt;
            let u = (ft.ttl / ft.max_ttl).clamp(0.0, 1.0);
            let a = (u * 2.2).min(1.0);
            label.color = label.color.with_alpha(a);
        }
    }
}

/// "Thoát game" in the Esc menu: leave the GameServer and go back to the login screen,
/// like the original `KUiESCDlg` exit button (`GOI_EXIT_GAME` + `KUiInit::OpenWindow`).
/// Runs in `PostUpdate`, after every `Update` command has been applied.
fn return_to_login(world: &mut World) {
    if !world.resource::<esc_menu::EscMenuState>().exit_requested {
        return;
    }

    // The GameServer saves and unlocks the role when it gets "quit".
    let bishop_addr = world.resource::<Form>().bishop_addr.clone();
    {
        let net = world.resource::<Net>();
        let _ = net.tx.send("quit".into());
        let _ = net.tx.send(format!("::connect {bishop_addr}"));
        let _ = net.tx.send(SKIP_ECHO.into());
    }

    // Despawn everything spawned since entering the game (map, NPCs, player, in-game UI).
    let keep = std::mem::take(&mut world.resource_mut::<PreGameEntities>().0);
    let mut roots = world.query_filtered::<Entity, (
        Without<ChildOf>,
        Without<Window>,
        Without<bevy::window::Monitor>,
        Without<Camera>,
        Without<bevy::ecs::observer::Observer>,
        // Bevy keeps each resource on an entity of its own.
        Without<bevy::ecs::resource::IsResource>,
    )>();
    let doomed: Vec<Entity> = roots.iter(world).filter(|e| !keep.contains(e)).collect();
    for e in doomed {
        if let Ok(em) = world.get_entity_mut(e) {
            em.despawn();
        }
    }
    let mut cams = world.query_filtered::<&mut Transform, With<Camera2d>>();
    for mut t in cams.iter_mut(world) {
        t.translation = Vec3::ZERO;
    }

    // Per-session state back to its startup value. Static catalogs and caches stay loaded.
    world.insert_resource(Sync::default());
    world.insert_resource(NpcRegistry::default());
    world.insert_resource(RemotePlayers::default());
    world.insert_resource(hud_ui::PlayerStats::default());
    world.insert_resource(hud_ui::InGameUiState::default());
    world.insert_resource(hud_ui::HudActions::default());
    world.insert_resource(minimap::MinimapState::default());
    world.insert_resource(pathfind::PathGrid::default());
    world.insert_resource(inv_ui::InventoryState::default());
    world.insert_resource(MapObjs::default());
    world.insert_resource(GroundLoot::default());
    world.insert_resource(dialog_ui::DialogState::default());
    world.insert_resource(quest_ui::QuestJournalState::default());
    world.insert_resource(rank_ui::RankState::default());
    world.insert_resource(jx_features::WorldMapState::default());
    world.insert_resource(jx_features::ShopState::default());
    world.insert_resource(chat_ui::ChatState::default());
    world.insert_resource(p0_ui::P0State::default());
    world.insert_resource(ui_manager::UiPointerState::default());
    world.insert_resource(window_drag::MovedWindows::default());
    world.insert_resource(world::MapView::default());
    world.insert_resource(esc_menu::EscMenuState::default());
    world.insert_resource(team_ui::TeamState::default());
    if let Some(mut remote) = world.get_resource_mut::<RemotePlayers>() {
        remote.revenge = None;
    }
    world.insert_resource(char_ui::CharSelectState::default());
    if let Some(mut nh) = world.get_resource_mut::<hud_ui::NetHealth>() {
        nh.reset();
    }

    {
        let mut f = world.resource_mut::<Form>();
        f.in_game = false;
        f.started = false;
        f.spawn = None;
        f.role.clear();
        f.account.clear();
        f.password.clear();
        f.incoming_roles.clear();
        f.auto_enter = false;
        f.handoff_in_flight = false;
        f.reauth_after_handoff_fail = false;
        f.skip_echoes += 1;
        f.notice = None;
        f.phase = char_ui::LoginPhase::Login;
    }

    let mut audio = world.resource_mut::<audio::Audio>();
    audio.play_ui(audio::UiSound::WndOpenClose);
    audio.play_title_music();
}

fn autologin(mut f: ResMut<Form>, net: Res<Net>) {
    f.frame += 1;
    if f.frame == 30 {
        if let Some((a, p)) = f.auto.take() {
            f.account = a;
            f.password = p;
            f.auto_enter = std::env::var("JX_PHASE").as_deref() != Ok("select")
                && (std::env::var_os("JX_SHOT").is_some() || std::env::var_os("JX_AUTOENTER").is_some());
            pregame_ui::submit(&mut f, &net);
        }
    }
}

fn shot(
    mut commands: Commands,
    mut f: ResMut<Form>,
    view: Res<world::MapView>,
    registry: Res<NpcRegistry>,
    stats: Res<hud_ui::PlayerStats>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("JX_SHOT") else { return };
    let ready = if std::env::var("JX_PHASE").as_deref() == Ok("select") {
        f.phase == char_ui::LoginPhase::CharSelect || (f.frame > 200 && f.notice.is_some())
    } else if std::env::var("JX_AUTOLOGIN").is_ok() {
        f.in_game && view.loaded.len() >= 9 && !registry.active.is_empty() && stats.synced && !stats.skills.is_empty()
    } else {
        f.frame > 60
    };
    if f.shot_at.is_none() && ready {
        f.shot_at = Some(f.frame + 20);
    }
    if !f.shot_taken && f.shot_at.is_some_and(|s| f.frame >= s) {
        f.shot_taken = true;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if f.shot_at.is_some_and(|s| f.frame > s + 30) {
        exit.write(AppExit::Success);
    }
    if f.frame > 1500 {
        exit.write(AppExit::Success);
    }
}

fn fnv1a_acct(acct: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for b in acct.trim().to_ascii_lowercase().as_bytes() {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

fn sync_remote_players(
    mut commands: Commands,
    f: Res<Form>,
    stats: Res<hud_ui::PlayerStats>,
    catalog: Res<hud_ui::SkillCatalog>,
    audio: Res<audio::Audio>,
    mut remote: ResMut<RemotePlayers>,
    mut actions: ResMut<hud_ui::HudActions>,
    mut player_q: Query<&mut Player>,
    mut marks: Query<&mut RemotePlayerMark>,
) {
    if !f.in_game {
        return;
    }
    let leaves: Vec<u32> = std::mem::take(&mut remote.pending_leaves);
    for id in leaves {
        remote.positions.remove(&id);
        remote.render_positions.remove(&id);
        remote.camps.remove(&id);
        remote.pk_modes.remove(&id);
        remote.status_flags.remove(&id);
        remote.hps.remove(&id);
        remote.curses.remove(&id);
        remote.dead.remove(&id);
        if let Some(ent) = remote.active.remove(&id) {
            commands.entity(ent).despawn();
        }
    }
    let moves = std::mem::take(&mut remote.pending_moves);
    for (id, pos, mstate, rs, dir) in moves {
        remote.positions.insert(id, pos);
        if let Some(&ent) = remote.active.get(&id) {
            if let Ok(mut m) = marks.get_mut(ent) {
                if (pos - m.target_pos).length() > 2.0 {
                    m.move_grace = 0.22;
                }
                if m.jump.is_none() {
                    m.target_pos = pos;
                }
                m.mstate = mstate;
                m.run_speed = rs;
                m.dir = dir;
            }
        }
    }
    let jumps = std::mem::take(&mut remote.pending_jumps);
    for (id, jm, dir) in jumps {
        let end = jm.end;
        remote.positions.insert(id, end);
        if let Some(&ent) = remote.active.get(&id) {
            if let Ok(mut m) = marks.get_mut(ent) {
                m.target_pos = end;
                m.render_pos = jm.start;
                m.dir = dir;
                m.anim_t = 0.0;
                m.move_grace = 0.0;
                m.mstate = "stand".to_string();
                m.jump = Some(jm);
                m.action_anim = None;
            }
        }
    }
    for (sid, pos) in std::mem::take(&mut remote.pending_mhit) {
        actions.pending_hit_impacts.push((sid, pos));
    }
    let casts = std::mem::take(&mut remote.pending_casts);
    let my_id = fnv1a_acct(&f.account);
    for (id, act_str, dir, skill_id, dur, src, dst, srv) in casts {
        let meta_opt = catalog.0.get(&skill_id);
        if id == my_id {
            if let Ok(mut p) = player_q.single_mut() {
                let act = if act_str == "hurt" {
                    PlayerAction::Hurt
                } else if let Some(meta) = meta_opt {
                    let a = meta.cast_action(stats.ranged_weapon, p.attack_swing_seq);
                    p.attack_swing_seq = p.attack_swing_seq.wrapping_add(1);
                    a
                } else {
                    match act_str.as_str() {
                        "attack" => {
                            let a = if p.attack_swing_seq % 2 == 0 {
                                PlayerAction::Attack
                            } else {
                                PlayerAction::Attack2
                            };
                            p.attack_swing_seq = p.attack_swing_seq.wrapping_add(1);
                            a
                        }
                        "attack2" => PlayerAction::Attack2,
                        _ => PlayerAction::Magic,
                    }
                };
                if act != PlayerAction::Hurt || p.attack_anim_t <= 0.0 {
                    p.attack_anim_action = Some(act);
                    p.attack_anim_t = dur.max(0.12);
                    p.attack_anim_dur = dur.max(0.12);
                    p.attack_anim_init = false;
                    p.anim_t = 0.0;
                    if act != PlayerAction::Hurt {
                        p.dir = dir;
                        let has_cast_snd = meta_opt.is_some_and(|m| !m.cast_snd(stats.sex).is_empty());
                        if matches!(act, PlayerAction::Attack | PlayerAction::Attack2) || !has_cast_snd {
                            p.pending_oneshot_sfx = Some(act);
                        }
                    } else {
                        p.pending_oneshot_sfx = Some(PlayerAction::Hurt);
                    }
                }
            }
        } else if let Some(&ent) = remote.active.get(&id) {
            if let Ok(mut m) = marks.get_mut(ent) {
                if m.mstate != "dead" && m.jump.is_none() {
                    let is_ranged = m.weapon.is_some_and(|(d, _, _)| d == 1);
                    let act = if act_str == "hurt" {
                        PlayerAction::Hurt
                    } else if let Some(meta) = meta_opt {
                        let a = meta.cast_action(is_ranged, m.swing_seq as u32);
                        m.swing_seq = m.swing_seq.wrapping_add(1);
                        a
                    } else {
                        match act_str.as_str() {
                            "attack" => {
                                let a = if m.swing_seq % 2 == 0 {
                                    PlayerAction::Attack
                                } else {
                                    PlayerAction::Attack2
                                };
                                m.swing_seq = m.swing_seq.wrapping_add(1);
                                a
                            }
                            "attack2" => PlayerAction::Attack2,
                            _ => PlayerAction::Magic,
                        }
                    };
                    if act != PlayerAction::Hurt || m.action_anim.is_none() {
                        m.action_anim = Some((act, 0.0, dur.max(0.12)));
                    }
                    if act != PlayerAction::Hurt {
                        m.dir = dir;
                        let has_cast_snd = meta_opt.is_some_and(|m_meta| !m_meta.cast_snd(m.sex).is_empty());
                        if matches!(act, PlayerAction::Attack | PlayerAction::Attack2) || !has_cast_snd {
                            audio.play_player_oneshot_for(act, m.sex, m.horse);
                        }
                    } else {
                        audio.play_player_oneshot_for(PlayerAction::Hurt, m.sex, m.horse);
                    }
                }
            }
        }
        if act_str != "hurt" && skill_id > 0 {
            if srv {
                actions.pending_cast_effects.push((skill_id, src, dst));
            } else {
                actions.pending_missiles.push((skill_id, src, dst));
            }
        }
    }
    let Some(list) = remote.fresh.take() else {
        return;
    };
    let mut seen: HashSet<u32> = HashSet::with_capacity(list.len());
    for rp in list {
        seen.insert(rp.id);
        let pos = Vec2::new(rp.x as f32, rp.y as f32);
        remote.positions.insert(rp.id, pos);
        if let Some(&ent) = remote.active.get(&rp.id) {
            if let Ok(mut m) = marks.get_mut(ent) {
                if m.jump.is_none() {
                    let delta = pos - m.target_pos;
                    if delta.length() > 2.0 {
                        m.move_grace = 0.22;
                    }
                    m.target_pos = pos;
                    m.dir = rp.dir;
                }
                m.horse = rp.horse;
                m.mstate = rp.mstate;
                m.run_speed = rp.run_speed;
                m.helm = rp.helm;
                m.armor = rp.armor;
                m.weapon = rp.weapon;
                m.helm_gold = rp.helm_gold;
                m.armor_gold = rp.armor_gold;
                m.weapon_gold = rp.weapon_gold;
                m.sex = rp.sex;
            }
            continue;
        }
        remote.render_positions.insert(rp.id, pos);
        let init_sit = if rp.mstate == "sit" { PLAYER_SIT_DROP } else { 0.0 };
        let (hp_y, name_y) = player_overhead_y(rp.horse, init_sit, 0.0);
        let ent = commands
            .spawn((
                Transform::from_xyz(pos.x, -pos.y / 2.0, world::depth(pos.y / 2.0) + 0.0001),
                Visibility::Visible,
                RemotePlayerMark {
                    id: rp.id,
                    target_pos: pos,
                    render_pos: pos,
                    horse: rp.horse,
                    mstate: rp.mstate,
                    run_speed: rp.run_speed,
                    helm: rp.helm,
                    armor: rp.armor,
                    weapon: rp.weapon,
                    helm_gold: rp.helm_gold,
                    armor_gold: rp.armor_gold,
                    weapon_gold: rp.weapon_gold,
                    sex: rp.sex,
                    dir: rp.dir,
                    anim_t: 0.0,
                    move_grace: 0.0,
                    jump: None,
                    action_anim: None,
                    swing_seq: 0,
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    Sprite::default(),
                    bevy::sprite::Anchor::TOP_LEFT,
                    Transform::default(),
                    Visibility::Hidden,
                    RemotePlayerShadow(rp.id),
                ));
                for part_id in PLAYER_PARTS {
                    parent.spawn((
                        Sprite::default(),
                        bevy::sprite::Anchor::TOP_LEFT,
                        Transform::default(),
                        Visibility::Hidden,
                        RemotePlayerPart(rp.id, part_id),
                    ));
                }
                parent.spawn((
                    Sprite {
                        color: LIFE_EMPTY_COLOR,
                        custom_size: Some(Vec2::new(SHOW_LIFE_WIDTH, SHOW_LIFE_HEIGHT)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, hp_y, 149.0),
                    Visibility::Hidden,
                    RemotePlayerHpBg(rp.id),
                ));
                parent.spawn((
                    Sprite {
                        color: Color::srgb(0.0, 1.0, 0.0),
                        custom_size: Some(Vec2::new(SHOW_LIFE_WIDTH, SHOW_LIFE_HEIGHT)),
                        ..default()
                    },
                    bevy::sprite::Anchor::CENTER_LEFT,
                    Transform::from_xyz(-SHOW_LIFE_WIDTH * 0.5, hp_y, 150.0),
                    Visibility::Hidden,
                    RemotePlayerHpFill(rp.id),
                ));
                parent.spawn((
                    WorldText::new(rp.name.clone(), 12, hud_ui::camp_name_color(rp.camp)),
                    bevy::sprite::Anchor::BOTTOM_CENTER,
                    Transform::from_xyz(0.0, name_y, 150.0),
                    RemotePlayerName(rp.id),
                ));
            })
            .id();
        remote.active.insert(rp.id, ent);
    }

    let gone: Vec<u32> = remote
        .active
        .keys()
        .copied()
        .filter(|id| !seen.contains(id))
        .collect();
    for id in gone {
        remote.positions.remove(&id);
        remote.render_positions.remove(&id);
        remote.camps.remove(&id);
        remote.pk_modes.remove(&id);
        remote.status_flags.remove(&id);
        remote.hps.remove(&id);
        remote.curses.remove(&id);
        remote.dead.remove(&id);
        if let Some(ent) = remote.active.remove(&id) {
            commands.entity(ent).despawn();
        }
    }
}

/// Why I cannot attack another player, `None` when I can: the rules of `pk::relation` on the server.
fn pvp_block(
    stats: &hud_ui::PlayerStats,
    camp: i32,
    pk_mode: u8,
    revenge: bool,
    same_party: bool,
) -> Option<&'static str> {
    const FREE: i32 = 4;
    const EVENT: i32 = 6;
    let my_camp = if stats.cur_camp != 0 { stats.cur_camp } else { stats.camp };
    if revenge {
        None
    } else if my_camp == 0 || camp == 0 {
        Some("Người chơi chữ trắng không thể PK!")
    } else if stats.pk_mode == 2 && my_camp != camp {
        // Đồ sát: every other camp, also people in Luyện công.
        None
    } else if stats.pk_mode == 0 {
        Some("Đang ở chế độ Luyện công, không thể tấn công người chơi khác!")
    } else if same_party {
        Some("Không thể tấn công đồng đội!")
    } else if my_camp == EVENT || camp == EVENT {
        Some("Không thể tấn công người chơi này!")
    } else if my_camp == camp && camp != FREE {
        Some("Hai người cùng màu không thể tấn công nhau!")
    } else if pk_mode == 0 {
        Some("Đối phương đang ở chế độ Luyện công, không thể tấn công ở chế độ Chiến đấu!")
    } else {
        None
    }
}

fn sync_remote_player_name_colors(
    stats: Res<hud_ui::PlayerStats>,
    options: Res<options::Options>,
    remote: Res<RemotePlayers>,
    team: Res<team_ui::TeamState>,
    marks: Query<&RemotePlayerMark, (Without<RemotePlayerName>, Without<RemotePlayerHpBg>, Without<RemotePlayerHpFill>)>,
    mut labels: Query<(&RemotePlayerName, &mut Transform, &mut WorldText, &mut Visibility), (Without<RemotePlayerHpBg>, Without<RemotePlayerHpFill>)>,
    mut hp_bgs: Query<(&RemotePlayerHpBg, &mut Transform, &mut Visibility), (Without<RemotePlayerHpFill>, Without<RemotePlayerName>)>,
    mut hp_fills: Query<(&RemotePlayerHpFill, &mut Transform, &mut Sprite, &mut Visibility), (Without<RemotePlayerHpBg>, Without<RemotePlayerName>)>,
) {
    let can_fight = |id: u32, camp: i32, other_pk: u8| -> bool {
        stats.fight_state != 0
            && pvp_block(&stats, camp, other_pk, remote.revenge == Some(id), team.has_member(id)).is_none()
    };
    let mut overhead: HashMap<u32, (f32, f32)> = HashMap::new();
    for m in &marks {
        let sit_drop = if m.mstate == "sit" { PLAYER_SIT_DROP } else { 0.0 };
        // Remote jump height is already applied to the parent `RemotePlayerMark` transform.
        overhead.insert(m.id, player_overhead_y(m.horse, sit_drop, 0.0));
    }
    for (name, mut tf, mut label, mut vis) in &mut labels {
        let camp = remote.camps.get(&name.0).copied().unwrap_or(0);
        recolor(&mut label, hud_ui::camp_name_color(camp));
        if let Some(&(_, name_y)) = overhead.get(&name.0) {
            tf.translation.y = name_y;
        }
        *vis = if options.show_player_name {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (bg, mut tf, mut vis) in &mut hp_bgs {
        let camp = remote.camps.get(&bg.0).copied().unwrap_or(0);
        let other_pk = remote.pk_modes.get(&bg.0).copied().unwrap_or(0);
        let dead = remote.dead.contains(&bg.0);
        if let Some(&(hp_y, _)) = overhead.get(&bg.0) {
            tf.translation.y = hp_y;
        }
        *vis = if options.show_player_life && !dead && !can_fight(bg.0, camp, other_pk) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (fill, mut tf, mut sp, mut vis) in &mut hp_fills {
        let camp = remote.camps.get(&fill.0).copied().unwrap_or(0);
        let other_pk = remote.pk_modes.get(&fill.0).copied().unwrap_or(0);
        let dead = remote.dead.contains(&fill.0);
        if let Some(&(hp_y, _)) = overhead.get(&fill.0) {
            tf.translation.y = hp_y;
        }
        if options.show_player_life && !dead && !can_fight(fill.0, camp, other_pk) {
            let (hp, hp_max) = remote.hps.get(&fill.0).copied().unwrap_or((1, 1));
            let ratio = (hp.max(0) as f32 / hp_max.max(1) as f32).clamp(0.0, 1.0);
            sp.custom_size = Some(Vec2::new(SHOW_LIFE_WIDTH * ratio, SHOW_LIFE_HEIGHT));
            sp.color = paint_life_color(ratio);
            *vis = if ratio > 0.0 { Visibility::Visible } else { Visibility::Hidden };
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn animate_remote_players(
    time: Res<Time>,
    f: Res<Form>,
    files: Res<Files>,
    player_res: Res<PlayerRes>,
    mut remote: ResMut<RemotePlayers>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut marks: Query<
        (&mut RemotePlayerMark, &mut Transform),
        (Without<RemotePlayerPart>, Without<RemotePlayerShadow>),
    >,
    mut shadows: Query<
        (&RemotePlayerShadow, &mut Sprite, &mut Transform, &mut Visibility),
        Without<RemotePlayerPart>,
    >,
    mut parts: Query<
        (&RemotePlayerPart, &mut Sprite, &mut Transform, &mut Visibility),
        Without<RemotePlayerShadow>,
    >,
) {
    if !f.in_game {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let mut state_map: HashMap<u32, (PlayerAction, usize, f32, bool, npcres::PlayerAppearance)> =
        HashMap::new();

    for (mut m, mut tf) in &mut marks {
        m.anim_t += dt;
        m.move_grace = (m.move_grace - dt).max(0.0);
        let is_dead = m.mstate == "dead";
        let mut jump_h = 0.0f32;
        let mut is_jumping = false;
        if let Some(mut jm) = m.jump.take() {
            jm.elapsed += dt;
            let u = (jm.elapsed / jm.duration.max(0.01)).clamp(0.0, 1.0);
            m.render_pos = jm.start.lerp(jm.end, u);
            jump_h = jm.height();
            is_jumping = true;
            if u >= 1.0 {
                m.render_pos = jm.end;
                m.target_pos = jm.end;
            } else {
                m.jump = Some(jm);
            }
        }
        let diff = m.target_pos - m.render_pos;
        let dist = diff.length();
        let is_walk = m.mstate == "walk";
        let cur_speed = if is_walk { 5 } else { m.run_speed.max(10) };

        if !is_jumping {
            if dist > 450.0 {
                m.render_pos = m.target_pos;
            } else if dist > 1.5 {
                let catchup = if dist > 32.0 { (dist / 32.0).min(3.5) } else { 1.0 };
                let step_vec = hud_ui::scene_step(diff, cur_speed, dt * catchup);
                if step_vec.length() >= dist {
                    m.render_pos = m.target_pos;
                } else {
                    m.render_pos += step_vec;
                }
            } else {
                m.render_pos = m.target_pos;
            }
        }

        remote.render_positions.insert(m.id, m.render_pos);
        tf.translation = Vec3::new(
            m.render_pos.x,
            -m.render_pos.y / 2.0 + jump_h,
            world::depth(m.render_pos.y / 2.0) + 0.0001,
        );

        let mut active_cast: Option<(PlayerAction, f32)> = None;
        if let Some((act, mut elapsed, dur)) = m.action_anim.take() {
            elapsed += dt;
            if elapsed < dur {
                active_cast = Some((act, (elapsed / dur.max(0.05)).clamp(0.0, 0.999)));
                m.action_anim = Some((act, elapsed, dur));
            }
        }
        let rp_sflags = remote.status_flags.get(&m.id).copied().unwrap_or(0);
        let rp_stunned = !is_dead && (rp_sflags & 4) != 0;
        let moving_anim = !is_dead
            && !rp_stunned
            && !is_jumping
            && active_cast.is_none()
            && (dist > 1.5 || m.move_grace > 0.0 || m.mstate == "run" || m.mstate == "walk");
        let action = if is_dead {
            PlayerAction::Dead
        } else if rp_stunned {
            PlayerAction::Stand
        } else if is_jumping {
            PlayerAction::Jump
        } else if let Some((act, _)) = active_cast {
            act
        } else if moving_anim {
            if is_walk { PlayerAction::Walk } else { PlayerAction::Run }
        } else if m.mstate == "sit" {
            PlayerAction::Sit
        } else {
            PlayerAction::Stand
        };

        let (base_speed, anim_speed) = match action {
            PlayerAction::Walk => (5.0, 5.0),
            PlayerAction::Run => (10.0, cur_speed as f32),
            _ => (1.0, 1.0),
        };
        let cycle = (player_res.cycle_secs(action) * base_speed / anim_speed).max(0.1);
        let frac = if let Some((_, f)) = active_cast {
            f
        } else if action == PlayerAction::Sit || action == PlayerAction::Dead {
            (m.anim_t / cycle).clamp(0.0, 0.999)
        } else {
            (m.anim_t / cycle).rem_euclid(1.0)
        };
        let horse_idx = if m.horse { Some(1) } else { None };
        let appearance = player_res.appearance_from_equipped_with_gold(
            m.helm,
            m.armor,
            m.weapon,
            (m.helm_gold, m.armor_gold, m.weapon_gold),
            horse_idx,
            m.sex,
        );
        state_map.insert(m.id, (action, m.dir, frac, m.horse, appearance));
    }

    for (sh, mut sp, mut tf, mut vis) in &mut shadows {
        let Some(&(action, dir, frac, horse, appearance)) = state_map.get(&sh.0) else {
            continue;
        };
        let Some(path) = player_res.shadow_path(action, appearance.weapon, horse, appearance.sex) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let Some(spr) = files.spr(path) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let dirs = (spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let frame_idx = (dir % dirs) * fpd + (((frac * fpd as f32) as usize) % fpd);
        apply_spr_frame(&spr, path, frame_idx, -0.00004, &mut cache, &mut images, &mut sp, &mut tf, &mut vis);
    }

    for (part, mut sp, mut tf, mut vis) in &mut parts {
        let Some(&(action, dir, frac, _horse, appearance)) = state_map.get(&part.0) else {
            continue;
        };
        let rank = player_res.layer_rank_for(appearance.sex, dir, part.1);
        let z = -0.00003 + rank as f32 * 0.000005;
        let Some(path) = player_res.part_path(action, part.1, appearance) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let Some(spr) = files.spr(path) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let dirs = (spr.directions as usize).max(1);
        let fpd = (spr.frames.len() / dirs).max(1);
        let frame_idx = (dir % dirs) * fpd + (((frac * f32::from(fpd as u16)) as usize) % fpd);
        apply_spr_frame(&spr, path, frame_idx, z, &mut cache, &mut images, &mut sp, &mut tf, &mut vis);
        let sflags = remote.status_flags.get(&part.0).copied().unwrap_or(0);
        sp.color = if (sflags & 1) != 0 {
            Color::srgb(0.18, 0.24, 0.18)
        } else if (sflags & 2) != 0 {
            Color::srgb(0.65, 0.85, 1.0)
        } else {
            Color::WHITE
        };
    }
}

/// Whether a skill may be cast freely at ground coordinates (`KSkill::CanCastSkill` `0x08101010`).
fn skill_allows_ground_cast(meta: Option<&hud_ui::SkillMeta>) -> bool {
    meta.is_some_and(|m| !m.target_only && !m.is_aura && m.skill_style == 0)
}

/// Whether a skill trigger with no hovered target may fall back to a locked or nearest target.
/// - Right-click on empty ground never auto-snaps (#494).
/// - Quick-cast (`F2..F8`) only auto-snaps when the skill cannot ground-cast (#358).
fn should_auto_target_on_empty_ground(
    from_right_click: bool,
    is_quick_cast: bool,
    can_ground_cast: bool,
) -> bool {
    if from_right_click {
        false
    } else {
        !(is_quick_cast && can_ground_cast)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pvp_block_follows_the_server_relation() {
        let can = |my_camp, my_mode, camp, mode, revenge, party| {
            let mut s = hud_ui::PlayerStats::default();
            (s.cur_camp, s.pk_mode) = (my_camp, my_mode);
            pvp_block(&s, camp, mode, revenge, party).is_none()
        };
        for a in 0..=2 {
            for b in 0..=2 {
                assert_eq!(can(1, a, 2, b, false, false), a == 2 || (a == 1 && b != 0), "mode {a} on {b}");
                assert!(!can(1, a, 1, b, false, false), "own camp, mode {a} on {b}");
                assert!(!can(1, a, 0, b, false, false) && !can(0, a, 1, b, false, false), "newbie");
            }
        }
        assert!(can(4, 1, 4, 1, false, false) && !can(4, 2, 4, 0, false, false));
        assert!(!can(1, 2, 1, 2, false, true) && !can(4, 1, 4, 1, false, true), "party");
        assert!(can(1, 0, 1, 0, true, true), "revenge ignores camp, mode and party");
    }

    #[test]
    fn leaving_the_game_removes_the_scene_but_no_resource() {
        #[derive(Resource)]
        struct MadeInGame;

        let mut world = World::new();
        let (tx, _cmds) = std::sync::mpsc::channel();
        let (_replies, rx) = std::sync::mpsc::channel();
        world.insert_resource(Net { tx, rx: Mutex::new(rx) });
        world.insert_resource(Form { in_game: true, ..Default::default() });
        world.insert_resource(audio::Audio::silent());
        world.init_resource::<esc_menu::EscMenuState>();
        world.resource_mut::<esc_menu::EscMenuState>().exit_requested = true;
        let before = world.spawn_empty().id();
        world.insert_resource(PreGameEntities([before].into_iter().collect()));
        let scene = world.spawn_empty().id();
        world.insert_resource(MadeInGame);

        return_to_login(&mut world);
        assert!(world.get_entity(before).is_ok());
        assert!(world.get_entity(scene).is_err());
        assert!(world.contains_resource::<MadeInGame>());
        assert!(!world.resource::<Form>().in_game);
    }

    #[test]
    fn names_on_the_ground_have_the_original_colours() {
        let rgb = |money, quality| {
            let c = drop_label_color(money, quality).to_srgba();
            [c.red, c.green, c.blue].map(|v| (v * 255.0).round() as u8)
        };
        assert_eq!(rgb(false, 0), [255, 255, 255]);
        assert_eq!(rgb(false, 1), [100, 100, 255]);
        assert_eq!(rgb(false, 2), [234, 189, 11]);
        assert_eq!(rgb(false, 3), [188, 64, 255]);
        assert_eq!(rgb(true, 0), [255, 255, 255]);
    }

    #[test]
    fn a_warp_drops_the_older_position_replies() {
        let mut sync = Sync::default();
        sync.take_position_reply(&["ok", "jump", "100", "200"]);
        sync.take_position_reply(&["fail", "blocked", "100", "200"]);
        sync.take_position_reply(&["warp", "78", "50944", "108064"]);
        assert_eq!(sync.pending_warp, Some((78, 50944, 108064)));
        assert_eq!(sync.snap, None);
        assert_eq!(sync.pending_jump_land, None);
    }

    #[test]
    fn a_move_refused_for_its_speed_puts_the_player_back() {
        let mut sync = Sync::default();
        sync.take_position_reply(&["fail", "speed_hack", "50944", "108064"]);
        let pos = Vec2::new(50944.0, 108064.0);
        assert_eq!(sync.snap, Some(Snap { pos, obstacle: false }));
        sync.take_position_reply(&["fail", "blocked", "50944", "108064"]);
        assert_eq!(sync.snap, Some(Snap { pos, obstacle: true }));
        sync.take_position_reply(&["ok", "move", "50944", "108064"]);
        assert_eq!(sync.snap, None);
    }

    #[test]
    fn n_and_l_toggle_overhead_name_and_life_unless_typing_or_blocked() {
        let mut opts = options::Options::default();
        let mut keys = ButtonInput::<KeyCode>::default();

        keys.press(KeyCode::KeyN);
        assert_eq!(apply_overhead_toggle_keys(&keys, true, false, &mut opts), (false, false));
        assert!(opts.show_player_name);
        assert_eq!(apply_overhead_toggle_keys(&keys, false, true, &mut opts), (false, false));
        assert!(opts.show_player_name);
        assert_eq!(apply_overhead_toggle_keys(&keys, false, false, &mut opts), (true, false));
        assert!(!opts.show_player_name);
        keys.clear_just_pressed(KeyCode::KeyN);

        keys.press(KeyCode::KeyL);
        assert_eq!(apply_overhead_toggle_keys(&keys, false, false, &mut opts), (false, true));
        assert!(!opts.show_player_life);
        keys.clear_just_pressed(KeyCode::KeyL);

        keys.press(KeyCode::ControlLeft);
        keys.press(KeyCode::KeyN);
        assert_eq!(apply_overhead_toggle_keys(&keys, false, false, &mut opts), (false, false));
        assert!(!opts.show_player_name);

        // Default mode uses F7/F8.
        let mut keys_def = ButtonInput::<KeyCode>::default();
        opts.shortcut_set = options::ShortcutSet::Default;
        keys_def.press(KeyCode::F7);
        assert_eq!(apply_overhead_toggle_keys(&keys_def, false, false, &mut opts), (true, false));
        keys_def.clear_just_pressed(KeyCode::F7);
        keys_def.press(KeyCode::F8);
        assert_eq!(apply_overhead_toggle_keys(&keys_def, false, false, &mut opts), (false, true));

        // Mix mode uses L/B.
        let mut keys_mix = ButtonInput::<KeyCode>::default();
        opts.shortcut_set = options::ShortcutSet::Mix;
        keys_mix.press(KeyCode::KeyL);
        assert_eq!(apply_overhead_toggle_keys(&keys_mix, false, false, &mut opts), (true, false));
        keys_mix.clear_just_pressed(KeyCode::KeyL);
        keys_mix.press(KeyCode::KeyB);
        assert_eq!(apply_overhead_toggle_keys(&keys_mix, false, false, &mut opts), (false, true));
    }

    #[test]
    fn hit_style_parses_tokens_and_formats_without_400_threshold() {
        assert_eq!(parse_hit_style(&["500", "1000"]), HitStyle::default());
        let style = parse_hit_style(&["0", "1000", "elem=fire", "crit", "fatal", "srv"]);
        assert_eq!(style, HitStyle { elem: DmgElem::Fire, crit: true, fatal: true });

        // No hard-coded 400 threshold: 100 and 800 physical hits render identically (except value).
        let (_, c1, px1) = format_hit_float(100, HitStyle::default());
        let (m2, c2, px2) = format_hit_float(800, HitStyle::default());
        assert_eq!((c1, px1), (c2, px2));
        assert_eq!(m2, "-800");
        assert_eq!(px1, 14);

        let (m_crit, c_fire, px_crit) = format_hit_float(320, HitStyle { elem: DmgElem::Fire, crit: true, fatal: false });
        assert_eq!(m_crit, "-320!");
        assert_eq!(px_crit, 16);
        assert_ne!(c_fire, c1);

        let (m_fatal, _, px_fatal) = format_hit_float(650, style);
        assert_eq!(m_fatal, "Chí tử -650!");
        assert_eq!(px_fatal, 17);
    }

    #[test]
    fn hold_walk_continues_over_non_modal_hud_only_when_started_on_ground() {
        assert!(can_continue_hold_walk(true, true, true, false, false, false, false, false));
        // Started on HUD (`hold_walking == false` or `mouse_armed == false`) -> blocked.
        assert!(!can_continue_hold_walk(false, true, true, false, false, false, false, false));
        assert!(!can_continue_hold_walk(true, false, true, false, false, false, false, false));
        // Released, modal open, dead/dialog, dragging UI, holding item, or jumping -> stops.
        assert!(!can_continue_hold_walk(true, true, false, false, false, false, false, false));
        assert!(!can_continue_hold_walk(true, true, true, true, false, false, false, false));
        assert!(!can_continue_hold_walk(true, true, true, false, true, false, false, false));
        assert!(!can_continue_hold_walk(true, true, true, false, false, true, false, false));
        assert!(!can_continue_hold_walk(true, true, true, false, false, false, true, false));
        assert!(!can_continue_hold_walk(true, true, true, false, false, false, false, true));
    }

    #[test]
    fn player_overhead_y_handles_walk_horse_sit_and_jump() {
        assert_eq!(player_overhead_y(false, 0.0, 0.0), (71.0, 82.0));
        assert_eq!(player_overhead_y(true, 0.0, 0.0), (93.0, 104.0));
        assert_eq!(player_overhead_y(false, PLAYER_SIT_DROP, 0.0), (45.0, 56.0));
        assert_eq!(player_overhead_y(false, 0.0, 40.0), (111.0, 122.0));
        // Sitting does not apply while mounted.
        assert_eq!(player_overhead_y(true, PLAYER_SIT_DROP, 0.0), (93.0, 104.0));
        // Jump height still adds when mounted.
        assert_eq!(player_overhead_y(true, 0.0, 40.0), (133.0, 144.0));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn player_horse_lift_matches_shxt_head_sprites_for_both_sexes() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(&root);
        let head_lift = |stand: &str, ride: &str| -> i32 {
            let s = files.spr(stand).unwrap_or_else(|| panic!("missing {stand}"));
            let r = files.spr(ride).unwrap_or_else(|| panic!("missing {ride}"));
            let min_y = |spr: &jx_spr::Spr| spr.frames.iter().map(|fr| fr.offset_y as i32).min().unwrap();
            min_y(&s) - min_y(&r)
        };
        let male = head_lift("spr/npcres/man/MA_HD_001_ST01.spr", "spr/npcres/man/MA_HD_001_RD01.spr");
        let female = head_lift("spr/npcres/woman/FM_HD_001_ST01.spr", "spr/npcres/woman/FM_HD_001_RD01.spr");
        assert!((20..=22).contains(&male), "unexpected male head lift: {male}");
        assert!((20..=22).contains(&female), "unexpected female head lift: {female}");
        assert!(PLAYER_HORSE_LIFT >= male as f32 && PLAYER_HORSE_LIFT >= female as f32);
    }

    #[test]
    fn right_click_ground_cast_respects_target_only_and_never_auto_targets() {
        let free_skill = hud_ui::SkillMeta {
            target_only: false,
            is_aura: false,
            skill_style: 0,
            ..Default::default()
        };
        let target_only_skill = hud_ui::SkillMeta {
            target_only: true,
            is_aura: false,
            skill_style: 0,
            ..Default::default()
        };
        let aura_skill = hud_ui::SkillMeta {
            target_only: false,
            is_aura: true,
            skill_style: 0,
            ..Default::default()
        };
        let non_attack_skill = hud_ui::SkillMeta {
            target_only: false,
            is_aura: false,
            skill_style: 2,
            ..Default::default()
        };

        assert!(skill_allows_ground_cast(Some(&free_skill)));
        assert!(!skill_allows_ground_cast(Some(&target_only_skill)));
        assert!(!skill_allows_ground_cast(Some(&aura_skill)));
        assert!(!skill_allows_ground_cast(Some(&non_attack_skill)));
        assert!(!skill_allows_ground_cast(None));

        // Right-click on empty ground never auto-snaps to locked/nearest target.
        assert!(!should_auto_target_on_empty_ground(true, false, true));
        assert!(!should_auto_target_on_empty_ground(true, false, false));

        // F2..F8 keeps #358 behavior: free skills ground-cast, TargetOnly skills keep auto-target fallback.
        assert!(!should_auto_target_on_empty_ground(false, true, true));
        assert!(should_auto_target_on_empty_ground(false, true, false));
    }
}
