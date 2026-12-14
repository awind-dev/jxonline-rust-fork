//! Wuxia-styled NPC dialog window and bottom-left system message feed (`bevy::ui`).

use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::hud_ui::InGameUiState;
use crate::Form;

const MAX_OPT_ROWS: usize = 6;

const BG_PANEL: Color = Color::srgba(0.075, 0.068, 0.060, 0.95);
const BG_HEADER: Color = Color::srgb_u8(34, 28, 22);
const BG_CARD: Color = Color::srgba(0.125, 0.110, 0.092, 0.96);
const BG_OPT: Color = Color::srgb_u8(46, 39, 31);
const BG_OPT_HOVER: Color = Color::srgb_u8(76, 63, 45);
const BG_OPT_PRESS: Color = Color::srgb_u8(32, 26, 20);
const BG_CLOSE: Color = Color::srgb_u8(92, 36, 34);
const BG_CLOSE_HOVER: Color = Color::srgb_u8(136, 48, 44);
const BORDER_GOLD: Color = Color::srgb_u8(186, 149, 86);
const BORDER_GOLD_HI: Color = Color::srgb_u8(244, 210, 126);
const BORDER_DIM: Color = Color::srgb_u8(88, 74, 54);
const TEXT_MAIN: Color = Color::srgb_u8(244, 235, 218);
const TEXT_GOLD: Color = Color::srgb_u8(248, 216, 120);
const TEXT_JADE: Color = Color::srgb_u8(132, 230, 144);

#[derive(Resource, Default)]
pub struct DialogState {
    pub open: bool,
    pub text: String,
    pub options: Vec<String>,
    pub hovered: Option<usize>,
    pub close_hovered: bool,
    pub pending_choose: Option<usize>,
    pub dead: bool,
    pub death_lost_exp: i32,
    pub death_lost_money: i32,
    pub death_dropped_money: i32,
    pub revive_hovered: bool,
    pub pending_revive: bool,
    pub messages: Vec<(String, f32)>,
}

impl DialogState {
    pub fn push_msg(&mut self, msg: impl Into<String>) {
        let cleaned = strip_jx_tags(&msg.into()).trim().to_string();
        if cleaned.is_empty() {
            return;
        }
        self.messages.push((cleaned, 8.0));
        if self.messages.len() > 6 {
            let excess = self.messages.len() - 6;
            self.messages.drain(0..excess);
        }
    }
}

#[derive(Component)]
pub struct DialogOverlay;

#[derive(Component)]
pub struct DialogTitleText;

#[derive(Component)]
pub struct DialogBodyText;

#[derive(Component)]
pub struct DialogCloseBtn;

#[derive(Component)]
pub struct DialogOptBtn(pub usize);

#[derive(Component)]
pub struct DialogOptText(pub usize);

#[derive(Component)]
pub struct MsgFeedCard;

#[derive(Component)]
pub struct MsgFeedText;

#[derive(Component)]
pub struct DeathOverlay;

#[derive(Component)]
pub struct DeathBodyText;

#[derive(Component)]
pub struct DeathReviveBtn;

pub fn strip_jx_tags(s: &str) -> String {
    let normalized = s.replace("\\n", "\n").replace('\r', "");
    let mut out = String::with_capacity(normalized.len());
    let mut chars = normalized.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut buf = String::new();
            let mut closed = false;
            for n in chars.by_ref() {
                if n == '>' {
                    closed = true;
                    break;
                }
                buf.push(n);
                if buf.len() > 40 {
                    break;
                }
            }
            if closed {
                if buf.eq_ignore_ascii_case("enter") {
                    out.push('\n');
                }
                continue;
            }
            out.push('<');
            out.push_str(&buf);
        } else {
            out.push(c);
        }
    }
    out
}

