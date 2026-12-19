//! The original `.fnt` bitmap fonts and the UI text that draws with them.
//!
//! Format (`KFontData`): `ASF\0`, data size, glyph count, width, height, an
//! offset table, then run-length glyphs. A run byte is `level << 5 | length`.
//! Glyphs are indexed by TCVN3 byte. Level 7 is the letter body, any other
//! non-zero level is its outline, and each takes its own colour.

use bevy::image::ImageSampler;
use bevy::prelude::*;

use crate::files::{rgba_image, Files};
use crate::CjkFont;

const HEADER: usize = 16;
const BODY: u8 = 7;

pub struct AsfFont {
    pub width: usize,
    pub height: usize,
    /// One level per pixel, `None` for a blank slot.
    glyphs: Vec<Option<Vec<u8>>>,
}

impl AsfFont {
    pub fn parse(d: &[u8]) -> Result<Self, String> {
        if d.get(..4) != Some(b"ASF\0") {
            return Err("not an ASF font".into());
        }
        let u32_at = |p: usize| {
            d.get(p..p + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("truncated font")
        };
        let u16_at =
            |p: usize| d.get(p..p + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or("truncated font");
        let (size, count) = (u32_at(4)?, u32_at(8)?);
        let (width, height) = (u16_at(12)?, u16_at(14)?);
        if width == 0 || height == 0 || width > 64 || height > 64 {
            return Err(format!("bad glyph size {width}x{height}"));
        }
        let base = count.checked_mul(4).and_then(|n| n.checked_add(HEADER)).ok_or("bad glyph count")?;
        let data = base.checked_add(size).and_then(|end| d.get(base..end)).ok_or("truncated font")?;
        let mut glyphs = Vec::new();
        for i in 0..count.min(256) {
            let offset = u32_at(HEADER + i * 4)?;
            if offset == 0 {
                glyphs.push(None);
                continue;
            }
            let mut px = Vec::with_capacity(width * height);
            let mut p = offset;
            while px.len() < width * height {
                let b = *data.get(p).ok_or("truncated glyph")?;
                if b & 31 == 0 {
                    return Err("empty glyph run".into());
                }
                px.extend(std::iter::repeat_n(b >> 5, (b & 31) as usize));
                p += 1;
            }
            px.truncate(width * height);
            glyphs.push(Some(px));
        }
        Ok(Self { width, height, glyphs })
    }

    fn glyph(&self, byte: u8) -> Option<&[u8]> {
        self.glyphs.get(byte as usize)?.as_deref()
    }

    /// Pen position after `n` characters: the halves of the cell width alternate,
    /// as in `KFont2::OutputText`.
    pub fn advance(&self, n: usize) -> usize {
        n * self.width / 2
    }

    /// Draw one line. The canvas is one cell wider than the text so the last
    /// outline is not cut.
    fn render(&self, bytes: &[u8], color_of: impl Fn(usize) -> ([u8; 4], [u8; 4])) -> Image {
        let w = self.advance(bytes.len()) + self.width;
        let mut rgba = vec![0u8; w * self.height * 4];
        // Outlines first: a neighbour's outline must not cover a letter body.
        for body_pass in [false, true] {
            for (n, &b) in bytes.iter().enumerate() {
                let Some(px) = self.glyph(b) else { continue };
                let (body, border) = color_of(n);
                let color = if body_pass { body } else { border };
                let x0 = self.advance(n);
                for (i, &level) in px.iter().enumerate() {
                    if level != 0 && (level == BODY) == body_pass {
                        let o = (i / self.width * w + x0 + i % self.width) * 4;
                        rgba[o..o + 4].copy_from_slice(&color);
                    }
                }
            }
        }
        let mut img = rgba_image(w as u32, self.height as u32, rgba);
        img.sampler = ImageSampler::nearest();
        img
    }
}

/// TCVN3 byte of every Vietnamese letter the code page has. It has no capital
/// letters with a tone mark.
#[rustfmt::skip]
const TCVN3: &[(char, u8)] = &[
    ('Ă', 0xA1), ('Â', 0xA2), ('Ê', 0xA3), ('Ô', 0xA4), ('Ơ', 0xA5), ('Ư', 0xA6), ('Đ', 0xA7),
    ('ă', 0xA8), ('â', 0xA9), ('ê', 0xAA), ('ô', 0xAB), ('ơ', 0xAC), ('ư', 0xAD), ('đ', 0xAE),
    ('à', 0xB5), ('ả', 0xB6), ('ã', 0xB7), ('á', 0xB8), ('ạ', 0xB9),
    ('ằ', 0xBB), ('ẳ', 0xBC), ('ẵ', 0xBD), ('ắ', 0xBE), ('ặ', 0xC6),
    ('ầ', 0xC7), ('ẩ', 0xC8), ('ẫ', 0xC9), ('ấ', 0xCA), ('ậ', 0xCB),
    ('è', 0xCC), ('ẻ', 0xCE), ('ẽ', 0xCF), ('é', 0xD0), ('ẹ', 0xD1),
    ('ề', 0xD2), ('ể', 0xD3), ('ễ', 0xD4), ('ế', 0xD5), ('ệ', 0xD6),
    ('ì', 0xD7), ('ỉ', 0xD8), ('ĩ', 0xDC), ('í', 0xDD), ('ị', 0xDE),
    ('ò', 0xDF), ('ỏ', 0xE1), ('õ', 0xE2), ('ó', 0xE3), ('ọ', 0xE4),
    ('ồ', 0xE5), ('ổ', 0xE6), ('ỗ', 0xE7), ('ố', 0xE8), ('ộ', 0xE9),
    ('ờ', 0xEA), ('ở', 0xEB), ('ỡ', 0xEC), ('ớ', 0xED), ('ợ', 0xEE),
    ('ù', 0xEF), ('ủ', 0xF1), ('ũ', 0xF2), ('ú', 0xF3), ('ụ', 0xF4),
    ('ừ', 0xF5), ('ử', 0xF6), ('ữ', 0xF7), ('ứ', 0xF8), ('ự', 0xF9),
    ('ỳ', 0xFA), ('ỷ', 0xFB), ('ỹ', 0xFC), ('ý', 0xFD), ('ỵ', 0xFE),
];

/// Join a letter and a combining mark into the single code point, if it exists.
fn compose(base: char, mark: char) -> Option<char> {
    const PLAIN: [char; 12] = ['a', 'ă', 'â', 'e', 'ê', 'i', 'o', 'ô', 'ơ', 'u', 'ư', 'y'];
    let toned = match mark {
        '\u{300}' => "àằầèềìòồờùừỳ",
        '\u{309}' => "ảẳẩẻểỉỏổởủửỷ",
        '\u{303}' => "ãẵẫẽễĩõỗỡũữỹ",
        '\u{301}' => "áắấéếíóốớúứý",
        '\u{323}' => "ạặậẹệịọộợụựỵ",
        '\u{302}' => return "aâeêoôAÂEÊOÔ".chars().collect::<Vec<_>>().chunks(2).find(|p| p[0] == base).map(|p| p[1]),
        '\u{306}' => return [('a', 'ă'), ('A', 'Ă')].iter().find(|p| p.0 == base).map(|p| p.1),
        '\u{31b}' => return "oơuưOƠUƯ".chars().collect::<Vec<_>>().chunks(2).find(|p| p[0] == base).map(|p| p[1]),
        _ => return None,
    };
    // A dot below typed before the circumflex or breve: ạ + ^ = ậ.
    PLAIN.iter().position(|&c| c == base).and_then(|i| toned.chars().nth(i))
}

/// `None` when a character has no glyph, such as `Ậ` or a Chinese character.
pub fn to_tcvn3(text: &str) -> Option<Vec<u8>> {
    let mut chars: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        match chars.last().and_then(|&prev| compose(prev, c)) {
            Some(joined) => *chars.last_mut()? = joined,
            None => chars.push(c),
        }
    }
    chars
        .into_iter()
        .map(|c| match c {
            ' '..='~' => Some(c as u8),
            '\u{a0}' => Some(b' '),
            _ => TCVN3.iter().find(|(ch, _)| *ch == c).map(|(_, b)| *b),
        })
        .collect()
}

/// Fonts by the size the ini files ask for (`UiPubLicSetting.ini` `[FontList]`).
#[derive(Resource, Default)]
pub struct FontSet(Vec<(u32, AsfFont)>);

impl FontSet {
    pub fn load(files: &Files) -> Self {
        let Some(text) = files.text(r"\Ui\ui3\UiPubLicSetting.ini") else {
            warn!("missing UiPubLicSetting.ini; UI text falls back to Noto");
            return Self::default();
        };
        let sections = crate::ui::parse_ini(&text);
        let Some(list) = sections.iter().find(|s| s.name.eq_ignore_ascii_case("FontList")) else {
            return Self::default();
        };
        let mut fonts = Vec::new();
        for i in 0..list.num("Count").unwrap_or(0.0) as usize {
            let (Some(size), Some(path)) = (list.num(&i.to_string()), list.str(&format!("{i}_File"))) else {
                continue;
            };
            // Size 10 is a Chinese font no exported screen uses.
            let Some(bytes) = files.read(path) else { continue };
            match AsfFont::parse(&bytes) {
                Ok(font) => fonts.push((size as u32, font)),
                Err(e) => warn!("bad font {path}: {e}"),
            }
        }
        Self(fonts)
    }

