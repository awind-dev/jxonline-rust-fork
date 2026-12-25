//! The original chat frame (`KUiMsgCentrePad`): message list, system messages, inline SHXT
//! emotes, emote picker (`KUiFaceSelector`), quick phrases (`Alt+0`..`Alt+9`), and the input row
//! of the player bar.

use std::collections::VecDeque;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::audio::{Audio, UiSound};
use crate::bitmap_font::{text_columns, BitmapText};
use crate::chat_emotes::{
    load_quick_phrases, ChatEmoteCatalog, ChatLine, ChatSegment, FacePickerConfig,
    QUICK_PHRASE_COUNT, SHXT_EMOTE_COUNT,
};
use crate::dialog_ui::DialogState;
use crate::files::Files;
use crate::rich_text::{self, RichLine, Slider, SliderPart};
use crate::ui::{load_spr_frames, Ini, Rect4, H};
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};
use crate::{Form, Net};

const FONT: u32 = 12;
const LINE_H: f32 = 13.0;
const CHAR_W: f32 = 6.0;
/// Visual size of an inline emote icon (`16 px` + `1 px` margin each side = `18 px` = `3 * CHAR_W`).
const EMOTE_INLINE_PX: f32 = 16.0;
/// Bottom tooltip strip height inside the emote picker window.
const FACE_TIP_H: f32 = 16.0;
/// Animation cadence for multi-frame `.spr` emotes (frames per second).
const EMOTE_ANIM_FPS: f32 = 5.0;
/// Rows that exist; the frame shows as many as its height allows.
const ROWS_MAX: usize = 24;
const HEIGHT_MIN: f32 = 98.0;
const HEIGHT_MAX: f32 = ROWS_MAX as f32 * LINE_H;
/// `MaxMsgCount`
const LINES_MAX: usize = 120;
/// `MaxLen` of `InputEdit`
const DRAFT_MAX: usize = 80;
const MENU_ROW: Vec2 = Vec2::new(110.0, 22.0);
const SHADE: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const DIM: Color = Color::srgb(0.5, 0.5, 0.5);

const QUICK_PHRASE_KEYS: [(KeyCode, KeyCode); QUICK_PHRASE_COUNT] = [
    (KeyCode::Digit0, KeyCode::Numpad0),
    (KeyCode::Digit1, KeyCode::Numpad1),
    (KeyCode::Digit2, KeyCode::Numpad2),
    (KeyCode::Digit3, KeyCode::Numpad3),
    (KeyCode::Digit4, KeyCode::Numpad4),
    (KeyCode::Digit5, KeyCode::Numpad5),
    (KeyCode::Digit6, KeyCode::Numpad6),
    (KeyCode::Digit7, KeyCode::Numpad7),
    (KeyCode::Digit8, KeyCode::Numpad8),
    (KeyCode::Digit9, KeyCode::Numpad9),
];

pub struct Channel {
    /// Name in the `say` command.
    pub key: &'static str,
    label: &'static str,
    /// The label on the button, at most five characters.
    short: &'static str,
    /// Section of `消息集合面板_左.ini` with the colours.
    ini: &'static str,
    icon: &'static str,
    /// The server refuses the other ones.
    open: bool,
}

pub const CHANNELS: [Channel; 5] = [
    Channel { key: "all", label: "Thế giới", short: "Chung", ini: "CH_WORLD", icon: "世界", open: true },
    Channel { key: "team", label: "Tổ đội", short: "Đội", ini: "CH_TEAM", icon: "队伍", open: true },
    Channel { key: "faction", label: "Phái", short: "Phái", ini: "CH_FACTION", icon: "门派", open: true },
    Channel { key: "whisper", label: "Mật", short: "Mật", ini: "CH_NEARBY", icon: "密人", open: false },
    Channel { key: "tong", label: "Bang", short: "Bang", ini: "CH_TONG", icon: "城市", open: false },
];

/// Lines of one list, the newest last.
struct Log<T> {
    lines: VecDeque<(usize, T)>,
    /// Lines below the shown ones.
    back: usize,
}

impl<T> Default for Log<T> {
    fn default() -> Self {
        Self { lines: VecDeque::new(), back: 0 }
    }
}

impl<T> Log<T> {
    /// A reader who scrolled up keeps the lines they look at.
    fn push_lines(&mut self, channel: usize, lines: impl IntoIterator<Item = T>) {
        for line in lines {
            self.lines.push_back((channel, line));
            if self.back > 0 {
                self.back += 1;
            }
        }
        while self.lines.len() > LINES_MAX {
            self.lines.pop_front();
        }
        self.back = self.back.min(self.lines.len().saturating_sub(1));
    }

    fn max_top(&self, rows: usize) -> usize {
        self.lines.len().saturating_sub(rows)
    }

    fn top(&self, rows: usize) -> usize {
        self.max_top(rows).saturating_sub(self.back)
    }

    fn set_top(&mut self, top: usize, rows: usize) {
        self.back = self.max_top(rows).saturating_sub(top);
    }

    fn scroll(&mut self, up: i32, rows: usize) {
        self.back = self.back.saturating_add_signed(up as isize).min(self.max_top(rows));
    }

    /// `TextBottom=1`: a short list is at the bottom.
    fn row(&self, row: usize, rows: usize) -> Option<&(usize, T)> {
        let empty = rows.saturating_sub(self.lines.len());
        self.lines.get(self.top(rows) + row.checked_sub(empty)?)
    }
}

impl Log<RichLine> {
    fn push(&mut self, channel: usize, chars: &[(char, Color)], columns: usize) {
        self.push_lines(channel, rich_text::wrap(chars, columns));
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    /// Distance from the cursor to the top left of the frame.
    Move(Vec2),
    /// Distance from the cursor to the top of the frame.
    Size(f32),
    Scroll,
}

#[derive(Resource)]
pub struct ChatState {
    pub typing: bool,
    pub draft: String,
    channel: usize,
    menu: bool,
    face_picker: bool,
    face_expanded: bool,
    emotes: ChatEmoteCatalog,
    emotes_synced: bool,
    chat: Log<ChatLine>,
    system: Log<RichLine>,
    system_open: bool,
    shade: bool,
    height: f32,
    /// How far the frame was moved from its place in the ini.
    moved: Vec2,
    drag: Option<Drag>,
}

impl Default for ChatState {
    fn default() -> Self {
        let mut state = Self {
            typing: false,
            draft: String::new(),
            channel: 0,
            menu: false,
            face_picker: false,
            face_expanded: false,
            emotes: ChatEmoteCatalog::default(),
            emotes_synced: false,
            chat: Log::default(),
            system: Log::default(),
            system_open: true,
            shade: false,
            height: 140.0,
            moved: Vec2::ZERO,
            drag: None,
        };
        state.push_sys("Chào mừng đến với Võ Lâm Truyền Kỳ!");
        state.push_sys("Enter: Chat, Alt+0..9: Câu nhanh, H: Lên ngựa, G: Bản đồ, I: Hành trang, 1-9: Uống thuốc");
        state
    }
}

/// `MsgColor` of both lists.
const SYSTEM_COLOR: Color = Color::srgb(1.0, 249.0 / 255.0, 148.0 / 255.0);
const LIST_COLUMNS: usize = (280.0 / CHAR_W) as usize;

impl ChatState {
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn moved(&self) -> Vec2 {
        self.moved
    }

