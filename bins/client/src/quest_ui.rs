//! Quest Guide & Task Journal window (`F12`), matching JX Online `KUiTaskNote`
//! (`Ui/ui3/任务记事.ini` and its `System`/`Personal` sub-pages).

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bitmap_font::BitmapText;
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::hud_ui::{
    HudActions, UiBlocker, BG_CLOSE, BG_PANEL, BORDER_GOLD, TEXT_GOLD, TEXT_MAIN, TEXT_MUTED,
};
use crate::ui::{load_spr_frame, load_spr_frames, Ini, Rect4};
use crate::ui_manager::{UiLayer, UiPointerState, UiSurface, UiSurfaceKind};
use crate::Form;

const TEXT_JADE: Color = Color::srgb_u8(140, 228, 168);
const TEXT_AMBER: Color = Color::srgb_u8(255, 206, 92);
const TEXT_CYAN: Color = Color::srgb_u8(126, 214, 245);

const INI_MAIN: &str = "任务记事";
const INI_SYSTEM: &str = "任务记事-系统任务分页";
const INI_PERSONAL: &str = "任务记事-个人记事分页";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuestTab {
    Bulletin,
    #[default]
    System,
    Personal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientQuestEntry {
    pub status: String,
    pub title: String,
    pub location: String,
    pub desc: String,
}

#[derive(Resource, Default)]
pub struct QuestJournalState {
    pub open: bool,
    pub tab: QuestTab,
    pub scroll_y: f32,
    pub entries: Vec<ClientQuestEntry>,
    pub notes: Vec<String>,
    pub incoming_entries: Vec<ClientQuestEntry>,
    pub incoming_notes: Vec<String>,
    pub dirty: bool,
}

impl QuestJournalState {
    pub fn push_incoming_quest(&mut self, rest: &str) {
        let mut parts = rest.splitn(4, '|');
        let status = parts.next().unwrap_or("ready").trim().to_string();
        let title = parts.next().unwrap_or("").trim().to_string();
        let location = parts.next().unwrap_or("").trim().to_string();
        let desc = parts.next().unwrap_or("").trim().to_string();
        if !title.is_empty() {
            self.incoming_entries.push(ClientQuestEntry {
                status,
                title,
                location,
                desc,
            });
        }
    }

    pub fn push_incoming_note(&mut self, rest: &str) {
        let s = rest.trim();
        if !s.is_empty() {
            self.incoming_notes.push(s.to_string());
        }
    }

    pub fn commit_incoming(&mut self) {
        let next_entries = std::mem::take(&mut self.incoming_entries);
        let next_notes = std::mem::take(&mut self.incoming_notes);
        if self.entries != next_entries || self.notes != next_notes {
            self.entries = next_entries;
            self.notes = next_notes;
            self.dirty = true;
        }
    }
}

#[derive(Clone, Debug)]
struct BtnSpec {
    rect: Rect4,
    image: String,
    up: usize,
    down: usize,
    over: usize,
}

#[derive(Clone, Debug)]
struct QuestLayout {
    main: Rect4,
    main_img: String,
    close: BtnSpec,
    bulletin: BtnSpec,
    system: BtnSpec,
    personal: BtnSpec,
    page: Rect4,
    page_img: String,
    list: Rect4,
    delete: BtnSpec,
    save: BtnSpec,
}

fn read_btn(ini: &Ini, section: &str, fallback_rect: Rect4, fallback_img: &str, checkbox: bool) -> BtnSpec {
    let sec = ini.find(section);
    let rect = sec
        .map(|s| s.rect())
        .filter(|r| r.w > 0.0 && r.h > 0.0)
        .unwrap_or(fallback_rect);
    let image = sec
        .and_then(|s| s.str("Image"))
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_img)
        .to_string();
    let (def_up, def_down, def_over) = if checkbox { (1, 0, 0) } else { (0, 1, 2) };
    let up = sec.and_then(|s| s.num("Up")).map(|v| v as usize).unwrap_or(def_up);
    let down = sec.and_then(|s| s.num("Down")).map(|v| v as usize).unwrap_or(def_down);
    let over = sec.and_then(|s| s.num("Over")).map(|v| v as usize).unwrap_or(def_over);
    BtnSpec { rect, image, up, down, over }
}

fn rect4(x: f32, y: f32, w: f32, h: f32) -> Rect4 {
    Rect4 { x, y, w, h }
}

