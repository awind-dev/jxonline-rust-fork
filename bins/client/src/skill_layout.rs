//! Skill window ("Kỹ năng võ công") from the VLOFFLINE `UiSkillsSheet.ini`, `UiSkillsLive.ini`
//! (the page of the fight skills, in spite of its name) and `UiSkillsFightSub.ini`, and the skill
//! list over a skill slot (`UiSkillTree.ini`), as pure data and functions. Values are in original
//! pixels (800x600 UI) from the corner of the window; the windows scale them by `bag_layout::SCALE`.

use crate::bag_layout::BtnSpec;
use crate::store_box_layout::Rect4;

/// `[Main]` of the sheet: the frame, the title and "Kỹ năng sống", which is only a picture.
/// Art in `vltk_vi` has the name of other art in the original folder.
pub const PANEL_IMG: &str = r"\Spr\Ui3\vltk_vi\skills_panel.spr";
pub const PANEL_W: f32 = 205.0;
pub const PANEL_H: f32 = 376.0;

/// `[Main]` of the fight page: the art has the cells and the label of the points drawn in.
pub const PAGE_IMG: &str = r"\Spr\Ui3\vltk_vi\skills_fight_opaque.spr";
pub const PAGE_RECT: Rect4 = (7.0, 57.0, 191.0, 278.0);

/// `[RemainPoint]`: `Font=12`, centred.
pub const POINTS_RECT: Rect4 = (PAGE_RECT.0 + 153.0, PAGE_RECT.1 + 262.0, 36.0, 12.0);
pub const POINTS_RGB: (u8, u8, u8) = (255, 253, 122);
pub const POINTS_BORDER_RGB: (u8, u8, u8) = (255, 0, 0);

/// `[Skill_0]`..`[Skill_24]`.
pub const ICON: f32 = 36.0;
pub const CELLS: usize = 25;
const COLS: usize = 5;
const CELL_TOP: f32 = 3.0;
const PITCH_X: f32 = 39.0;
const PITCH_Y: f32 = 51.0;
pub const PAGES: u8 = 2;

/// `[SkillText]` and `[RemainPoint]`.
pub const TEXT_FONT: f32 = 12.0;
pub const LEVEL_RGB: (u8, u8, u8) = (218, 255, 165);
pub const LEVEL_BORDER_RGB: (u8, u8, u8) = (23, 68, 0);

/// `[SkillAdd]`: a filled box with a "+". The colours are the plain, the hover and the press one.
pub const PLUS: f32 = 11.0;
pub const PLUS_RGB: (u8, u8, u8) = (232, 244, 214);
pub const PLUS_OVER_RGB: (u8, u8, u8) = (255, 255, 210);
pub const PLUS_SEL_RGB: (u8, u8, u8) = (200, 236, 170);
pub const PLUS_BORDER_RGB: (u8, u8, u8) = (28, 56, 24);
pub const PLUS_BG_RGB: (u8, u8, u8) = (88, 140, 78);