    pub fn height(&self) -> f32 {
        self.height
    }

    pub fn apply_saved(&mut self, moved: Option<Vec2>, height: Option<f32>) {
        if let Some(m) = moved {
            self.moved = m;
        }
        if let Some(h) = height {
            self.height = h.clamp(HEIGHT_MIN, HEIGHT_MAX);
        }
    }

    /// Closes open chat popups (emote picker, channel menu). Returns `true` if any was open.
    pub fn close_popups(&mut self) -> bool {
        let was_open = self.face_picker || self.menu;
        self.face_picker = false;
        self.menu = false;
        was_open
    }

    /// Inserts an emote shortcut into the draft and focuses the input box.
    fn insert_emote(&mut self, code: &str) -> bool {
        if code.is_empty() {
            return false;
        }
        if self.draft.chars().count() + code.chars().count() > DRAFT_MAX {
            return false;
        }
        self.draft.push_str(code);
        self.typing = true;
        true
    }

    /// What a player said. Colour tags in their text do nothing; SHXT emote shortcuts become icons.
    pub fn push(&mut self, key: &str, sender: &str, body: &str) {
        let channel = CHANNELS.iter().position(|c| c.key == key).unwrap_or(0);
        let tag = if channel == 0 { String::new() } else { format!("[{}] ", CHANNELS[channel].label) };
        let prefix = format!("{tag}{sender}: ");
        let lines = self.emotes.wrap_player_message(&prefix, body, LIST_COLUMNS);
        self.chat.push_lines(channel, lines);
    }

    pub fn push_sys(&mut self, msg: impl AsRef<str>) {
        let chars = rich_text::parse(msg.as_ref().trim(), SYSTEM_COLOR);
        if !chars.iter().all(|c| c.0.is_whitespace()) {
            self.system.push(0, &chars, LIST_COLUMNS);
        }
    }

    fn rows(&self) -> usize {
        ((self.height / LINE_H) as usize).min(ROWS_MAX)
    }

    /// The end of the draft that fits in the input box.
    fn draft_tail(&self, columns: usize) -> String {
        let mut tail: Vec<char> = Vec::new();
        for c in self.draft.chars().rev() {
            tail.push(c);
            if text_columns(&tail.iter().rev().collect::<String>()) > columns {
                tail.pop();
                break;
            }
        }
        tail.into_iter().rev().collect()
    }
}

/// `消息集合面板_左.ini`, `Ui/ui3/表情符号选择窗口.ini`, `Ui/autoexec.lua`, and the input row of
/// `UiPlayerBar.ini`, for a window of 800×600.
#[derive(Resource, Clone)]
pub struct ChatLayout {
    main: Rect4,
    list: Rect4,
    scroll: Rect4,
    scroll_begin: f32,
    /// From `SlideEnd` to the end of the bar, kept when the frame grows.
    scroll_below: f32,
    thumb: Rect4,
    size_btn: Rect4,
    shade_btn: Rect4,
    move_btn: Rect4,
    system: Rect4,
    system_list: Rect4,
    system_up: Rect4,
    system_down: Rect4,
    system_open: Rect4,
    channel_btn: Rect4,
    input: Rect4,
    face_btn: Rect4,
    send: Rect4,
    input_color: Color,
    focus_color: Color,
    channel_colors: Vec<(Color, Color)>,
    picker: FacePickerConfig,
    emotes: ChatEmoteCatalog,
    emote_frames: Vec<Vec<Handle<Image>>>,
    phrases: [String; QUICK_PHRASE_COUNT],
}

impl ChatLayout {
    fn load(files: &Files, images: &mut Assets<Image>) -> Self {
        let mut layout = Self::load_geometry(files);
        layout.emote_frames = layout
            .emotes
            .entries
            .iter()
            .map(|e| load_spr_frames(files, images, &e.spr))
            .collect();
        layout
    }

    fn load_geometry(files: &Files) -> Self {
        let pad = Ini::load(files, "消息集合面板_左");
        let bar = Ini::load(files, "UiPlayerBar");
        let mut main = pad.rect("Main");
        let mut system = pad.rect("SysRoom");
        let input = bar.rect("InputEdit");
        // The ini puts the system messages over the input row. Both lists go up to clear it.
        let up = (system.y + system.h - (input.y - 3.0)).max(0.0);
        main.y -= up;
        system.y -= up;
        let scroll = pad.rect("ChatRoom_Scroll");
        let room = pad.rect("ChatRoom");
        let mut face_btn = bar.rect("Face");
        if face_btn.w <= 0.0 || face_btn.h <= 0.0 {
            face_btn = Rect4 { x: 281.0, y: 520.0, w: 20.0, h: 20.0 };
        }
        Self {
            main,
            list: Rect4 { x: room.x, ..pad.rect("ChatRoom_List") },
            scroll: Rect4 { x: room.x + scroll.x, ..scroll },
            scroll_begin: pad.num("ChatRoom_Scroll", "SlideBegin"),
            scroll_below: scroll.h - pad.num("ChatRoom_Scroll", "SlideEnd"),
            thumb: pad.rect("ChatRoom_Scroll_Btn"),
            size_btn: pad.rect("SizeBtn"),
            shade_btn: pad.rect("ShadowBtn"),
            move_btn: pad.rect("MoveImg"),
            system,
            system_list: pad.rect("SysRoom_List"),
            system_up: pad.rect("SysRoom_Up"),
            system_down: pad.rect("SysRoom_Down"),
            system_open: pad.rect("SysRoom_Open"),
            channel_btn: bar.rect("ChannelBtn"),
            input,
            face_btn,
            send: bar.rect("SendBtn"),
            input_color: bar.color("InputEdit", "Color"),
            focus_color: bar.color("InputEdit", "FocusBKColor").with_alpha(0.7),
            channel_colors: CHANNELS
                .iter()
                .map(|c| (pad.color(c.ini, "TextColor"), pad.color(c.ini, "TextBorderColor")))
                .collect(),
            picker: FacePickerConfig::load(files),
            emotes: ChatEmoteCatalog::load(files),
            emote_frames: Vec::new(),
            phrases: load_quick_phrases(files),
        }
    }

    fn emote_frame(&self, idx: usize, anim_tick: usize) -> Option<Handle<Image>> {
        let frames = self.emote_frames.get(idx)?;
        if frames.is_empty() {
            return None;
        }
        Some(frames[anim_tick % frames.len()].clone())
    }

    /// Where the 800×600 ini frame is in the window: at the left, on the bottom.
    fn origin(win: Vec2) -> Vec2 {
        Vec2::new(0.0, (win.y - H).max(0.0).floor())
    }

