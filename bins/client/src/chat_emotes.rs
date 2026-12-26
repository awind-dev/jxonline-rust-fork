//! SHXT 2006 chat emotes (`Ui/表情大全.ini`, `Ui/ChatPics.ini`, `Ui/ui3/表情符号选择窗口.ini`)
//! and quick phrases (`Ui/autoexec.lua`, `Alt+0`..`Alt+9`).

use std::collections::HashSet;

use bevy::prelude::*;

use crate::bitmap_font::text_columns;
use crate::files::Files;
use crate::ui::{parse_ini, Ini};

/// Number of SHXT 2006 chat emotes (`ChatPics.ini` `Count=58`).
pub const SHXT_EMOTE_COUNT: usize = 58;
/// Columns reserved per inline emote (3 × 6 px = 18 px for a 16 px icon + 1 px margin each side).
pub const EMOTE_COLS: usize = 3;
pub const QUICK_PHRASE_COUNT: usize = 10;

/// One SHXT 2006 chat emote loaded from `Ui/表情大全.ini` and validated against `Ui/ChatPics.ini`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmoteDef {
    pub code: String,
    pub tip: String,
    pub spr: String,
}

/// One visual unit inside a wrapped player chat line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatSegment {
    Text(String),
    Emote(usize),
}

/// One wrapped line of player chat containing plain text and inline emote indices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatLine {
    pub segments: Vec<ChatSegment>,
}

impl ChatLine {
    #[cfg(test)]
    pub fn has_emotes(&self) -> bool {
        self.segments.iter().any(|s| matches!(s, ChatSegment::Emote(_)))
    }

    #[cfg(test)]
    pub fn text(&self) -> String {
        let mut out = String::new();
        for seg in &self.segments {
            if let ChatSegment::Text(s) = seg {
                out.push_str(s);
            }
        }
        out
    }

