//! Bag window ("Hành Trang") layout from the VLOFFLINE `Ui/Ui3/UiItem.ini`, as pure data and
//! functions. Values are in original pixels (800x600 UI); the window scales them by `SCALE`.
//! Spec: `docs/spec/vlo-bag-status-window-spec.md` (R2, R2a, R3, R4).

/// Original pixels (800x600 UI) scaled like the party panel and the Esc menu.
pub const SCALE: f32 = 1.24;

/// `[Main]`: the background art. It has the grid, the money bars and the stall slots drawn
/// in, but no buttons and no tabs.
pub const BAG_IMG: &str = r"\spr\ui3\道具\daojumianban.spr";
pub const MAIN_W: f32 = 214.0;
pub const MAIN_H: f32 = 474.0;

/// `[TitleIcon]`: "HÀNH TRANG" over the top ornament (checked on a VLOFFLINE screenshot).
pub const TITLE_IMG: &str = r"\Spr\Ui3\道具\name.spr";
pub const TITLE_LEFT: f32 = 6.0;
pub const TITLE_TOP: f32 = 10.0;

/// `[ItemBox]`: 6x10 units of 28 px (168x280), `UnitBorder=2`.
pub const GRID_LEFT: f32 = 24.0;
pub const GRID_TOP: f32 = 72.0;
pub const GRID_COLS: usize = 6;
pub const GRID_ROWS: usize = 10;
pub const CELL: f32 = 28.0;
pub const GRID_W: f32 = GRID_COLS as f32 * CELL;

/// `[Money]` and `[Gold]` text rects; `[MoneyIcon]` and `[GoldIcon]` places (icons at their own size).
pub const MONEY_RECT: (f32, f32, f32, f32) = (53.0, 353.0, 135.0, 14.0);
pub const GOLD_RECT: (f32, f32, f32, f32) = (53.0, 373.0, 135.0, 14.0);
pub const MONEY_ICON: (&str, f32, f32) = (r"\spr\ui3\道具\yingliangtubiao.spr", 25.0, 350.0);
pub const GOLD_ICON: (&str, f32, f32) = (r"\spr\item\tongqian.spr", 26.0, 367.0);
/// `Color=` of `[Money]` and `[Gold]`, `Font=14`.
pub const MONEY_RGB: (u8, u8, u8) = (255, 217, 78);
pub const GOLD_RGB: (u8, u8, u8) = (255, 107, 107);
pub const MONEY_FONT: f32 = 14.0;

/// `[BagTab]` is 30x22 with no image and no place in the ini (`Game.exe` places it). The
/// VLOFFLINE screenshot shows one row on the old title band (y 32-62), from the grid's left
/// edge to its right edge.
pub const TAB_COUNT: u8 = 5;
pub const TAB_W: f32 = 30.0;
pub const TAB_H: f32 = 22.0;
pub const TAB_TOP: f32 = 36.0;
const TAB_PITCH: f32 = (GRID_W - TAB_W) / (TAB_COUNT as f32 - 1.0);
/// `[BagTab_Text]` colour and `Font=12`; `[Settings]` `BGBorderColor` and `BGSpriteColor`.
pub const TAB_TEXT_RGB: (u8, u8, u8) = (255, 217, 78);
pub const TAB_FONT: f32 = 12.0;
pub const TAB_BORDER_RGB: (u8, u8, u8) = (100, 80, 30);
pub const TAB_SELECTED_BORDER_RGB: (u8, u8, u8) = (243, 194, 70);

/// One ini button section: art, place and frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtnSpec {
    pub path: &'static str,
    pub left: f32,
    pub top: f32,
    pub w: f32,
    pub h: f32,
    pub up: usize,
    pub down: usize,
    pub over: Option<usize>,
    /// `DisableFrame`, if the ini has one.
    pub disable: Option<usize>,
}

/// Sprite frame of an ini button (spec R4). A disabled button shows its `DisableFrame`, or
/// its `Up` frame when the ini has none (the bag sprites), and does not react to the mouse.
pub fn btn_frame(s: &BtnSpec, enabled: bool, hot: bool, pressed: bool) -> usize {
    match (enabled, hot, pressed) {
        (false, _, _) => s.disable.unwrap_or(s.up),
        (true, true, true) => s.down,
        (true, true, false) => s.over.unwrap_or(s.up),
        _ => s.up,
    }
}

/// "Gửi tiền" works only while the chest is open (`KUiItem::OnClickButton`).
pub fn get_money_enabled(box_open: bool) -> bool {
    box_open
}

/// Buttons of `UiItem.ini`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagBtn {
    GetMoney,
    OpenStatus,
    Close,
    MakeAdv,
    MarkPrice,
    MakeStall,
}

