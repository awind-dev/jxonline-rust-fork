//! Character Select & Character Creation UI overlays for Bishop login flow (`bevy::ui`).

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use jx_role::{series_starter_stats, MAX_ROLES_PER_ACCOUNT};

use crate::audio::{Audio, UiSound};
use crate::files::Files;
use crate::ui::LoginUi;
use crate::{CjkFont, Form, Net};

const BG_BACKDROP: Color = Color::srgba(0.03, 0.03, 0.035, 0.90);
const BG_PANEL: Color = Color::srgba(0.075, 0.068, 0.060, 0.96);
const BG_HEADER: Color = Color::srgb_u8(34, 28, 22);
const BG_CARD: Color = Color::srgba(0.115, 0.100, 0.084, 0.96);
const BG_CARD_SEL: Color = Color::srgba(0.18, 0.145, 0.105, 0.98);
const BG_CARD_HOVER: Color = Color::srgba(0.15, 0.125, 0.095, 0.98);
const BG_BTN: Color = Color::srgb_u8(46, 39, 31);
const BG_BTN_HOVER: Color = Color::srgb_u8(76, 63, 45);
const BG_BTN_PRESS: Color = Color::srgb_u8(32, 26, 20);
const BG_BTN_PRIMARY: Color = Color::srgb_u8(54, 78, 46);
const BG_BTN_PRIMARY_HOVER: Color = Color::srgb_u8(72, 106, 60);
const BG_BTN_DANGER: Color = Color::srgb_u8(94, 36, 34);
const BG_BTN_DANGER_HOVER: Color = Color::srgb_u8(136, 48, 44);
const BG_BTN_DISABLED: Color = Color::srgb_u8(34, 31, 28);
const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
const BORDER_GOLD_HI: Color = Color::srgb_u8(248, 214, 124);
const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);
const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
const TEXT_DIM: Color = Color::srgb_u8(168, 156, 136);
const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);
const TEXT_JADE: Color = Color::srgb_u8(132, 230, 144);
const TEXT_ERR: Color = Color::srgb_u8(248, 126, 118);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LoginPhase {
    #[default]
    Login,
    CharSelect,
    CharCreate,
    InGame,
}

#[derive(Clone, Debug)]
pub struct RoleEntry {
    pub name: String,
    pub series: u8,
    pub sex: i32,
    pub level: i32,
    pub world: i32,
    pub faction: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharBtnKind {
    Enter,
    OpenCreate,
    Delete,
    Logout,
    ConfirmCreate,
    CancelCreate,
    Series(u8),
    Sex(i32),
}

#[derive(Resource)]
pub struct CharSelectState {
    pub roles: Vec<RoleEntry>,
    pub selected: usize,
    pub new_name: String,
    pub new_series: u8,
    pub new_sex: i32,
    pub confirm_delete: Option<String>,
    pub status: String,
    pub is_error: bool,
    pub busy: bool,
    pub spawned: bool,
    pub hover_slot: Option<usize>,
    pub hover_btn: Option<CharBtnKind>,
}

impl Default for CharSelectState {
    fn default() -> Self {
        Self {
            roles: Vec::new(),
            selected: 0,
            new_name: String::new(),
            new_series: 1, // Mộc default
            new_sex: 0,    // Nam default
            confirm_delete: None,
            status: String::new(),
            is_error: false,
            busy: false,
            spawned: false,
            hover_slot: None,
            hover_btn: None,
        }
    }
}

impl CharSelectState {
    pub fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status = msg.into();
        self.is_error = is_error;
    }

    pub fn clamp_selected(&mut self) {
        if self.roles.is_empty() {
            self.selected = 0;
        } else if self.selected >= self.roles.len() {
            self.selected = self.roles.len() - 1;
        }
    }

    pub fn selected_role(&self) -> Option<&RoleEntry> {
        self.roles.get(self.selected)
    }
}

#[derive(Component)]
pub struct CharSelectUi;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PaneKind {
    Select,
    Create,
}

#[derive(Component)]
pub struct CharPane(PaneKind);

#[derive(Component)]
pub struct SlotCard(pub usize);

#[derive(Component)]
pub struct CharActionBtn(pub CharBtnKind);