    /// The parts for the place and height of the frame, in window pixels.
    fn parts(&self, state: &ChatState, win: Vec2) -> Parts {
        let origin = Self::origin(win);
        let grown = state.height - self.list.h;
        // The bottom of the frame stays when the height changes.
        let top = origin + Vec2::new(self.main.x, self.main.y) + state.moved - Vec2::new(0.0, grown);
        let at = |r: Rect4, by: Vec2| Rect4 { x: r.x + by.x, y: r.y + by.y, ..r };
        let low = top + Vec2::new(0.0, grown);
        let scroll = Rect4 { h: self.scroll.h + grown, ..at(self.scroll, top) };
        let sys = origin + Vec2::new(self.system.x, self.system.y);
        let channel = at(self.channel_btn, origin);
        let face = at(self.face_btn, origin);

        let cols = if state.face_expanded { self.picker.cols_large } else { self.picker.cols_small };
        let rows = self.picker.rows;
        let picker_w = cols as f32 * self.picker.btn_w;
        let grid_h = rows as f32 * self.picker.btn_h;
        let picker_h = grid_h + FACE_TIP_H;
        let picker_x = face.x.clamp(0.0, (win.x - picker_w).max(0.0));
        let picker_y = (face.y - picker_h - 2.0).max(0.0);
        let face_picker = Rect4 { x: picker_x, y: picker_y, w: picker_w, h: picker_h };
        let capacity = cols.saturating_mul(rows).saturating_sub(1);
        let total = self.emotes.len();
        let face_visible = total.min(capacity);
        let cell_at = |slot: usize| Rect4 {
            x: face_picker.x + (slot % cols) as f32 * self.picker.btn_w,
            y: face_picker.y + (slot / cols) as f32 * self.picker.btn_h,
            w: self.picker.btn_w,
            h: self.picker.btn_h,
        };
        let face_more = (!state.face_expanded && total > face_visible).then(|| cell_at(capacity));
        let face_less = state.face_expanded.then(|| {
            // Matches `[BtnLess]` (`Left=209, Top=131`, col 8 row 5 on the 10×6 grid).
            let slot = (cols * rows).saturating_sub(2).max(face_visible);
            cell_at(slot.min(cols * rows - 1))
        });
        let face_tip = Rect4 {
            x: face_picker.x + 4.0,
            y: face_picker.y + grid_h + 1.0,
            w: (face_picker.w - 8.0).max(0.0),
            h: LINE_H,
        };

        Parts {
            list: Rect4 { h: state.height, ..at(self.list, top) },
            size_btn: at(self.size_btn, top),
            shade_btn: at(self.shade_btn, low),
            move_btn: at(self.move_btn, low),
            slider: Slider {
                bar: scroll,
                begin: self.scroll_begin,
                end: scroll.h - self.scroll_below,
                thumb: Vec2::new(self.thumb.w, self.thumb.h),
            },
            system_list: at(self.system_list, sys),
            system_up: at(self.system_up, sys),
            system_down: at(self.system_down, sys),
            system_open: at(self.system_open, sys),
            input: at(self.input, origin),
            face,
            send: at(self.send, origin),
            menu: Rect4 {
                x: channel.x,
                y: channel.y - (CHANNELS.len() + 1) as f32 * MENU_ROW.y,
                w: MENU_ROW.x,
                h: (CHANNELS.len() + 1) as f32 * MENU_ROW.y,
            },
            channel,
            face_picker,
            face_cols: cols,
            face_visible,
            face_btn_w: self.picker.btn_w,
            face_btn_h: self.picker.btn_h,
            face_indent_h: self.picker.indent_h,
            face_indent_v: self.picker.indent_v,
            face_more,
            face_less,
            face_tip,
            top,
        }
    }

    /// Keeps the whole frame in the window.
    fn clamp(&self, state: &mut ChatState, win: Vec2) {
        let base = Self::origin(win) + Vec2::new(self.main.x, self.main.y);
        let bottom = base.y + self.list.h;
        state.height = state.height.clamp(HEIGHT_MIN, HEIGHT_MAX.min(win.y).max(HEIGHT_MIN));
        let room = (win.x - self.list.x - self.list.w).max(0.0);
        state.moved.x = state.moved.x.clamp(-base.x, room - base.x);
        state.moved.y = state.moved.y.clamp((state.height - bottom).min(0.0), 0.0);
    }
}

/// Rectangles in window pixels.
#[derive(Clone, Copy)]
struct Parts {
    top: Vec2,
    list: Rect4,
    size_btn: Rect4,
    shade_btn: Rect4,
    move_btn: Rect4,
    slider: Slider,
    system_list: Rect4,
    system_up: Rect4,
    system_down: Rect4,
    system_open: Rect4,
    channel: Rect4,
    input: Rect4,
    face: Rect4,
    send: Rect4,
    menu: Rect4,
    face_picker: Rect4,
    face_cols: usize,
    face_visible: usize,
    face_btn_w: f32,
    face_btn_h: f32,
    face_indent_h: f32,
    face_indent_v: f32,
    face_more: Option<Rect4>,
    face_less: Option<Rect4>,
    face_tip: Rect4,
}

impl Parts {
    fn menu_row(&self, i: usize) -> Rect4 {
        Rect4 { y: self.menu.y + i as f32 * MENU_ROW.y, h: MENU_ROW.y, ..self.menu }
    }

    fn face_cell(&self, i: usize) -> Option<Rect4> {
        if i >= self.face_visible || self.face_cols == 0 {
            return None;
        }
        let col = i % self.face_cols;
        let row = i / self.face_cols;
        Some(Rect4 {
            x: self.face_picker.x + col as f32 * self.face_btn_w,
            y: self.face_picker.y + row as f32 * self.face_btn_h,
            w: self.face_btn_w,
            h: self.face_btn_h,
        })
    }

    fn face_icon(&self, i: usize) -> Option<Rect4> {
        let cell = self.face_cell(i)?;
        Some(Rect4 {
            x: cell.x + self.face_indent_h,
            y: cell.y + self.face_indent_v,
            w: (cell.w - self.face_indent_h * 2.0).max(1.0),
            h: (cell.h - self.face_indent_v * 2.0).max(1.0),
        })
    }

    fn face_at(&self, p: Vec2) -> Option<usize> {
        (0..self.face_visible).find(|&i| self.face_cell(i).is_some_and(|r| r.contains(p)))
    }
}

/// A node of the frame; `sync_chat_ui` places all of them.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum ChatPart {
    /// Takes the clicks on the buttons at the left of the list.
    Handles,
    List,
    Line(usize),
    Size,
    Bar,
    Thumb,
    Shade,
    Move,
    /// Takes the clicks on the buttons of the system messages.
    SystemHandles,
    SystemList,
    SystemLine(usize),
    SystemUp,
    SystemDown,
    SystemOpen,
    /// The dark bar behind the input row, which has no art.
    InputRow,
    Channel,
    Input,
    Face,
    Send,
    Menu,
    MenuRow(usize),
    MenuIcon(usize),
    MenuLabel(usize),
    FacePicker,
    FaceCell(usize),
    FaceIcon(usize),
    FaceMore,
    FaceLess,
    FaceTip,
}

/// Frames of a button: normal, pressed or on, under the cursor.
#[derive(Component)]
pub struct ChatFrames(Vec<Handle<Image>>);

/// Tracks what `ChatPart::Line(i)` currently displays so children are only rebuilt on change.
#[derive(Component, Default)]
pub struct ChatLineView {
    shown: Option<(usize, ChatLine)>,
}