impl BagBtn {
    pub const ALL: [BagBtn; 6] =
        [BagBtn::GetMoney, BagBtn::OpenStatus, BagBtn::Close, BagBtn::MakeAdv, BagBtn::MarkPrice, BagBtn::MakeStall];

    /// The ini section. The 3 Vietnamese buttons live in `vltk_vi`, because Chinese art with
    /// the same names exists in `Spr/Ui3/道具/`.
    pub fn spec(self) -> BtnSpec {
        let b = |path, left, top, w, h, over| BtnSpec { path, left, top, w, h, up: 0, down: 1, over, disable: None };
        match self {
            BagBtn::GetMoney => b(r"\Spr\Ui3\vltk_vi\bag_getmoney.spr", 7.0, 414.0, 64.0, 28.0, Some(2)),
            BagBtn::OpenStatus => b(r"\Spr\Ui3\vltk_vi\bag_equip.spr", 70.0, 414.0, 72.0, 28.0, Some(2)),
            BagBtn::Close => b(r"\Spr\Ui3\vltk_vi\bag_close.spr", 142.0, 414.0, 65.0, 28.0, Some(2)),
            BagBtn::MakeAdv => b(r"\spr\Ui3\道具\道具－摆摊广告.spr", 6.0, 390.0, 64.0, 20.0, Some(2)),
            BagBtn::MarkPrice => b(r"\spr\Ui3\道具\道具－摆摊标价.spr", 75.0, 390.0, 64.0, 20.0, Some(2)),
            // `CheckBox=1` with Up and Down only.
            BagBtn::MakeStall => b(r"\spr\Ui3\道具\道具－摆摊开关.spr", 144.0, 390.0, 64.0, 20.0, None),
        }
    }

    /// The client has no stall feature, so the 3 stall buttons stay disabled.
    pub fn enabled(self, box_open: bool) -> bool {
        match self {
            BagBtn::GetMoney => get_money_enabled(box_open),
            BagBtn::OpenStatus | BagBtn::Close => true,
            BagBtn::MakeAdv | BagBtn::MarkPrice | BagBtn::MakeStall => false,
        }
    }
}

/// Rect `(left, top, w, h)` of grid cell `(x, y)`.
pub fn cell_rect(x: usize, y: usize) -> (f32, f32, f32, f32) {
    (GRID_LEFT + x as f32 * CELL, GRID_TOP + y as f32 * CELL, CELL, CELL)
}

/// Rect `(left, top, w, h)` of an item of `w`x`h` cells at cell (`gx`, `gy`), relative to the grid.
pub fn item_rect(gx: usize, gy: usize, w: usize, h: usize) -> (f32, f32, f32, f32) {
    (gx as f32 * CELL, gy as f32 * CELL, w as f32 * CELL, h as f32 * CELL)
}

/// `(fill, border)` of a page tab (spec R3): `BGBorderColor`, or `BGSpriteColor` when selected.
pub fn tab_colors(selected: bool) -> ((u8, u8, u8), (u8, u8, u8)) {
    if selected { ((58, 46, 20), TAB_SELECTED_BORDER_RGB) } else { ((20, 16, 8), TAB_BORDER_RGB) }
}

/// Rect `(left, top, w, h)` of page tab `i` (0 to 4).
pub fn tab_rect(i: u8) -> (f32, f32, f32, f32) {
    (GRID_LEFT + i as f32 * TAB_PITCH, TAB_TOP, TAB_W, TAB_H)
}

/// Tiền text in the VLOFFLINE formats `%d lượng`, `%d vạn lượng`, `%d vạn %d lượng` (spec R2a).
pub fn money_text(n: i64) -> String {
    let (v, r) = (n / 10000, n % 10000);
    match (v, r) {
        (0, _) => format!("{n} lượng"),
        (_, 0) => format!("{v} vạn lượng"),
        _ => format!("{v} vạn {r} lượng"),
    }
}