pub fn wrap_cjk(s: &str, max_cols: usize) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for (line_idx, raw_line) in s.split('\n').enumerate() {
        if line_idx > 0 {
            out.push('\n');
        }
        let mut cols = 0usize;
        for ch in raw_line.chars() {
            let cp = ch as u32;
            let w = if cp >= 0x2E80 { 2 } else { 1 };
            if cols + w > max_cols && cols > 0 {
                out.push('\n');
                cols = 0;
            }
            out.push(ch);
            cols += w;
        }
    }
    out
}

fn split_speaker_and_body(raw: &str) -> (String, String) {
    let clean = strip_jx_tags(raw);
    let trimmed = clean.trim();
    for sep in ['：', ':'] {
        if let Some((head, rest)) = trimmed.split_once(sep) {
            let head = head.trim();
            if !head.is_empty() && head.chars().count() <= 28 && !head.contains('\n') {
                return (crate::vi::npc_name(head), rest.trim_start().to_string());
            }
        }
    }
    ("Đối thoại NPC".to_string(), trimmed.to_string())
}

pub fn spawn_dialog_ui(
    commands: &mut Commands,
    files: &crate::files::Files,
    images: &mut Assets<Image>,
    font: Handle<Font>,
) {
    let top_scroll = crate::ui::load_spr_crop(files, images, r"\Spr\Ui3\状态与装备\装备和属性-男.spr", 0, 0, 0, 428, 22);
    // Centered modal dialog container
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
                display: Display::None,
                ..default()
            },
            GlobalZIndex(30),
            DialogOverlay,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(460.0),
                    max_width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.22, 0.21, 0.19, 0.97)),
                BorderColor::all(Color::srgb(0.08, 0.08, 0.07)),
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
                // Header bar
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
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
                            Text::new("Đối thoại NPC"),
                            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(17.0), ..default() },
                            TextColor(TEXT_GOLD),
                            DialogTitleText,
                        ));
                        hdr.spawn((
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
                            DialogCloseBtn,
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new("×"),
                                TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                                TextFont { font: font.clone().into(), font_size: FontSize::Px(18.0), ..default() },
                                TextColor(TEXT_MAIN),
                            ));
                        });
                    });

                // Body card
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            min_height: Val::Px(82.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|body| {
                        body.spawn((
                            Text::new(""),
                            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0), ..default() },
                            TextColor(TEXT_MAIN),
                            DialogBodyText,
                        ));
                    });

                // Options stack
                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|opts| {
                        for i in 0..MAX_OPT_ROWS {
                            opts.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(40.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(0.0)),
                                    justify_content: JustifyContent::FlexStart,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    display: Display::None,
                                    ..default()
                                },
                                BackgroundColor(BG_OPT),
                                BorderColor::all(BORDER_DIM),
                                DialogOptBtn(i),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new(""),
                                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                                    TextFont { font: font.clone().into(), font_size: FontSize::Px(15.0), ..default() },
                                    TextColor(TEXT_GOLD),
                                    DialogOptText(i),
                                ));
                            });
                        }
                    });
            });
        });

    // Bottom-left system message feed card
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                bottom: Val::Px(82.0),
                max_width: Val::Px(420.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.045, 0.04, 0.84)),
            BorderColor::all(BORDER_DIM),
            GlobalZIndex(12),
            MsgFeedCard,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(""),
                TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                TextFont { font: font.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                TextColor(TEXT_JADE),
                MsgFeedText,
            ));
        });

    // Centered Death / Revive modal ("Về thành dưỡng sức")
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
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.01, 0.01, 0.55)),
            GlobalZIndex(35),
            DeathOverlay,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(420.0),
                    max_width: Val::Percent(90.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor::all(Color::srgb_u8(205, 76, 68)),
            ))
            .with_children(|panel| {
                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(54, 22, 20)),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("Bạn đã trọng thương"),
                            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(18.0), ..default() },
                            TextColor(Color::srgb_u8(255, 198, 128)),
                        ));
                    });

                panel
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor::all(BORDER_DIM),
                    ))
                    .with_children(|body| {
                        body.spawn((
                            Text::new("Nhân vật đã kiệt sức.\nHãy bấm nút bên dưới để về thành dưỡng sức."),
                            TextLayout { linebreak: LineBreak::WordBoundary, ..default() },
                            TextFont { font: font.clone().into(), font_size: FontSize::Px(14.5), ..default() },
                            TextColor(TEXT_MAIN),
                            DeathBodyText,
                        ));
                    });

                panel
                    .spawn((
                        Node {
                            width: Val::Px(240.0),
                            height: Val::Px(42.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CLOSE),
                        BorderColor::all(BORDER_GOLD),
                        DeathReviveBtn,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Về thành dưỡng sức"),
                            TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                            TextFont { font: font.into(), font_size: FontSize::Px(15.5), ..default() },
                            TextColor(TEXT_GOLD),
                        ));
                    });
            });
        });
}