#[derive(Component)]
pub enum CharTextTag {
    AccountTitle,
    SlotTitle(usize),
    SlotMeta(usize),
    NameInput,
    StatsPreview,
    Status,
    BtnLabel(CharBtnKind),
}

pub fn series_name(series: u8) -> &'static str {
    match series {
        0 => "Kim",
        1 => "Mộc",
        2 => "Thủy",
        3 => "Hỏa",
        4 => "Thổ",
        _ => "Mộc",
    }
}

fn series_color(series: u8) -> Color {
    match series {
        0 => Color::srgb_u8(244, 206, 98),  // Kim
        1 => Color::srgb_u8(112, 224, 132), // Mộc
        2 => Color::srgb_u8(110, 198, 250), // Thủy
        3 => Color::srgb_u8(248, 124, 102), // Hỏa
        4 => Color::srgb_u8(218, 174, 118), // Thổ
        _ => TEXT_GOLD,
    }
}

fn world_name(world: i32) -> String {
    match world {
        53 => "Ba Lăng Huyện".to_string(),
        20 => "Giang Tân Thôn".to_string(),
        54 => "Nam Nhạc Trấn".to_string(),
        78 => "Tương Dương".to_string(),
        11 => "Thành Đô".to_string(),
        37 => "Biện Kinh".to_string(),
        80 => "Dương Châu".to_string(),
        1 => "Phượng Tường".to_string(),
        162 | 176 => "Lâm An".to_string(),
        other => format!("Bản đồ {other}"),
    }
}

pub fn default_role_name(account: &str) -> String {
    let mut cleaned: String = account
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .take(20)
        .collect();
    if let Some(first) = cleaned.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    if cleaned.is_empty() {
        "HiepKhach".to_string()
    } else {
        cleaned
    }
}

fn spawn_btn(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    kind: CharBtnKind,
    label: &str,
    w: f32,
    h: f32,
    font_px: f32,
    bg: Color,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(w),
                height: Val::Px(h),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(BORDER_GOLD),
            CharActionBtn(kind),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(font_px),
                    ..default()
                },
                TextColor(TEXT_GOLD),
                CharTextTag::BtnLabel(kind),
            ));
        });
}