    pub fn get(&self, size: u32) -> Option<&AsfFont> {
        self.0.iter().min_by_key(|(s, _)| s.abs_diff(size)).map(|(_, f)| f)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl Align {
    /// `HAlign=` in the ini files.
    pub fn from_ini(v: f32) -> Self {
        match v as i32 {
            1 => Align::Center,
            2 => Align::Right,
            _ => Align::Left,
        }
    }
}

/// One line of UI text. The owner sizes the `Node`; the line is aligned in it.
#[derive(Component, Clone, PartialEq, Debug)]
#[require(Node, BitmapTextChild)]
pub struct BitmapText {
    pub text: String,
    pub size: u32,
    pub color: Color,
    pub border: Color,
    pub align: Align,
    /// One character drawn in its own body and outline colours.
    pub highlight: Option<(usize, Color, Color)>,
}

impl Default for BitmapText {
    fn default() -> Self {
        Self {
            text: String::new(),
            size: 12,
            color: Color::WHITE,
            border: Color::BLACK,
            align: Align::Left,
            highlight: None,
        }
    }
}

/// The child that shows the line, and whether it is the bitmap form.
#[derive(Component, Default)]
pub struct BitmapTextChild(Option<(Entity, Option<Handle<Image>>)>);

pub fn sync_bitmap_texts(
    mut commands: Commands,
    fonts: Res<FontSet>,
    noto: Res<CjkFont>,
    mut images: ResMut<Assets<Image>>,
    mut q: Query<(Entity, &BitmapText, &mut BitmapTextChild, &mut Node), Changed<BitmapText>>,
) {
    let rgba = |c: Color| c.to_srgba().to_u8_array();
    for (entity, t, mut child, mut node) in &mut q {
        let justify = match t.align {
            Align::Left => JustifyContent::FlexStart,
            Align::Center => JustifyContent::Center,
            Align::Right => JustifyContent::FlexEnd,
        };
        if node.justify_content != justify {
            node.justify_content = justify;
        }
        let Some((bytes, font)) = to_tcvn3(&t.text).zip(fonts.get(t.size)) else {
            // Mixing two fonts in one line reads badly, so the whole line switches.
            if let Some((old, _)) = child.0.take() {
                commands.entity(old).despawn();
            }
            let label = commands
                .spawn((
                    Text::new(t.text.clone()),
                    TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                    TextFont { font: noto.0.clone().into(), font_size: FontSize::Px(t.size as f32), ..default() },
                    TextColor(t.color),
                    Node { flex_shrink: 0.0, ..default() },
                    ChildOf(entity),
                ))
                .id();
            child.0 = Some((label, None));
            continue;
        };
        let image = font.render(&bytes, |n| match t.highlight {
            Some((at, body, border)) if at == n => (rgba(body), rgba(border)),
            _ => (rgba(t.color), rgba(t.border)),
        });
        let line = Node {
            width: Val::Px(image.width() as f32),
            height: Val::Px(image.height() as f32),
            // The spare cell on the right must not shift centred or right-aligned text.
            margin: UiRect::right(Val::Px(-(font.width as f32))),
            flex_shrink: 0.0,
            ..default()
        };
        if let Some((shown, Some(handle))) = &child.0 {
            // Reusing the asset keeps one image per label however often it changes.
            if images.insert(handle.id(), image).is_ok() {
                commands.entity(*shown).insert(line);
                continue;
            }
        } else {
            let handle = images.add(image);
            if let Some((old, _)) = child.0.take() {
                commands.entity(old).despawn();
            }
            let shown = commands.spawn((ImageNode::new(handle.clone()), line, ChildOf(entity))).id();
            child.0 = Some((shown, Some(handle)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const FILES: [&str; 5] =
        ["gbk_fs12.fnt", "gbk_fs14.fnt", "gbk_fs16.fnt", "vt_readable17.fnt", "vt_readable18.fnt"];

    fn bytes(name: &str) -> Vec<u8> {
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client/Font").join(name)).unwrap()
    }

    fn client_files() -> Files {
        Files::scan_with_pak(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client"), None)
    }

    #[test]
    fn every_font_has_a_glyph_for_every_tcvn3_letter() {
        for name in FILES {
            let font = AsfFont::parse(&bytes(name)).unwrap();
            for b in (b'!'..=b'~').chain(TCVN3.iter().map(|t| t.1)) {
                let px = font.glyph(b).unwrap_or_else(|| panic!("{name}: no glyph {b:#x}"));
                assert!(px.contains(&BODY), "{name}: blank glyph {b:#x}");
            }
        }
    }

    #[test]
    fn truncated_fonts_are_errors() {
        let full = bytes("gbk_fs12.fnt");
        for n in [0, 3, 10, 15, 100, 2063, full.len() - 1] {
            assert!(AsfFont::parse(&full[..n]).is_err(), "{n} bytes parsed");
        }
        let mut huge = full.clone();
        huge[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(AsfFont::parse(&huge).is_err());
    }

    #[test]
    fn vietnamese_encodes_and_the_rest_falls_back() {
        assert_eq!(to_tcvn3("Đá ự"), Some(vec![0xA7, 0xB8, b' ', 0xF9]));
        // "ế" as e + circumflex + acute.
        assert_eq!(to_tcvn3("e\u{302}\u{301}"), Some(vec![0xD5]));
        assert_eq!(to_tcvn3("ĐẤU"), None);
        assert_eq!(to_tcvn3("金"), None);
    }

    #[test]
    fn rendered_text_has_body_and_outline_colours() {
        let font = AsfFont::parse(&bytes("gbk_fs14.fnt")).unwrap();
        let line = to_tcvn3("Trang bị Hoàng Kim").unwrap();
        let img = font.render(&line, |_| ([255, 0, 0, 255], [0, 0, 255, 255]));
        assert_eq!(img.width() as usize, 18 * 7 + 14);
        let px: Vec<&[u8]> = img.data.as_ref().unwrap().chunks(4).collect();
        assert!(px.contains(&&[255u8, 0, 0, 255][..]));
        assert!(px.contains(&&[0u8, 0, 255, 255][..]));
    }

    #[test]
    fn font_list_maps_sizes_to_files() {
        let fonts = FontSet::load(&client_files());
        for (size, width) in [(12, 12), (13, 12), (14, 14), (16, 16), (17, 17), (18, 18)] {
            assert_eq!(fonts.get(size).unwrap().width, width);
        }
    }

    #[test]
    fn changing_a_label_does_not_leak_images() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .insert_resource(FontSet::load(&client_files()))
            .insert_resource(CjkFont(Handle::default()))
            .add_systems(Update, sync_bitmap_texts);
        let label = app.world_mut().spawn(BitmapText { text: "0".into(), ..default() }).id();
        for n in 0..1000 {
            app.world_mut().get_mut::<BitmapText>(label).unwrap().text = format!("Sinh lực {n}");
            app.update();
        }
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 1);
        assert_eq!(app.world().get::<Children>(label).unwrap().len(), 1);
        // A line the font cannot draw switches to Noto and frees the bitmap.
        app.world_mut().get_mut::<BitmapText>(label).unwrap().text = "金".into();
        app.update();
        app.update();
        let child = app.world().get::<Children>(label).unwrap()[0];
        assert!(app.world().get::<Text>(child).is_some());
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 0);
    }
}