/// Dynamically spawned inline emote icon inside a chat line (animated in `sync_chat_ui`).
#[derive(Component, Clone, Copy)]
pub struct ChatInlineIcon(usize);

pub fn spawn_chat_ui(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let layout = ChatLayout::load(files, images);
    let node = || Node { position_type: PositionType::Absolute, ..default() };
    let z = |by: i32| GlobalZIndex(UiLayer::HUD_CHAT + by);
    for part in [ChatPart::List, ChatPart::SystemList] {
        commands.spawn((node(), BackgroundColor(Color::NONE), z(0), part));
    }
    for part in [ChatPart::Handles, ChatPart::SystemHandles, ChatPart::InputRow, ChatPart::Menu] {
        // Only these take the pointer: a click on a message goes to the game world.
        let above = if part == ChatPart::Menu { 30 } else { 0 };
        let back = match part {
            ChatPart::InputRow => Color::srgba(0.0, 0.0, 0.0, 0.45),
            // `MenuBkColor`
            ChatPart::Menu => Color::srgb_u8(32, 32, 32),
            _ => Color::NONE,
        };
        commands.spawn((
            node(),
            BackgroundColor(back),
            z(above),
            UiSurface::new(UiSurfaceKind::Chat, UiLayer::HUD_CHAT + above),
            part,
        ));
    }
    // Emote picker popup surface (`Ui/ui3/表情符号选择窗口.ini`).
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(layout.picker.bg_color),
        BorderColor::all(layout.picker.border_color),
        z(30),
        UiSurface::new(UiSurfaceKind::Chat, UiLayer::HUD_CHAT + 30),
        ChatPart::FacePicker,
    ));
    for i in 0..ROWS_MAX {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            z(1),
            ChatLineView::default(),
            ChatPart::Line(i),
        ));
    }
    let system = (0..(layout.system_list.h / LINE_H) as usize).map(ChatPart::SystemLine);
    for part in system.chain([ChatPart::Input, ChatPart::Channel]) {
        commands.spawn((node(), BitmapText::default(), BackgroundColor(Color::NONE), z(1), part));
    }
    commands.spawn((node(), BitmapText::default(), BackgroundColor(Color::NONE), z(32), ChatPart::FaceTip));
    let mut art = |part: ChatPart, path: String, above: i32| {
        let frames = load_spr_frames(files, images, &path);
        let image = frames.first().cloned().unwrap_or_default();
        let mode = if part == ChatPart::Bar {
            NodeImageMode::Tiled { tile_x: false, tile_y: true, stretch_value: 1.0 }
        } else {
            NodeImageMode::Auto
        };
        commands.spawn((
            node(),
            ImageNode { image, image_mode: mode, ..default() },
            ChatFrames(frames),
            z(above),
            part,
        ));
    };
    for (part, name) in [
        (ChatPart::Bar, "聊天条中部改"),
        (ChatPart::Size, "聊天条底部改"),
        (ChatPart::Shade, "聊天条阴影按钮"),
        (ChatPart::Move, "聊天条顶部改"),
        (ChatPart::SystemUp, "提示信息窗－上"),
        (ChatPart::SystemDown, "提示信息窗－下"),
        (ChatPart::SystemOpen, "提示信息窗－开关"),
    ] {
        art(part, format!(r"\Spr\Ui3\聊天条\{name}.spr"), if part == ChatPart::Bar { 1 } else { 2 });
    }
    art(ChatPart::Thumb, r"\Spr\Ui3\好友qq\通用拖动条.spr".into(), 3);
    art(ChatPart::Face, r"\Spr\Ui3\表情\01.spr".into(), 1);
    art(ChatPart::Send, r"\Spr\Ui3\主界面\主界面按钮-聊天发送.spr".into(), 1);
    for (i, channel) in CHANNELS.iter().enumerate() {
        let path = format!(r"\Spr\Ui3\主界面\主界面按钮-{}频道选择.spr", channel.icon);
        art(ChatPart::MenuIcon(i), path, 32);
    }
    art(ChatPart::FaceMore, layout.picker.more_img.clone(), 32);
    art(ChatPart::FaceLess, layout.picker.less_img.clone(), 32);
    for i in 0..=CHANNELS.len() {
        commands.spawn((node(), BackgroundColor(Color::NONE), z(31), ChatPart::MenuRow(i)));
        commands.spawn((node(), BitmapText::default(), z(32), ChatPart::MenuLabel(i)));
    }
    let emote_count = layout.emotes.len().min(SHXT_EMOTE_COUNT);
    for i in 0..emote_count {
        commands.spawn((node(), BackgroundColor(Color::NONE), z(31), ChatPart::FaceCell(i)));
        let image = layout.emote_frame(i, 0).unwrap_or_default();
        commands.spawn((node(), ImageNode { image, ..default() }, z(32), ChatPart::FaceIcon(i)));
    }
    commands.insert_resource(layout);
}

/// Returns `0..10` when `Alt+0`..`Alt+9` (digit or numpad) was pressed this frame.
pub fn pressed_quick_phrase(keys: &ButtonInput<KeyCode>) -> Option<usize> {
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if !alt || ctrl {
        return None;
    }
    QUICK_PHRASE_KEYS
        .iter()
        .position(|&(d, n)| keys.just_pressed(d) || keys.just_pressed(n))
}

/// Formats the `say` command for quick phrase `idx` on the currently selected channel.
fn quick_phrase_command(chat: &ChatState, phrases: &[String; QUICK_PHRASE_COUNT], idx: usize) -> Option<String> {
    let phrase = phrases.get(idx)?.trim();
    if phrase.is_empty() {
        return None;
    }
    Some(format!("say {} {phrase}", CHANNELS[chat.channel].key))
}