pub fn update_dialog_ui(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    win: Query<&Window>,
    f: Res<Form>,
    audio: Res<Audio>,
    mut dialog: ResMut<DialogState>,
    mut ui_state: ResMut<InGameUiState>,
    close_q: Query<(&ComputedNode, &UiGlobalTransform), (With<DialogCloseBtn>, Without<DeathReviveBtn>)>,
    opt_q: Query<(&DialogOptBtn, &ComputedNode, &UiGlobalTransform), (Without<DialogCloseBtn>, Without<DeathReviveBtn>)>,
    revive_q: Query<(&ComputedNode, &UiGlobalTransform), (With<DeathReviveBtn>, Without<DialogCloseBtn>, Without<DialogOptBtn>)>,
) {
    let dt = time.delta_secs();
    for (_, ttl) in &mut dialog.messages {
        *ttl -= dt;
    }
    dialog.messages.retain(|(_, ttl)| *ttl > 0.0);

    if !f.in_game {
        dialog.hovered = None;
        dialog.close_hovered = false;
        dialog.revive_hovered = false;
        return;
    }

    let phys_cursor = win.iter().next().and_then(|w| w.physical_cursor_position());

    if dialog.dead {
        ui_state.pointer_over_ui = true;
        dialog.open = false;
        dialog.hovered = None;
        dialog.close_hovered = false;
        let rev_hot = phys_cursor.is_some_and(|pt| {
            revive_q
                .iter()
                .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt))
        });
        if rev_hot && !dialog.revive_hovered {
            audio.play_ui(UiSound::OverOutgameBtn);
        }
        dialog.revive_hovered = rev_hot;
        if (rev_hot && mouse.just_released(MouseButton::Left)) || keys.just_pressed(KeyCode::Enter) {
            audio.play_ui(UiSound::WndOpenClose);
            dialog.pending_revive = true;
        }
        return;
    }
    dialog.revive_hovered = false;

    if !dialog.open {
        dialog.hovered = None;
        dialog.close_hovered = false;
        return;
    }

    ui_state.pointer_over_ui = true;

    if keys.just_pressed(KeyCode::Escape) {
        dialog.open = false;
        dialog.hovered = None;
        dialog.close_hovered = false;
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }

    let close_hot = phys_cursor.is_some_and(|pt| {
        close_q
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt))
    });
    if close_hot && !dialog.close_hovered {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    dialog.close_hovered = close_hot;

    if close_hot && mouse.just_released(MouseButton::Left) {
        dialog.open = false;
        dialog.hovered = None;
        dialog.close_hovered = false;
        audio.play_ui(UiSound::WndOpenClose);
        return;
    }

    let shown_count = dialog.options.len().clamp(1, MAX_OPT_ROWS);
    let prev_hover = dialog.hovered;
    dialog.hovered = phys_cursor.and_then(|pt| {
        opt_q.iter().find_map(|(opt, cn, tf)| {
            (opt.0 < shown_count && cn.size.x > 0.0 && cn.contains_point(*tf, pt)).then_some(opt.0)
        })
    });
    if dialog.hovered.is_some() && dialog.hovered != prev_hover {
        audio.play_ui(UiSound::OverOutgameBtn);
    }

    let mut chosen: Option<usize> = None;
    if mouse.just_released(MouseButton::Left) {
        if let Some(i) = dialog.hovered {
            chosen = Some(i);
        }
    }
    let key_map = [
        (KeyCode::Digit1, 0usize),
        (KeyCode::Digit2, 1),
        (KeyCode::Digit3, 2),
        (KeyCode::Digit4, 3),
        (KeyCode::Digit5, 4),
        (KeyCode::Digit6, 5),
    ];
    for (kc, idx) in key_map {
        if keys.just_pressed(kc) && idx < shown_count {
            chosen = Some(idx);
        }
    }
    if (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space)) && shown_count == 1 {
        chosen = Some(0);
    }

    if let Some(idx) = chosen {
        audio.play_ui(UiSound::WndOpenClose);
        if dialog.options.is_empty() {
            dialog.open = false;
        } else {
            dialog.pending_choose = Some(idx);
        }
    }
}