    #[cfg(test)]
    pub fn emote_indices(&self) -> Vec<usize> {
        self.segments
            .iter()
            .filter_map(|s| match *s {
                ChatSegment::Emote(i) => Some(i),
                ChatSegment::Text(_) => None,
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChatAtom {
    Char(char),
    Emote(usize),
}

/// Catalog of the 58 SHXT chat emotes, plus longest-first matcher order.
#[derive(Clone, Debug)]
pub struct ChatEmoteCatalog {
    pub entries: Vec<EmoteDef>,
    match_order: Vec<usize>,
}

impl Default for ChatEmoteCatalog {
    fn default() -> Self {
        Self::from_entries(default_shxt_emotes())
    }
}

impl ChatEmoteCatalog {
    pub fn from_entries(entries: Vec<EmoteDef>) -> Self {
        let mut match_order: Vec<usize> = (0..entries.len()).collect();
        match_order.sort_by(|&a, &b| {
            entries[b].code.len().cmp(&entries[a].code.len()).then_with(|| a.cmp(&b))
        });
        Self { entries, match_order }
    }

    /// Loads strictly the SHXT 2006 emotes listed in `Ui/ChatPics.ini`, using shortcuts and tips
    /// from `Ui/表情大全.ini`. Post-SHXT entries (59+) are excluded.
    pub fn load(files: &Files) -> Self {
        let allowed = load_chat_pics(files);
        if allowed.is_empty() {
            return Self::default();
        }
        let Some(text) = files.text(r"\Ui\表情大全.ini") else {
            return Self::default();
        };
        let sections = parse_ini(&text);
        let count = sections
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case("List"))
            .and_then(|s| s.num("Count"))
            .unwrap_or(0.0) as usize;
        let mut entries = Vec::with_capacity(SHXT_EMOTE_COUNT);
        for i in 1..=count {
            if entries.len() >= SHXT_EMOTE_COUNT {
                break;
            }
            let name = format!("Face{i}");
            let Some(sec) = sections.iter().find(|s| s.name.eq_ignore_ascii_case(&name)) else {
                continue;
            };
            let Some(code) = sec.str("Text").filter(|c| !c.is_empty()) else {
                continue;
            };
            let Some(spr) = sec.str("Spr").filter(|p| !p.is_empty()) else {
                continue;
            };
            if !allowed.contains(&spr_basename(spr)) {
                continue;
            }
            let tip = sec.str("Tip").unwrap_or("").trim().to_string();
            entries.push(EmoteDef {
                code: code.to_string(),
                tip,
                spr: spr.to_string(),
            });
        }
        if entries.is_empty() {
            Self::default()
        } else {
            Self::from_entries(entries)
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, idx: usize) -> Option<&EmoteDef> {
        self.entries.get(idx)
    }

    /// Finds the index of an emote by its exact shortcut text (e.g. `":)"`).
    #[cfg(test)]
    pub fn find_code(&self, code: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.code == code)
    }

    /// Replaces emote shortcuts in a player's message body with `ChatAtom::Emote`,
    /// leaving all other characters — including `<color=...>` tags — literal.
    fn tokenize_body(&self, body: &str) -> Vec<ChatAtom> {
        let mut out = Vec::with_capacity(body.len());
        let mut rest = body;
        while !rest.is_empty() {
            if let Some(idx) = self
                .match_order
                .iter()
                .copied()
                .find(|&i| !self.entries[i].code.is_empty() && rest.starts_with(&self.entries[i].code))
            {
                out.push(ChatAtom::Emote(idx));
                rest = &rest[self.entries[idx].code.len()..];
                continue;
            }
            let Some(c) = rest.chars().next() else {
                break;
            };
            out.push(ChatAtom::Char(c));
            rest = &rest[c.len_utf8()..];
        }
        out
    }

    /// Wraps `prefix + body` into chat lines of at most `columns` half-width units.
    /// `prefix` (channel tag and sender name) is never scanned for emote shortcuts.
    pub fn wrap_player_message(&self, prefix: &str, body: &str, columns: usize) -> Vec<ChatLine> {
        let mut atoms: Vec<ChatAtom> = prefix.chars().map(ChatAtom::Char).collect();
        atoms.extend(self.tokenize_body(body));
        wrap_atoms(&atoms, columns)
    }
}

fn atom_width(atom: ChatAtom) -> usize {
    match atom {
        ChatAtom::Char(c) => {
            let mut buf = [0u8; 4];
            text_columns(c.encode_utf8(&mut buf))
        }
        ChatAtom::Emote(_) => EMOTE_COLS,
    }
}

fn finish_atoms(mut atoms: Vec<ChatAtom>) -> ChatLine {
    while atoms.last() == Some(&ChatAtom::Char(' ')) {
        atoms.pop();
    }
    let mut segments: Vec<ChatSegment> = Vec::new();
    for atom in atoms {
        match atom {
            ChatAtom::Char(c) => {
                if let Some(ChatSegment::Text(s)) = segments.last_mut() {
                    s.push(c);
                } else {
                    segments.push(ChatSegment::Text(c.to_string()));
                }
            }
            ChatAtom::Emote(i) => segments.push(ChatSegment::Emote(i)),
        }
    }
    ChatLine { segments }
}

fn wrap_atoms(atoms: &[ChatAtom], columns: usize) -> Vec<ChatLine> {
    let columns = columns.max(EMOTE_COLS);
    let mut lines = Vec::new();
    for paragraph in atoms.split(|a| *a == ChatAtom::Char('\n')) {
        let mut line: Vec<ChatAtom> = Vec::new();
        let mut used = 0usize;
        for word in paragraph.split_inclusive(|a| *a == ChatAtom::Char(' ')) {
            let end = word
                .iter()
                .rposition(|a| *a != ChatAtom::Char(' '))
                .map_or(0, |i| i + 1);
            let wide: usize = word[..end].iter().map(|&a| atom_width(a)).sum();
            if used > 0 && used + wide > columns && wide <= columns {
                lines.push(finish_atoms(std::mem::take(&mut line)));
                used = 0;
            }
            for &a in word {
                let w = atom_width(a);
                if used + w > columns {
                    if a == ChatAtom::Char(' ') {
                        continue;
                    }
                    lines.push(finish_atoms(std::mem::take(&mut line)));
                    used = 0;
                }
                line.push(a);
                used += w;
            }
        }
        lines.push(finish_atoms(line));
    }
    lines
}

fn spr_basename(path: &str) -> String {
    path.trim()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn load_chat_pics(files: &Files) -> HashSet<String> {
    let Some(text) = files.text(r"\Ui\ChatPics.ini") else {
        return HashSet::new();
    };
    let sections = parse_ini(&text);
    let Some(main) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("Main")) else {
        return HashSet::new();
    };
    let count = main.num("Count").unwrap_or(0.0) as usize;
    let mut allowed = HashSet::with_capacity(count);
    for i in 0..count {
        if let Some(name) = main.str(&i.to_string()) {
            let base = spr_basename(name);
            if !base.is_empty() {
                allowed.insert(base);
            }
        }
    }
    allowed
}

/// Layout and colours of `Ui/ui3/表情符号选择窗口.ini`.
#[derive(Clone, Debug)]
pub struct FacePickerConfig {
    pub cols_small: usize,
    pub cols_large: usize,
    pub rows: usize,
    pub btn_w: f32,
    pub btn_h: f32,
    pub indent_h: f32,
    pub indent_v: f32,
    pub bg_color: Color,
    pub bg_over: Color,
    pub border_color: Color,
    pub more_img: String,
    pub less_img: String,
    pub more_tip: String,
    pub less_tip: String,
}

impl Default for FacePickerConfig {
    fn default() -> Self {
        Self {
            cols_small: 5,
            cols_large: 10,
            rows: 6,
            btn_w: 26.0,
            btn_h: 26.0,
            indent_h: 3.0,
            indent_v: 3.0,
            bg_color: Color::srgba(0.0, 0.0, 0.0, 0.88),
            bg_over: Color::srgb_u8(54, 86, 68),
            border_color: Color::srgb_u8(87, 85, 79),
            more_img: r"\Spr\Ui3\主界面\表情符号扩展.spr".into(),
            less_img: r"\Spr\Ui3\主界面\表情符号扩展2.spr".into(),
            more_tip: "Biểu thị nhiều hơn".into(),
            less_tip: "Biểu thị ít hơn".into(),
        }
    }
}

impl FacePickerConfig {
    pub fn load(files: &Files) -> Self {
        let ini = Ini::load(files, "表情符号选择窗口");
        Self::from_sections(ini.find("Main"), ini.find("BtnMore"), ini.find("BtnLess"))
    }

    #[cfg(test)]
    pub fn from_ini_text(src: &str) -> Self {
        let sections = parse_ini(src);
        let find = |name: &str| sections.iter().find(|s| s.name.eq_ignore_ascii_case(name));
        Self::from_sections(find("Main"), find("BtnMore"), find("BtnLess"))
    }

    fn from_sections(
        main: Option<&crate::ui::Section>,
        more: Option<&crate::ui::Section>,
        less: Option<&crate::ui::Section>,
    ) -> Self {
        let mut cfg = Self::default();
        if let Some(main) = main {
            if let Some(v) = main.num("Row").filter(|&v| v >= 1.0) {
                cfg.rows = v as usize;
            }
            if let Some(v) = main.num("BtnWidth").filter(|&v| v >= 8.0) {
                cfg.btn_w = v;
            }
            if let Some(v) = main.num("BtnHeight").filter(|&v| v >= 8.0) {
                cfg.btn_h = v;
            }
            let cols_from_width = main
                .num("Width")
                .filter(|&w| w >= cfg.btn_w)
                .map(|w| (w / cfg.btn_w).round() as usize)
                .filter(|&c| c >= 1);
            let col = main.num("ColumnCount").filter(|&v| v >= 1.0).map(|v| v as usize);
            let big = main.num("BigColumnCount").filter(|&v| v >= 1.0).map(|v| v as usize);
            match (col, big) {
                (Some(c), Some(b)) => {
                    // SHXT 2006 INI uses `ColumnCount=5, BigColumnCount=5` (`BigColumnCount` is
                    // the extra columns revealed when expanded -> `5 + 5 = 10`).
                    // Later VNG INI uses `ColumnCount=10, BigColumnCount=5, Width=130` (`5` compact,
                    // `10` expanded).
                    cfg.cols_small = cols_from_width
                        .filter(|&w| w == c || w == b)
                        .unwrap_or_else(|| c.min(b));
                    cfg.cols_large = if c == b { c + b } else { c.max(b) };
                }
                (Some(c), None) => {
                    cfg.cols_small = cols_from_width.unwrap_or(c).min(c);
                    cfg.cols_large = c;
                }
                (None, Some(b)) => {
                    cfg.cols_small = b;
                    cfg.cols_large = b;
                }
                (None, None) => {}
            }
            if let Some(v) = main.num("IndentH").filter(|&v| v >= 0.0) {
                cfg.indent_h = v;
            }
            if let Some(v) = main.num("IndentV").filter(|&v| v >= 0.0) {
                cfg.indent_v = v;
            }
            if let Some(c) = main.color("BgColor") {
                cfg.bg_color = c.with_alpha(0.88);
            }
            if let Some(c) = main.color("BgOver") {
                cfg.bg_over = c;
            }
            if let Some(c) = main.color("BorderColor") {
                cfg.border_color = c;
            }
        }
        if let Some(more) = more {
            if let Some(img) = more.str("Image").filter(|s| !s.is_empty()) {
                cfg.more_img = img.to_string();
            }
            if let Some(tip) = more.str("Tip").filter(|s| !s.is_empty()) {
                cfg.more_tip = tip.trim().to_string();
            }
        }
        if let Some(less) = less {
            if let Some(img) = less.str("Image").filter(|s| !s.is_empty()) {
                cfg.less_img = img.to_string();
            }
            if let Some(tip) = less.str("Tip").filter(|s| !s.is_empty()) {
                cfg.less_tip = tip.trim().to_string();
            }
            if let Some(left) = less.num("Left").filter(|&l| l >= 0.0) {
                let less_cols = (left / cfg.btn_w).floor() as usize + 1;
                cfg.cols_large = cfg.cols_large.max(less_cols);
            }
        }
        // Always ensure expanded view can hold all 58 SHXT emotes + the `BtnLess` cell.
        let min_cols_for_all = (SHXT_EMOTE_COUNT + 2).div_ceil(cfg.rows.max(1));
        cfg.cols_large = cfg.cols_large.max(min_cols_for_all).max(cfg.cols_small);
        cfg
    }
}

/// Default Vietnamese quick phrases matching `data/client/ui/autoexec.lua` (`Alt+0`..`Alt+9`).
pub const DEFAULT_QUICK_PHRASES: [&str; QUICK_PHRASE_COUNT] = [
    "Các hạ ở đâu?:S",
    "Theo tại hạ đến đây!:K",
    "Mọi người hãy cùng lên, thêm người thì thêm sức!:F",
    "Nguy hiểm, chạy lẹ!:$",
    "Giúp tại hạ tăng máu nhanh đi!:M",
    "Có ai lập tổ đội không? Tại hạ đang cô đơn quá!^o^",
    "Bà con cô bác ơi, hàng nóng hổi đây!.:E",
    "Các hạ là người ở đâu, cấp bao nhiêu rồi?:o",
    "Huhu, các huynh tỷ cho đệ xin ít tiền đi!:)",
    "Tại hạ là người mới, xin các huynh tỷ chiếu cố!:I",
];

pub fn default_quick_phrases() -> [String; QUICK_PHRASE_COUNT] {
    std::array::from_fn(|i| DEFAULT_QUICK_PHRASES[i].to_string())
}

/// Parses `SetPhrase(n, "...")` lines from `Ui/autoexec.lua`, keeping [`DEFAULT_QUICK_PHRASES`]
/// (Vietnamese) whenever a slot is missing or the shipped `autoexec.lua` is still unlocalized
/// Chinese (e.g. SHXT 2006 `SetPhrase(0, "你在哪里？:S")`).
pub fn load_quick_phrases(files: &Files) -> [String; QUICK_PHRASE_COUNT] {
    let mut phrases = default_quick_phrases();
    let Some(text) = files.text(r"\Ui\autoexec.lua") else {
        return phrases;
    };
    parse_set_phrases(&text, &mut phrases);
    phrases
}

fn contains_cjk(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c as u32,
            0x3000..=0x303F
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
            | 0xFF00..=0xFFEF
        )
    })
}

