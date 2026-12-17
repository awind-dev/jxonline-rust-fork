//! Party ("Tổ đội") on the client: the `team_*` / `lead` server lines, the
//! Ctrl+right-click player menu (original `PopUpContextPeopleMenu`) and the invite prompt.
//!
//! Protocol: `docs/spec/to-doi-party-spec.md` and `bins/gameserver/src/team.rs`.
//! Names on the wire have spaces replaced by `_`.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::ui_manager::{UiLayer, UiPointerState, UiSurface, UiSurfaceKind};
use crate::{Form, Net, RemotePlayers};

const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
const BORDER_GOLD: Color = Color::srgba(0.86, 0.70, 0.36, 0.85);
const PANEL_BG: Color = Color::srgba(0.08, 0.07, 0.05, 0.96);
const HOVER_BG: Color = Color::srgba(0.70, 0.56, 0.28, 0.35);
const INVITE_W: f32 = 300.0;

/// Writes a component field only when the value differs. Writing through Bevy's `Mut` marks the
/// component changed (and the UI layout dirty) even when the value is the same.
macro_rules! set_if_neq {
    ($place:expr, $value:expr) => {{
        let value = $value;
        if $place != value {
            $place = value;
        }
    }};
}

/// One person of the party snapshot (`team_member`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamMember {
    pub id: u32,
    pub level: i32,
    pub leader: bool,
    pub world: i32,
    /// Wire name (`_` for spaces); see [`TeamMember::display_name`].
    pub name: String,
}

impl TeamMember {
    pub fn display_name(&self) -> String {
        self.name.replace('_', " ")
    }

    /// `MemberList` line: "name (level)".
    pub fn row_label(&self) -> String {
        format!("{} ({})", self.display_name(), self.level)
    }
}

/// Ctrl+right-click menu on another player, at a logical UI position.
#[derive(Clone, Debug, PartialEq)]
pub struct PeopleMenu {
    pub target: u32,
    pub pos: Vec2,
}

#[derive(Resource, Default)]
pub struct TeamState {
    /// Party id, 0 = no party.
    pub id: u32,
    /// Member cap of the leader (leader not counted).
    pub cap: i32,
    /// Leader first.
    pub members: Vec<TeamMember>,
    building: Option<(u32, i32, Vec<TeamMember>)>,
    /// `team_hp`: id -> (hp, hp_max, world).
    pub hp: HashMap<u32, (i32, i32, i32)>,
    pub lead_level: i32,
    pub lead_exp: i64,
    pub lead_next: i64,
    /// Open invite prompt: (leader id, display name).
    pub invite: Option<(u32, String)>,
    pub menu: Option<PeopleMenu>,
    menu_hovered: bool,
    /// Hovered invite button: `true` = "Đồng ý".
    invite_hovered: Option<bool>,
    /// Party panel (`P`).
    pub panel_open: bool,
    /// Selected `MemberList` line (player id).
    pub selected: Option<u32>,
    panel_hovered: Option<PanelBtn>,
    row_hovered: Option<usize>,
}

fn wire_name(s: &str) -> String {
    s.replace(' ', "_")
}

impl TeamState {
    /// Applies one server line. Returns `true` when the line belongs to the party feature.
    pub fn handle_line(&mut self, line: &str) -> bool {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let num = |i: usize| parts.get(i).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        match parts.first().copied() {
            Some("team_invited") => {
                let name = parts.get(2..).map(|p| p.join(" ")).unwrap_or_default();
                self.invite = Some((num(1) as u32, name.replace('_', " ")));
            }
            Some("team_begin") => self.building = Some((num(1) as u32, num(2) as i32, Vec::new())),
            Some("team_member") => {
                if let Some((_, _, list)) = self.building.as_mut() {
                    list.push(TeamMember {
                        id: num(1) as u32,
                        level: num(2) as i32,
                        leader: num(3) == 1,
                        world: num(4) as i32,
                        name: parts.get(5..).map(|p| p.join("_")).unwrap_or_default(),
                    });
                }
            }
            Some("team_end") => {
                if let Some((id, cap, list)) = self.building.take() {
                    self.hp.retain(|k, _| list.iter().any(|m| m.id == *k));
                    self.id = id;
                    self.cap = cap;
                    self.members = list;
                    if self.selected.is_some_and(|id| !self.members.iter().any(|m| m.id == id)) {
                        self.selected = None;
                    }
                }
            }
            Some("team_none") => {
                self.id = 0;
                self.cap = 0;
                self.members.clear();
                self.hp.clear();
                self.building = None;
                self.selected = None;
            }
            Some("team_hp") => {
                self.hp.insert(num(1) as u32, (num(2) as i32, num(3) as i32, num(4) as i32));
            }
            Some("lead") => {
                self.lead_level = num(1) as i32;
                self.lead_exp = num(2);
                self.lead_next = num(3);
            }
            // Feedback comes in the `msg` line after it.
            Some("ok" | "fail") if parts.get(1).is_some_and(|v| v.starts_with("team_")) => {}
            _ => return false,
        }
        true
    }