fn spawn_char_screen(commands: &mut Commands, font: Handle<Font>) {
    commands
        .spawn((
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
            BackgroundColor(BG_BACKDROP),
            GlobalZIndex(40),
            CharSelectUi,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(640.0),
                    max_width: Val::Percent(94.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor::all(BORDER_GOLD),
            ))
            .with_children(|panel| {
                // Header
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BG_HEADER),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("Chọn Nhân Vật — Võ Lâm Truyền Kỳ"),
                            TextLayout {
                                linebreak: LineBreak::NoWrap,
                                ..default()
                            },
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(TEXT_GOLD),
                        ));
                        hdr.spawn((
                            Text::new(""),
                            TextLayout {
                                linebreak: LineBreak::NoWrap,
                                ..default()
                            },
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(13.5),
                                ..default()
                            },
                            TextColor(TEXT_JADE),
                            CharTextTag::AccountTitle,
                        ));
                    });

                // Pane A: Character Select
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(10.0),
                            ..default()
                        },
                        CharPane(PaneKind::Select),
                    ))
                    .with_children(|sel| {
                        for idx in 0..MAX_ROLES_PER_ACCOUNT {
                            sel.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(74.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::Center,
                                    row_gap: Val::Px(4.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(BG_CARD),
                                BorderColor::all(BORDER_DIM),
                                SlotCard(idx),
                            ))
                            .with_children(|card| {
                                card.spawn((
                                    Text::new(""),
                                    TextLayout {
                                        linebreak: LineBreak::NoWrap,
                                        ..default()
                                    },
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(16.5),
                                        ..default()
                                    },
                                    TextColor(TEXT_GOLD),
                                    CharTextTag::SlotTitle(idx),
                                ));
                                card.spawn((
                                    Text::new(""),
                                    TextLayout {
                                        linebreak: LineBreak::NoWrap,
                                        ..default()
                                    },
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(13.0),
                                        ..default()
                                    },
                                    TextColor(TEXT_DIM),
                                    CharTextTag::SlotMeta(idx),
                                ));
                            });
                        }

                        // Action row
                        sel.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::Enter,
                                "Vào giang hồ",
                                152.0,
                                42.0,
                                15.0,
                                BG_BTN_PRIMARY,
                            );
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::OpenCreate,
                                "Tạo nhân vật",
                                146.0,
                                42.0,
                                15.0,
                                BG_BTN,
                            );
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::Delete,
                                "Xóa nhân vật",
                                140.0,
                                42.0,
                                15.0,
                                BG_BTN_DANGER,
                            );
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::Logout,
                                "Đăng xuất",
                                122.0,
                                42.0,
                                15.0,
                                BG_BTN,
                            );
                        });
                    });

                // Pane B: Character Create
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(12.0),
                            display: Display::None,
                            ..default()
                        },
                        CharPane(PaneKind::Create),
                    ))
                    .with_children(|cr| {
                        // Name input card
                        cr.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(6.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(BG_CARD),
                            BorderColor::all(BORDER_GOLD),
                        ))
                        .with_children(|box_n| {
                            box_n.spawn((
                                Text::new("Tên nhân vật (không dấu cách, tối đa 20 ký tự):"),
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(13.5),
                                    ..default()
                                },
                                TextColor(TEXT_DIM),
                            ));
                            box_n.spawn((
                                Text::new("_"),
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(TEXT_GOLD),
                                CharTextTag::NameInput,
                            ));
                        });

                        // Five Elements selector
                        cr.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|el_col| {
                            el_col.spawn((
                                Text::new("Chọn Ngũ Hành:"),
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(TEXT_MAIN),
                            ));
                            el_col
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(8.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    for s in 0..=4u8 {
                                        spawn_btn(
                                            row,
                                            &font,
                                            CharBtnKind::Series(s),
                                            series_name(s),
                                            112.0,
                                            38.0,
                                            15.0,
                                            BG_BTN,
                                        );
                                    }
                                });
                        });

                        // Gender selector
                        cr.spawn(Node {
                            width: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new("Giới tính:"),
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(TEXT_MAIN),
                            ));
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::Sex(0),
                                "Nam",
                                110.0,
                                36.0,
                                15.0,
                                BG_BTN,
                            );
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::Sex(1),
                                "Nữ",
                                110.0,
                                36.0,
                                15.0,
                                BG_BTN,
                            );
                        });

                        // Starter attributes preview
                        cr.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(BG_CARD),
                            BorderColor::all(BORDER_DIM),
                        ))
                        .with_children(|prev| {
                            prev.spawn((
                                Text::new(""),
                                TextLayout {
                                    linebreak: LineBreak::WordBoundary,
                                    ..default()
                                },
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(13.5),
                                    ..default()
                                },
                                TextColor(TEXT_JADE),
                                CharTextTag::StatsPreview,
                            ));
                        });

                        // Create action row
                        cr.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::FlexEnd,
                            column_gap: Val::Px(12.0),
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::CancelCreate,
                                "Quay lại",
                                140.0,
                                42.0,
                                15.0,
                                BG_BTN,
                            );
                            spawn_btn(
                                row,
                                &font,
                                CharBtnKind::ConfirmCreate,
                                "Xác nhận tạo",
                                168.0,
                                42.0,
                                15.0,
                                BG_BTN_PRIMARY,
                            );
                        });
                    });

                // Status footer
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            min_height: Val::Px(26.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|st| {
                        st.spawn((
                            Text::new(""),
                            TextLayout {
                                linebreak: LineBreak::WordBoundary,
                                ..default()
                            },
                            TextFont {
                                font: font.into(),
                                font_size: FontSize::Px(13.5),
                                ..default()
                            },
                            TextColor(TEXT_JADE),
                            CharTextTag::Status,
                        ));
                    });
            });
        });
}