impl QuestLayout {
    fn load(files: &Files) -> Self {
        let main_ini = Ini::load(files, INI_MAIN);
        let sys_ini = Ini::load(files, INI_SYSTEM);
        let per_ini = Ini::load(files, INI_PERSONAL);

        let main = main_ini
            .find("Main")
            .map(|s| s.rect())
            .filter(|r| r.w > 0.0 && r.h > 0.0)
            .unwrap_or_else(|| rect4(182.0, 100.0, 433.0, 300.0));
        let main_img = main_ini
            .find("Main")
            .and_then(|s| s.str("Image"))
            .unwrap_or(r"\Spr\Ui3\任务记事\任务记事.spr")
            .to_string();

        let page = sys_ini
            .find("Main")
            .map(|s| s.rect())
            .filter(|r| r.w > 0.0 && r.h > 0.0)
            .unwrap_or_else(|| rect4(18.0, 42.0, 397.0, 255.0));
        let page_img = sys_ini
            .find("Main")
            .and_then(|s| s.str("Image"))
            .unwrap_or(r"\Spr\Ui3\任务记事\任务记事－分页.spr")
            .to_string();

        let list_outer = sys_ini.find("List").map(|s| s.rect()).unwrap_or_else(|| rect4(2.0, 2.0, 395.0, 233.0));
        let list_inner = sys_ini.find("List_List").map(|s| s.rect()).filter(|r| r.w > 0.0 && r.h > 0.0).unwrap_or_else(|| rect4(2.0, 0.0, 382.0, 233.0));
        let list = rect4(
            list_outer.x + list_inner.x,
            list_outer.y + list_inner.y,
            list_inner.w,
            list_inner.h,
        );

        Self {
            main,
            main_img,
            close: read_btn(&main_ini, "CloseBtn", rect4(209.0, 277.0, 205.0, 19.0), r"\spr\Ui3\任务记事\任务记事－关闭.spr", false),
            bulletin: read_btn(&main_ini, "BulletinBtn", rect4(19.0, 24.0, 133.0, 18.0), r"\spr\Ui3\任务记事\游戏更新历史.spr", true),
            system: read_btn(&main_ini, "SystemBtn", rect4(152.0, 24.0, 129.0, 18.0), r"\spr\Ui3\任务记事\游戏任务记录.spr", true),
            personal: read_btn(&main_ini, "PersonalBtn", rect4(281.0, 24.0, 129.0, 18.0), r"\spr\Ui3\任务记事\个人游戏记事.spr", true),
            page,
            page_img,
            list,
            delete: read_btn(&sys_ini, "DeleteBtn", rect4(1.0, 235.0, 191.0, 19.0), r"\spr\Ui3\任务记事\任务记事－删除.spr", false),
            save: read_btn(&per_ini, "SaveBtn", rect4(1.0, 235.0, 191.0, 19.0), r"\spr\Ui3\任务记事\任务记事－保存.spr", false),
        }
    }
}

pub const WINDOW_SIZE: Vec2 = Vec2::new(433.0, 300.0);

/// Returns true when `p` (local to the Quest panel) lies on a draggable bare frame area.
pub fn is_bare_at(p: Vec2) -> bool {
    let inside = |x: f32, y: f32, w: f32, h: f32| p.x >= x && p.x < x + w && p.y >= y && p.y < y + h;
    if p.x < 0.0 || p.y < 0.0 || p.x >= WINDOW_SIZE.x || p.y >= WINDOW_SIZE.y {
        return false;
    }
    let on_tabs = inside(19.0, 24.0, 391.0, 18.0);
    let on_page = inside(18.0, 42.0, 397.0, 233.0);
    let on_bottom_btns = inside(18.0, 275.0, 397.0, 22.0);
    !(on_tabs || on_page || on_bottom_btns)
}

#[derive(Component)]
pub struct QuestPanel;

#[derive(Component)]
pub struct QuestBodyViewport;

#[derive(Component)]
pub struct QuestBody;

#[derive(Clone, Copy, PartialEq, Eq)]
enum QuestBtnKind {
    Close,
    Tab(QuestTab),
    Delete,
    Save,
}

#[derive(Component)]
pub struct QuestBtn {
    kind: QuestBtnKind,
    frames: Vec<Handle<Image>>,
    up: usize,
    down: usize,
    over: usize,
    was_hot: bool,
}