    pub fn is_leader(&self, my_name: &str) -> bool {
        self.id != 0 && self.members.first().is_some_and(|m| m.leader && m.name == wire_name(my_name))
    }

    /// The "Mời vào nhóm" item shows with no party, or for the leader of a party that is not full.
    pub fn can_invite(&self, my_name: &str) -> bool {
        self.id == 0 || (self.is_leader(my_name) && (self.members.len() as i32 - 1) < self.cap)
    }

    /// `Leave` and `Dismiss` share one place: `Dismiss` for the leader, `Leave` otherwise.
    pub fn panel_btn_visible(&self, my_name: &str, b: PanelBtn) -> bool {
        match b {
            PanelBtn::Leave => !self.is_leader(my_name),
            PanelBtn::Dismiss => self.is_leader(my_name),
            _ => true,
        }
    }

    /// `Invite`, `Refresh` and `CloseTeam` have no action in V1 and stay disabled.
    pub fn panel_btn_enabled(&self, my_name: &str, b: PanelBtn) -> bool {
        let me = wire_name(my_name);
        let other_selected = self
            .selected
            .is_some_and(|id| self.members.iter().any(|m| m.id == id && m.name != me));
        match b {
            PanelBtn::Kick | PanelBtn::Appoint => self.is_leader(my_name) && other_selected,
            PanelBtn::Leave => self.id != 0 && !self.is_leader(my_name),
            PanelBtn::Dismiss => self.is_leader(my_name),
            PanelBtn::Cancel => true,
            PanelBtn::Invite | PanelBtn::Refresh | PanelBtn::CloseTeam => false,
        }
    }

    /// Server line a panel button sends.
    pub fn panel_btn_command(&self, b: PanelBtn) -> Option<String> {
        match b {
            PanelBtn::Kick => self.selected.map(|id| format!("team_kick {id}")),
            PanelBtn::Appoint => self.selected.map(|id| format!("team_captain {id}")),
            PanelBtn::Leave => Some("team_leave".into()),
            PanelBtn::Dismiss => Some("team_dismiss".into()),
            _ => None,
        }
    }
}

/// `[Main]` of `UiTeamManage.ini`, copied from the VLOFFLINE client with the original names.
const PANEL_IMG: &str = r"\Spr\Ui3\组队\组队2.spr";
const PANEL_W: f32 = 340.0;
const PANEL_H: f32 = 257.0;
/// Original pixels (800x600 UI) scaled like the Esc menu.
const SCALE: f32 = 1.24;
/// Above other windows, below the menu and the invite prompt.
const PANEL_LAYER: i32 = UiLayer::POPUP - 1;
/// `[MemberList]`: 8 lines fit 140 px (leader + 7 members).
const LIST_LEFT: f32 = 5.0;
const LIST_TOP: f32 = 54.0;
const LIST_W: f32 = 125.0;
const LIST_ROWS: usize = 8;
const ROW_H: f32 = 140.0 / LIST_ROWS as f32;
const LIST_COLOR: Color = Color::srgb_u8(218, 255, 165);
const LIST_SEL_COLOR: Color = Color::srgb_u8(255, 253, 122);
const LIST_SEL_BG: Color = Color::srgb_u8(150, 142, 105);

/// Buttons of `UiTeamManage.ini`.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanelBtn {
    Invite,
    Kick,
    Appoint,
    Refresh,
    Leave,
    Dismiss,
    CloseTeam,
    Cancel,
}

/// One ini button section: place and frames.
struct BtnSpec {
    path: &'static str,
    left: f32,
    top: f32,
    w: f32,
    h: f32,
    up: usize,
    down: usize,
    over: Option<usize>,
    disable: Option<usize>,
}

impl PanelBtn {
    const ALL: [PanelBtn; 8] = [
        PanelBtn::Invite,
        PanelBtn::Kick,
        PanelBtn::Appoint,
        PanelBtn::Refresh,
        PanelBtn::Leave,
        PanelBtn::Dismiss,
        PanelBtn::CloseTeam,
        PanelBtn::Cancel,
    ];