pub fn sync_char_screen_lifecycle(
    mut commands: Commands,
    f: Res<Form>,
    mut char_ui: ResMut<CharSelectState>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    font: Res<CjkFont>,
    login_q: Query<Entity, (With<LoginUi>, Without<CharSelectUi>)>,
    char_q: Query<Entity, (With<CharSelectUi>, Without<LoginUi>)>,
) {
    match f.phase {
        LoginPhase::Login => {
            if char_ui.spawned || !char_q.is_empty() {
                for e in &char_q {
                    commands.entity(e).despawn();
                }
                char_ui.spawned = false;
            }
            if login_q.is_empty() {
                crate::spawn_login_screen(&mut commands, &files, &mut images, &font.0);
            }
        }
        LoginPhase::CharSelect | LoginPhase::CharCreate => {
            for e in &login_q {
                commands.entity(e).despawn();
            }
            if !char_ui.spawned || char_q.is_empty() {
                spawn_char_screen(&mut commands, font.0.clone());
                char_ui.spawned = true;
            }
        }
        LoginPhase::InGame => {
            for e in &login_q {
                commands.entity(e).despawn();
            }
            if char_ui.spawned || !char_q.is_empty() {
                for e in &char_q {
                    commands.entity(e).despawn();
                }
                char_ui.spawned = false;
            }
        }
    }
}

fn btn_active_in_phase(kind: CharBtnKind, phase: LoginPhase) -> bool {
    match phase {
        LoginPhase::CharSelect => matches!(
            kind,
            CharBtnKind::Enter | CharBtnKind::OpenCreate | CharBtnKind::Delete | CharBtnKind::Logout
        ),
        LoginPhase::CharCreate => matches!(
            kind,
            CharBtnKind::ConfirmCreate
                | CharBtnKind::CancelCreate
                | CharBtnKind::Series(_)
                | CharBtnKind::Sex(_)
        ),
        _ => false,
    }
}

fn trigger_enter(char_ui: &mut CharSelectState, net: &Net) {
    if char_ui.busy {
        return;
    }
    let Some(role) = char_ui.selected_role().cloned() else {
        char_ui.set_status("Chưa có nhân vật nào — hãy bấm Tạo nhân vật!", true);
        return;
    };
    char_ui.confirm_delete = None;
    char_ui.busy = true;
    char_ui.set_status(format!("Đang kết nối vào GameServer ({})...", role.name), false);
    let _ = net.tx.send(format!("select {}", role.name));
}

fn trigger_confirm_create(char_ui: &mut CharSelectState, net: &Net) {
    if char_ui.busy {
        return;
    }
    let trimmed = char_ui.new_name.trim().to_string();
    let count = trimmed.chars().count();
    if count == 0 || count > 20 || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        char_ui.set_status("Tên nhân vật phải dài 1..20 ký tự và không chứa dấu cách!", true);
        return;
    }
    char_ui.busy = true;
    char_ui.set_status(format!("Đang tạo nhân vật {trimmed}..."), false);
    let _ = net.tx.send(format!(
        "create {trimmed} {} {} 53",
        char_ui.new_series, char_ui.new_sex
    ));
}