fn abs_node(r: Rect4) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r.x),
        top: Val::Px(r.y),
        width: Val::Px(r.w),
        height: Val::Px(r.h),
        ..default()
    }
}

fn spawn_spr_btn(
    parent: &mut ChildSpawnerCommands,
    files: &Files,
    images: &mut Assets<Image>,
    spec: &BtnSpec,
    kind: QuestBtnKind,
    initial_frame: usize,
) {
    let frames = load_spr_frames(files, images, &spec.image);
    let img_node = frames
        .get(initial_frame)
        .or_else(|| frames.first())
        .cloned()
        .map(ImageNode::new)
        .unwrap_or_else(|| ImageNode::solid_color(BG_CLOSE));
    parent.spawn((
        abs_node(spec.rect),
        img_node,
        QuestBtn {
            kind,
            frames,
            up: spec.up,
            down: spec.down,
            over: spec.over,
            was_hot: false,
        },
    ));
}

pub fn spawn_quest_panel(
    commands: &mut Commands,
    files: &Files,
    images: &mut Assets<Image>,
) {
    let layout = QuestLayout::load(files);
    let main_bg = load_spr_frame(files, images, &layout.main_img, 0);
    let page_bg = load_spr_frame(files, images, &layout.page_img, 0);

    let mut root = commands.spawn((
        Node {
            display: Display::None,
            ..abs_node(layout.main)
        },
        GlobalZIndex(UiLayer::DOCK_LEFT),
        UiBlocker,
        UiSurface::new(UiSurfaceKind::QuestPanel, UiLayer::DOCK_LEFT),
        QuestPanel,
    ));
    if let Some(bg) = main_bg {
        root.insert(ImageNode::new(bg));
    } else {
        root.insert((BackgroundColor(BG_PANEL), BorderColor::all(BORDER_GOLD)));
    }

    root.with_children(|w| {
        spawn_spr_btn(w, files, images, &layout.bulletin, QuestBtnKind::Tab(QuestTab::Bulletin), layout.bulletin.up);
        spawn_spr_btn(w, files, images, &layout.system, QuestBtnKind::Tab(QuestTab::System), layout.system.down);
        spawn_spr_btn(w, files, images, &layout.personal, QuestBtnKind::Tab(QuestTab::Personal), layout.personal.up);

        let mut page = w.spawn(abs_node(layout.page));
        if let Some(bg) = page_bg {
            page.insert(ImageNode::new(bg));
        }
        page.with_children(|p| {
            p.spawn((
                Node {
                    overflow: Overflow::clip(),
                    ..abs_node(layout.list)
                },
                QuestBodyViewport,
            ))
            .with_children(|vp| {
                vp.spawn((
                    Node {
                        width: Val::Px(layout.list.w),
                        padding: UiRect::all(Val::Px(6.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                    QuestBody,
                ));
            });

            spawn_spr_btn(p, files, images, &layout.delete, QuestBtnKind::Delete, layout.delete.up);
            spawn_spr_btn(p, files, images, &layout.save, QuestBtnKind::Save, layout.save.up);
        });

        // Spawn CloseBtn after the sub-page so it sits on top at (209, 277).
        spawn_spr_btn(w, files, images, &layout.close, QuestBtnKind::Close, layout.close.up);
    });
}

pub fn update_quest_input(
    hotkeys: crate::hotkeys::Hotkeys,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    f: Res<Form>,
    dialog: Res<DialogState>,
    minimap: Res<crate::minimap::MinimapState>,
    chat: Res<crate::chat_ui::ChatState>,
    mut actions: ResMut<HudActions>,
    mut state: ResMut<QuestJournalState>,
    mut ui_pointer: ResMut<UiPointerState>,
    audio: Res<Audio>,
    mut btn_q: Query<(&mut QuestBtn, &ComputedNode, &UiGlobalTransform, &mut ImageNode, &mut Node)>,
    vp_q: Query<(&ComputedNode, &UiGlobalTransform), With<QuestBodyViewport>>,
    body_q: Query<&ComputedNode, With<QuestBody>>,
) {
    if !f.in_game {
        return;
    }
    if dialog.open || dialog.dead {
        return;
    }

    let allow_keys = !chat.typing && !minimap.blocks_keyboard() && ui_pointer.active_modal.is_none();
    if (allow_keys && hotkeys.pressed(crate::hotkeys::HotkeyAction::ToggleQuests)) || std::mem::take(&mut actions.toggle_quests) {
        state.open = !state.open;
        if state.open {
            state.dirty = true;
        }
        audio.play_ui(UiSound::WndOpenClose);
    }

    if !state.open {
        return;
    }

    let phys_cursor = if ui_pointer.allows(UiSurfaceKind::QuestPanel) {
        ui_pointer.cursor_phys
    } else {
        None
    };

    // Scroll quest body with mouse wheel when hovering over the list viewport.
    if let Some(pt) = phys_cursor {
        let over_vp = vp_q
            .iter()
            .any(|(cn, tf)| cn.size.x > 0.0 && cn.contains_point(*tf, pt));
        if over_vp {
            let vp_h = vp_q.iter().next().map(|(cn, _)| cn.size.y).unwrap_or(233.0);
            let body_h = body_q.iter().next().map(|cn| cn.size.y).unwrap_or(0.0);
            let max_scroll = (body_h - vp_h).max(0.0);
            for ev in wheel.read() {
                let dy = match ev.unit {
                    MouseScrollUnit::Line => ev.y * 24.0,
                    MouseScrollUnit::Pixel => ev.y,
                };
                state.scroll_y = (state.scroll_y - dy).clamp(0.0, max_scroll);
            }
        }
    }

    let pressed = mouse.pressed(MouseButton::Left) && ui_pointer.allows_left(UiSurfaceKind::QuestPanel);
    let released = mouse.just_released(MouseButton::Left) && ui_pointer.allows_left(UiSurfaceKind::QuestPanel);

    for (mut btn, cn, tf, mut img, mut node) in &mut btn_q {
        let visible = match btn.kind {
            QuestBtnKind::Delete => state.tab == QuestTab::System,
            QuestBtnKind::Save => state.tab == QuestTab::Personal,
            _ => true,
        };
        let want_disp = if visible { Display::Flex } else { Display::None };
        if node.display != want_disp {
            node.display = want_disp;
        }
        if !visible {
            btn.was_hot = false;
            continue;
        }

        let hot = cn.size.x > 0.0 && phys_cursor.is_some_and(|pt| cn.contains_point(*tf, pt));
        if hot && !btn.was_hot {
            audio.play_ui(UiSound::OverOutgameBtn);
        }
        btn.was_hot = hot;

        let frame = match btn.kind {
            QuestBtnKind::Tab(tab) => {
                if state.tab == tab || (hot && pressed) {
                    btn.down
                } else {
                    btn.up
                }
            }
            _ => {
                if hot && pressed {
                    btn.down
                } else if hot {
                    btn.over
                } else {
                    btn.up
                }
            }
        };
        if let Some(h) = btn.frames.get(frame).or_else(|| btn.frames.first()) {
            if img.image != *h {
                img.image = h.clone();
            }
        }

        if hot && released {
            ui_pointer.consume_left();
            match btn.kind {
                QuestBtnKind::Close => {
                    state.open = false;
                    audio.play_ui(UiSound::WndOpenClose);
                }
                QuestBtnKind::Tab(tab) => {
                    if state.tab != tab {
                        state.tab = tab;
                        state.scroll_y = 0.0;
                        state.dirty = true;
                        audio.play_ui(UiSound::OverOutgameBtn);
                    }
                }
                QuestBtnKind::Delete | QuestBtnKind::Save => {
                    audio.play_ui(UiSound::OverOutgameBtn);
                }
            }
        }
    }
}

fn status_badge(status: &str) -> (&'static str, Color) {
    match status {
        "active" => ("[Đang làm]", TEXT_AMBER),
        "ready" => ("[Có thể nhận]", TEXT_JADE),
        "done" => ("[Hoàn thành]", TEXT_CYAN),
        _ => ("[Chưa đủ cấp]", TEXT_MUTED),
    }
}

pub fn sync_quest_ui(
    mut commands: Commands,
    f: Res<Form>,
    mut state: ResMut<QuestJournalState>,
    mut panel_q: Query<&mut Node, With<QuestPanel>>,
    mut body_q: Query<(Entity, Option<&Children>, &mut Node), (With<QuestBody>, Without<QuestPanel>)>,
) {
    if !f.in_game {
        return;
    }
    let want_disp = if state.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_q {
        if node.display != want_disp {
            node.display = want_disp;
        }
    }
    if !state.open {
        return;
    }

    let Ok((body_entity, children, mut body_node)) = body_q.single_mut() else {
        return;
    };
    let want_top = Val::Px(-state.scroll_y);
    if body_node.top != want_top {
        body_node.top = want_top;
    }

    if !state.dirty {
        return;
    }
    state.dirty = false;

    if let Some(ch) = children {
        for child in ch.iter() {
            commands.entity(child).despawn();
        }
    }

    let wrap_w = 370.0;
    let list_green = Color::srgb_u8(218, 255, 165);
    commands.entity(body_entity).with_children(|body| match state.tab {
        QuestTab::System => {
            let active_entries: Vec<&ClientQuestEntry> = state
                .entries
                .iter()
                .filter(|q| q.status != "done")
                .collect();

            if active_entries.is_empty() {
                body.spawn((
                    BitmapText::label("Hiện không có nhiệm vụ nào chưa hoàn thành.", 12.0, list_green)
                        .wrapped(wrap_w),
                ));
            } else {
                for q in active_entries {
                    let (badge, badge_color) = status_badge(&q.status);
                    body.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::bottom(Val::Px(6.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        },
                    ))
                    .with_children(|card| {
                        card.spawn((
                            BitmapText::label(format!("{badge} {}", q.title), 12.0, badge_color)
                                .wrapped(wrap_w),
                        ));
                        if !q.location.is_empty() {
                            card.spawn((
                                BitmapText::label(format!("Vị trí: {}", q.location), 11.5, TEXT_GOLD)
                                    .wrapped(wrap_w),
                            ));
                        }
                        if !q.desc.is_empty() {
                            card.spawn((
                                BitmapText::label(q.desc.clone(), 11.5, list_green)
                                    .wrapped(wrap_w),
                            ));
                        }
                    });
                }
            }
        }
        QuestTab::Personal => {
            if state.notes.is_empty() {
                body.spawn((
                    BitmapText::label("Chưa có ghi chú cá nhân nào.", 12.0, list_green)
                        .wrapped(wrap_w),
                ));
            } else {
                for note in &state.notes {
                    body.spawn((
                        BitmapText::label(note.clone(), 12.0, list_green)
                            .wrapped(wrap_w),
                    ));
                }
            }
        }
        QuestTab::Bulletin => {
            let done_entries: Vec<&ClientQuestEntry> = state
                .entries
                .iter()
                .filter(|q| q.status == "done")
                .collect();
            if done_entries.is_empty() {
                body.spawn((
                    BitmapText::label("Chưa có nhiệm vụ nào hoàn thành.", 12.0, list_green)
                        .wrapped(wrap_w),
                ));
            } else {
                for q in done_entries {
                    body.spawn((
                        BitmapText::label(format!("[Hoàn thành] {}", q.title), 12.0, TEXT_CYAN)
                            .wrapped(wrap_w),
                    ));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn quest_state_commit_incoming_marks_dirty() {
        let mut st = QuestJournalState::default();
        st.push_incoming_quest("active|Nhiệm vụ A|Ba Lăng|Nói chuyện với Dã Tẩu");
        st.push_incoming_note("Ghi chú 1");
        st.commit_incoming();
        assert!(st.dirty);
        assert_eq!(st.entries.len(), 1);
        assert_eq!(st.notes, vec!["Ghi chú 1"]);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn quest_layout_matches_shxt_2006_ini() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan(&root);
        let layout = QuestLayout::load(&files);
        assert_eq!((layout.main.w, layout.main.h), (433.0, 300.0));
        assert_eq!((layout.page.w, layout.page.h), (397.0, 255.0));
        assert_eq!((layout.close.rect.x, layout.close.rect.y, layout.close.rect.w, layout.close.rect.h), (209.0, 277.0, 205.0, 19.0));
        assert_eq!((layout.bulletin.rect.x, layout.bulletin.rect.w), (19.0, 133.0));
        assert_eq!((layout.system.rect.x, layout.system.rect.w), (152.0, 129.0));
        assert_eq!((layout.personal.rect.x, layout.personal.rect.w), (281.0, 129.0));
        assert_eq!((layout.delete.rect.x, layout.delete.rect.y, layout.delete.rect.w), (1.0, 235.0, 191.0));
        assert_eq!((layout.save.rect.x, layout.save.rect.y, layout.save.rect.w), (1.0, 235.0, 191.0));
    }
}