/// Sends the draft, or runs it when it starts with `/`.
fn submit(
    chat: &mut ChatState,
    net: &Net,
    remote: &crate::RemotePlayers,
    inv: &crate::inv_ui::InventoryState,
) {
    let msg = std::mem::take(&mut chat.draft).trim().to_string();
    chat.typing = false;
    chat.face_picker = false;
    chat.chat.back = 0;
    if msg.is_empty() {
        return;
    }
    let Some(rest) = msg.strip_prefix('/') else {
        let _ = net.tx.send(format!("say {} {msg}", CHANNELS[chat.channel].key));
        return;
    };
    let mut it = rest.split_whitespace();
    let cmd = it.next().unwrap_or("").to_ascii_lowercase();
    let target_name = rest.split_once(' ').map(|(_, v)| v.trim().to_string()).unwrap_or_default();
    match cmd.as_str() {
        "giup" | "help" => {
            chat.push_sys("Lệnh: /gd [tên] mở giao dịch · /tui xem túi đồ · /dua [uid] [sl] đưa đồ · /lay [uid] lấy lại · /tien [số] đưa tiền · /khoa khóa · /nhan đồng ý · /tu từ chối · /huy hủy");
        }
        "tui" => {
            if inv.bag.is_empty() {
                chat.push_sys("Hành trang trống.");
            } else {
                for it in inv.bag.iter().take(20) {
                    chat.push_sys(format!("[{}] {} x{}", it.uid, it.name, it.count));
                }
            }
        }
        "gd" => {
            let found = if let Ok(id) = target_name.parse::<u32>() {
                Some((id, target_name.clone()))
            } else {
                remote.names.iter()
                    .find(|(_, n)| n.eq_ignore_ascii_case(&target_name))
                    .map(|(id, n)| (*id, n.clone()))
            };
            match found {
                Some((id, name)) => {
                    let _ = net.tx.send(format!("trade {id}"));
                    chat.push_sys(format!("Đã gửi lời mời giao dịch tới [{name}]."));
                }
                None => chat.push_sys("Không thấy người chơi đó quanh đây. Hãy lại gần và thử lại."),
            }
        }
        "nhan" => { let _ = net.tx.send("trade_accept".into()); }
        "tu" => { let _ = net.tx.send("trade_decline".into()); }
        "huy" => { let _ = net.tx.send("trade_cancel".into()); }
        "khoa" => { let _ = net.tx.send("trade_lock".into()); }
        "tien" => {
            match it.next().and_then(|v| v.parse::<i32>().ok()) {
                Some(n) if n >= 0 => { let _ = net.tx.send(format!("trade_cash {n}")); }
                _ => chat.push_sys("Dùng: /tien [số lượng]"),
            }
        }
        "dua" => {
            match it.next().and_then(|v| v.parse::<u32>().ok()) {
                Some(uid) => {
                    let qty = it.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).max(1);
                    let _ = net.tx.send(format!("trade_offer {uid} {qty}"));
                }
                None => chat.push_sys("Dùng: /dua [uid] [số lượng]"),
            }
        }
        "lay" => {
            match it.next().and_then(|v| v.parse::<u32>().ok()) {
                Some(uid) => { let _ = net.tx.send(format!("trade_remove {uid}")); }
                None => chat.push_sys("Dùng: /lay [uid]"),
            }
        }
        _ => chat.push_sys("Lệnh không hợp lệ. Gõ /giup để xem hướng dẫn."),
    }
}

fn select_channel(chat: &mut ChatState, i: usize) {
    if CHANNELS[i].open {
        chat.channel = i;
    } else {
        chat.push_sys(format!("Kênh {} chưa mở!", CHANNELS[i].label));
    }
}

fn select_menu(chat: &mut ChatState, team: &mut crate::team_ui::TeamState, i: usize) -> Option<&'static str> {
    if i == CHANNELS.len() {
        team.nearby_open = true;
        team.panel_open = false;
        team.nearby_scroll = 0;
        Some("team_nearby")
    } else {
        if i < CHANNELS.len() { select_channel(chat, i); }
        None
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ChatUiRes<'w> {
    layout: Res<'w, ChatLayout>,
    metrics: Res<'w, UiLayoutMetrics>,
    windows: Res<'w, crate::window_drag::MovedWindows>,
    keys: Res<'w, ButtonInput<KeyCode>>,
}