pub fn update_char_select_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut key_ev: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    mut f: ResMut<Form>,
    mut char_ui: ResMut<CharSelectState>,
    net: Res<Net>,
    audio: Res<Audio>,
    slots_q: Query<(&SlotCard, &ComputedNode, &UiGlobalTransform)>,
    btns_q: Query<(&CharActionBtn, &ComputedNode, &UiGlobalTransform), Without<SlotCard>>,
) {
    if !matches!(f.phase, LoginPhase::CharSelect | LoginPhase::CharCreate) {
        char_ui.hover_slot = None;
        char_ui.hover_btn = None;
        return;
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());
    let prev_slot = char_ui.hover_slot;
    let prev_btn = char_ui.hover_btn;

    char_ui.hover_slot = if f.phase == LoginPhase::CharSelect {
        phys_cursor.and_then(|pt| {
            slots_q.iter().find_map(|(slot, cn, tf)| {
                (slot.0 < MAX_ROLES_PER_ACCOUNT && cn.size.x > 0.0 && cn.contains_point(*tf, pt))
                    .then_some(slot.0)
            })
        })
    } else {
        None
    };

    char_ui.hover_btn = phys_cursor.and_then(|pt| {
        btns_q.iter().find_map(|(btn, cn, tf)| {
            (btn_active_in_phase(btn.0, f.phase) && cn.size.x > 0.0 && cn.contains_point(*tf, pt))
                .then_some(btn.0)
        })
    });

    if (char_ui.hover_slot.is_some() && char_ui.hover_slot != prev_slot)
        || (char_ui.hover_btn.is_some() && char_ui.hover_btn != prev_btn)
    {
        audio.play_ui(UiSound::OverOutgameBtn);
    }

    if f.phase == LoginPhase::CharCreate && !char_ui.busy {
        for e in key_ev.read() {
            if !e.state.is_pressed() {
                continue;
            }
            match &e.logical_key {
                Key::Backspace => {
                    char_ui.new_name.pop();
                }
                Key::Escape => {
                    f.phase = LoginPhase::CharSelect;
                    char_ui.status.clear();
                }
                Key::Enter => {
                    trigger_confirm_create(&mut char_ui, &net);
                }
                _ => {
                    if let Some(t) = &e.text {
                        for ch in t.chars().filter(|c| !c.is_control() && !c.is_whitespace()) {
                            if char_ui.new_name.chars().count() < 20 {
                                char_ui.new_name.push(ch);
                            }
                        }
                    }
                }
            }
        }
    } else if f.phase == LoginPhase::CharSelect && !char_ui.busy {
        if !char_ui.roles.is_empty() {
            if keys.just_pressed(KeyCode::ArrowUp) {
                char_ui.selected = if char_ui.selected == 0 {
                    char_ui.roles.len() - 1
                } else {
                    char_ui.selected - 1
                };
                char_ui.confirm_delete = None;
            } else if keys.just_pressed(KeyCode::ArrowDown) {
                char_ui.selected = (char_ui.selected + 1) % char_ui.roles.len();
                char_ui.confirm_delete = None;
            }
        }
        if keys.just_pressed(KeyCode::Escape) {
            char_ui.confirm_delete = None;
        }
        if keys.just_pressed(KeyCode::Enter) {
            if !char_ui.roles.is_empty() {
                trigger_enter(&mut char_ui, &net);
            } else {
                char_ui.new_name = default_role_name(&f.account);
                char_ui.new_series = 1;
                char_ui.new_sex = 0;
                char_ui.status.clear();
                f.phase = LoginPhase::CharCreate;
            }
        }
    }

    if !mouse.just_released(MouseButton::Left) {
        return;
    }

    if let Some(slot_idx) = char_ui.hover_slot {
        audio.play_ui(UiSound::WndOpenClose);
        if slot_idx < char_ui.roles.len() {
            char_ui.selected = slot_idx;
            char_ui.confirm_delete = None;
        } else if !char_ui.busy && char_ui.roles.len() < MAX_ROLES_PER_ACCOUNT {
            if char_ui.new_name.is_empty() && char_ui.roles.is_empty() {
                char_ui.new_name = default_role_name(&f.account);
            }
            char_ui.confirm_delete = None;
            char_ui.status.clear();
            f.phase = LoginPhase::CharCreate;
        }
        return;
    }

    let Some(clicked_btn) = char_ui.hover_btn else {
        return;
    };
    audio.play_ui(UiSound::WndOpenClose);

    match clicked_btn {
        CharBtnKind::Enter => trigger_enter(&mut char_ui, &net),
        CharBtnKind::OpenCreate => {
            if char_ui.busy {
                return;
            }
            if char_ui.roles.len() >= MAX_ROLES_PER_ACCOUNT {
                char_ui.set_status("Tài khoản đã đạt tối đa 3 nhân vật!", true);
                return;
            }
            if char_ui.new_name.is_empty() && char_ui.roles.is_empty() {
                char_ui.new_name = default_role_name(&f.account);
            } else if char_ui.roles.iter().any(|r| r.name == char_ui.new_name) {
                char_ui.new_name.clear();
            }
            char_ui.confirm_delete = None;
            char_ui.status.clear();
            f.phase = LoginPhase::CharCreate;
        }
        CharBtnKind::Delete => {
            if char_ui.busy {
                return;
            }
            let Some(role) = char_ui.selected_role().cloned() else {
                char_ui.set_status("Chưa chọn nhân vật để xóa!", true);
                return;
            };
            if char_ui.confirm_delete.as_deref() == Some(&role.name) {
                char_ui.confirm_delete = None;
                char_ui.busy = true;
                char_ui.set_status(format!("Đang xóa nhân vật {}...", role.name), false);
                let _ = net.tx.send(format!("delete {}", role.name));
            } else {
                char_ui.confirm_delete = Some(role.name.clone());
                char_ui.set_status(
                    format!("Nhấn \"Xóa nhân vật\" lần nữa để xác nhận xóa {}!", role.name),
                    true,
                );
            }
        }
        CharBtnKind::Logout => {
            let _ = net.tx.send("quit".into());
            let _ = net.tx.send(format!("::connect {}", f.bishop_addr));
            let kept_spawned = char_ui.spawned;
            *char_ui = CharSelectState::default();
            char_ui.spawned = kept_spawned;
            f.account.clear();
            f.password.clear();
            f.incoming_roles.clear();
            f.status = "Đã đăng xuất.".into();
            f.phase = LoginPhase::Login;
        }
        CharBtnKind::Series(s) => {
            if !char_ui.busy {
                char_ui.new_series = s.min(4);
            }
        }
        CharBtnKind::Sex(sx) => {
            if !char_ui.busy {
                char_ui.new_sex = if sx != 0 { 1 } else { 0 };
            }
        }
        CharBtnKind::ConfirmCreate => trigger_confirm_create(&mut char_ui, &net),
        CharBtnKind::CancelCreate => {
            if !char_ui.busy {
                char_ui.status.clear();
                f.phase = LoginPhase::CharSelect;
            }
        }
    }
}

