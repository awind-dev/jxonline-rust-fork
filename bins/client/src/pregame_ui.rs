//! Screens before the game: start menu, server list, login, notice and character choice.
//!
//! Positions, art and fonts come from `Ui/ui3/*.ini`. Keys and transitions follow the
//! original `UiInit`, `UiSelServer`, `UiLogin`, `UiConnectInfo` and `UiSelPlayer`.
//! Everything is laid out on an 800x600 stage that is scaled to fit the window.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use jx_role::{normalize_series_sex, MAX_ROLES_PER_ACCOUNT};

use crate::audio::{Audio, UiSound};
use crate::bitmap_font::{Align, BitmapText};
use crate::char_ui::{self, load_jpg_image, CharSelectState, CharUiAssets, LoginPhase};
use crate::files::{frame_image, Files};
use crate::options_ui::OptionsUi;
use crate::ui::{parse_ini, Rect4, Section, H, W};
use crate::{skip_pending_replies, Form, Net};

const DOUBLE_CLICK_SECS: f32 = 0.4;
/// Characters of the 14 px font that fit the 280 px message area of the notice plate.
const NOTICE_COLS: usize = 38;
const NOTICE_LINES: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    Start,
    SelServer,
    Login,
    Notice,
    Roles,
}

impl Screen {
    fn ini(self) -> &'static str {
        match self {
            Screen::Start => "UiInit",
            Screen::SelServer => "UiSelServer",
            Screen::Login => "UiLogin",
            Screen::Notice => "UiConnectInfo",
            Screen::Roles => "UiSelPlayer",
        }
    }

    fn buttons(self, deleting: bool) -> &'static [(Btn, &'static str)] {
        match self {
            Screen::Start => &[
                (Btn::EnterGame, "EnterGame"),
                (Btn::GameConfig, "GameConfig"),
                (Btn::Designers, "DesignerList"),
                (Btn::Exit, "ExitGame"),
            ],
            Screen::SelServer => &[(Btn::ServerOk, "Login"), (Btn::ServerCancel, "Cancel")],
            Screen::Login => {
                &[(Btn::Login, "Login"), (Btn::LoginCancel, "Cancel"), (Btn::Remember, "Remember")]
            }
            Screen::Notice if deleting => &[(Btn::DeleteOk, "DelRole"), (Btn::DeleteCancel, "CancelDelRole")],
            Screen::Notice => &[(Btn::NoticeBack, "ConfirmBtn")],
            Screen::Roles => {
                &[(Btn::RoleOk, "Ok"), (Btn::RoleNew, "New"), (Btn::RoleDel, "Del"), (Btn::RoleCancel, "Cancel")]
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn {
    EnterGame,
    GameConfig,
    Designers,
    Exit,
    ServerOk,
    ServerCancel,
    Login,
    LoginCancel,
    Remember,
    NoticeBack,
    DeleteOk,
    DeleteCancel,
    RoleOk,
    RoleNew,
    RoleDel,
    RoleCancel,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Nav {
    Up,
    Down,
    Left,
    Right,
}

/// Button an arrow key moves to (`OnKeyDown` of each window). `None` keeps the current one.
fn nav_target(screen: Screen, active: Option<Btn>, key: Nav) -> Option<Btn> {
    use Btn::*;
    match (screen, key) {
        (Screen::Start, Nav::Up | Nav::Down) => {
            const ORDER: [Btn; 4] = [EnterGame, GameConfig, Designers, Exit];
            let at = ORDER.iter().position(|b| Some(*b) == active);
            let step = if key == Nav::Down { 1 } else { ORDER.len() - 1 };
            Some(ORDER[at.map_or(0, |i| (i + step) % ORDER.len())])
        }
        (Screen::SelServer, Nav::Left) => Some(ServerOk),
        (Screen::SelServer, Nav::Right) => Some(ServerCancel),
        (Screen::Login, Nav::Left) => Some(Login),
        (Screen::Login, Nav::Right) => Some(LoginCancel),
        (Screen::Roles, Nav::Up) => Some(match active {
            Some(RoleCancel) => RoleDel,
            Some(RoleDel) => RoleNew,
            Some(RoleOk) => RoleCancel,
            _ => RoleOk,
        }),
        (Screen::Roles, Nav::Down) => Some(match active {
            Some(RoleOk) => RoleNew,
            Some(RoleNew) => RoleDel,
            Some(RoleCancel) => RoleOk,
            _ => RoleCancel,
        }),
        _ => None,
    }
}

/// Where typing goes on the login screen: an edit box or a button.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Spot {
    #[default]
    Account,
    Password,
    Button(Option<Btn>),
}

/// Tab order of `KUiLogin`: account, password, login, remember, cancel.
fn tab_spot(spot: Spot, back: bool) -> Spot {
    const ORDER: [Spot; 5] = [
        Spot::Account,
        Spot::Password,
        Spot::Button(Some(Btn::Login)),
        Spot::Button(Some(Btn::Remember)),
        Spot::Button(Some(Btn::LoginCancel)),
    ];
    let Some(i) = ORDER.iter().position(|s| *s == spot) else { return Spot::Account };
    ORDER[(i + if back { ORDER.len() - 1 } else { 1 }) % ORDER.len()]
}

/// Text on the notice plate and what its button does.
#[derive(Clone, PartialEq, Debug)]
pub struct Notice {
    pub text: String,
    kind: NoticeKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum NoticeKind {
    /// A step that cannot be cancelled; the reply closes it.
    Busy,
    /// A connection step. The button gives up and returns to the server list.
    Connecting,
    /// An error. The button opens this screen.
    Back(LoginPhase),
    /// Ask before the selected character is deleted.
    ConfirmDelete,
}

impl Notice {
    pub fn busy(text: impl Into<String>) -> Self {
        Self { text: text.into(), kind: NoticeKind::Busy }
    }
    pub fn connecting(text: impl Into<String>) -> Self {
        Self { text: text.into(), kind: NoticeKind::Connecting }
    }
    pub fn back(text: impl Into<String>, to: LoginPhase) -> Self {
        Self { text: text.into(), kind: NoticeKind::Back(to) }
    }
    pub fn is_connecting(&self) -> bool {
        self.kind == NoticeKind::Connecting
    }
}

/// Screen the player returns to after a server error (`KUiConnectInfo::Breathe`):
/// a lost connection goes to the server list, anything else stays where it happened.
pub fn screen_after_error(phase: LoginPhase, reply: &str) -> LoginPhase {
    let lost = reply.starts_with("fail connect") || reply == "fail no reply";
    match phase {
        _ if lost => LoginPhase::SelServer,
        LoginPhase::CharSelect => LoginPhase::CharSelect,
        _ => LoginPhase::Login,
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
struct Server {
    title: String,
    address: String,
}

/// `settings/ServerList.ini` and the current choice.
#[derive(Default)]
struct ServerPick {
    regions: Vec<(String, Vec<Server>)>,
    region: usize,
    server: usize,
    choosing_region: bool,
    top: usize,
}

impl ServerPick {
    /// `launch` is the gateway address the client was started with. Its port is the
    /// default port, and the address itself is selected (and added if it is not listed).
    fn load(text: &str, launch: &str) -> Self {
        let sections = parse_ini(text);
        let find = |name: &str| sections.iter().find(|s| s.name.eq_ignore_ascii_case(name));
        let port = launch.rsplit_once(':').map_or("5622", |(_, p)| p);
        let mut regions = Vec::new();
        let count = find("List").and_then(|s| s.num("RegionCount")).unwrap_or(0.0) as usize;
        for r in 0..count {
            let name = find("List").and_then(|s| s.str(&format!("Region_{r}"))).unwrap_or("").to_string();
            let mut servers = Vec::new();
            if let Some(sec) = find(&format!("Region_{r}")) {
                for i in 0..sec.num("Count").unwrap_or(0.0) as usize {
                    let (Some(title), Some(addr)) =
                        (sec.str(&format!("{i}_Title")), sec.str(&format!("{i}_Address")))
                    else {
                        continue;
                    };
                    let address = if addr.contains(':') { addr.to_string() } else { format!("{addr}:{port}") };
                    servers.push(Server { title: title.to_string(), address });
                }
            }
            regions.push((name, servers));
        }
        if regions.is_empty() {
            regions.push(("Võ Lâm Truyền Kỳ".into(), Vec::new()));
        }
        let mut pick = Self { regions, ..default() };
        if !pick.select(|s| s.address == launch) {
            pick.regions[0].1.insert(0, Server { title: launch.to_string(), address: launch.to_string() });
        }
        pick
    }

    fn select(&mut self, wanted: impl Fn(&Server) -> bool) -> bool {
        for (r, (_, servers)) in self.regions.iter().enumerate() {
            if let Some(i) = servers.iter().position(&wanted) {
                (self.region, self.server) = (r, i);
                return true;
            }
        }
        false
    }

    /// Open at the servers of the remembered region.
    fn open(&mut self, rows: usize) {
        self.choosing_region = false;
        self.top = 0;
        self.show_selected(rows);
    }

    fn len(&self) -> usize {
        if self.choosing_region {
            self.regions.len()
        } else {
            self.regions[self.region].1.len()
        }
    }

    fn title(&self, i: usize) -> Option<&str> {
        if self.choosing_region {
            self.regions.get(i).map(|r| r.0.as_str())
        } else {
            self.regions[self.region].1.get(i).map(|s| s.title.as_str())
        }
    }

    fn selected(&self) -> usize {
        if self.choosing_region { self.region } else { self.server }
    }

    fn set_selected(&mut self, i: usize, rows: usize) {
        if i >= self.len() {
            return;
        }
        if self.choosing_region {
            if self.region != i {
                self.server = 0;
            }
            self.region = i;
        } else {
            self.server = i;
        }
        self.show_selected(rows);
    }

    fn show_selected(&mut self, rows: usize) {
        let sel = self.selected();
        if self.top > sel {
            self.top = sel;
        } else if sel >= self.top + rows {
            self.top = sel + 1 - rows;
        }
    }

    fn scroll_to(&mut self, top: i32, rows: usize) {
        self.top = top.clamp(0, self.len().saturating_sub(rows) as i32) as usize;
    }

    /// A region opens its server list; a server gives the address to connect to.
    fn confirm(&mut self, rows: usize) -> Option<String> {
        if self.choosing_region {
            self.open(rows);
            return None;
        }
        self.regions[self.region].1.get(self.server).map(|s| s.address.clone())
    }

    /// `true` when the window should close.
    fn cancel(&mut self, rows: usize) -> bool {
        if self.choosing_region {
            return true;
        }
        self.choosing_region = true;
        self.top = 0;
        self.show_selected(rows);
        false
    }
}

/// Choices kept between runs, in the user's configuration directory. Never the password.
#[derive(Clone, PartialEq, Debug, Default)]
struct Remembered {
    account: String,
    region: String,
    server: String,
}

impl Remembered {
    fn path() -> Option<PathBuf> {
        crate::options::config_file("login.ini")
    }

    fn load(path: &Path) -> Self {
        let sections = parse_ini(&std::fs::read_to_string(path).unwrap_or_default());
        let get = |k: &str| sections.first().and_then(|s| s.str(k)).unwrap_or("").to_string();
        Self { account: get("Account"), region: get("Region"), server: get("Server") }
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(
            path,
            format!("[Login]\nAccount={}\nRegion={}\nServer={}\n", self.account, self.region, self.server),
        )
    }
}

struct Widget {
    id: Btn,
    rect: Rect4,
    /// `CheckBox=1`: toggles on press and shows the `Down` frame while checked.
    checkbox: bool,
}

#[derive(Component)]
pub struct ButtonImage {
    id: Btn,
    frames: Vec<Handle<Image>>,
    up: usize,
    down: usize,
    over: Option<usize>,
}

impl ButtonImage {
    fn frame(&self, pressed: bool, active: bool) -> usize {
        match self.over {
            _ if pressed => self.down,
            Some(over) if active => over,
            _ => self.up,
        }
    }
}

struct Clip {
    path: String,
    frames: Vec<(Handle<Image>, Rect4)>,
    secs: f32,
}

impl Clip {
    fn load(files: &Files, images: &mut Assets<Image>, path: &str) -> Option<Self> {
        let spr = files.spr(path)?;
        let frames: Vec<_> = (0..spr.frames.len())
            .filter_map(|i| {
                let f = spr.frame(i)?;
                let rect = Rect4 {
                    x: f.offset_x as f32,
                    y: f.offset_y as f32,
                    w: f.width as f32,
                    h: f.height as f32,
                };
                // An empty frame keeps its place in the timing.
                let img = frame_image(&spr, i).map(|im| images.add(im)).unwrap_or_default();
                Some((img, rect))
            })
            .collect();
        (!frames.is_empty()).then(|| Self {
            path: path.to_string(),
            frames,
            secs: spr.interval.max(20) as f32 / 1000.0,
        })
    }

    fn frame_at(&self, t: f32) -> usize {
        (t / self.secs) as usize % self.frames.len()
    }

    fn duration(&self) -> f32 {
        self.frames.len() as f32 * self.secs
    }
}

/// Leaves that drift across the background (`*_Butterfly_*`).
#[derive(Component)]
pub struct Drifter {
    clip: Clip,
    origin: Vec2,
    /// Shortest and longest pause between two runs, in seconds.
    gap: (f32, f32),
    t: f32,
    wait: f32,
}

#[derive(Component)]
pub struct Root;

#[derive(Component)]
pub enum Field {
    Account,
    Password,
    /// Row of the server list, from its top visible line.
    Row(usize),
    NoticeLine(usize),
    RoleStatus,
}

#[derive(Component)]
pub struct RowBack(usize);

#[derive(Component)]
pub struct ScrollKnob;

#[derive(Component)]
pub struct RoleImage(usize);

#[derive(Resource, Default)]
pub struct PreGame {
    inis: HashMap<&'static str, Vec<Section>>,
    built: Option<(Screen, bool, usize)>,
    widgets: Vec<Widget>,
    /// Button under the mouse or chosen with the keyboard.
    active: Option<Btn>,
    pressed: Option<Btn>,
    hovered: Option<Btn>,
    spot: Spot,
    remember: bool,
    pick: ServerPick,
    dragging: bool,
    last_click: Option<(usize, f32)>,
    remember_file: Option<PathBuf>,
    remembered: Remembered,
    clips: HashMap<(u8, i32, u8), Option<Clip>>,
    notice_t: f32,
}

impl PreGame {
    pub fn load(files: &Files, launch: &str) -> Self {
        let mut inis = HashMap::new();
        for (name, cn_name) in [
            ("UiInit", "开始"),
            ("UiSelServer", "选服务器"),
            ("UiLogin", "登陆"),
            ("UiConnectInfo", "登陆过程提示"),
            ("UiSelPlayer", "选游戏存档人物"),
            ("UiLoginBg", "登陆过程背景窗口"),
        ] {
            match files
                .text(&format!(r"\Ui\ui3\{name}.ini"))
                .or_else(|| files.text(&format!(r"\ui\ui3\{cn_name}.ini")))
            {
                Some(text) => inis.insert(name, parse_ini(&text)),
                None => {
                    warn!("missing UI layout {name}.ini");
                    None
                }
            };
        }
        let remember_file = Remembered::path();
        let remembered = remember_file.as_deref().map(Remembered::load).unwrap_or_default();
        let list = files.text(r"\settings\ServerList.ini").unwrap_or_default();
        let mut pick = ServerPick::load(&list, launch);
        // An explicit address wins over the remembered one; the default port one does not.
        if !crate::launch_address_given() {
            let wanted = remembered.clone();
            if let Some(r) = pick.regions.iter().position(|r| r.0 == wanted.region) {
                if let Some(i) = pick.regions[r].1.iter().position(|s| s.title == wanted.server) {
                    (pick.region, pick.server) = (r, i);
                }
            }
        }
        Self { inis, remember: !remembered.account.is_empty(), pick, remember_file, remembered, ..default() }
    }

    fn section(&self, ini: &str, name: &str) -> Option<&Section> {
        self.inis.get(ini)?.iter().find(|s| s.name.eq_ignore_ascii_case(name))
    }

    fn rect(&self, ini: &str, name: &str) -> Rect4 {
        self.section(ini, name).map(Section::rect).unwrap_or_default()
    }

    /// The server window is not at the stage corner; its parts are relative to it.
    fn origin(&self, screen: Screen) -> Vec2 {
        if screen != Screen::SelServer {
            return Vec2::ZERO;
        }
        let r = self.rect(screen.ini(), "Main");
        Vec2::new(r.x, r.y)
    }

    fn list_rect(&self) -> Rect4 {
        let (r, o) = (self.rect("UiSelServer", "List"), self.origin(Screen::SelServer));
        Rect4 { x: r.x + o.x, y: r.y + o.y, ..r }
    }

    fn row_height(&self) -> f32 {
        self.section("UiSelServer", "List").and_then(|s| s.num("Font")).unwrap_or(16.0) + 1.0
    }

    fn rows(&self) -> usize {
        ((self.list_rect().h / self.row_height()) as usize).max(1)
    }

    /// Centre of the scroll knob for the current position, relative to the scroll bar.
    fn knob_y(&self) -> f32 {
        let Some(s) = self.section("UiSelServer", "Scroll") else { return 0.0 };
        let (a, b) = (s.num("SlideBegin").unwrap_or(0.0), s.num("SlideEnd").unwrap_or(0.0));
        let range = self.pick.len().saturating_sub(self.rows()).max(1) as f32;
        a + self.pick.top as f32 * (b - a) / range
    }

    /// Save after a successful login. The account is kept only when the box is ticked.
    pub fn save_choice(&mut self, account: &str) {
        let pick = &self.pick;
        let (region, servers) = &pick.regions[pick.region];
        let choice = Remembered {
            account: if self.remember { account.to_string() } else { String::new() },
            region: region.clone(),
            server: servers.get(pick.server).map(|s| s.title.clone()).unwrap_or_default(),
        };
        if choice == self.remembered {
            return;
        }
        if let Some(path) = &self.remember_file {
            if let Err(e) = choice.save(path) {
                warn!("could not save the login choice: {e}");
            }
        }
        self.remembered = choice;
    }
}

/// X offset of each character and Y offset of the middle one, by character count.
fn role_offsets(sec: Option<&Section>, count: usize) -> [Vec2; MAX_ROLES_PER_ACCOUNT] {
    let n = |k: &str| sec.and_then(|s| s.num(k)).unwrap_or(0.0);
    match count {
        2 => [Vec2::new(n("Player2Pos_0"), 0.0), Vec2::new(n("Player2Pos_1"), 0.0), Vec2::ZERO],
        3 => [
            Vec2::new(n("Player3Pos_0"), 0.0),
            Vec2::new(0.0, n("Player3Pos_1")),
            Vec2::new(n("Player3Pos_2"), 0.0),
        ],
        _ => [Vec2::ZERO; MAX_ROLES_PER_ACCOUNT],
    }
}

fn button_enabled(btn: Btn, roles: usize) -> bool {
    match btn {
        Btn::RoleOk | Btn::RoleDel => roles > 0,
        Btn::RoleNew => roles < MAX_ROLES_PER_ACCOUNT,
        _ => true,
    }
}

/// Scale and top-left corner of the 800x600 stage in a window.
fn stage_in(win_w: f32, win_h: f32) -> (f32, Vec2) {
    let scale = (win_w / W).min(win_h / H).max(0.1);
    (scale, Vec2::new((win_w - W * scale) / 2.0, (win_h - H * scale) / 2.0))
}

fn stage_cursor(win: &Window) -> Option<Vec2> {
    let (scale, corner) = stage_in(win.width(), win.height());
    win.cursor_position().map(|p| (p - corner) / scale)
}

/// Break a message into lines of at most `cols` characters at spaces.
fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= cols => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

fn screen_of(f: &Form) -> Option<Screen> {
    let screen = match f.phase {
        LoginPhase::Start => Screen::Start,
        LoginPhase::SelServer => Screen::SelServer,
        LoginPhase::Login => Screen::Login,
        LoginPhase::CharSelect => Screen::Roles,
        LoginPhase::NativePlace | LoginPhase::CharCreate | LoginPhase::InGame => return None,
    };
    Some(if f.notice.is_some() { Screen::Notice } else { screen })
}

/// Send the login command, or complain about an empty box.
pub fn submit(f: &mut Form, net: &Net) {
    if f.account.is_empty() || f.password.is_empty() {
        f.notice = Some(Notice::back("Vui lòng nhập tài khoản và mật khẩu", LoginPhase::Login));
        return;
    }
    f.incoming_roles.clear();
    f.notice = Some(Notice::connecting("Đang kết nối máy chủ..."));
    let _ = net.tx.send(format!("login {} {}", f.account, f.password));
}

#[derive(SystemParam)]
pub struct Ctx<'w> {
    f: ResMut<'w, Form>,
    ui: ResMut<'w, PreGame>,
    chars: ResMut<'w, CharSelectState>,
    assets: Res<'w, CharUiAssets>,
    net: Res<'w, Net>,
    audio: Res<'w, Audio>,
    options: ResMut<'w, OptionsUi>,
    exit: MessageWriter<'w, AppExit>,
}

impl Ctx<'_> {
    fn click(&mut self, btn: Btn) {
        if !button_enabled(btn, self.chars.roles.len()) {
            return;
        }
        self.audio.play_ui(UiSound::WndOpenClose);
        match btn {
            Btn::EnterGame => self.open_servers(),
            Btn::GameConfig => self.options.open = true,
            Btn::Designers => {}
            Btn::Exit => {
                self.exit.write(AppExit::Success);
            }
            Btn::ServerOk => self.confirm_server(),
            Btn::ServerCancel => {
                let rows = self.ui.rows();
                if self.ui.pick.cancel(rows) {
                    self.f.phase = LoginPhase::Start;
                }
            }
            Btn::Login => submit(&mut self.f, &self.net),
            Btn::LoginCancel => self.open_servers(),
            Btn::Remember => self.ui.remember = !self.ui.remember,
            Btn::NoticeBack => self.close_notice(),
            Btn::DeleteOk => {
                let Some(name) = self.chars.selected_role().map(|r| r.name.clone()) else {
                    self.f.notice = None;
                    return;
                };
                self.f.notice = Some(Notice::busy(format!("Đang xóa nhân vật {name}...")));
                let _ = self.net.tx.send(format!("delete {name}"));
            }
            Btn::DeleteCancel => self.f.notice = None,
            Btn::RoleOk => self.enter_role(),
            Btn::RoleNew => {
                self.audio.stop_select_voice();
                char_ui::open_create_flow(&mut self.f, &mut self.chars);
            }
            Btn::RoleDel => {
                if let Some(r) = self.chars.selected_role() {
                    let text = format!("Xóa nhân vật {}? Không thể khôi phục!", r.name);
                    self.f.notice = Some(Notice { text, kind: NoticeKind::ConfirmDelete });
                }
            }
            Btn::RoleCancel => self.log_out(),
        }
    }

    fn open_servers(&mut self) {
        let rows = self.ui.rows();
        self.ui.pick.open(rows);
        self.f.phase = LoginPhase::SelServer;
        self.audio.play_ui(UiSound::PopupOutgameWnd);
    }

    fn confirm_server(&mut self) {
        let rows = self.ui.rows();
        if let Some(address) = self.ui.pick.confirm(rows) {
            let _ = self.net.tx.send(format!("::connect {address}"));
            self.f.bishop_addr = address;
            self.f.notice = Some(Notice::connecting("Đang kết nối máy chủ..."));
        }
    }

    fn close_notice(&mut self) {
        let Some(notice) = self.f.notice.take() else { return };
        let to = match notice.kind {
            NoticeKind::Back(to) => to,
            NoticeKind::Connecting => {
                skip_pending_replies(&mut self.f, &self.net);
                LoginPhase::SelServer
            }
            NoticeKind::Busy | NoticeKind::ConfirmDelete => return,
        };
        if to == LoginPhase::SelServer {
            self.open_servers();
        } else {
            self.f.phase = to;
        }
    }

    fn enter_role(&mut self) {
        let Some(name) = self.chars.selected_role().map(|r| r.name.clone()) else { return };
        self.audio.stop_select_voice();
        self.chars.busy = true;
        self.f.notice = Some(Notice::busy("Đang vào trò chơi..."));
        let _ = self.net.tx.send(format!("select {name}"));
    }

    /// Back to the login screen, connected to the same gateway.
    fn log_out(&mut self) {
        self.audio.stop_select_voice();
        let _ = self.net.tx.send("quit".into());
        let _ = self.net.tx.send(format!("::connect {}", self.f.bishop_addr));
        skip_pending_replies(&mut self.f, &self.net);
        *self.chars = CharSelectState::default();
        self.f.account.clear();
        self.f.incoming_roles.clear();
        self.f.phase = LoginPhase::Login;
    }

    fn select_role(&mut self, i: usize) {
        let Some(role) = self.chars.roles.get(i).cloned() else { return };
        self.chars.selected = i;
        self.chars.slot_click_anim[i] = Some(0.0);
        char_ui::play_role_voice(&mut self.chars, &self.assets, &self.audio, role.series, role.sex);
    }

    fn activate(&mut self, btn: Option<Btn>) {
        if btn.is_some() && self.ui.active != btn {
            self.ui.active = btn;
            self.audio.play_ui(UiSound::OverOutgameBtn);
        }
    }

    /// Returns `true` if the screen may have changed and later keys must wait.
    fn key(&mut self, screen: Screen, key: &Key, text: Option<&str>, shift: bool) -> bool {
        let nav = match key {
            Key::ArrowUp => Some(Nav::Up),
            Key::ArrowDown => Some(Nav::Down),
            Key::ArrowLeft => Some(Nav::Left),
            Key::ArrowRight => Some(Nav::Right),
            _ => None,
        };
        let active = self.ui.active;
        match screen {
            Screen::Start => match key {
                Key::Enter => self.click(active.unwrap_or(Btn::EnterGame)),
                _ => {
                    self.activate(nav.and_then(|n| nav_target(screen, active, n)));
                    return false;
                }
            },
            Screen::SelServer => match key {
                Key::Enter if active == Some(Btn::ServerCancel) => self.click(Btn::ServerCancel),
                Key::Enter => self.click(Btn::ServerOk),
                Key::Escape => self.click(Btn::ServerCancel),
                _ => {
                    let (sel, rows) = (self.ui.pick.selected(), self.ui.rows());
                    match nav {
                        Some(Nav::Up) => self.ui.pick.set_selected(sel.saturating_sub(1), rows),
                        Some(Nav::Down) => self.ui.pick.set_selected(sel + 1, rows),
                        Some(n) => self.activate(nav_target(screen, active, n)),
                        None => {}
                    }
                    return false;
                }
            },
            Screen::Login => return self.login_key(key, text, nav, shift),
            Screen::Notice => {
                let deleting = self.f.notice.as_ref().is_some_and(|n| n.kind == NoticeKind::ConfirmDelete);
                match key {
                    Key::Enter if deleting => self.click(Btn::DeleteOk),
                    Key::Escape if deleting => self.click(Btn::DeleteCancel),
                    Key::Enter | Key::Escape => self.click(Btn::NoticeBack),
                    _ => return false,
                }
            }
            Screen::Roles => match key {
                Key::Enter => self.click(active.unwrap_or(Btn::RoleOk)),
                Key::Escape => self.click(Btn::RoleCancel),
                _ => {
                    let sel = self.chars.selected;
                    match nav {
                        Some(Nav::Left) if sel > 0 => self.select_role(sel - 1),
                        Some(Nav::Right) => self.select_role(sel + 1),
                        None if *key == Key::Space => self.select_role(sel + 1),
                        Some(n) => self.activate(nav_target(screen, active, n)),
                        None => {}
                    }
                    return false;
                }
            },
        }
        true
    }

    fn login_key(&mut self, key: &Key, text: Option<&str>, nav: Option<Nav>, shift: bool) -> bool {
        let spot = match self.ui.spot {
            Spot::Button(_) => Spot::Button(self.ui.active),
            s => s,
        };
        let edit = match spot {
            Spot::Account => Some(&mut self.f.account),
            Spot::Password => Some(&mut self.f.password),
            Spot::Button(_) => None,
        };
        match (key, spot) {
            (Key::Tab, _) => {
                self.ui.spot = tab_spot(spot, shift);
                match self.ui.spot {
                    Spot::Button(b) => self.activate(b),
                    _ => self.ui.active = None,
                }
                return false;
            }
            (Key::Escape, _) => self.click(Btn::LoginCancel),
            (Key::Enter, Spot::Account) => {
                self.ui.spot = Spot::Password;
                return false;
            }
            (Key::Enter, Spot::Button(Some(Btn::LoginCancel))) => self.click(Btn::LoginCancel),
            (Key::Enter, _) => self.click(Btn::Login),
            (Key::Space, Spot::Button(Some(b))) => self.click(b),
            (Key::Backspace, _) => {
                edit.map(|s| s.pop());
                return false;
            }
            (_, Spot::Button(_)) => {
                self.activate(nav.and_then(|n| nav_target(Screen::Login, None, n)));
                return false;
            }
            _ => {
                if let (Some(s), Some(t)) = (edit, text) {
                    // A space would end the argument in the login command.
                    for c in t.chars().filter(|c| !c.is_control() && !c.is_whitespace()) {
                        if s.len() + c.len_utf8() <= 80 {
                            s.push(c);
                        }
                    }
                }
                return false;
            }
        }
        true
    }

    /// Character under the cursor, by the visible pixels of its picture.
    fn role_at(&mut self, files: &Files, p: Vec2) -> Option<usize> {
        let count = self.chars.roles.len().min(MAX_ROLES_PER_ACCOUNT);
        let offsets = role_offsets(self.ui.section("UiSelPlayer", "SelRole"), count);
        let base = self.ui.rect("UiSelPlayer", "Player");
        // Later pictures are drawn over earlier ones.
        (0..count).rev().find(|&i| {
            let role = &self.chars.roles[i];
            let (series, sex) = normalize_series_sex(role.series, role.sex);
            let (pose, t) = role_pose(&self.chars, i);
            let Some(Some(clip)) = self.ui.clips.get(&(series, sex, pose)) else { return false };
            let n = clip.frame_at(t);
            let Some(spr) = files.spr(&clip.path) else { return false };
            let Some(f) = spr.frame(n) else { return false };
            let q = p - Vec2::new(base.x, base.y) - offsets[i] - Vec2::new(f.offset_x as f32, f.offset_y as f32);
            let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
            (0..f.width as i32).contains(&x)
                && (0..f.height as i32).contains(&y)
                && f.rgba[(y as usize * f.width as usize + x as usize) * 4 + 3] > 0
        })
    }
}

/// `_1` plays once after a click, then `_0`; characters that are not selected show `_2`.
fn role_pose(chars: &CharSelectState, i: usize) -> (u8, f32) {
    match chars.slot_click_anim[i] {
        Some(t) if i == chars.selected => (1, t),
        _ if i == chars.selected => (0, chars.anim_time),
        _ => (2, chars.anim_time),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_input(
    mut ctx: Ctx,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut key_events: MessageReader<KeyboardInput>,
    mut wheel: MessageReader<MouseWheel>,
    win: Query<&Window>,
    files: Res<Files>,
) {
    // Always drain, so a key pressed on another screen is not replayed here.
    let events: Vec<KeyboardInput> = key_events.read().cloned().collect();
    let scroll: f32 = wheel.read().map(|w| w.y).sum();
    if ctx.options.open {
        return;
    }
    let Some(screen) = screen_of(&ctx.f) else { return };
    if ctx.ui.built.map(|b| b.0) != Some(screen) {
        return;
    }
    if ctx.chars.input_cooldown > 0 {
        ctx.chars.input_cooldown -= 1;
        return;
    }

    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for e in events.iter().filter(|e| e.state.is_pressed()) {
        let editing = matches!(e.logical_key, Key::Backspace | Key::Character(_))
            || matches!(e.logical_key, Key::ArrowUp | Key::ArrowDown);
        if e.repeat && !editing {
            continue;
        }
        if ctx.key(screen, &e.logical_key, e.text.as_deref(), shift) {
            return;
        }
    }

    let Some(p) = win.iter().next().and_then(stage_cursor) else { return };
    let roles = ctx.chars.roles.len();
    let hot = ctx.ui.widgets.iter().find(|w| w.rect.contains(p) && button_enabled(w.id, roles)).map(|w| w.id);
    // Only a moving mouse changes the choice, so the keyboard can move away from it.
    if hot != ctx.ui.hovered {
        ctx.ui.hovered = hot;
        match hot {
            Some(_) => ctx.activate(hot),
            None => ctx.ui.active = None,
        }
    }

    let (down, up) = (mouse.just_pressed(MouseButton::Left), mouse.just_released(MouseButton::Left));
    if down {
        ctx.ui.pressed = hot;
        let is_box = ctx.ui.widgets.iter().any(|w| Some(w.id) == hot && w.checkbox);
        if is_box {
            ctx.ui.pressed = None;
            ctx.click(Btn::Remember);
        }
    }
    if up {
        let pressed = ctx.ui.pressed.take();
        ctx.ui.dragging = false;
        if let Some(btn) = pressed.filter(|_| pressed == hot) {
            ctx.click(btn);
            return;
        }
    }

    let now = time.elapsed_secs();
    let double = |ctx: &mut Ctx, item: usize| {
        let twice = ctx.ui.last_click.is_some_and(|(i, t)| i == item && now - t < DOUBLE_CLICK_SECS);
        ctx.ui.last_click = (!twice).then_some((item, now));
        twice
    };
    match screen {
        Screen::Login if down => {
            for (name, spot) in [("Account", Spot::Account), ("Password", Spot::Password)] {
                if ctx.ui.rect("UiLogin", name).contains(p) {
                    ctx.ui.spot = spot;
                }
            }
        }
        Screen::SelServer => {
            let (list, rows) = (ctx.ui.list_rect(), ctx.ui.rows());
            if list.contains(p) {
                if scroll != 0.0 {
                    let top = ctx.ui.pick.top as i32 - scroll.signum() as i32;
                    ctx.ui.pick.scroll_to(top, rows);
                }
                if down {
                    let i = ctx.ui.pick.top + ((p.y - list.y) / ctx.ui.row_height()) as usize;
                    if i < ctx.ui.pick.len() {
                        ctx.ui.pick.set_selected(i, rows);
                        if double(&mut ctx, i) {
                            ctx.confirm_server();
                            return;
                        }
                    }
                }
            }
            let (bar, o) = (ctx.ui.rect("UiSelServer", "Scroll"), ctx.ui.origin(screen));
            let knob = ctx.ui.rect("UiSelServer", "Scroll_Btn");
            let y = p.y - o.y - bar.y;
            let on_bar = Rect4 { x: bar.x + o.x, y: bar.y + o.y, ..bar }.contains(p);
            if down && on_bar && ctx.ui.pick.len() > rows {
                let from_knob = y - ctx.ui.knob_y();
                if from_knob.abs() <= knob.h.max(1.0) / 2.0 {
                    ctx.ui.dragging = true;
                } else {
                    let top = ctx.ui.pick.top as i32 + from_knob.signum() as i32;
                    ctx.ui.pick.scroll_to(top, rows);
                }
            }
            if ctx.ui.dragging {
                let sec = ctx.ui.section("UiSelServer", "Scroll");
                let n = |k: &str| sec.and_then(|s| s.num(k)).unwrap_or(0.0);
                let (a, b) = (n("SlideBegin"), n("SlideEnd"));
                let range = ctx.ui.pick.len().saturating_sub(rows) as f32;
                let top = ((y - a) * range / (b - a).max(1.0)).round() as i32;
                ctx.ui.pick.scroll_to(top, rows);
            }
        }
        Screen::Roles if down && hot.is_none() => {
            if let Some(i) = ctx.role_at(&files, p) {
                if double(&mut ctx, i) {
                    ctx.chars.selected = i;
                    ctx.enter_role();
                } else {
                    ctx.select_role(i);
                }
            }
        }
        _ => {}
    }
}

fn at(r: Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.x),
        top: Val::Px(r.y),
        width: Val::Px(r.w),
        height: Val::Px(r.h),
        ..default()
    }
}

/// Picture at its own size, as the original draws it.
fn picture_at(x: f32, y: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), ..default() }
}

fn line_style(sec: &Section) -> BitmapText {
    BitmapText {
        size: sec.num("Font").unwrap_or(12.0) as u32,
        color: sec.color("Color").unwrap_or(Color::BLACK),
        border: sec.color("BorderColor").unwrap_or(Color::BLACK),
        align: Align::from_ini(sec.num("HAlign").unwrap_or(0.0)),
        ..default()
    }
}

/// The options window takes the place of the start menu, as in the original.
pub fn hide_menu_under_options(options: Res<OptionsUi>, mut q: Query<&mut Visibility, With<ButtonImage>>) {
    let want = if options.open { Visibility::Hidden } else { Visibility::Inherited };
    for mut v in &mut q {
        v.set_if_neq(want);
    }
}

/// Keep the right screen on the stage, and the scale that fits it to the window.
pub fn sync_screen(
    mut commands: Commands,
    mut f: ResMut<Form>,
    mut ui: ResMut<PreGame>,
    mut ctx: (ResMut<CharSelectState>, Res<CharUiAssets>, Res<Audio>, Res<Files>),
    mut images: ResMut<Assets<Image>>,
    mut scale: ResMut<UiScale>,
    win: Query<&Window>,
    roots: Query<Entity, With<Root>>,
) {
    let (chars, assets, audio, files) = (&mut ctx.0, &ctx.1, &ctx.2, &ctx.3);
    if f.phase == LoginPhase::InGame {
        f.notice = None;
    }
    let screen = screen_of(&f);
    let deleting = f.notice.as_ref().is_some_and(|n| n.kind == NoticeKind::ConfirmDelete);
    let has_button = f.notice.as_ref().is_none_or(|n| n.kind != NoticeKind::Busy);
    let want_scale = match (screen, f.phase, win.iter().next()) {
        (Some(_), _, Some(w)) => stage_in(w.width(), w.height()).0,
        (None, LoginPhase::InGame, Some(w)) => crate::ui_manager::in_game_ui_scale(w.width(), w.height()),
        _ => 1.0,
    };
    if scale.0 != want_scale {
        scale.0 = want_scale;
    }

    // Character count for the choice screen, the button set for a notice.
    let variant = match screen {
        Some(Screen::Notice) => deleting as usize + 2 * has_button as usize,
        Some(Screen::Roles) => chars.roles.len(),
        _ => 0,
    };
    let in_roles = f.phase == LoginPhase::CharSelect;
    let want = screen.map(|s| (s, in_roles, variant));
    if ui.built == want {
        return;
    }
    for e in &roots {
        commands.entity(e).despawn();
    }
    let before = std::mem::replace(&mut ui.built, want);
    ui.widgets.clear();
    (ui.active, ui.pressed, ui.hovered, ui.last_click, ui.dragging) = (None, None, None, None, false);
    if !in_roles {
        ui.clips.clear();
    }
    let Some(screen) = screen else { return };

    match screen {
        Screen::Start => ui.active = Some(Btn::EnterGame),
        Screen::Login => {
            f.password.clear();
            if f.account.is_empty() {
                f.account = ui.remembered.account.clone();
            }
            ui.spot = if f.account.is_empty() { Spot::Account } else { Spot::Password };
        }
        Screen::Notice => ui.notice_t = 0.0,
        Screen::Roles if before.is_none_or(|b| b.0 != Screen::Roles) || !chars.roles.is_empty() => {
            let i = chars.selected;
            if let Some(role) = chars.roles.get(i).cloned() {
                chars.slot_click_anim[i] = Some(0.0);
                char_ui::play_role_voice(chars, assets, audio, role.series, role.sex);
            }
        }
        _ => {}
    }

    let ini = screen.ini();
    let origin = ui.origin(screen);
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            GlobalZIndex(40),
            Root,
        ))
        .id();
    let stage = commands
        .spawn((
            Node {
                width: Val::Px(W),
                height: Val::Px(H),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
            ChildOf(root),
        ))
        .id();

    // A notice has no background of its own and keeps the one behind it.
    let behind = if screen == Screen::Notice {
        if in_roles { "UiSelPlayer" } else { "UiLogin" }
    } else {
        ini
    };
    let bg = ["Main", "SelRole"]
        .iter()
        .find_map(|s| ui.section(behind, s)?.str("LoginBg"))
        .unwrap_or("Login")
        .to_string();
    if let Some(h) = ui
        .section("UiLoginBg", &bg)
        .and_then(|s| s.str("Image"))
        .and_then(|path| load_jpg_image(files, &mut images, path))
    {
        commands.spawn((ImageNode::new(h), picture_at(0.0, 0.0), ChildOf(stage)));
    }
    for i in 0..3 {
        let Some(sec) = ui.section("UiLoginBg", &format!("{bg}_Butterfly_{i}")) else { continue };
        let Some(path) = sec.str("Image").filter(|p| !p.is_empty() && !p.ends_with('\\')) else { continue };
        let Some(clip) = Clip::load(files, &mut images, path) else { continue };
        let mut gap = sec.str("Interval").unwrap_or("").split(',').filter_map(|v| v.trim().parse::<f32>().ok());
        let min = gap.next().unwrap_or(0.0) / 1000.0;
        let max = gap.next().unwrap_or(0.0) / 1000.0;
        let r = sec.rect();
        commands.spawn((
            ImageNode::new(clip.frames[0].0.clone()),
            picture_at(r.x, r.y),
            Drifter { clip, origin: Vec2::new(r.x, r.y), gap: (min, max.max(min)), t: 0.0, wait: 0.0 },
            ChildOf(stage),
        ));
    }

    let plate = if screen == Screen::Notice { "RuningImgBg" } else { "Main" };
    if let Some(path) = ui.section(ini, plate).and_then(|s| s.str("Image")).filter(|p| !p.is_empty()) {
        if let Some(h) = crate::ui::load_spr_frame(files, &mut images, path, 0) {
            commands.spawn((ImageNode::new(h), picture_at(origin.x, origin.y), ChildOf(stage)));
        }
    }

    match screen {
        Screen::Login => {
            for (name, field) in [("Account", Field::Account), ("Password", Field::Password)] {
                if let Some(sec) = ui.section(ini, name) {
                    commands.spawn((at(sec.rect()), line_style(sec), field, ChildOf(stage)));
                }
            }
        }
        Screen::SelServer => {
            let (list, rh) = (ui.list_rect(), ui.row_height());
            if let Some(sec) = ui.section(ini, "List") {
                for i in 0..ui.rows() {
                    let r = Rect4 { y: list.y + i as f32 * rh, h: rh, ..list };
                    let row = commands.spawn((at(r), BackgroundColor(Color::NONE), RowBack(i), ChildOf(stage))).id();
                    let full = Rect4 { x: 0.0, y: 0.0, w: list.w, h: rh };
                    commands.spawn((at(full), line_style(sec), Field::Row(i), ChildOf(row)));
                }
            }
            let bar = ui.rect(ini, "Scroll");
            if let Some(h) = ui
                .section(ini, "Scroll_Btn")
                .and_then(|s| s.str("Image"))
                .and_then(|p| crate::ui::load_spr_frame(files, &mut images, p, 0))
            {
                let node = picture_at(origin.x + bar.x, origin.y + bar.y);
                commands.spawn((ImageNode::new(h), node, ScrollKnob, ChildOf(stage)));
            }
        }
        Screen::Notice => {
            let num2 = |k: &str| -> Vec2 {
                let s = ui.section(ini, "Message").and_then(|s| s.str(k)).unwrap_or("");
                let mut v = s.split(',').filter_map(|v| v.trim().parse::<f32>().ok());
                Vec2::new(v.next().unwrap_or(0.0), v.next().unwrap_or(0.0))
            };
            let (pos, size) = (num2("Pos"), num2("Size"));
            let lines = f.notice.as_ref().map_or(1, |n| wrap(&n.text, NOTICE_COLS).len()).min(NOTICE_LINES);
            for i in 0..NOTICE_LINES {
                // The first line sits where the ini puts it; extra lines grow around it.
                let y = pos.y + (i as f32 - (lines as f32 - 1.0) / 2.0) * (size.y + 4.0);
                let r = Rect4 { x: pos.x, y: y.round(), w: size.x, h: size.y };
                commands.spawn((
                    at(r),
                    BitmapText { size: size.y as u32, align: Align::Center, ..default() },
                    Field::NoticeLine(i),
                    ChildOf(stage),
                ));
            }
        }
        Screen::Roles => {
            let count = chars.roles.len().min(MAX_ROLES_PER_ACCOUNT);
            let offsets = role_offsets(ui.section(ini, "SelRole"), count);
            for (i, off) in offsets.iter().enumerate().take(count) {
                let role = &chars.roles[i];
                let moved = |r: Rect4| Rect4 { x: r.x + off.x, y: r.y + off.y, ..r };
                if let Some(sec) = ui.section(ini, "PlayerInfoBg") {
                    let r = moved(sec.rect());
                    if let Some(h) =
                        sec.str("Image").and_then(|p| crate::ui::load_spr_frame(files, &mut images, p, 0))
                    {
                        commands.spawn((ImageNode::new(h), picture_at(r.x, r.y), ChildOf(stage)));
                    }
                }
                commands.spawn((
                    ImageNode::default(),
                    picture_at(0.0, 0.0),
                    Visibility::Hidden,
                    RoleImage(i),
                    ChildOf(stage),
                ));
                for (name, text) in [("Name", role.name.clone()), ("Level", role.level.to_string())] {
                    if let Some(sec) = ui.section(ini, name) {
                        let style = BitmapText { text, ..line_style(sec) };
                        commands.spawn((at(moved(sec.rect())), style, ChildOf(stage)));
                    }
                }
            }
            if let Some(sec) = ui.section(ini, "LifeTime") {
                let style = BitmapText { align: Align::Center, ..line_style(sec) };
                commands.spawn((at(sec.rect()), style, Field::RoleStatus, ChildOf(stage)));
            }
        }
        Screen::Start => {}
    }

    let buttons = if has_button || screen != Screen::Notice { screen.buttons(deleting) } else { &[] };
    let mut widgets = Vec::new();
    for &(id, name) in buttons {
        let Some(sec) = ui.section(ini, name) else { continue };
        let r = sec.rect();
        let rect = Rect4 { x: r.x + origin.x, y: r.y + origin.y, ..r };
        let frames = sec.str("Image").map(|p| crate::ui::load_spr_frames(files, &mut images, p)).unwrap_or_default();
        let image = ButtonImage {
            id,
            up: sec.num("Up").unwrap_or(0.0) as usize,
            down: sec.num("Down").unwrap_or(1.0) as usize,
            over: (sec.num("Over").unwrap_or(0.0) > 0.0).then(|| sec.num("OverFrame").unwrap_or(2.0) as usize),
            frames,
        };
        widgets.push(Widget { id, rect, checkbox: sec.num("CheckBox").unwrap_or(0.0) > 0.0 });
        let first = image.frames.first().cloned().unwrap_or_default();
        commands.spawn((ImageNode::new(first), picture_at(rect.x, rect.y), image, ChildOf(stage)));
    }
    ui.widgets = widgets;
}

/// Button frames, text, the list and the moving pictures.
#[allow(clippy::type_complexity)]
pub fn sync_widgets(
    time: Res<Time>,
    f: Res<Form>,
    mut ui: ResMut<PreGame>,
    mut chars: ResMut<CharSelectState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut buttons: Query<(&ButtonImage, &mut ImageNode), (Without<RoleImage>, Without<Drifter>)>,
    mut fields: Query<(&Field, &mut BitmapText)>,
    mut rows: Query<(&RowBack, &mut BackgroundColor)>,
    mut knob: Query<&mut Node, (With<ScrollKnob>, Without<RoleImage>, Without<Drifter>)>,
    mut roles: Query<(&RoleImage, &mut ImageNode, &mut Node, &mut Visibility), Without<Drifter>>,
    mut drifters: Query<(&mut Drifter, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let Some((screen, ..)) = ui.built else { return };
    let dt = time.delta_secs();
    let now = time.elapsed_secs();

    for (b, mut node) in &mut buttons {
        let checked = b.id == Btn::Remember && ui.remember;
        let pressed = checked || (ui.pressed == Some(b.id) && ui.hovered == Some(b.id));
        if let Some(h) = b.frames.get(b.frame(pressed, ui.active == Some(b.id))) {
            if node.image != *h {
                node.image = h.clone();
            }
        }
    }

    if screen == Screen::Notice {
        ui.notice_t += dt;
    }
    let notice = f.notice.as_ref().map(|n| wrap(&n.text, NOTICE_COLS)).unwrap_or_default();
    let total: usize = notice.iter().map(|l| l.chars().count()).sum();
    let msg = ui.section("UiConnectInfo", "Message");
    let msg_color = |k: &str| msg.and_then(|s| s.color(k)).unwrap_or(Color::BLACK);
    let step = msg.and_then(|s| s.num("ColorChangeInterval")).unwrap_or(200.0).max(20.0) / 1000.0;
    let lit = (ui.notice_t / step) as usize % total.max(1);
    let list = ui.section("UiSelServer", "List");

    for (field, mut line) in &mut fields {
        let mut want = line.clone();
        match field {
            Field::Account | Field::Password => {
                let (text, focused) = match field {
                    Field::Account => (f.account.clone(), ui.spot == Spot::Account),
                    _ => ("*".repeat(f.password.chars().count()), ui.spot == Spot::Password),
                };
                // The caret keeps its place while it blinks, so centred text does not move.
                let caret_at = text.chars().count();
                let on = (now * 2.0) as i32 % 2 == 0;
                want.highlight = (focused && !on).then_some((caret_at, Color::NONE, Color::NONE));
                want.text = if focused { text + "|" } else { text };
            }
            Field::Row(i) => {
                let n = ui.pick.top + i;
                want.text = ui.pick.title(n).unwrap_or("").to_string();
                let (c, b) = if n == ui.pick.selected() {
                    ("SelColor", "SelBorderColor")
                } else {
                    ("Color", "BorderColor")
                };
                want.color = list.and_then(|s| s.color(c)).unwrap_or(Color::BLACK);
                want.border = list.and_then(|s| s.color(b)).unwrap_or(Color::WHITE);
            }
            Field::NoticeLine(i) => {
                want.text = notice.get(*i).cloned().unwrap_or_default();
                want.color = msg_color("MsgColor");
                want.border = msg_color("MsgBorderColor");
                let before: usize = notice.iter().take(*i).map(|l| l.chars().count()).sum();
                want.highlight = lit
                    .checked_sub(before)
                    .filter(|n| *n < want.text.chars().count())
                    .map(|n| (n, msg_color("MsgColor2"), msg_color("MsgBorderColor2")));
            }
            Field::RoleStatus => want.text = chars.status.clone(),
        }
        // Only a real change may rebuild the text image.
        if *line != want {
            *line = want;
        }
    }

    for (row, mut bg) in &mut rows {
        let n = ui.pick.top + row.0;
        let selected = n == ui.pick.selected() && n < ui.pick.len();
        let color = list.and_then(|s| s.color("SelItemBgColor")).filter(|_| selected).unwrap_or(Color::NONE);
        if bg.0 != color {
            bg.0 = color;
        }
    }
    if let Ok(mut node) = knob.single_mut() {
        let (bar, o) = (ui.rect("UiSelServer", "Scroll"), ui.origin(Screen::SelServer));
        let top = Val::Px(o.y + bar.y + (ui.knob_y() - ui.rect("UiSelServer", "Scroll_Btn").h / 2.0).floor());
        if node.top != top {
            node.top = top;
        }
    }

    for (mut d, mut img, mut node, mut vis) in &mut drifters {
        if d.wait > 0.0 {
            d.wait -= dt;
            if d.wait > 0.0 {
                continue;
            }
            d.t = 0.0;
        }
        d.t += dt;
        if d.t >= d.clip.duration() {
            let spread = (now * 977.0).fract();
            d.wait = d.gap.0 + (d.gap.1 - d.gap.0) * spread;
            d.t = 0.0;
            if d.wait > 0.0 {
                *vis = Visibility::Hidden;
                continue;
            }
        }
        let (h, r) = &d.clip.frames[d.clip.frame_at(d.t)];
        show_frame(h, *r, d.origin, &mut img, &mut node, &mut vis);
    }

    if screen != Screen::Roles {
        return;
    }
    chars.anim_time += dt;
    let sel = chars.selected;
    let count = chars.roles.len().min(MAX_ROLES_PER_ACCOUNT);
    let offsets = role_offsets(ui.section("UiSelPlayer", "SelRole"), count);
    let base = ui.rect("UiSelPlayer", "Player");
    let prefix = ui
        .section("UiSelPlayer", "SelRole")
        .and_then(|s| s.str("PlayerImgPrefix"))
        .unwrap_or_default()
        .to_string();
    for (slot, mut img, mut node, mut vis) in &mut roles {
        let i = slot.0;
        let Some(role) = chars.roles.get(i).cloned() else { continue };
        let (series, sex) = normalize_series_sex(role.series, role.sex);
        if let (Some(t), true) = (chars.slot_click_anim[i], i == sel) {
            let clip = role_clip(&mut ui.clips, &files, &mut images, &prefix, (series, sex, 1));
            let t = t + dt;
            chars.slot_click_anim[i] = clip.filter(|c| t < c.duration()).map(|_| t);
        }
        let (pose, t) = role_pose(&chars, i);
        let Some(clip) = role_clip(&mut ui.clips, &files, &mut images, &prefix, (series, sex, pose)) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let (h, r) = &clip.frames[clip.frame_at(t)];
        show_frame(h, *r, Vec2::new(base.x, base.y) + offsets[i], &mut img, &mut node, &mut vis);
    }
}

fn role_clip<'a>(
    clips: &'a mut HashMap<(u8, i32, u8), Option<Clip>>,
    files: &Files,
    images: &mut Assets<Image>,
    prefix: &str,
    key: (u8, i32, u8),
) -> Option<&'a Clip> {
    clips
        .entry(key)
        .or_insert_with(|| Clip::load(files, images, &role_sprite(prefix, key.0, key.1, key.2)))
        .as_ref()
}