#[allow(clippy::too_many_arguments)]
pub fn update_chat_ui(
    f: Res<Form>,
    mut kb: MessageReader<KeyboardInput>,
    mut wheel: MessageReader<MouseWheel>,
    mouse: Res<ButtonInput<MouseButton>>,
    dialog: Res<DialogState>,
    minimap: Res<crate::minimap::MinimapState>,
    p0: Res<crate::p0_ui::P0State>,
    net: Res<Net>,
    audio: Res<Audio>,
    res: ChatUiRes,
    mut chat: ResMut<ChatState>,
    mut ui_pointer: ResMut<UiPointerState>,
    remote: Res<crate::RemotePlayers>,
    inv: Res<crate::inv_ui::InventoryState>,
    mut team: ResMut<crate::team_ui::TeamState>,
) {
    let ChatUiRes { layout, metrics, windows, keys } = res;
    let notches: f32 =
        wheel.read().map(|w| if w.unit == MouseScrollUnit::Line { w.y } else { w.y / 20.0 }).sum();
    if !f.in_game {
        kb.clear();
        chat.drag = None;
        chat.menu = false;
        chat.face_picker = false;
        return;
    }
    let chat = &mut *chat;
    if !chat.emotes_synced {
        chat.emotes = layout.emotes.clone();
        chat.emotes_synced = true;
    }
    let win = Vec2::new(metrics.win_w, metrics.win_h);
    layout.clamp(chat, win);
    let parts = layout.parts(chat, win);
    let rows = chat.rows();
    let system_rows = (parts.system_list.h / LINE_H) as usize;
    let cursor = ui_pointer.cursor_logical.filter(|_| ui_pointer.active_modal.is_none());

    // The wheel works over the messages, where the clicks go to the game world.
    if let Some(p) = cursor.filter(|_| notches != 0.0 && !ui_pointer.covers_chat()) {
        let up = if notches > 0.0 { 1 } else { -1 };
        if parts.list.contains(p) || parts.slider.bar.contains(p) {
            chat.chat.scroll(up, rows);
        } else if chat.system_open && parts.system_list.contains(p) {
            chat.system.scroll(up, system_rows);
        }
    }

    let pressed = mouse.just_pressed(MouseButton::Left);
    if !mouse.pressed(MouseButton::Left) {
        if matches!(chat.drag, Some(Drag::Move(_) | Drag::Size(_))) {
            windows.save_layout(chat.moved, chat.height);
        }
        chat.drag = None;
    }
    if let Some(p) = cursor.filter(|_| pressed && ui_pointer.allows_left(UiSurfaceKind::Chat)) {
        if chat.face_picker && parts.face_picker.contains(p) {
            if parts.face_more.is_some_and(|r| r.contains(p)) {
                chat.face_expanded = true;
            } else if parts.face_less.is_some_and(|r| r.contains(p)) {
                chat.face_expanded = false;
            } else if let Some(idx) = parts.face_at(p) {
                if let Some(emote) = layout.emotes.get(idx) {
                    chat.insert_emote(&emote.code);
                    chat.face_picker = false;
                }
            }
            audio.play_ui(UiSound::OverOutgameBtn);
        } else {
            let menu_row = (0..=CHANNELS.len()).find(|&i| chat.menu && parts.menu_row(i).contains(p));
            let was_menu_open = std::mem::take(&mut chat.menu);
            let was_face_open = std::mem::take(&mut chat.face_picker);
            if let Some(i) = menu_row {
                if let Some(command) = select_menu(chat, &mut team, i) { let _ = net.tx.send(command.into()); }
            } else if parts.channel.contains(p) {
                chat.menu = !was_menu_open;
            } else if parts.face.contains(p) {
                chat.face_picker = !was_face_open;
            } else if parts.send.contains(p) {
                submit(chat, &net, &remote, &inv);
            } else if parts.input.contains(p) {
                chat.typing = true;
            } else if parts.size_btn.contains(p) {
                chat.drag = Some(Drag::Size(p.y - parts.top.y));
            } else if parts.move_btn.contains(p) {
                chat.drag = Some(Drag::Move(p - chat.moved));
            } else if parts.shade_btn.contains(p) {
                chat.shade = !chat.shade;
            } else if parts.system_open.contains(p) {
                chat.system_open = !chat.system_open;
            } else if parts.system_up.contains(p) {
                chat.system.scroll(1, system_rows);
            } else if parts.system_down.contains(p) {
                chat.system.scroll(-1, system_rows);
            } else {
                match parts.slider.part_at(p) {
                    Some(SliderPart::Up) => chat.chat.scroll(1, rows),
                    Some(SliderPart::Down) => chat.chat.scroll(-1, rows),
                    Some(SliderPart::Track) => chat.drag = Some(Drag::Scroll),
                    None => {}
                }
            }
            audio.play_ui(UiSound::OverOutgameBtn);
        }
    } else if pressed {
        chat.menu = false;
        chat.face_picker = false;
    }
    if ui_pointer.allows(UiSurfaceKind::Chat) || chat.drag.is_some() {
        ui_pointer.consume_left();
    }
    if let (Some(p), Some(drag)) = (ui_pointer.cursor_logical, chat.drag) {
        match drag {
            Drag::Move(grab) => chat.moved = (p - grab).round(),
            Drag::Size(grab) => chat.height = (chat.height + parts.top.y - (p.y - grab)).round(),
            Drag::Scroll => chat.chat.set_top(parts.slider.top_at(p.y, chat.chat.max_top(rows)), rows),
        }
        layout.clamp(chat, win);
    }

    // Enter opens the input and Alt+0..9 send quick phrases; skip while another window takes the keyboard.
    if dialog.open || minimap.blocks_keyboard() || p0.blocks_keyboard() || ui_pointer.active_modal.is_some() {
        kb.clear();
        return;
    }
    if let Some(idx) = pressed_quick_phrase(&keys) {
        if let Some(cmd) = quick_phrase_command(chat, &layout.phrases, idx) {
            chat.chat.back = 0;
            let _ = net.tx.send(cmd);
        }
    }
    let alt_held = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    for ev in kb.read().filter(|ev| ev.state.is_pressed()) {
        match &ev.logical_key {
            Key::Enter if chat.typing => submit(chat, &net, &remote, &inv),
            Key::Enter => chat.typing = true,
            Key::Backspace if chat.typing => {
                chat.draft.pop();
            }
            _ if chat.typing && !alt_held => {
                for ch in ev.text.iter().flat_map(|t| t.chars()).filter(|c| !c.is_control()) {
                    if chat.draft.chars().count() < DRAFT_MAX {
                        chat.draft.push(ch);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The parts exist only while the game world is shown, as the rest of the HUD.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_chat_ui(
    mut commands: Commands,
    f: Res<Form>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<UiPointerState>,
    layout: Res<ChatLayout>,
    metrics: Res<UiLayoutMetrics>,
    chat: Res<ChatState>,
    children_q: Query<&Children>,
    mut inline_icons: Query<(&ChatInlineIcon, &mut ImageNode), Without<ChatPart>>,
    mut q: Query<(
        Entity,
        &ChatPart,
        &mut Node,
        Option<&mut BitmapText>,
        Option<&mut BackgroundColor>,
        Option<(&mut ImageNode, Option<&ChatFrames>)>,
        Option<&mut ChatLineView>,
    )>,
) {
    let parts = layout.parts(&chat, Vec2::new(metrics.win_w, metrics.win_h));
    let rows = chat.rows();
    let cursor = pointer.cursor_logical.filter(|_| pointer.allows(UiSurfaceKind::Chat));
    let row_of = |r: Rect4, i: usize| Rect4 { y: r.y + i as f32 * LINE_H, h: LINE_H, ..r };
    let shade = if chat.shade { SHADE } else { Color::NONE };
    let anim_tick = (time.elapsed_secs() * EMOTE_ANIM_FPS) as usize;
    let hovered_face = chat
        .face_picker
        .then(|| cursor.and_then(|p| parts.face_at(p)))
        .flatten();
    for (entity, part, mut node, label, back, art, line_view) in &mut q {
        let mut on = false;
        let mut text = None;
        let mut fill = None;
        let mut custom_image: Option<Handle<Image>> = None;
        let rect = match *part {
            ChatPart::Handles => {
                let top = parts.size_btn.y;
                Some(Rect4 { h: parts.move_btn.y + parts.move_btn.h - top, ..parts.size_btn })
            }
            ChatPart::List => {
                fill = Some(shade);
                Some(parts.list)
            }
            ChatPart::Line(i) => {
                let line = chat.chat.row(i, rows).filter(|_| i < rows && f.in_game);
                if let Some(mut view) = line_view {
                    if view.shown.as_ref() != line {
                        if let Ok(children) = children_q.get(entity) {
                            for child in children.iter() {
                                commands.entity(child).despawn();
                            }
                        }
                        view.shown = line.cloned();
                        if let Some((channel, chat_line)) = line {
                            let (body_color, border_color) = layout
                                .channel_colors
                                .get(*channel)
                                .copied()
                                .unwrap_or((Color::WHITE, Color::BLACK));
                            for seg in &chat_line.segments {
                                match seg {
                                    ChatSegment::Text(s) => {
                                        commands.spawn((
                                            Node {
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            BitmapText {
                                                text: s.clone(),
                                                size: FONT,
                                                color: body_color,
                                                border: border_color,
                                                ..default()
                                            },
                                            ChildOf(entity),
                                        ));
                                    }
                                    ChatSegment::Emote(idx) => {
                                        let image = layout.emote_frame(*idx, anim_tick).unwrap_or_default();
                                        commands.spawn((
                                            Node {
                                                width: Val::Px(EMOTE_INLINE_PX),
                                                height: Val::Px(EMOTE_INLINE_PX),
                                                margin: UiRect::horizontal(Val::Px(1.0)),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            ImageNode { image, ..default() },
                                            ChatInlineIcon(*idx),
                                            ChildOf(entity),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                line.map(|_| row_of(parts.list, i))
            }
            ChatPart::Size => Some(parts.size_btn),
            ChatPart::Bar => {
                let top = parts.size_btn.y + parts.size_btn.h - 1.0;
                Some(Rect4 { x: parts.size_btn.x, y: top, w: parts.size_btn.w, h: parts.shade_btn.y - top })
            }
            ChatPart::Thumb => Some(Rect4 {
                x: parts.slider.bar.x + layout.thumb.x,
                y: parts.slider.thumb_y(chat.chat.top(rows), chat.chat.max_top(rows)),
                ..layout.thumb
            }),
            ChatPart::Shade => Some(parts.shade_btn),
            ChatPart::Move => Some(parts.move_btn),
            ChatPart::SystemHandles => {
                let h = parts.system_open.y + parts.system_open.h - parts.system_up.y;
                Some(Rect4 { h, ..parts.system_up })
            }
            ChatPart::SystemList => {
                fill = Some(shade);
                chat.system_open.then_some(parts.system_list)
            }
            ChatPart::SystemLine(i) => {
                let rows = (parts.system_list.h / LINE_H) as usize;
                let line = chat.system.row(i, rows).filter(|_| chat.system_open);
                text = line.map(|(_, l)| l.label(FONT, None));
                line.map(|_| row_of(parts.system_list, i))
            }
            ChatPart::SystemUp => Some(parts.system_up),
            ChatPart::SystemDown => Some(parts.system_down),
            ChatPart::SystemOpen => {
                on = !chat.system_open;
                Some(parts.system_open)
            }
            ChatPart::InputRow => {
                let left = parts.channel.x - 4.0;
                let right = parts.send.x + parts.send.w + 2.0;
                Some(Rect4 { x: left, y: parts.send.y, w: right - left, h: parts.send.h })
            }
            ChatPart::Channel => {
                let color = layout.channel_colors.get(chat.channel).map_or(Color::WHITE, |c| c.0);
                let label = CHANNELS[chat.channel].short;
                text = Some(BitmapText { text: label.into(), size: FONT, color, ..default() });
                Some(Rect4 { x: parts.channel.x - 3.0, y: parts.input.y + 1.0, h: LINE_H, ..parts.channel })
            }
            ChatPart::Input => {
                fill = Some(if chat.typing { layout.focus_color } else { Color::NONE });
                let columns = ((parts.input.w / CHAR_W) as usize).saturating_sub(1);
                let (line, color) = if chat.typing {
                    (format!("{}_", chat.draft_tail(columns)), layout.input_color)
                } else if chat.draft.is_empty() {
                    ("Nhấn Enter để trò chuyện".into(), DIM)
                } else {
                    (chat.draft_tail(columns), DIM)
                };
                text = Some(BitmapText { text: line, size: FONT, color, ..default() });
                Some(parts.input)
            }
            ChatPart::Face => {
                on = chat.face_picker;
                Some(parts.face)
            }
            ChatPart::Send => Some(parts.send),
            ChatPart::Menu => chat.menu.then_some(parts.menu),
            ChatPart::MenuRow(i) => {
                let row = parts.menu_row(i);
                let hot = CHANNELS.get(i).is_none_or(|c| c.open) && cursor.is_some_and(|p| row.contains(p));
                fill = Some(if hot { Color::srgba(1.0, 1.0, 1.0, 0.15) } else { Color::NONE });
                chat.menu.then_some(row)
            }
            ChatPart::MenuIcon(i) => {
                let row = parts.menu_row(i);
                chat.menu.then_some(Rect4 { x: row.x + 1.0, y: row.y + 1.0, w: 20.0, h: 20.0 })
            }
            ChatPart::MenuLabel(i) => {
                let color = if CHANNELS.get(i).is_some_and(|c| !c.open) {
                    DIM
                } else {
                    layout.channel_colors.get(i).map_or(Color::WHITE, |c| c.0)
                };
                text = Some(BitmapText { text: CHANNELS.get(i).map_or("Người gần đó", |c| c.label).into(), size: FONT, color, ..default() });
                let row = parts.menu_row(i);
                chat.menu.then_some(Rect4 { x: row.x + 26.0, y: row.y + 5.0, w: row.w - 26.0, h: LINE_H })
            }
            ChatPart::FacePicker => chat.face_picker.then_some(parts.face_picker),
            ChatPart::FaceCell(i) => {
                let hot = hovered_face == Some(i);
                fill = Some(if hot { layout.picker.bg_over } else { Color::NONE });
                chat.face_picker.then(|| parts.face_cell(i)).flatten()
            }
            ChatPart::FaceIcon(i) => {
                if chat.face_picker {
                    custom_image = layout.emote_frame(i, anim_tick);
                }
                chat.face_picker.then(|| parts.face_icon(i)).flatten()
            }
            ChatPart::FaceMore => chat.face_picker.then_some(parts.face_more).flatten(),
            ChatPart::FaceLess => chat.face_picker.then_some(parts.face_less).flatten(),
            ChatPart::FaceTip => {
                if chat.face_picker {
                    let tip_str = if let Some(idx) = hovered_face {
                        layout
                            .emotes
                            .get(idx)
                            .map(|e| format!("{} {}", e.tip, e.code))
                            .unwrap_or_default()
                    } else if parts.face_more.is_some_and(|r| cursor.is_some_and(|p| r.contains(p))) {
                        layout.picker.more_tip.clone()
                    } else if parts.face_less.is_some_and(|r| cursor.is_some_and(|p| r.contains(p))) {
                        layout.picker.less_tip.clone()
                    } else {
                        "Chọn biểu cảm".into()
                    };
                    text = Some(BitmapText { text: tip_str, size: FONT, color: layout.input_color, ..default() });
                }
                chat.face_picker.then_some(parts.face_tip)
            }
        };
        let Some(r) = rect.filter(|_| f.in_game) else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        let want = Node {
            position_type: PositionType::Absolute,
            display: Display::Flex,
            left: Val::Px(r.x),
            top: Val::Px(r.y),
            width: Val::Px(r.w),
            height: Val::Px(r.h),
            border: node.border,
            flex_direction: node.flex_direction,
            align_items: node.align_items,
            // `sync_bitmap_texts` owns it.
            justify_content: node.justify_content,
            ..default()
        };
        node.set_if_neq(want);
        if let Some((mut label, text)) = label.zip(text) {
            label.set_if_neq(text);
        }
        if let Some((mut back, fill)) = back.zip(fill) {
            back.set_if_neq(BackgroundColor(fill));
        }
        if let Some((mut image, frames)) = art {
            if let Some(shown) = custom_image {
                if image.image != shown {
                    image.image = shown;
                }
            } else if let Some(frames) = frames {
                let hot = cursor.is_some_and(|p| r.contains(p));
                let frame = match (on || hot && mouse.pressed(MouseButton::Left), hot) {
                    (true, _) => 1,
                    (_, true) => 2,
                    _ => 0,
                };
                let shown = frames.0.get(frame).or(frames.0.first());
                if let Some(shown) = shown.filter(|h| **h != image.image) {
                    image.image = shown.clone();
                }
                let dim = matches!(part, ChatPart::MenuIcon(i) if !CHANNELS[*i].open);
                let tint = if dim { DIM } else { Color::WHITE };
                if image.color != tint {
                    image.color = tint;
                }
            }
        }
    }
    if f.in_game {
        for (icon, mut image) in &mut inline_icons {
            if let Some(shown) = layout.emote_frame(icon.0, anim_tick) {
                if image.image != shown {
                    image.image = shown;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> ChatLayout {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        ChatLayout::load_geometry(&Files::scan_with_pak(&root, None))
    }

    const SMALL: Vec2 = Vec2::new(800.0, 600.0);

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_parts_do_not_cover_each_other_at_800x600() {
        let (l, state) = (layout(), ChatState::default());
        let p = l.parts(&state, SMALL);
        assert_eq!((p.list.x, p.list.w, p.list.h), (15.0, 280.0, 140.0));
        assert!(p.list.y + p.list.h <= p.system_list.y + 2.0, "the ini lets them touch by 2 px");
        assert!(p.system_list.y + p.system_list.h <= p.send.y);
        // The quick slots of the bar start at 545, and `[Face]` fits between InputEdit and SendBtn.
        assert!(p.send.y + p.send.h <= 545.0 && p.input.x + p.input.w < p.face.x && p.face.x + p.face.w < p.send.x);
        assert_eq!(l.channel_colors[1].0, Color::srgb_u8(64, 190, 255));
        // The same distance from the bottom in a larger window.
        assert_eq!(l.parts(&state, Vec2::new(1920.0, 1080.0)).input.y, p.input.y + 480.0);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn face_picker_fits_above_input_and_expands_to_all_58_shxt_emotes() {
        let (l, mut state) = (layout(), ChatState::default());
        let compact = l.parts(&state, SMALL);
        assert_eq!(compact.face_cols, 5);
        assert_eq!(compact.face_visible, 29);
        assert!(compact.face_more.is_some() && compact.face_less.is_none());
        assert!(compact.face_picker.y + compact.face_picker.h <= compact.face.y);

        state.face_expanded = true;
        let expanded = l.parts(&state, SMALL);
        assert_eq!(expanded.face_cols, 10);
        assert_eq!(expanded.face_visible, SHXT_EMOTE_COUNT);
        assert!(expanded.face_more.is_none() && expanded.face_less.is_some());
        assert!(expanded.face_picker.x + expanded.face_picker.w <= SMALL.x);
        assert!(expanded.face_picker.y + expanded.face_picker.h <= expanded.face.y);

        // Clicking a cell hits the exact emote index, and Esc closes the popup.
        let last_cell = expanded.face_cell(SHXT_EMOTE_COUNT - 1).unwrap();
        let center = Vec2::new(last_cell.x + last_cell.w * 0.5, last_cell.y + last_cell.h * 0.5);
        assert_eq!(expanded.face_at(center), Some(SHXT_EMOTE_COUNT - 1));
        state.face_picker = true;
        assert!(state.close_popups());
        assert!(!state.face_picker);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_frame_grows_upwards_and_stays_in_the_window() {
        let (l, mut state) = (layout(), ChatState::default());
        let before = l.parts(&state, SMALL);
        state.height = 200.0;
        let after = l.parts(&state, SMALL);
        assert_eq!(after.list.y + after.list.h, before.list.y + before.list.h);
        assert_eq!(after.move_btn.y, before.move_btn.y);
        assert!(after.slider.bar.h == before.slider.bar.h + 60.0);
        for (moved, height) in [(Vec2::splat(-5000.0), 5000.0), (Vec2::splat(5000.0), 0.0)] {
            (state.moved, state.height) = (moved, height);
            l.clamp(&mut state, SMALL);
            let p = l.parts(&state, SMALL);
            assert!(p.size_btn.x >= 0.0 && p.top.y >= 0.0 && p.list.x + p.list.w <= 800.0, "{moved}");
            // The ini lets the last handle go 4 px over the system messages.
            assert!(p.move_btn.y + p.move_btn.h <= p.system_up.y + 4.0, "{moved}");
        }
    }

    #[test]
    fn a_reader_who_scrolled_up_keeps_the_lines() {
        let mut log = Log::<RichLine>::default();
        let say = |log: &mut Log<RichLine>, n: usize| log.push(0, &rich_text::parse(&format!("dòng {n}"), Color::WHITE), 40);
        (0..3).for_each(|n| say(&mut log, n));
        assert!(log.row(0, 5).is_none() && log.row(4, 5).unwrap().1.text() == "dòng 2", "at the bottom");
        (3..20).for_each(|n| say(&mut log, n));
        assert_eq!(log.row(4, 5).unwrap().1.text(), "dòng 19");
        log.scroll(3, 5);
        assert_eq!(log.row(4, 5).unwrap().1.text(), "dòng 16");
        say(&mut log, 20);
        assert_eq!(log.row(4, 5).unwrap().1.text(), "dòng 16");
        log.set_top(0, 5);
        assert_eq!(log.row(0, 5).unwrap().1.text(), "dòng 0");
        (0..500).for_each(|n| say(&mut log, n));
        assert_eq!(log.lines.len(), LINES_MAX);
        assert!(log.row(0, 5).is_some());
    }

    #[test]
    fn players_cannot_colour_their_text_and_closed_channels_cannot_be_selected() {
        let mut state = ChatState::default();
        state.push("team", "A", "<color=red>x");
        let (channel, line) = state.chat.lines.back().unwrap();
        assert_eq!((*channel, line.text().as_str()), (1, "[Tổ đội] A: <color=red>x"));
        assert!(!line.has_emotes());
        for (i, channel) in CHANNELS.iter().enumerate() {
            state.channel = 0;
            select_channel(&mut state, i);
            assert_eq!(state.channel, if channel.open { i } else { 0 });
        }
    }

    #[test]
    fn player_emotes_render_for_sender_and_receiver_without_enabling_colour_tags() {
        let mut state = ChatState::default();
        state.push("all", "NguoiGui", "<color=red>Chào :) :D");
        let (ch, line) = state.chat.lines.back().unwrap();
        assert_eq!(*ch, 0);
        assert!(line.has_emotes());
        assert_eq!(line.text(), "NguoiGui: <color=red>Chào  ");
        assert_eq!(line.emote_indices(), vec![0, 1]);
    }

    #[test]
    fn picking_emote_appends_shortcut_to_draft_and_respects_max_len() {
        let mut state = ChatState::default();
        assert!(state.insert_emote(":)"));
        assert!(state.typing);
        assert_eq!(state.draft, ":)");
        state.draft = "a".repeat(DRAFT_MAX - 1);
        assert!(!state.insert_emote(":)"));
        assert_eq!(state.draft.len(), DRAFT_MAX - 1);
    }

    #[test]
    fn alt_digits_trigger_quick_phrases_on_active_channel_without_drinking_potions() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::AltLeft);
        keys.press(KeyCode::Digit5);
        assert_eq!(pressed_quick_phrase(&keys), Some(5));
        assert_eq!(crate::hud_ui::pressed_quick_slot(&keys), None);

        let mut state = ChatState::default();
        select_channel(&mut state, 1); // team
        let phrases = crate::chat_emotes::default_quick_phrases();
        let cmd = quick_phrase_command(&state, &phrases, 5).unwrap();
        assert_eq!(cmd, format!("say team {}", phrases[5]));
    }

    #[test]
    fn the_input_shows_the_end_of_a_long_draft() {
        let state = ChatState { draft: "một hai ba".into(), ..default() };
        assert_eq!(state.draft_tail(6), "hai ba");
        assert_eq!(state.draft_tail(50), "một hai ba");
    }
}

#[cfg(test)]
mod nearby_menu_tests {
    use super::*;
    #[test]
    fn nearby_menu_opens_window_and_requests_snapshot_without_changing_channel() {
        let mut chat = ChatState::default();
        chat.channel = 1;
        let mut team = crate::team_ui::TeamState::default();
        team.panel_open = true;
        team.nearby_scroll = 5;
        assert_eq!(select_menu(&mut chat, &mut team, CHANNELS.len()), Some("team_nearby"));
        assert!(team.nearby_open && !team.panel_open);
        assert_eq!(team.nearby_scroll, 0);
        assert_eq!(chat.channel, 1);
        assert_eq!(select_menu(&mut chat, &mut team, 0), None);
        assert_eq!(chat.channel, 0);
    }
}