pub fn sync_char_panes(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    char_ui: Res<CharSelectState>,
    mut panes_q: Query<(&CharPane, &mut Node)>,
    mut slots_q: Query<(&SlotCard, &mut BackgroundColor, &mut BorderColor), Without<CharActionBtn>>,
    mut btns_q: Query<(&CharActionBtn, &mut BackgroundColor, &mut BorderColor), Without<SlotCard>>,
) {
    if !matches!(f.phase, LoginPhase::CharSelect | LoginPhase::CharCreate) {
        return;
    }

    for (pane, mut node) in &mut panes_q {
        let show = matches!(
            (pane.0, f.phase),
            (PaneKind::Select, LoginPhase::CharSelect) | (PaneKind::Create, LoginPhase::CharCreate)
        );
        node.display = if show { Display::Flex } else { Display::None };
    }

    let pressed = mouse.pressed(MouseButton::Left);

    for (slot, mut bg, mut border) in &mut slots_q {
        let occupied = slot.0 < char_ui.roles.len();
        let selected = occupied && slot.0 == char_ui.selected;
        let hot = char_ui.hover_slot == Some(slot.0);
        bg.0 = if selected {
            BG_CARD_SEL
        } else if hot {
            BG_CARD_HOVER
        } else {
            BG_CARD
        };
        *border = BorderColor::all(if selected {
            BORDER_GOLD_HI
        } else if hot {
            BORDER_GOLD
        } else {
            BORDER_DIM
        });
    }

    for (btn, mut bg, mut border) in &mut btns_q {
        let hot = char_ui.hover_btn == Some(btn.0);
        let disabled = char_ui.busy
            || match btn.0 {
                CharBtnKind::Enter | CharBtnKind::Delete => char_ui.roles.is_empty(),
                CharBtnKind::OpenCreate => char_ui.roles.len() >= MAX_ROLES_PER_ACCOUNT,
                _ => false,
            };

        let is_selected_choice = match btn.0 {
            CharBtnKind::Series(s) => char_ui.new_series == s,
            CharBtnKind::Sex(sx) => char_ui.new_sex == sx,
            _ => false,
        };

        bg.0 = if disabled {
            BG_BTN_DISABLED
        } else if hot && pressed {
            BG_BTN_PRESS
        } else {
            match btn.0 {
                CharBtnKind::Enter | CharBtnKind::ConfirmCreate => {
                    if hot { BG_BTN_PRIMARY_HOVER } else { BG_BTN_PRIMARY }
                }
                CharBtnKind::Delete => {
                    if hot { BG_BTN_DANGER_HOVER } else { BG_BTN_DANGER }
                }
                _ if is_selected_choice => BG_BTN_HOVER,
                _ => {
                    if hot { BG_BTN_HOVER } else { BG_BTN }
                }
            }
        };

        *border = BorderColor::all(if is_selected_choice || hot {
            BORDER_GOLD_HI
        } else if disabled {
            BORDER_DIM
        } else {
            BORDER_GOLD
        });
    }
}