    fn spec(self) -> BtnSpec {
        let b = |path, left, top| BtnSpec {
            path,
            left,
            top,
            w: 60.0,
            h: 16.0,
            up: 0,
            down: 1,
            over: Some(3),
            disable: Some(2),
        };
        match self {
            PanelBtn::Invite => b(r"\Spr\Ui3\组队\邀请加入.spr", 140.0, 58.0),
            PanelBtn::Kick => b(r"\Spr\Ui3\组队\踢出队伍.spr", 140.0, 78.0),
            // The sprite has one frame only: the disabled state is drawn dimmed.
            PanelBtn::Appoint => BtnSpec { up: 0, down: 0, over: None, disable: None, ..b(r"\Spr\Ui3\组队\队长移交.spr", 138.0, 96.0) },
            PanelBtn::Refresh => b(r"\Spr\Ui3\组队\刷新列表.spr", 140.0, 118.0),
            PanelBtn::Leave => b(r"\Spr\Ui3\组队\离开队伍.spr", 140.0, 138.0),
            PanelBtn::Dismiss => b(r"\Spr\Ui3\组队\解散队伍.spr", 140.0, 138.0),
            // Check box: Up=0, Down=2, DisableFrame=1.
            PanelBtn::CloseTeam => BtnSpec {
                path: r"\Spr\Ui3\组队\组队开关.spr",
                left: 4.0,
                top: 235.0,
                w: 173.0,
                h: 18.0,
                up: 0,
                down: 2,
                over: None,
                disable: Some(1),
            },
            PanelBtn::Cancel => BtnSpec {
                path: r"\spr\Ui3\组队\关闭.spr",
                left: 177.0,
                top: 235.0,
                w: 159.0,
                h: 18.0,
                up: 0,
                down: 1,
                over: Some(2),
                disable: None,
            },
        }
    }
}

#[derive(Component)]
pub struct TeamPanelRoot;

/// `MemberList` line `i`.
#[derive(Component, Clone, Copy)]
pub struct TeamPanelRow(usize);

/// `LeaderAbility` text.
#[derive(Component)]
pub struct TeamPanelCap;

#[derive(Component)]
pub struct TeamBtnFrames(Vec<Handle<Image>>);

#[derive(Component)]
pub struct TeamMenuRoot;

#[derive(Component)]
pub struct TeamMenuItem;

#[derive(Component)]
pub struct TeamInviteRoot;

#[derive(Component)]
pub struct TeamInviteText;

/// `true` = "Đồng ý", `false` = "Từ chối".
#[derive(Component, Clone, Copy)]
pub struct TeamInviteBtn(bool);

pub fn spawn_team_ui(commands: &mut Commands, font: Handle<Font>) {
    let text_font = |size: f32| TextFont { font: font.clone().into(), font_size: FontSize::Px(size), ..default() };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::all(Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(BORDER_GOLD),
            GlobalZIndex(UiLayer::POPUP),
            UiSurface::new(UiSurfaceKind::TeamMenu, UiLayer::POPUP),
            TeamMenuRoot,
        ))
        .with_children(|menu| {
            menu.spawn((
                Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)), ..default() },
                BackgroundColor(Color::NONE),
                TeamMenuItem,
            ))
            .with_children(|item| {
                item.spawn((Text::new("Mời vào nhóm"), text_font(15.0), TextColor(TEXT_MAIN)));
            });
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(20.0),
                margin: UiRect::left(Val::Px(-INVITE_W / 2.0)),
                width: Val::Px(INVITE_W),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(BORDER_GOLD),
            GlobalZIndex(UiLayer::POPUP),
            UiSurface::new(UiSurfaceKind::TeamInvite, UiLayer::POPUP),
            TeamInviteRoot,
        ))
        .with_children(|root| {
            root.spawn((Text::new(""), text_font(16.0), TextColor(TEXT_MAIN), TeamInviteText));
            root.spawn(Node { column_gap: Val::Px(16.0), ..default() }).with_children(|row| {
                for (accept, label) in [(true, "Đồng ý"), (false, "Từ chối")] {
                    row.spawn((
                        Node {
                            width: Val::Px(96.0),
                            height: Val::Px(28.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BorderColor::all(BORDER_GOLD),
                        TeamInviteBtn(accept),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(label), text_font(15.0), TextColor(TEXT_MAIN)));
                    });
                }
            });
        });
}

fn under_cursor(pointer: &UiPointerState, cn: &ComputedNode, tf: &UiGlobalTransform) -> bool {
    pointer.cursor_phys.is_some_and(|pt| cn.size.x > 0.0 && cn.contains_point(*tf, pt))
}