pub fn sync_dialog_ui(
    f: Res<Form>,
    mouse: Res<ButtonInput<MouseButton>>,
    dialog: Res<DialogState>,
    mut overlay_q: Query<&mut Node, (With<DialogOverlay>, Without<DialogOptBtn>, Without<MsgFeedCard>, Without<DeathOverlay>)>,
    mut death_overlay_q: Query<&mut Node, (With<DeathOverlay>, Without<DialogOverlay>, Without<DialogOptBtn>, Without<MsgFeedCard>)>,
    mut death_body_q: Query<&mut Text, (With<DeathBodyText>, Without<DialogTitleText>, Without<DialogBodyText>, Without<DialogOptText>, Without<MsgFeedText>)>,
    mut death_btn_q: Query<(&mut BackgroundColor, &mut BorderColor), (With<DeathReviveBtn>, Without<DialogCloseBtn>, Without<DialogOptBtn>)>,
    mut title_q: Query<&mut Text, (With<DialogTitleText>, Without<DialogBodyText>, Without<DialogOptText>, Without<MsgFeedText>, Without<DeathBodyText>)>,
    mut body_q: Query<&mut Text, (With<DialogBodyText>, Without<DialogTitleText>, Without<DialogOptText>, Without<MsgFeedText>, Without<DeathBodyText>)>,
    mut close_q: Query<(&mut BackgroundColor, &mut BorderColor), (With<DialogCloseBtn>, Without<DialogOptBtn>, Without<DeathReviveBtn>)>,
    mut opt_btns: Query<
        (&DialogOptBtn, &mut Node, &mut BackgroundColor, &mut BorderColor),
        (Without<DialogOverlay>, Without<DialogCloseBtn>, Without<MsgFeedCard>, Without<DeathOverlay>, Without<DeathReviveBtn>),
    >,
    mut opt_texts: Query<(&DialogOptText, &mut Text, &mut TextColor), (Without<DialogTitleText>, Without<DialogBodyText>, Without<MsgFeedText>, Without<DeathBodyText>)>,
    mut feed_card: Query<&mut Node, (With<MsgFeedCard>, Without<DialogOverlay>, Without<DialogOptBtn>, Without<DeathOverlay>)>,
    mut feed_text: Query<&mut Text, (With<MsgFeedText>, Without<DialogTitleText>, Without<DialogBodyText>, Without<DialogOptText>, Without<DeathBodyText>)>,
) {
    if !f.in_game {
        return;
    }
    let pressed = mouse.pressed(MouseButton::Left);

    for mut n in &mut death_overlay_q {
        n.display = if dialog.dead { Display::Flex } else { Display::None };
    }
    if dialog.dead {
        let mut lines = vec!["Nhân vật đã trọng thương trên chiến trường.".to_string()];
        if dialog.death_lost_exp > 0 {
            lines.push(format!("• Tổn thất kinh nghiệm: -{} EXP", dialog.death_lost_exp));
        }
        if dialog.death_lost_money > 0 {
            if dialog.death_dropped_money > 0 {
                lines.push(format!(
                    "• Tổn thất ngân lượng: -{} lượng (rơi {} lượng tại chỗ)",
                    dialog.death_lost_money, dialog.death_dropped_money
                ));
            } else {
                lines.push(format!("• Tổn thất ngân lượng: -{} lượng", dialog.death_lost_money));
            }
        }
        let body_str = lines.join("\n");
        for mut t in &mut death_body_q {
            if t.0 != body_str {
                t.0 = body_str.clone();
            }
        }
        for (mut bg, mut border) in &mut death_btn_q {
            bg.0 = if dialog.revive_hovered && pressed {
                BG_OPT_PRESS
            } else if dialog.revive_hovered {
                BG_CLOSE_HOVER
            } else {
                BG_CLOSE
            };
            *border = BorderColor::all(if dialog.revive_hovered { BORDER_GOLD_HI } else { BORDER_GOLD });
        }
    }

    for mut n in &mut overlay_q {
        n.display = if dialog.open && !dialog.dead { Display::Flex } else { Display::None };
    }

    if dialog.open && !dialog.dead {
        let (speaker, body) = split_speaker_and_body(&dialog.text);
        let wrapped = wrap_cjk(&body, 54);
        for mut t in &mut title_q {
            if t.0 != speaker {
                t.0 = speaker.clone();
            }
        }
        for mut t in &mut body_q {
            if t.0 != wrapped {
                t.0 = wrapped.clone();
            }
        }

        for (mut bg, mut border) in &mut close_q {
            bg.0 = if dialog.close_hovered { BG_CLOSE_HOVER } else { BG_CLOSE };
            *border = BorderColor::all(if dialog.close_hovered { BORDER_GOLD_HI } else { BORDER_GOLD });
        }

        let shown_count = dialog.options.len().clamp(1, MAX_OPT_ROWS);
        for (opt, mut node, mut bg, mut border) in &mut opt_btns {
            let show = opt.0 < shown_count;
            node.display = if show { Display::Flex } else { Display::None };
            if !show {
                continue;
            }
            let hot = dialog.hovered == Some(opt.0);
            bg.0 = if hot && pressed {
                BG_OPT_PRESS
            } else if hot {
                BG_OPT_HOVER
            } else {
                BG_OPT
            };
            *border = BorderColor::all(if hot { BORDER_GOLD_HI } else { BORDER_DIM });
        }
        for (opt, mut t, mut color) in &mut opt_texts {
            let next_str = if dialog.options.is_empty() {
                if opt.0 == 0 {
                    "Xác nhận / Đóng".to_string()
                } else {
                    String::new()
                }
            } else if let Some(lbl) = dialog.options.get(opt.0) {
                format!("{}. {}", opt.0 + 1, strip_jx_tags(lbl))
            } else {
                String::new()
            };
            if t.0 != next_str {
                t.0 = next_str;
            }
            color.0 = if dialog.hovered == Some(opt.0) { TEXT_MAIN } else { TEXT_GOLD };
        }
    }

    let has_msgs = !dialog.messages.is_empty();
    for mut n in &mut feed_card {
        n.display = if has_msgs { Display::Flex } else { Display::None };
    }
    if has_msgs {
        let joined = dialog
            .messages
            .iter()
            .map(|(m, _)| wrap_cjk(m, 50))
            .collect::<Vec<_>>()
            .join("\n");
        for mut t in &mut feed_text {
            if t.0 != joined {
                t.0 = joined.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_jx_color_tags_and_wraps_cjk() {
        let clean = strip_jx_tags("先去磨练磨练，到了<color=Red>十级<color>以后再来找我吧！");
        assert_eq!(clean, "先去磨练磨练，到了十级以后再来找我吧！");
        let wrapped = wrap_cjk(&clean, 20);
        assert!(wrapped.contains('\n'));
    }
}