pub fn sync_char_texts(
    f: Res<Form>,
    char_ui: Res<CharSelectState>,
    mut texts_q: Query<(&CharTextTag, &mut Text, &mut TextColor)>,
) {
    if !matches!(f.phase, LoginPhase::CharSelect | LoginPhase::CharCreate) {
        return;
    }

    for (tag, mut text, mut color) in &mut texts_q {
        match tag {
            CharTextTag::AccountTitle => {
                let s = format!(
                    "Tài khoản: {} ({}/{})",
                    f.account,
                    char_ui.roles.len(),
                    MAX_ROLES_PER_ACCOUNT
                );
                if text.0 != s {
                    text.0 = s;
                }
            }
            CharTextTag::SlotTitle(idx) => {
                if let Some(role) = char_ui.roles.get(*idx) {
                    let s = format!("{}  —  Lv.{}", role.name, role.level);
                    if text.0 != s {
                        text.0 = s;
                    }
                    color.0 = series_color(role.series);
                } else {
                    let s = format!("Ô {}  —  Trống (bấm để tạo nhân vật mới)", idx + 1);
                    if text.0 != s {
                        text.0 = s;
                    }
                    color.0 = TEXT_DIM;
                }
            }
            CharTextTag::SlotMeta(idx) => {
                if let Some(role) = char_ui.roles.get(*idx) {
                    let sex_str = if role.sex != 0 { "Nữ" } else { "Nam" };
                    let fac_str = if role.faction.is_empty() || role.faction == "none" {
                        "Chưa nhập phái".to_string()
                    } else {
                        role.faction.replace('_', " ")
                    };
                    let s = format!(
                        "Hệ {} · {} · {} · Vị trí: {}",
                        series_name(role.series),
                        sex_str,
                        fac_str,
                        world_name(role.world)
                    );
                    if text.0 != s {
                        text.0 = s;
                    }
                    color.0 = TEXT_MAIN;
                } else {
                    if !text.0.is_empty() {
                        text.0.clear();
                    }
                    color.0 = TEXT_DIM;
                }
            }
            CharTextTag::NameInput => {
                let s = format!("{}_", char_ui.new_name);
                if text.0 != s {
                    text.0 = s;
                }
            }
            CharTextTag::StatsPreview => {
                let (st, dx, vt, en, hp, mp) = series_starter_stats(char_ui.new_series);
                let s = format!(
                    "Chỉ số khởi đầu (Hệ {}): Sinh lực {} · Nội lực {} · Thể lực 100\nSức mạnh {} · Thân pháp {} · Sinh khí {} · Nội công {}",
                    series_name(char_ui.new_series),
                    hp,
                    mp,
                    st,
                    dx,
                    vt,
                    en
                );
                if text.0 != s {
                    text.0 = s;
                }
            }
            CharTextTag::Status => {
                if text.0 != char_ui.status {
                    text.0 = char_ui.status.clone();
                }
                color.0 = if char_ui.is_error { TEXT_ERR } else { TEXT_JADE };
            }
            CharTextTag::BtnLabel(kind) => {
                if *kind == CharBtnKind::Delete {
                    let want = if char_ui.confirm_delete.is_some() {
                        "Xác nhận xóa!"
                    } else {
                        "Xóa nhân vật"
                    };
                    if text.0 != want {
                        text.0 = want.to_string();
                    }
                }
                let dim = match kind {
                    CharBtnKind::Enter | CharBtnKind::Delete => char_ui.roles.is_empty(),
                    CharBtnKind::OpenCreate => char_ui.roles.len() >= MAX_ROLES_PER_ACCOUNT,
                    _ => false,
                };
                color.0 = if dim || char_ui.busy {
                    TEXT_DIM
                } else {
                    TEXT_GOLD
                };
            }
        }
    }
}