/// Clicks on the player menu and the invite prompt. Runs before `walk`, which opens the menu.
pub fn update_team_ui(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    net: Res<Net>,
    audio: Res<Audio>,
    remote: Res<RemotePlayers>,
    mut team: ResMut<TeamState>,
    mut pointer: ResMut<UiPointerState>,
    item_q: Query<(&ComputedNode, &UiGlobalTransform), With<TeamMenuItem>>,
    btn_q: Query<(&TeamInviteBtn, &ComputedNode, &UiGlobalTransform)>,
) {
    if !f.in_game {
        team.menu = None;
        return;
    }

    if let Some(menu) = team.menu.clone() {
        let over_menu = pointer.allows(UiSurfaceKind::TeamMenu);
        team.menu_hovered = over_menu && item_q.iter().any(|(cn, tf)| under_cursor(&pointer, cn, tf));
        if !remote.positions.contains_key(&menu.target) {
            team.menu = None;
        } else if mouse.just_released(MouseButton::Left) {
            if team.menu_hovered && pointer.allows_left(UiSurfaceKind::TeamMenu) {
                pointer.consume_left();
                let _ = net.tx.send(format!("team_invite {}", menu.target));
                audio.play_ui(UiSound::WndOpenClose);
            }
            team.menu = None;
        } else if mouse.just_pressed(MouseButton::Right) && !over_menu {
            // A new Ctrl+right-click in `walk` opens it again at the new place.
            team.menu = None;
        }
    }
    if team.menu.is_none() {
        team.menu_hovered = false;
    }

    let Some((leader, _)) = team.invite.clone() else {
        team.invite_hovered = None;
        return;
    };
    let hovered = if pointer.allows(UiSurfaceKind::TeamInvite) {
        btn_q.iter().find_map(|(b, cn, tf)| under_cursor(&pointer, cn, tf).then_some(b.0))
    } else {
        None
    };
    if hovered.is_some() && hovered != team.invite_hovered {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    team.invite_hovered = hovered;
    if let Some(accept) = hovered {
        if mouse.just_released(MouseButton::Left) && pointer.allows_left(UiSurfaceKind::TeamInvite) {
            pointer.consume_left();
            let _ = net.tx.send(format!("team_reply {leader} {}", u8::from(accept)));
            audio.play_ui(UiSound::WndOpenClose);
            team.invite = None;
            team.invite_hovered = None;
        }
    }
}

pub fn sync_team_ui(
    team: Res<TeamState>,
    mut menu_q: Query<&mut Node, (With<TeamMenuRoot>, Without<TeamInviteRoot>)>,
    mut item_q: Query<&mut BackgroundColor, (With<TeamMenuItem>, Without<TeamInviteBtn>)>,
    mut invite_q: Query<&mut Node, (With<TeamInviteRoot>, Without<TeamMenuRoot>)>,
    mut text_q: Query<&mut Text, With<TeamInviteText>>,
    mut btn_q: Query<(&TeamInviteBtn, &mut BackgroundColor), Without<TeamMenuItem>>,
) {
    for mut n in &mut menu_q {
        match &team.menu {
            Some(m) => {
                set_if_neq!(n.display, Display::Flex);
                set_if_neq!(n.left, Val::Px(m.pos.x + 2.0));
                set_if_neq!(n.top, Val::Px(m.pos.y + 2.0));
            }
            None => set_if_neq!(n.display, Display::None),
        }
    }
    for mut bg in &mut item_q {
        set_if_neq!(bg.0, if team.menu_hovered { HOVER_BG } else { Color::NONE });
    }
    for mut n in &mut invite_q {
        set_if_neq!(n.display, if team.invite.is_some() { Display::Flex } else { Display::None });
    }
    if let Some((_, name)) = &team.invite {
        let want = format!("[{name}] mời bạn gia nhập đội ngũ.");
        for mut t in &mut text_q {
            if t.0 != want {
                t.0 = want.clone();
            }
        }
    }
    for (b, mut bg) in &mut btn_q {
        set_if_neq!(bg.0, if team.invite_hovered == Some(b.0) { HOVER_BG } else { Color::NONE });
    }
}

fn px(v: f32) -> Val {
    Val::Px(v * SCALE)
}

/// Party panel (`UiTeamManage.ini`), centered like `[Main]` (Left=230, Top=170 of 800x600).
pub fn spawn_team_panel(
    commands: &mut Commands,
    files: &crate::files::Files,
    images: &mut Assets<Image>,
    font: Handle<Font>,
) {
    let bg = crate::ui::load_spr_frames(files, images, PANEL_IMG).into_iter().next();
    let buttons: Vec<(PanelBtn, Vec<Handle<Image>>)> = PanelBtn::ALL
        .into_iter()
        .map(|b| (b, crate::ui::load_spr_frames(files, images, b.spec().path)))
        .collect();
    let text_font = |size: f32| TextFont { font: font.clone().into(), font_size: FontSize::Px(size * SCALE), ..default() };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                margin: UiRect { left: px(-PANEL_W / 2.0), top: px(-PANEL_H / 2.0), ..default() },
                width: px(PANEL_W),
                height: px(PANEL_H),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(PANEL_LAYER),
            UiSurface::new(UiSurfaceKind::TeamPanel, PANEL_LAYER),
            TeamPanelRoot,
        ))
        .with_children(|panel| {
            if let Some(bg) = bg {
                panel.spawn((
                    Node { position_type: PositionType::Absolute, width: px(PANEL_W), height: px(229.0), ..default() },
                    ImageNode::new(bg),
                ));
            }
            panel
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(LIST_LEFT),
                    top: px(LIST_TOP),
                    width: px(LIST_W),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|list| {
                    for i in 0..LIST_ROWS {
                        list.spawn((
                            Node { width: px(LIST_W), height: px(ROW_H), padding: UiRect::left(px(2.0)), ..default() },
                            Text::new(""),
                            text_font(13.0),
                            TextColor(LIST_COLOR),
                            BackgroundColor(Color::NONE),
                            TeamPanelRow(i),
                        ));
                    }
                });
            // `[LeaderAbility]`: Left=80 Top=207 Width=50, centered.
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(80.0),
                    top: px(205.0),
                    width: px(50.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Text::new(""),
                text_font(14.0),
                TextColor(LIST_COLOR),
                TeamPanelCap,
            ));
            for (btn, frames) in buttons {
                let s = btn.spec();
                let Some(up) = frames.get(s.up).cloned() else { continue };
                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(s.left),
                        top: px(s.top),
                        width: px(s.w),
                        height: px(s.h),
                        ..default()
                    },
                    ImageNode::new(up),
                    TeamBtnFrames(frames),
                    btn,
                ));
            }
        });
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct PanelKeys<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    chat: Res<'w, crate::jx_features::ChatState>,
    minimap: Res<'w, crate::minimap::MinimapState>,
    p0: Res<'w, crate::p0_ui::P0State>,
    dialog: Res<'w, crate::dialog_ui::DialogState>,
}