pub fn parse_set_phrases(src: &str, out: &mut [String; QUICK_PHRASE_COUNT]) {
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("--") {
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("SetPhrase(") else {
            continue;
        };
        let Some((idx_s, after_comma)) = rest.split_once(',') else {
            continue;
        };
        let Ok(idx) = idx_s.trim().parse::<usize>() else {
            continue;
        };
        if idx >= QUICK_PHRASE_COUNT {
            continue;
        }
        let arg = after_comma.trim();
        let parsed = if let Some(inner) = arg.strip_prefix('"') {
            extract_lua_quoted(inner, '"')
        } else if let Some(inner) = arg.strip_prefix('\'') {
            extract_lua_quoted(inner, '\'')
        } else if let Some(inner) = arg.strip_prefix("[[") {
            inner.split_once("]]").map(|(s, _)| s.to_string())
        } else {
            None
        };
        if let Some(phrase) = parsed {
            let clean = phrase.trim().to_string();
            if !clean.is_empty() && !contains_cjk(&clean) {
                out[idx] = clean;
            }
        }
    }
}

fn extract_lua_quoted(s: &str, quote: char) -> Option<String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(esc) = chars.next() {
                out.push(esc);
            }
        } else if c == quote {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

/// The 58 SHXT 2006 emotes (`Face1`..`Face58` in `Ui/表情大全.ini`, matching `Ui/ChatPics.ini`).
fn default_shxt_emotes() -> Vec<EmoteDef> {
    const TABLE: [(&str, &str, &str); SHXT_EMOTE_COUNT] = [
        (":)", "Mỉm cười", r"\Spr\Ui3\表情\01.spr"),
        (":D", "cười lớn", r"\Spr\Ui3\表情\02.spr"),
        (":o", "Giật mình", r"\Spr\Ui3\表情\03.spr"),
        (":(", "Khó xử", r"\Spr\Ui3\表情\04.spr"),
        (":L", "Khóc la", r"\Spr\Ui3\表情\05.spr"),
        (":B", "Bẽn lẽn", r"\Spr\Ui3\表情\06.spr"),
        (":@", "Thịnh nộ", r"\Spr\Ui3\表情\07.spr"),
        (":0", "Mỹ nữ", r"\Spr\Ui3\表情\08.spr"),
        (":$", "Giật mình", r"\Spr\Ui3\表情\09.spr"),
        ("@@", "Hôn mê", r"\Spr\Ui3\表情\10.spr"),
        (":H", "lạnh...", r"\Spr\Ui3\表情\11.spr"),
        ("^^", "Mồ hôi", r"\Spr\Ui3\表情\12.spr"),
        (":P", "Nhăn mặt", r"\Spr\Ui3\表情\13.spr"),
        (":M", "U sầu", r"\Spr\Ui3\表情\14.spr"),
        (":S", "im lặng", r"\Spr\Ui3\表情\15.spr"),
        (":T", "Khinh miệt", r"\Spr\Ui3\表情\16.spr"),
        (":Z", "Cân nhắc", r"\Spr\Ui3\表情\17.spr"),
        (":F", "Hăm dọa", r"\Spr\Ui3\表情\18.spr"),
        (":<", "Phiền muộn", r"\Spr\Ui3\表情\19.spr"),
        (r":\", "bị bạn đánh bại", r"\Spr\Ui3\表情\20.spr"),
        (":E", "Cười xấu xí", r"\Spr\Ui3\表情\21.spr"),
        (":!", "Bảo mật", r"\Spr\Ui3\表情\22.spr"),
        (":I", "nghe tôi nói", r"\Spr\Ui3\表情\23.spr"),
        ("^m^", "hey hey", r"\Spr\Ui3\表情\24.spr"),
        ("^0^", "Thân mật 1", r"\Spr\Ui3\表情\25.spr"),
        ("^o^", "Thân mật 2", r"\Spr\Ui3\表情\26.spr"),
        (":U", "Nước miếng", r"\Spr\Ui3\表情\27.spr"),
        (":-", "Ngủ", r"\Spr\Ui3\表情\28.spr"),
        (":K", "Rất", r"\Spr\Ui3\表情\29.spr"),
        (":W", "Bị đánh", r"\Spr\Ui3\表情\30.spr"),
        ("(bl)", "Trái dứa", r"\Spr\Ui3\表情\31.spr"),
        ("(bz)", "Túi", r"\Spr\Ui3\表情\32.spr"),
        ("(hz)", "Lạnh~", r"\Spr\Ui3\表情\33.spr"),
        ("(kl)", "Sọ người", r"\Spr\Ui3\表情\34.spr"),
        ("(pg)", "Trái táo", r"\Spr\Ui3\表情\35.spr"),
        ("(tl)", "Mặt trời", r"\Spr\Ui3\表情\36.spr"),
        ("(sl)", "Thắng lợi", r"\Spr\Ui3\表情\37.spr"),
        ("(xg)", "Trái dưa", r"\Spr\Ui3\表情\38.spr"),
        ("(xj)", "Trái chuối", r"\Spr\Ui3\表情\39.spr"),
        ("(db)", "Một đống túi", r"\Spr\Ui3\表情\40.spr"),
        ("(yt)", "Anh đào", r"\Spr\Ui3\表情\41.spr"),
        ("(yl)", "ánh trăng", r"\Spr\Ui3\表情\42.spr"),
        ("(zt)", "Đầu heo", r"\Spr\Ui3\表情\43.spr"),
        ("(xy)", "Mưa rơi", r"\Spr\Ui3\表情\44.spr"),
        ("(wh)", "Hỏi", r"\Spr\Ui3\表情\45.spr"),
        ("(sd)", "thiểm điện", r"\Spr\Ui3\表情\46.spr"),
        ("(gt)", "Kêu lên", r"\Spr\Ui3\表情\47.spr"),
        ("(qt)", "Nắm đấm", r"\Spr\Ui3\表情\48.spr"),
        ("(dm)", "Ngón cái", r"\Spr\Ui3\表情\49.spr"),
        ("(hx)", "Hồng tâm", r"\Spr\Ui3\表情\55.spr"),
        ("(gw1)", "Cống hoàn 1", r"\Spr\Ui3\表情\50.spr"),
        ("(gw2)", "Cống hoàn 2", r"\Spr\Ui3\表情\51.spr"),
        ("(gw3)", "Cống hoàn 3", r"\Spr\Ui3\表情\52.spr"),
        ("(gw4)", "Cống hoàn 4", r"\Spr\Ui3\表情\53.spr"),
        ("(gw5)", "Cống hoàn 5", r"\Spr\Ui3\表情\54.spr"),
        ("(jt)", "Tĩnh rượu", r"\Spr\Ui3\表情\56.spr"),
        ("(xm)", "Ngón tay nhỏ", r"\Spr\Ui3\表情\57.spr"),
        ("(xh)", "Hoa tươi", r"\Spr\Ui3\表情\58.spr"),
    ];
    TABLE
        .into_iter()
        .map(|(code, tip, spr)| EmoteDef {
            code: code.into(),
            tip: tip.into(),
            spr: spr.into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_emote_shortcuts_in_body_without_touching_prefix_or_colour_tags() {
        let cat = ChatEmoteCatalog::default();
        assert_eq!(cat.len(), SHXT_EMOTE_COUNT);
        let smile = cat.find_code(":)").unwrap();
        let laugh = cat.find_code(":D").unwrap();
        let cozy = cat.find_code("^o^").unwrap();
        let flower = cat.find_code("(xh)").unwrap();

        let lines = cat.wrap_player_message(
            "[Tổ đội] A:): ",
            "<color=red>Chào :) bạn :D ^o^ (xh)",
            80,
        );
        assert_eq!(lines.len(), 1);
        assert_eq!(
            lines[0].segments,
            vec![
                ChatSegment::Text("[Tổ đội] A:): <color=red>Chào ".into()),
                ChatSegment::Emote(smile),
                ChatSegment::Text(" bạn ".into()),
                ChatSegment::Emote(laugh),
                ChatSegment::Text(" ".into()),
                ChatSegment::Emote(cozy),
                ChatSegment::Text(" ".into()),
                ChatSegment::Emote(flower),
            ]
        );
    }

    #[test]
    fn wrapping_accounts_for_emote_column_width() {
        let cat = ChatEmoteCatalog::default();
        // 8 chars + 3-col emote = 11 > 10 => wraps onto next line.
        let lines = cat.wrap_player_message("A: ", "12345 :)", 10);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text(), "A: 12345");
        assert_eq!(lines[1].emote_indices(), vec![cat.find_code(":)").unwrap()]);
    }

    #[test]
    fn parses_set_phrase_from_autoexec_lua_and_keeps_vietnamese_over_chinese() {
        let mut out = default_quick_phrases();
        parse_set_phrases(
            "-- SetPhrase(0, \"commented\")\n\
             SetPhrase(0, \"你在哪里？:S\")\n\
             SetPhrase(2, \"Xin chào!:)\")\n\
             SetPhrase(9, [[Tạm biệt :D]])\n\
             SetPhrase(10, \"out of bounds\")\n",
            &mut out,
        );
        // Unlocalized Chinese `autoexec.lua` must not overwrite Vietnamese defaults.
        assert_eq!(out[0], DEFAULT_QUICK_PHRASES[0]);
        assert_eq!(out[2], "Xin chào!:)");
        assert_eq!(out[9], "Tạm biệt :D");
        assert_eq!(out[1], DEFAULT_QUICK_PHRASES[1]);
    }

    #[test]
    fn face_picker_config_handles_both_shxt_2006_and_vng_ini_layouts() {
        // SHXT 2006 original: `ColumnCount=5`, `BigColumnCount=5`, `BtnMore Left=105`, `BtnLess Left=235`.
        let shxt_ini = "\
[Main]
Width=130
Height=156
ColumnCount=5
BigColumnCount=5
Row=6
BtnWidth=26
BtnHeight=26
[BtnMore]
Left=105
Image=\\Spr\\Ui3\\主界面\\表情符号扩展.spr
[BtnLess]
Left=235
Image=\\Spr\\Ui3\\主界面\\表情符号扩展2.spr
";
        let shxt = FacePickerConfig::from_ini_text(shxt_ini);
        assert_eq!((shxt.cols_small, shxt.cols_large, shxt.rows), (5, 10, 6));
        assert!(shxt.more_img.ends_with("表情符号扩展.spr"));
        assert!(shxt.less_img.ends_with("表情符号扩展2.spr"));

        // Localized VNG variant: `ColumnCount=10`, `BigColumnCount=5`, `Width=130`.
        let vng_ini = "\
[Main]
Width=130
Height=156
ColumnCount=10
BigColumnCount=5
Row=6
BtnWidth=26
BtnHeight=26
[BtnMore]
Left=235
Image=\\Spr\\Ui3\\主界面\\表情符号扩展3.spr
[BtnLess]
Left=209
Image=\\Spr\\Ui3\\主界面\\表情符号扩展4.spr
";
        let vng = FacePickerConfig::from_ini_text(vng_ini);
        assert_eq!((vng.cols_small, vng.cols_large, vng.rows), (5, 10, 6));
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn loads_exact_58_shxt_emotes_and_10_phrases_from_client_data() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        let files = Files::scan_with_pak(&root, None);
        let cat = ChatEmoteCatalog::load(&files);
        assert_eq!(cat.len(), SHXT_EMOTE_COUNT);
        assert_eq!(cat.find_code(":)"), Some(0));
        assert_eq!(cat.find_code(":D"), Some(1));
        assert_eq!(cat.find_code("(xh)"), Some(57));
        // Post-SHXT emotes (Face59+) must not be included.
        assert_eq!(cat.find_code("(!hx)"), None);
        assert_eq!(cat.find_code("(hod)"), None);
        // Every SHXT emote sprite must exist in data/client.
        for e in &cat.entries {
            let spr = files.spr(&e.spr).unwrap_or_else(|| panic!("missing sprite {}", e.spr));
            assert!(!spr.frames.is_empty(), "empty sprite {}", e.spr);
        }
        // Picker layout matches 表情符号选择窗口.ini (both SHXT 2006 and VNG variants).
        let picker = FacePickerConfig::load(&files);
        assert_eq!((picker.cols_small, picker.cols_large, picker.rows), (5, 10, 6));
        assert_eq!((picker.btn_w, picker.btn_h), (26.0, 26.0));
        assert!(files.spr(&picker.more_img).is_some(), "missing {}", picker.more_img);
        assert!(files.spr(&picker.less_img).is_some(), "missing {}", picker.less_img);
        // Quick phrases must stay Vietnamese even when data/client ships Chinese autoexec.lua.
        let phrases = load_quick_phrases(&files);
        for (i, p) in phrases.iter().enumerate() {
            assert!(!p.is_empty(), "phrase {i} is empty");
            assert!(!contains_cjk(p), "phrase {i} contains CJK: {p}");
        }
        assert!(phrases[0].contains(":S"), "{}", phrases[0]);
        assert!(phrases[5].contains("^o^"), "{}", phrases[5]);
    }
}