/// `KUiSelPlayer::GetRoleImageName`.
fn role_sprite(prefix: &str, series: u8, sex: i32, pose: u8) -> String {
    let series = ["金", "木", "水", "火", "土"][series.min(4) as usize];
    let sex = if sex != 0 { "女" } else { "男" };
    format!("{prefix}_{series}_{sex}_{pose}.spr")
}

fn show_frame(
    h: &Handle<Image>,
    r: Rect4,
    origin: Vec2,
    img: &mut ImageNode,
    node: &mut Node,
    vis: &mut Visibility,
) {
    img.image = h.clone();
    node.left = Val::Px(origin.x + r.x);
    node.top = Val::Px(origin.y + r.y);
    node.width = Val::Px(r.w);
    node.height = Val::Px(r.h);
    *vis = Visibility::Inherited;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Files {
        Files::scan_with_pak(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client"), None)
    }

    const LIST: &str = "[List]\nRegionCount=2\nRegion_0=Bắc\nRegion_1=Nam\n\
        [Region_0]\nCount=2\n0_Title=A\n0_Address=127.0.0.1\n1_Title=B\n1_Address=127.0.0.2:7000\n\
        [Region_1]\nCount=1\n0_Title=C\n0_Address=127.0.0.3\n";

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn every_picture_the_layouts_name_loads_from_the_bundled_data() {
        let files = files();
        let layouts = [
            "UiInit", "UiLoginBg", "UiLogin", "UiSelServer", "UiSelPlayer", "UiConnectInfo", "UiPlayerBar",
            "UiHeaderControlBar", "UiToolsControlBar", "UiSkillTree", "弹出说明文字", "UiPubLicSetting",
        ];
        let mut seen = 0;
        for name in layouts {
            let text = files.text(&format!(r"\Ui\ui3\{name}.ini")).unwrap_or_else(|| panic!("no {name}.ini"));
            assert!(!text.contains('\u{fffd}'), "{name}.ini is not clean UTF-8");
            for sec in parse_ini(&text) {
                let Some(path) = sec.str("Image").filter(|p| !p.is_empty() && !p.ends_with('\\')) else { continue };
                seen += 1;
                if path.to_ascii_lowercase().ends_with(".jpg") {
                    assert!(files.read(path).is_some(), "{name} [{}]: {path}", sec.name);
                } else {
                    let spr = files.spr(path).unwrap_or_else(|| panic!("{name} [{}]: {path}", sec.name));
                    assert!(!spr.frames.is_empty(), "{path} has no frame");
                }
            }
        }
        assert!(seen > 50, "only {seen} pictures checked");
        for series in 0..5 {
            for sex in 0..2 {
                let (series, sex) = normalize_series_sex(series, sex);
                for pose in 0..3 {
                    let path = role_sprite(r"\Spr\Ui3\登入界面\选存档人物\角色", series, sex, pose);
                    assert!(files.spr(&path).is_some(), "{path}");
                }
            }
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_bundled_server_list_only_has_loopback_addresses() {
        let text = files().text(r"\settings\ServerList.ini").unwrap();
        let pick = ServerPick::load(&text, "127.0.0.1:5622");
        let all: Vec<&Server> = pick.regions.iter().flat_map(|r| &r.1).collect();
        assert!(!all.is_empty());
        // The client sends the password in plain text, so no public host may be listed.
        for s in all {
            let ip: std::net::SocketAddr = s.address.parse().unwrap();
            assert!(ip.ip().is_loopback(), "{}", s.address);
        }
    }

    #[test]
    fn the_server_list_fills_ports_and_selects_the_launch_address() {
        let pick = ServerPick::load(LIST, "127.0.0.3:9000");
        assert_eq!(pick.regions[0].1[0].address, "127.0.0.1:9000");
        assert_eq!(pick.regions[0].1[1].address, "127.0.0.2:7000");
        assert_eq!((pick.region, pick.server), (1, 0));

        let mut pick = ServerPick::load(LIST, "10.0.0.5:5622");
        assert_eq!(pick.regions[0].1.len(), 3, "an unlisted address becomes the first entry");
        assert_eq!(pick.confirm(20), Some("10.0.0.5:5622".into()));
        let mut pick = ServerPick::load("", "127.0.0.1:5622");
        assert_eq!(pick.confirm(20), Some("127.0.0.1:5622".into()));
    }

    #[test]
    fn server_window_goes_from_servers_to_regions_to_start() {
        let mut pick = ServerPick::load(LIST, "127.0.0.1:5622");
        pick.open(20);
        assert!(!pick.cancel(20));
        assert!(pick.choosing_region);
        pick.set_selected(1, 20);
        assert_eq!(pick.confirm(20), None, "a region only opens its list");
        assert_eq!(pick.title(0), Some("C"));
        pick.set_selected(5, 20);
        assert_eq!(pick.selected(), 0, "past the end keeps the row");
        assert_eq!(pick.confirm(20), Some("127.0.0.3:5622".into()));
        assert!(!pick.cancel(20));
        assert!(pick.cancel(20));
    }

    #[test]
    fn the_list_scrolls_to_keep_the_selection_visible() {
        let rows: String = (0..30).map(|i| format!("{i}_Title=S{i}\n{i}_Address=127.0.0.1:{}\n", 100 + i)).collect();
        let mut pick = ServerPick::load(
            &format!("[List]\nRegionCount=1\n[Region_0]\nCount=30\n{rows}"),
            "127.0.0.1:100",
        );
        pick.set_selected(25, 20);
        assert_eq!(pick.top, 6);
        pick.scroll_to(99, 20);
        assert_eq!(pick.top, 10);
        pick.set_selected(0, 20);
        assert_eq!(pick.top, 0);
    }

    #[test]
    fn arrow_keys_follow_the_original_windows() {
        use Btn::*;
        let go = |s, from, keys: &[Nav]| keys.iter().fold(from, |b, k| nav_target(s, b, *k).or(b));
        assert_eq!(go(Screen::Start, Some(EnterGame), &[Nav::Up]), Some(Exit));
        assert_eq!(go(Screen::Start, Some(Exit), &[Nav::Down]), Some(EnterGame));
        assert_eq!(go(Screen::SelServer, None, &[Nav::Right]), Some(ServerCancel));
        assert_eq!(
            [1, 2, 3, 4].map(|n| go(Screen::Roles, Some(RoleOk), &vec![Nav::Down; n]).unwrap()),
            [RoleNew, RoleDel, RoleCancel, RoleOk]
        );
        assert_eq!(
            [1, 2, 3, 4].map(|n| go(Screen::Roles, Some(RoleOk), &vec![Nav::Up; n]).unwrap()),
            [RoleCancel, RoleDel, RoleNew, RoleOk]
        );
    }

    #[test]
    fn tab_walks_the_login_screen_both_ways() {
        let mut spot = Spot::Account;
        let mut seen = vec![spot];
        for _ in 0..4 {
            spot = tab_spot(spot, false);
            seen.push(spot);
        }
        assert_eq!(seen[1], Spot::Password);
        assert_eq!(seen[2..], [Btn::Login, Btn::Remember, Btn::LoginCancel].map(|b| Spot::Button(Some(b))));
        assert_eq!(tab_spot(spot, false), Spot::Account);
        assert_eq!(tab_spot(Spot::Account, true), spot);
    }

    #[test]
    fn errors_return_to_the_screen_the_original_opens() {
        use LoginPhase::*;
        assert_eq!(screen_after_error(Login, "fail password"), Login);
        assert_eq!(screen_after_error(Login, "fail connect refused"), SelServer);
        assert_eq!(screen_after_error(SelServer, "fail connect refused"), SelServer);
        assert_eq!(screen_after_error(CharSelect, "fail no_gameserver"), CharSelect);
        assert_eq!(screen_after_error(CharSelect, "fail connection lost"), SelServer);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn characters_stand_where_the_layout_puts_them() {
        let text = files().text(r"\Ui\ui3\UiSelPlayer.ini").unwrap();
        let sections = parse_ini(&text);
        let sec = sections.iter().find(|s| s.name == "SelRole");
        assert_eq!(role_offsets(sec, 1)[0], Vec2::ZERO);
        assert_eq!(role_offsets(sec, 2)[..2], [Vec2::new(-160.0, 0.0), Vec2::new(160.0, 0.0)]);
        assert_eq!(
            role_offsets(sec, 3),
            [Vec2::new(-250.0, 0.0), Vec2::new(0.0, -10.0), Vec2::new(250.0, 0.0)]
        );
    }

    #[test]
    fn character_buttons_follow_the_character_count() {
        assert!(!button_enabled(Btn::RoleOk, 0) && !button_enabled(Btn::RoleDel, 0));
        assert!(button_enabled(Btn::RoleNew, 2) && !button_enabled(Btn::RoleNew, 3));
    }

    #[test]
    fn the_stage_fits_the_window_and_stays_centred() {
        assert_eq!(stage_in(800.0, 600.0), (1.0, Vec2::ZERO));
        assert_eq!(stage_in(1920.0, 1080.0), (1.8, Vec2::new(240.0, 0.0)));
        assert_eq!(stage_in(1024.0, 768.0), (1.28, Vec2::ZERO));
    }

    #[test]
    fn button_frames_follow_press_and_hover() {
        let b = ButtonImage { id: Btn::Login, frames: vec![], up: 0, down: 1, over: Some(2) };
        assert_eq!([b.frame(false, false), b.frame(false, true), b.frame(true, true)], [0, 2, 1]);
        let plain = ButtonImage { over: None, ..b };
        assert_eq!(plain.frame(false, true), 0);
    }

    #[test]
    fn the_saved_choice_has_the_account_and_no_password() {
        let path = std::env::temp_dir().join(format!("jx-login-{}", std::process::id())).join("login.ini");
        let mut ui = PreGame {
            pick: ServerPick::load(LIST, "127.0.0.3:5622"),
            remember: true,
            remember_file: Some(path.clone()),
            ..default()
        };
        ui.save_choice("hiep=khach");
        let want = Remembered { account: "hiep=khach".into(), region: "Nam".into(), server: "C".into() };
        assert_eq!(Remembered::load(&path), want);
        assert!(!std::fs::read_to_string(&path).unwrap().to_lowercase().contains("pass"));
        ui.remember = false;
        ui.save_choice("hiep=khach");
        assert_eq!(Remembered::load(&path).account, "");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn long_messages_wrap_at_spaces() {
        let lines = wrap("Nhân vật đang đăng nhập ở máy chủ khác hoặc chưa mở khóa!", NOTICE_COLS);
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| l.chars().count() <= NOTICE_COLS));
    }
}