impl PanelKeys<'_> {
    /// `P` toggles the panel when no text input or modal takes the keyboard.
    fn toggle_pressed(&self) -> bool {
        !self.chat.typing
            && !self.minimap.blocks_keyboard()
            && !self.p0.blocks_keyboard()
            && !self.dialog.open
            && !self.dialog.dead
            && self.keys.just_pressed(KeyCode::KeyP)
    }
}

/// `P` key and clicks on the party panel.
pub fn update_team_panel(
    f: Res<Form>,
    keys: PanelKeys,
    mouse: Res<ButtonInput<MouseButton>>,
    net: Res<Net>,
    audio: Res<Audio>,
    mut team: ResMut<TeamState>,
    mut pointer: ResMut<UiPointerState>,
    btn_q: Query<(&PanelBtn, &ComputedNode, &UiGlobalTransform)>,
    row_q: Query<(&TeamPanelRow, &ComputedNode, &UiGlobalTransform)>,
) {
    if !f.in_game {
        team.panel_open = false;
        return;
    }
    if keys.toggle_pressed() {
        team.panel_open = !team.panel_open;
        audio.play_ui(UiSound::WndOpenClose);
    }
    if !team.panel_open || !pointer.allows(UiSurfaceKind::TeamPanel) {
        team.panel_hovered = None;
        team.row_hovered = None;
        return;
    }

    let me = f.role.clone();
    let hovered = btn_q.iter().find_map(|(b, cn, tf)| {
        (team.panel_btn_visible(&me, *b) && under_cursor(&pointer, cn, tf)).then_some(*b)
    });
    if hovered.is_some_and(|b| team.panel_btn_enabled(&me, b)) && hovered != team.panel_hovered {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    team.panel_hovered = hovered;
    team.row_hovered = row_q
        .iter()
        .find_map(|(r, cn, tf)| (r.0 < team.members.len() && under_cursor(&pointer, cn, tf)).then_some(r.0));

    if !(mouse.just_released(MouseButton::Left) && pointer.allows_left(UiSurfaceKind::TeamPanel)) {
        return;
    }
    pointer.consume_left();
    if let Some(row) = team.row_hovered {
        team.selected = team.members.get(row).map(|m| m.id);
        return;
    }
    let Some(btn) = hovered.filter(|b| team.panel_btn_enabled(&me, *b)) else { return };
    audio.play_ui(UiSound::WndOpenClose);
    if btn == PanelBtn::Cancel {
        team.panel_open = false;
    } else if let Some(cmd) = team.panel_btn_command(btn) {
        let _ = net.tx.send(cmd);
    }
}

pub fn sync_team_panel(
    f: Res<Form>,
    team: Res<TeamState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut root_q: Query<&mut Node, (With<TeamPanelRoot>, Without<PanelBtn>)>,
    mut btn_q: Query<(&PanelBtn, &TeamBtnFrames, &mut ImageNode, &mut Node), Without<TeamPanelRoot>>,
    mut row_q: Query<(&TeamPanelRow, &mut Text, &mut TextColor, &mut BackgroundColor), Without<TeamPanelCap>>,
    mut cap_q: Query<&mut Text, (With<TeamPanelCap>, Without<TeamPanelRow>)>,
) {
    for mut n in &mut root_q {
        let want = if team.panel_open { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    if !team.panel_open {
        return;
    }
    let me = f.role.as_str();
    let pressed = mouse.pressed(MouseButton::Left);
    for (btn, frames, mut img, mut node) in &mut btn_q {
        let visible = team.panel_btn_visible(me, *btn);
        set_if_neq!(node.display, if visible { Display::Flex } else { Display::None });
        let s = btn.spec();
        let enabled = team.panel_btn_enabled(me, *btn);
        let hot = team.panel_hovered == Some(*btn);
        let idx = match (enabled, s.disable) {
            (false, Some(d)) => d,
            (false, None) => s.up,
            (true, _) if hot && pressed => s.down,
            (true, _) if hot => s.over.unwrap_or(s.up),
            _ => s.up,
        };
        if let Some(h) = frames.0.get(idx) {
            if img.image != *h {
                img.image = h.clone();
            }
        }
        // Sprites without a disabled frame are dimmed instead.
        set_if_neq!(img.color, if !enabled && s.disable.is_none() { Color::srgba(1.0, 1.0, 1.0, 0.45) } else { Color::WHITE });
    }
    for (row, mut text, mut color, mut bg) in &mut row_q {
        let member = team.members.get(row.0);
        let label = member.map(TeamMember::row_label).unwrap_or_default();
        if text.0 != label {
            text.0 = label;
        }
        let selected = member.is_some_and(|m| team.selected == Some(m.id));
        set_if_neq!(color.0, if selected { LIST_SEL_COLOR } else { LIST_COLOR });
        set_if_neq!(bg.0, if selected { LIST_SEL_BG } else { Color::NONE });
    }
    let cap = if team.id != 0 { team.cap.to_string() } else { String::new() };
    for mut t in &mut cap_q {
        if t.0 != cap {
            t.0 = cap.clone();
        }
    }
}

/// Most rows: 7 members besides the local player.
const HP_ROWS: usize = 7;
const HP_ROW_W: f32 = 150.0;
const HP_BAR_H: f32 = 6.0;
const GREY: Color = Color::srgb(0.55, 0.55, 0.55);

/// One member HP row at the left side.
#[derive(Clone, Debug, PartialEq)]
pub struct HpRow {
    pub label: String,
    pub ratio: f32,
    /// On another map or dead.
    pub grey: bool,
}

impl TeamState {
    /// Rows for the other members, leader first. A member without `team_hp` yet shows full.
    pub fn hp_rows(&self, my_name: &str, my_world: i32) -> Vec<HpRow> {
        let me = wire_name(my_name);
        self.members
            .iter()
            .filter(|m| m.name != me)
            .map(|m| {
                let (ratio, world, dead) = match self.hp.get(&m.id) {
                    Some(&(hp, max, world)) => ((hp as f32 / max.max(1) as f32).clamp(0.0, 1.0), world, hp <= 0),
                    None => (1.0, m.world, false),
                };
                HpRow { label: m.row_label(), ratio, grey: dead || world != my_world }
            })
            .collect()
    }
}

/// Same color steps as the head HP bar (`sync_player_hp_bar`).
pub fn hp_color(ratio: f32) -> Color {
    if ratio > 0.5 {
        Color::srgb(0.22, 0.84, 0.34)
    } else if ratio > 0.25 {
        Color::srgb(0.92, 0.68, 0.18)
    } else {
        Color::srgb(0.90, 0.20, 0.20)
    }
}

#[derive(Component, Clone, Copy)]
pub struct TeamHpRow(usize);

#[derive(Component, Clone, Copy)]
pub struct TeamHpName(usize);

#[derive(Component, Clone, Copy)]
pub struct TeamHpFill(usize);

/// Member HP rows below the top HUD. No pointer surface: clicks go to the world.
pub fn spawn_team_hp(commands: &mut Commands, font: Handle<Font>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(crate::ui_manager::LEFT_DOCK_LEFT),
                top: Val::Px(crate::ui_manager::LEFT_DOCK_TOP),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            GlobalZIndex(UiLayer::HUD_BASE),
        ))
        .with_children(|col| {
            for i in 0..HP_ROWS {
                col.spawn((
                    Node {
                        width: Val::Px(HP_ROW_W),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.0),
                        display: Display::None,
                        ..default()
                    },
                    TeamHpRow(i),
                ))
                .with_children(|row| {
                    row.spawn((
                        Text::new(""),
                        TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                        TextColor(TEXT_MAIN),
                        TeamHpName(i),
                    ));
                    row.spawn((
                        Node { width: Val::Px(HP_ROW_W), height: Val::Px(HP_BAR_H), border: UiRect::all(Val::Px(1.0)), ..default() },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.9)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                            BackgroundColor(hp_color(1.0)),
                            TeamHpFill(i),
                        ));
                    });
                });
            }
        });
}