/// Xu text in the VLOFFLINE format `%d Xu`.
pub fn xu_text(n: i64) -> String {
    format!("{n} Xu")
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_item_covers_its_cells_of_the_grid() {
        // A 2x3 item at column 1, row 2 of the grid.
        assert_eq!(item_rect(1, 2, 2, 3), (28.0, 56.0, 56.0, 84.0));
        // A 1x1 item in the last cell ends on the grid edge.
        let (l, t, w, h) = item_rect(5, 9, 1, 1);
        assert_eq!((l + w, t + h), (GRID_W, GRID_ROWS as f32 * CELL));
    }

    #[test]
    fn the_selected_tab_has_the_bright_border_and_a_lighter_fill() {
        let (fill, border) = tab_colors(false);
        let (sel_fill, sel_border) = tab_colors(true);
        assert_eq!(border, TAB_BORDER_RGB);
        assert_eq!(sel_border, TAB_SELECTED_BORDER_RGB);
        let lum = |(r, g, b): (u8, u8, u8)| r as u32 + g as u32 + b as u32;
        assert!(lum(sel_fill) > lum(fill), "{sel_fill:?} vs {fill:?}");
    }

    use super::*;

    fn spec(path: &'static str, up: usize, down: usize, over: Option<usize>) -> BtnSpec {
        BtnSpec { path, left: 0.0, top: 0.0, w: 10.0, h: 10.0, up, down, over, disable: None }
    }

    #[test]
    fn enabled_button_shows_down_while_pressed_over_on_hover_else_up() {
        let s = spec("x", 0, 1, Some(2));
        assert_eq!(btn_frame(&s, true, true, true), 1);
        assert_eq!(btn_frame(&s, true, true, false), 2);
        assert_eq!(btn_frame(&s, true, false, false), 0);
    }

    #[test]
    fn button_without_over_frame_shows_up_on_hover() {
        let s = spec("x", 0, 1, None);
        assert_eq!(btn_frame(&s, true, true, false), 0);
    }

    #[test]
    fn disabled_button_keeps_its_up_frame_on_hover_and_press() {
        let s = spec("x", 0, 1, Some(2));
        for (hot, pressed) in [(false, false), (true, false), (true, true)] {
            assert_eq!(btn_frame(&s, false, hot, pressed), 0);
        }
    }

    /// `[AddStrength]` of `UiStatus.ini` has `DisableFrame=2`: a disabled button shows it, not dimmed.
    #[test]
    fn disabled_button_with_disable_frame_shows_that_frame() {
        let s = BtnSpec { disable: Some(2), ..spec("x", 1, 0, None) };
        assert_eq!(btn_frame(&s, false, true, false), 2);
        assert_eq!(btn_frame(&s, true, false, false), 1);
    }

    #[test]
    fn stall_check_box_shows_its_unchecked_frame() {
        assert_eq!(btn_frame(&BagBtn::MakeStall.spec(), false, true, true), 0);
    }

    #[test]
    fn get_money_works_only_while_the_chest_is_open() {
        assert!(get_money_enabled(true));
        assert!(!get_money_enabled(false));
        assert!(BagBtn::GetMoney.enabled(true));
        assert!(!BagBtn::GetMoney.enabled(false));
    }

    #[test]
    fn stall_buttons_are_always_disabled_and_the_others_always_enabled() {
        for open in [false, true] {
            for b in [BagBtn::MakeAdv, BagBtn::MarkPrice, BagBtn::MakeStall] {
                assert!(!b.enabled(open), "{b:?}");
            }
            for b in [BagBtn::OpenStatus, BagBtn::Close] {
                assert!(b.enabled(open), "{b:?}");
            }
        }
    }

    #[test]
    fn money_text_uses_van_luong_as_vloffline() {
        assert_eq!(money_text(0), "0 lượng");
        assert_eq!(money_text(9999), "9999 lượng");
        assert_eq!(money_text(10000), "1 vạn lượng");
        assert_eq!(money_text(15000), "1 vạn 5000 lượng");
        assert_eq!(money_text(120000), "12 vạn lượng");
        assert_eq!(money_text(1234567), "123 vạn 4567 lượng");
    }

    #[test]
    fn xu_text_is_a_plain_number() {
        assert_eq!(xu_text(0), "0 Xu");
        assert_eq!(xu_text(25000), "25000 Xu");
    }

    #[test]
    fn grid_cells_are_28_px_from_the_item_box_corner() {
        assert_eq!(cell_rect(0, 0), (24.0, 72.0, 28.0, 28.0));
        assert_eq!(cell_rect(5, 9), (164.0, 324.0, 28.0, 28.0));
    }

    #[test]
    fn five_tabs_span_the_grid_width_on_the_title_band() {
        assert_eq!(tab_rect(0), (24.0, 36.0, 30.0, 22.0));
        let (l, _, w, _) = tab_rect(4);
        assert_eq!(l + w, 192.0);
        for i in 0..4 {
            let (a, _, aw, _) = tab_rect(i);
            let (b, _, _, _) = tab_rect(i + 1);
            assert!(a + aw < b, "tabs {i} and {} overlap", i + 1);
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_is_the_one_of_the_ini_file() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let ini = crate::ui::Ini::load(&crate::files::Files::scan(&root), "UiItem");
        let rect = |s: &str| {
            let r = ini.rect(s);
            (r.x, r.y, r.w, r.h)
        };
        let at = |s: &str| (ini.num(s, "Left"), ini.num(s, "Top"));
        assert_eq!((ini.num("Main", "Width"), ini.num("Main", "Height")), (MAIN_W, MAIN_H));
        assert_eq!(rect("ItemBox"), (GRID_LEFT, GRID_TOP, GRID_W, GRID_ROWS as f32 * CELL));
        assert_eq!((ini.num("ItemBox", "HUnits"), ini.num("ItemBox", "VUnits")), (GRID_COLS as f32, GRID_ROWS as f32));
        assert_eq!((rect("Money"), rect("Gold")), (MONEY_RECT, GOLD_RECT));
        assert_eq!(at("TitleIcon"), (TITLE_LEFT, TITLE_TOP));
        assert_eq!((at("MoneyIcon"), at("GoldIcon")), ((MONEY_ICON.1, MONEY_ICON.2), (GOLD_ICON.1, GOLD_ICON.2)));
        assert_eq!((ini.num("BagTab", "Width"), ini.num("BagTab", "Height")), (TAB_W, TAB_H));
        let sections = ["GetMoneyBtn", "OpenStatus", "CloseBtn", "MakeAdvBtn", "MarkPriceBtn", "MakeStallBtn"];
        for (b, section) in BagBtn::ALL.into_iter().zip(sections) {
            let s = b.spec();
            assert_eq!((s.left, s.top, s.w, s.h), rect(section), "{section}");
            assert_eq!(s.over.is_some(), ini.num(section, "Over") > 0.0, "{section}");
        }
    }

    /// Mean grey level of the art in a rect.
    fn mean(bg: &jx_spr::SprFrame, (l, t, w, h): (f32, f32, f32, f32)) -> u32 {
        let (mut s, mut n) = (0u32, 0u32);
        for y in t as usize..(t + h) as usize {
            for x in l as usize..(l + w) as usize {
                let o = (y * bg.width as usize + x) * 4;
                s += (bg.rgba[o] as u32 + bg.rgba[o + 1] as u32 + bg.rgba[o + 2] as u32) / 3;
                n += 1;
            }
        }
        s / n.max(1)
    }

    /// Mean grey level of the 1 px ring 2 px outside a rect.
    fn ring(bg: &jx_spr::SprFrame, (l, t, w, h): (f32, f32, f32, f32)) -> u32 {
        let parts = [(l, t - 2.0, w, 1.0), (l, t + h + 1.0, w, 1.0), (l - 2.0, t, 1.0, h), (l + w + 1.0, t, 1.0, h)];
        parts.iter().map(|r| mean(bg, *r)).sum::<u32>() / 4
    }

    fn inset((l, t, w, h): (f32, f32, f32, f32), d: f32) -> (f32, f32, f32, f32) {
        (l + d, t + d, w - 2.0 * d, h - 2.0 * d)
    }

    fn bag_art() -> Option<std::sync::Arc<jx_spr::Spr>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return None;
        }
        crate::files::Files::scan(&root).spr(BAG_IMG)
    }

    /// The bag art has no buttons drawn in. Each place of the ini is an empty region of the art:
    /// dark grid cells, dark money bars, dark stall slots, and a light band for the buttons.
    /// A rect that is one slot off lands on a frame line or another region and fails.
    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn ini_places_sit_on_their_regions_of_the_bag_art() {
        let Some(spr) = bag_art() else { return };
        let bg = spr.frame(0).unwrap();
        assert_eq!((bg.width, bg.height), (MAIN_W as u16, MAIN_H as u16));
        for y in 0..GRID_ROWS {
            for x in 0..GRID_COLS {
                let m = mean(bg, inset(cell_rect(x, y), 2.0));
                assert!(m < 10, "cell ({x}, {y}): grey {m}, want a dark cell");
            }
        }
        for r in [MONEY_RECT, GOLD_RECT] {
            let (m, o) = (mean(bg, inset(r, 2.0)), ring(bg, r));
            assert!(m < 10 && o > 25, "money bar {r:?}: inside {m}, ring {o}");
        }
        for b in BagBtn::ALL {
            let s = b.spec();
            let r = inset((s.left, s.top, s.w, s.h), 2.0);
            let m = mean(bg, r);
            match b {
                BagBtn::MakeAdv | BagBtn::MarkPrice | BagBtn::MakeStall => {
                    let o = ring(bg, (s.left, s.top, s.w, s.h));
                    assert!(m + 5 < o, "{b:?}: inside {m}, ring {o}, want a dark slot");
                }
                _ => assert!(m > 80, "{b:?}: grey {m}, want the light button band"),
            }
        }
    }

    /// The tabs cover the Chinese title band "物品" (y 32-62) inside the grid width.
    #[test]
    fn tabs_sit_on_the_title_band_of_the_bag_art() {
        for i in 0..TAB_COUNT {
            let (l, t, w, h) = tab_rect(i);
            assert!(t >= 32.0 && t + h <= 62.0, "tab {i} leaves the band");
            assert!(l >= GRID_LEFT && l + w <= GRID_LEFT + GRID_W, "tab {i} leaves the grid width");
        }
    }
}