/// `[Main]` of `UiSkillTree.ini`: the name of the key is red, in font 16.
pub const KEY_FONT: f32 = 16.0;
pub const KEY_RGB: (u8, u8, u8) = (255, 0, 0);
pub const PICKER_COLS: usize = 8;
/// Right edge of `[ImediaLeftSkill]` and `[ImediaRightSkill]` of `UiPlayerBar.ini`, in the 800 px
/// frame of the bottom bar, which is not scaled.
pub const SLOT_RIGHT: [f32; 2] = [408.0, 445.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillBtn {
    /// "Chiêu thức": the only tab, so it is always down.
    Fight,
    Page(u8),
    Close,
}

impl SkillBtn {
    pub const ALL: [SkillBtn; 4] = [SkillBtn::Fight, SkillBtn::Page(0), SkillBtn::Page(1), SkillBtn::Close];

    /// The ini section. Its size is the part that takes the mouse; the sprite has its own size.
    pub fn spec(self) -> BtnSpec {
        let b = |path, (left, top, w, h): Rect4, up, down, over| BtnSpec { path, left, top, w, h, up, down, over, disable: None };
        let (page_l, page_t, ..) = PAGE_RECT;
        match self {
            SkillBtn::Fight => b(r"\Spr\Ui3\vltk_vi\skills_tab_fight.spr", (7.0, 42.0, 95.0, 14.0), 1, 0, None),
            SkillBtn::Page(0) => b(r"\Spr\Ui3\vltk_vi\skills_page_1.spr", (page_l, page_t + 258.0, 36.0, 20.0), 1, 0, None),
            SkillBtn::Page(_) => b(r"\Spr\Ui3\vltk_vi\skills_page_2.spr", (page_l + 37.0, page_t + 258.0, 31.0, 16.0), 1, 0, None),
            SkillBtn::Close => b(r"\spr\Ui3\技能\技能－关闭.spr", (53.0, 342.0, 97.0, 29.0), 0, 1, Some(2)),
        }
    }
}

/// The icon of cell `i` of a page.
pub fn cell_rect(i: usize) -> Rect4 {
    let (col, row) = ((i % COLS) as f32, (i / COLS) as f32);
    (PAGE_RECT.0 + col * PITCH_X, PAGE_RECT.1 + CELL_TOP + row * PITCH_Y, ICON, ICON)
}

/// The level under the icon (`[SkillText]`, `Offset=0,36`), centred on the icon.
pub fn level_rect(i: usize) -> Rect4 {
    let (l, t, w, h) = cell_rect(i);
    (l, t + h, w, TEXT_FONT)
}

/// The "+" beside the level. `Game.exe` places it.
pub fn plus_rect(i: usize) -> Rect4 {
    let (l, t, w, h) = cell_rect(i);
    (l + w - 10.0, t + h + 2.0, PLUS, PLUS)
}

/// The skills on a page.
pub fn page_skills<T>(skills: &[T], page: u8) -> &[T] {
    skills.chunks(CELLS).nth(page as usize).unwrap_or_default()
}

/// Column from the right and row from the top of icon `i` of the skill list (`KUiSkillTree`).
pub fn picker_cell(i: usize) -> (usize, usize) {
    (i % PICKER_COLS, i / PICKER_COLS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Files;
    use crate::ui::Ini;

    fn client_files() -> Option<Files> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        root.is_dir().then(|| Files::scan(&root))
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_is_the_one_of_the_ini_files() {
        use crate::inv_ui::rgb;
        let Some(files) = client_files() else { return };
        let [sheet, page, sub, tree] =
            ["UiSkillsSheet", "UiSkillsLive", "UiSkillsFightSub", "UiSkillTree"].map(|n| Ini::load(&files, n));
        let rect = |ini: &Ini, s: &str| {
            let r = ini.rect(s);
            (r.x, r.y, r.w, r.h)
        };
        let on_page = |(l, t, w, h): Rect4| (l - PAGE_RECT.0, t - PAGE_RECT.1, w, h);
        let main = sheet.rect("Main");
        assert_eq!((main.w, main.h), (PANEL_W, PANEL_H));
        assert_eq!(rect(&page, "Main"), PAGE_RECT);
        assert_eq!(rect(&page, "RemainPoint"), on_page(POINTS_RECT));
        for i in 0..CELLS {
            assert_eq!(rect(&sub, &format!("Skill_{i}")), on_page(cell_rect(i)), "cell {i}");
        }
        assert!(sub.find(&format!("Skill_{CELLS}")).is_none());
        let add = sub.rect("SkillAdd");
        assert_eq!((add.w, add.h), (PLUS, PLUS));
        assert_eq!(sub.find("SkillText").and_then(|s| s.str("Offset")), Some("0,36"));

        for (btn, ini, section) in [
            (SkillBtn::Fight, &sheet, "FightBtn"),
            (SkillBtn::Close, &sheet, "CloseBtn"),
            (SkillBtn::Page(0), &page, "SubPageBtn_0"),
            (SkillBtn::Page(1), &page, "SubPageBtn_1"),
        ] {
            let s = btn.spec();
            let at = (s.left, s.top, s.w, s.h);
            let at = if matches!(btn, SkillBtn::Page(_)) { on_page(at) } else { at };
            assert_eq!(at, rect(ini, section), "{section}");
            assert_eq!((s.up as f32, s.down as f32), (ini.num(section, "Up"), ini.num(section, "Down")), "{section}");
            assert_eq!(s.over.unwrap_or(0) as f32, ini.num(section, "Over"), "{section}");
        }

        for (ini, section, key, want) in [
            (&page, "RemainPoint", "Color", POINTS_RGB),
            (&page, "RemainPoint", "BorderColor", POINTS_BORDER_RGB),
            (&sub, "SkillText", "Color", LEVEL_RGB),
            (&sub, "SkillText", "BorderColor", LEVEL_BORDER_RGB),
            (&sub, "SkillAdd", "Color", PLUS_RGB),
            (&sub, "SkillAdd", "OverColor", PLUS_OVER_RGB),
            (&sub, "SkillAdd", "SelColor", PLUS_SEL_RGB),
            (&sub, "SkillAdd", "BorderColor", PLUS_BORDER_RGB),
            (&sub, "SkillAdd", "BgColor", PLUS_BG_RGB),
            (&tree, "Main", "KeyColor", KEY_RGB),
        ] {
            assert_eq!(ini.color(section, key), rgb(want), "{section} {key}");
        }
        let fonts = [page.num("RemainPoint", "Font"), sub.num("SkillText", "Font"), sub.num("SkillAdd", "Font")];
        assert_eq!(fonts, [TEXT_FONT; 3]);
        let bar = Ini::load(&files, "UiPlayerBar");
        let slots = ["ImediaLeftSkill", "ImediaRightSkill"].map(|s| bar.rect(s));
        assert_eq!(slots.map(|r| r.x + r.w), SLOT_RIGHT);
        assert_eq!((tree.num("Main", "KeyFont"), tree.num("Main", "BtnSize")), (KEY_FONT, ICON));
    }

    /// The art is loose files in `data/client`, so the window needs no `JX_PAK_ROOT`.
    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_art_is_in_the_client_data() {
        let Some(files) = client_files() else { return };
        let art = |path: &str| {
            let spr = files.spr(path).unwrap_or_else(|| panic!("{path} is missing"));
            (spr.width, spr.height, spr.frames.len())
        };
        assert_eq!(art(PANEL_IMG), (205, 376, 1));
        assert_eq!(art(PAGE_IMG), (191, 278, 1));
        assert_eq!(SkillBtn::ALL.map(|b| art(b.spec().path)), [(95, 14, 2), (36, 20, 2), (37, 20, 2), (97, 29, 3)]);
    }

    #[test]
    fn a_page_has_25_skills_and_the_rest_is_on_the_next_one() {
        let skills: Vec<usize> = (1..=50).collect();
        assert_eq!(page_skills(&skills, 0).last(), Some(&25));
        assert_eq!(page_skills(&skills, 1).first(), Some(&26));
        assert_eq!(page_skills(&skills, 1).last(), Some(&50));
        assert!(page_skills(&skills[..25], 1).is_empty());
    }

    #[test]
    fn the_skill_list_has_8_icons_in_a_row() {
        assert_eq!([0, 7, 8, 16].map(picker_cell), [(0, 0), (7, 0), (0, 1), (0, 2)]);
    }
}