pub fn sync_team_hp(
    f: Res<Form>,
    team: Res<TeamState>,
    mut row_q: Query<(&TeamHpRow, &mut Node), Without<TeamHpFill>>,
    mut name_q: Query<(&TeamHpName, &mut Text, &mut TextColor)>,
    mut fill_q: Query<(&TeamHpFill, &mut Node, &mut BackgroundColor), Without<TeamHpRow>>,
) {
    let my_world = f.spawn.map(|s| s.0).unwrap_or(0);
    let rows = if f.in_game { team.hp_rows(&f.role, my_world) } else { Vec::new() };
    for (r, mut node) in &mut row_q {
        let want = if r.0 < rows.len() { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (n, mut text, mut color) in &mut name_q {
        let Some(row) = rows.get(n.0) else { continue };
        if text.0 != row.label {
            text.0 = row.label.clone();
        }
        set_if_neq!(color.0, if row.grey { GREY } else { TEXT_MAIN });
    }
    for (fl, mut node, mut bg) in &mut fill_q {
        let Some(row) = rows.get(fl.0) else { continue };
        set_if_neq!(node.width, Val::Percent(row.ratio * 100.0));
        set_if_neq!(bg.0, if row.grey { GREY } else { hp_color(row.ratio) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(t: &mut TeamState, lines: &[&str]) {
        for l in lines {
            assert!(t.handle_line(l), "not a party line: {l}");
        }
    }

    #[test]
    fn snapshot_builds_the_party_leader_first() {
        let mut t = TeamState::default();
        feed(
            &mut t,
            &["team_begin 7 3", "team_member 11 20 1 53 Tieu_Phong", "team_member 22 18 0 11 Nhac", "team_end"],
        );
        assert_eq!((t.id, t.cap, t.members.len()), (7, 3, 2));
        assert_eq!(
            t.members[0],
            TeamMember { id: 11, level: 20, leader: true, world: 53, name: "Tieu_Phong".into() }
        );
        assert_eq!(t.members[0].display_name(), "Tieu Phong");
        assert!(t.is_leader("Tieu Phong"));
        assert!(!t.is_leader("Nhac"));
    }

    #[test]
    fn party_is_unchanged_until_team_end() {
        let mut t = TeamState::default();
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 A", "team_end"]);
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 A"]);
        assert_eq!(t.members.len(), 1);
        feed(&mut t, &["team_member 22 9 0 53 B", "team_end"]);
        assert_eq!(t.members.len(), 2);
    }

    #[test]
    fn team_none_clears_party_and_hp() {
        let mut t = TeamState::default();
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 A", "team_member 22 9 0 53 B", "team_end"]);
        feed(&mut t, &["team_hp 22 50 100 53"]);
        assert_eq!(t.hp.get(&22), Some(&(50, 100, 53)));
        feed(&mut t, &["team_none"]);
        assert_eq!((t.id, t.cap), (0, 0));
        assert!(t.members.is_empty() && t.hp.is_empty());
    }

    #[test]
    fn new_snapshot_drops_hp_of_people_who_left() {
        let mut t = TeamState::default();
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 A", "team_member 22 9 0 53 B", "team_end"]);
        feed(&mut t, &["team_hp 22 50 100 53"]);
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 A", "team_end"]);
        assert!(t.hp.is_empty());
    }

    #[test]
    fn invite_lead_and_replies() {
        let mut t = TeamState::default();
        feed(&mut t, &["team_invited 11 Tieu_Phong", "lead 6 1200 3400", "ok team_invite", "fail team_full"]);
        assert_eq!(t.invite, Some((11, "Tieu Phong".to_string())));
        assert_eq!((t.lead_level, t.lead_exp, t.lead_next), (6, 1200, 3400));
        assert!(!t.handle_line("stat 1 2 3"));
        assert!(!t.handle_line("fail blocked 1 2"));
        assert!(!t.handle_line("msg team_x"));
    }

    fn party(t: &mut TeamState) {
        feed(t, &["team_begin 7 3", "team_member 11 20 1 53 A", "team_member 22 9 0 53 B", "team_end"]);
    }

    #[test]
    fn panel_buttons_without_party() {
        let t = TeamState::default();
        for b in PanelBtn::ALL {
            assert_eq!(t.panel_btn_enabled("A", b), b == PanelBtn::Cancel, "{b:?}");
        }
        assert!(t.panel_btn_visible("A", PanelBtn::Leave));
        assert!(!t.panel_btn_visible("A", PanelBtn::Dismiss));
    }

    #[test]
    fn panel_buttons_for_member_and_leader() {
        let mut t = TeamState::default();
        party(&mut t);
        // Member B: Leave only.
        assert!(t.panel_btn_visible("B", PanelBtn::Leave) && !t.panel_btn_visible("B", PanelBtn::Dismiss));
        assert!(t.panel_btn_enabled("B", PanelBtn::Leave));
        t.selected = Some(11);
        assert!(!t.panel_btn_enabled("B", PanelBtn::Kick) && !t.panel_btn_enabled("B", PanelBtn::Appoint));
        // Leader A: Dismiss in the same place; Kick/Appoint need another selected member.
        assert!(t.panel_btn_visible("A", PanelBtn::Dismiss) && !t.panel_btn_visible("A", PanelBtn::Leave));
        assert!(t.panel_btn_enabled("A", PanelBtn::Dismiss));
        assert!(!t.panel_btn_enabled("A", PanelBtn::Kick), "self selected");
        t.selected = Some(22);
        assert!(t.panel_btn_enabled("A", PanelBtn::Kick) && t.panel_btn_enabled("A", PanelBtn::Appoint));
        for b in [PanelBtn::Invite, PanelBtn::Refresh, PanelBtn::CloseTeam] {
            assert!(!t.panel_btn_enabled("A", b), "{b:?} has no action in V1");
        }
    }

    #[test]
    fn panel_commands() {
        let mut t = TeamState::default();
        party(&mut t);
        t.selected = Some(22);
        assert_eq!(t.panel_btn_command(PanelBtn::Kick).as_deref(), Some("team_kick 22"));
        assert_eq!(t.panel_btn_command(PanelBtn::Appoint).as_deref(), Some("team_captain 22"));
        assert_eq!(t.panel_btn_command(PanelBtn::Leave).as_deref(), Some("team_leave"));
        assert_eq!(t.panel_btn_command(PanelBtn::Dismiss).as_deref(), Some("team_dismiss"));
        assert_eq!(t.panel_btn_command(PanelBtn::Cancel), None);
    }

    #[test]
    fn selection_is_dropped_when_the_member_leaves() {
        let mut t = TeamState::default();
        party(&mut t);
        t.selected = Some(22);
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 A", "team_end"]);
        assert_eq!(t.selected, None);
        t.selected = Some(11);
        feed(&mut t, &["team_none"]);
        assert_eq!(t.selected, None);
    }

    #[test]
    fn hp_rows_list_other_members_and_grey_out_other_map_or_dead() {
        let mut t = TeamState::default();
        feed(
            &mut t,
            &[
                "team_begin 7 3",
                "team_member 11 20 1 53 A",
                "team_member 22 9 0 53 B",
                "team_member 33 30 0 53 C",
                "team_member 44 12 0 11 D",
                "team_end",
                "team_hp 22 30 100 53",
                "team_hp 33 0 200 53",
            ],
        );
        let rows = t.hp_rows("B", 53);
        let names: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(names, ["A (20)", "C (30)", "D (12)"], "own row left out, leader first");
        assert_eq!((rows[0].ratio, rows[0].grey), (1.0, false), "no team_hp yet: full, not grey");
        assert_eq!((rows[1].ratio, rows[1].grey), (0.0, true), "dead");
        assert!(rows[2].grey, "other map");
        let rows = t.hp_rows("A", 53);
        assert_eq!((rows[0].label.as_str(), rows[0].ratio, rows[0].grey), ("B (9)", 0.3, false));
        assert!(TeamState::default().hp_rows("A", 53).is_empty());
    }

    #[test]
    fn hp_color_steps_match_the_head_bar() {
        assert_eq!(hp_color(0.6), Color::srgb(0.22, 0.84, 0.34));
        assert_eq!(hp_color(0.5), Color::srgb(0.92, 0.68, 0.18));
        assert_eq!(hp_color(0.25), Color::srgb(0.90, 0.20, 0.20));
    }

    #[test]
    fn member_row_label() {
        let mut t = TeamState::default();
        feed(&mut t, &["team_begin 7 3", "team_member 11 20 1 53 Tieu_Phong", "team_end"]);
        assert_eq!(t.members[0].row_label(), "Tieu Phong (20)");
    }

    #[test]
    fn party_panel_art_loads_from_data_client() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = crate::files::Files::scan(&root);
        let bg = files.spr(PANEL_IMG).expect("panel image");
        assert_eq!((bg.width, bg.height), (340, 229));
        // Every frame index the panel uses exists in its sprite.
        for b in PanelBtn::ALL {
            let s = b.spec();
            let n = files.spr(s.path).map(|spr| spr.frames.len()).unwrap_or(0);
            let max = [Some(s.up), Some(s.down), s.over, s.disable].into_iter().flatten().max().unwrap_or(0);
            assert!(max < n, "{b:?}: frame {max} of {n}");
        }
    }

    #[test]
    fn can_invite_with_no_party_or_as_leader_below_cap() {
        let mut t = TeamState::default();
        assert!(t.can_invite("A"));
        feed(&mut t, &["team_begin 7 1", "team_member 11 20 1 53 A", "team_end"]);
        assert!(t.can_invite("A"));
        feed(&mut t, &["team_begin 7 1", "team_member 11 20 1 53 A", "team_member 22 9 0 53 B", "team_end"]);
        assert!(!t.can_invite("A"), "full: 1 member for cap 1");
        assert!(!t.can_invite("B"), "a member cannot invite");
    }
}
