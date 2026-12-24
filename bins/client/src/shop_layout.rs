//! NPC shop window ("Cửa hàng") from the VLOFFLINE `UiShop.ini`, and its buy box from
//! `UiTradeConfirmWnd.ini`. Values are in original pixels (800x600 UI); the windows scale them
//! by `bag_layout::SCALE`. The art lives in `vltk_vi`, because Chinese art with the same names
//! exists in the original folders.

use crate::bag_layout::BtnSpec;

pub type Rect4 = (f32, f32, f32, f32);

/// `[Main]`: the part that takes the mouse. The art is 214 wide and has the cells drawn in.
pub const SHOP_IMG: &str = r"\Spr\Ui3\vltk_vi\npcshop_panel.spr";
pub const SHOP_LEFT: f32 = 40.0;
pub const SHOP_TOP: f32 = 40.0;
pub const SHOP_W: f32 = 211.0;
pub const SHOP_H: f32 = 430.0;

/// `[ItemBox]`: 6x10 units of 28 px, `UnitBorder=2`.
pub const ITEM_BOX_LEFT: f32 = 24.0;
pub const ITEM_BOX_TOP: f32 = 72.0;
pub const GRID_COLS: usize = 6;
pub const GRID_ROWS: usize = 10;
pub const CELL: f32 = 28.0;
pub const ITEM_BOX_W: f32 = GRID_COLS as f32 * CELL; // 168.0
pub const ITEM_BOX_H: f32 = GRID_ROWS as f32 * CELL; // 280.0
pub const PAGE_CAP: usize = GRID_COLS * GRID_ROWS; // 60 items per page (1x1)

/// `[Main]` and `[BuyImg]` of `UiTradeConfirmWnd.ini`. All its texts have `Font=12`.
pub const CONFIRM_IMG: &str = r"\Spr\Ui3\vltk_vi\confirm_panel.spr";
pub const CONFIRM_BUY_IMG: &str = r"\Spr\Ui3\vltk_vi\confirm_buy.spr";
pub const CONFIRM_FONT: f32 = 12.0;
pub const CONFIRM_NAME_BORDER_RGB: (u8, u8, u8) = (255, 0, 0);
pub const CONFIRM_W: f32 = 122.0;
pub const CONFIRM_H: f32 = 115.0;
pub const CONFIRM_BUY_POS: (f32, f32) = (4.0, 4.0);
pub const CONFIRM_NAME_RECT: Rect4 = (5.0, 31.0, 112.0, 14.0);
pub const CONFIRM_NAME_RGB: (u8, u8, u8) = (255, 253, 122);
pub const CONFIRM_QTY_RECT: Rect4 = (29.0, 50.0, 51.0, 15.0);
pub const CONFIRM_QTY_RGB: (u8, u8, u8) = (255, 246, 108);
pub const CONFIRM_PRICE_RECT: Rect4 = (29.0, 69.0, 64.0, 15.0);
pub const CONFIRM_PRICE_RGB: (u8, u8, u8) = (255, 246, 108);
pub const CONFIRM_CANT_BUY_RGB: (u8, u8, u8) = (0, 135, 133);
pub const CONFIRM_CURRENCY_RECT: Rect4 = (85.0, 70.0, 40.0, 14.0);
pub const CONFIRM_CURRENCY_RGB: (u8, u8, u8) = (255, 255, 181);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmBtn {
    Inc,
    Dec,
    Ok,
    Cancel,
}

impl ConfirmBtn {
    pub const ALL: [ConfirmBtn; 4] = [
        ConfirmBtn::Inc,
        ConfirmBtn::Dec,
        ConfirmBtn::Ok,
        ConfirmBtn::Cancel,
    ];

    pub fn spec(self) -> BtnSpec {
        let b = |path, (left, top, w, h): Rect4| BtnSpec {
            path,
            left,
            top,
            w,
            h,
            up: 0,
            down: 1,
            over: Some(2),
            disable: None,
        };
        match self {
            ConfirmBtn::Inc => b(r"\Spr\Ui3\vltk_vi\confirm_inc.spr", (83.0, 49.0, 17.0, 17.0)),
            ConfirmBtn::Dec => b(r"\Spr\Ui3\vltk_vi\confirm_dec.spr", (101.0, 49.0, 17.0, 17.0)),
            ConfirmBtn::Ok => b(r"\Spr\Ui3\vltk_vi\money_ok.spr", (5.0, 92.0, 56.0, 18.0)),
            ConfirmBtn::Cancel => b(r"\Spr\Ui3\vltk_vi\money_cancel.spr", (61.0, 92.0, 56.0, 18.0)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopBtn {
    Buy,
    Sell,
    Repair,
    PrevPage,
    NextPage,
    Close,
}

impl ShopBtn {
    pub const ALL: [ShopBtn; 6] = [
        ShopBtn::Buy,
        ShopBtn::Sell,
        ShopBtn::Repair,
        ShopBtn::PrevPage,
        ShopBtn::NextPage,
        ShopBtn::Close,
    ];

    /// The ini section.
    pub fn spec(self) -> BtnSpec {
        let b = |path, (left, top, w, h): Rect4, over| BtnSpec {
            path,
            left,
            top,
            w,
            h,
            up: 0,
            down: 1,
            over,
            disable: None,
        };
        match self {
            ShopBtn::Buy => b(r"\Spr\Ui3\vltk_vi\npcshop_buy.spr", (7.0, 370.0, 57.0, 28.0), None),
            ShopBtn::Sell => b(r"\Spr\Ui3\vltk_vi\npcshop_sell.spr", (63.0, 370.0, 36.0, 28.0), None),
            ShopBtn::Repair => b(r"\Spr\Ui3\vltk_vi\npcshop_repair.spr", (99.0, 370.0, 43.0, 28.0), None),
            ShopBtn::PrevPage => b(r"\Spr\Ui3\买卖\买卖面板－左.spr", (43.0, 353.0, 10.0, 16.0), None),
            ShopBtn::NextPage => b(r"\Spr\Ui3\买卖\买卖面板－右.spr", (165.0, 353.0, 10.0, 16.0), None),
            ShopBtn::Close => b(r"\Spr\Ui3\vltk_vi\bag_close.spr", (142.0, 370.0, 65.0, 28.0), Some(2)),
        }
    }
}

/// A single item placed on a shop page (0-based grid coordinates).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShopGridPlacement {
    pub index: usize,
    pub gx: usize,
    pub gy: usize,
    pub w: usize,
    pub h: usize,
}

/// Pack items onto 6×10 shop pages following original JX `CoreShell.cpp` (`GDI_TRADE_NPC_ITEM`)
/// + `KInventory::FindRoom`: column-major scan (`gx` outer, `gy` inner), advancing to a new page
/// without backfilling earlier pages when the current page cannot fit the next item.
pub fn pack_shop_pages(sizes: &[(u8, u8)]) -> Vec<Vec<ShopGridPlacement>> {
    let mut pages: Vec<Vec<ShopGridPlacement>> = vec![Vec::new()];
    let mut grid = [[false; GRID_COLS]; GRID_ROWS];

    for (index, &(raw_w, raw_h)) in sizes.iter().enumerate() {
        let w = (raw_w as usize).clamp(1, GRID_COLS);
        let h = (raw_h as usize).clamp(1, GRID_ROWS);
        let pos = if let Some(p) = find_fit(&grid, w, h) {
            p
        } else {
            grid = [[false; GRID_COLS]; GRID_ROWS];
            pages.push(Vec::new());
            find_fit(&grid, w, h).unwrap_or((0, 0))
        };
        mark_fit(&mut grid, pos.0, pos.1, w, h);
        pages.last_mut().expect("pages non-empty").push(ShopGridPlacement {
            index,
            gx: pos.0,
            gy: pos.1,
            w,
            h,
        });
    }
    pages
}

/// Column-major first-fit matching `KInventory::FindRoom` (`i` over X, `j` over Y).
fn find_fit(grid: &[[bool; GRID_COLS]; GRID_ROWS], w: usize, h: usize) -> Option<(usize, usize)> {
    for gx in 0..=GRID_COLS - w {
        for gy in 0..=GRID_ROWS - h {
            let mut free = true;
            'check: for dx in 0..w {
                for dy in 0..h {
                    if grid[gy + dy][gx + dx] {
                        free = false;
                        break 'check;
                    }
                }
            }
            if free {
                return Some((gx, gy));
            }
        }
    }
    None
}

fn mark_fit(grid: &mut [[bool; GRID_COLS]; GRID_ROWS], gx: usize, gy: usize, w: usize, h: usize) {
    for dy in 0..h {
        for dx in 0..w {
            grid[gy + dy][gx + dx] = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Files;
    use crate::ui::Ini;

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_is_the_one_of_the_ini_files() {
        let root = std::path::Path::new("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(root);
        let (shop, confirm) = (Ini::load(&files, "UiShop"), Ini::load(&files, "UiTradeConfirmWnd"));
        let rect = |ini: &Ini, s: &str| {
            let r = ini.rect(s);
            (r.x, r.y, r.w, r.h)
        };
        assert_eq!(rect(&shop, "Main"), (SHOP_LEFT, SHOP_TOP, SHOP_W, SHOP_H));
        assert_eq!(rect(&shop, "ItemBox"), (ITEM_BOX_LEFT, ITEM_BOX_TOP, ITEM_BOX_W, ITEM_BOX_H));
        assert_eq!((shop.num("ItemBox", "HUnits"), shop.num("ItemBox", "VUnits")), (GRID_COLS as f32, GRID_ROWS as f32));
        let check = |ini: &Ini, section: &str, s: BtnSpec| {
            assert_eq!((s.left, s.top, s.w, s.h), rect(ini, section), "{section}");
            assert_eq!(s.over.is_some(), ini.num(section, "Over") > 0.0, "{section}");
        };
        let sections = ["BuyBtn", "SellBtn", "RepairBtn", "LeftBtn", "RightBtn", "CloseBtn"];
        ShopBtn::ALL.into_iter().zip(sections).for_each(|(b, s)| check(&shop, s, b.spec()));
        let sections = ["Increase", "Decrease", "OkBtn", "CancelBtn"];
        ConfirmBtn::ALL.into_iter().zip(sections).for_each(|(b, s)| check(&confirm, s, b.spec()));
        assert_eq!(rect(&confirm, "Main"), (0.0, 0.0, CONFIRM_W, CONFIRM_H));
        assert_eq!((confirm.num("BuyImg", "Left"), confirm.num("BuyImg", "Top")), CONFIRM_BUY_POS);
        for (section, r) in [
            ("ItemName", CONFIRM_NAME_RECT),
            ("BuyNumber", CONFIRM_QTY_RECT),
            ("Price", CONFIRM_PRICE_RECT),
            ("MoneyUnit", CONFIRM_CURRENCY_RECT),
        ] {
            assert_eq!(rect(&confirm, section), r, "{section}");
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_art_is_in_the_client_data_at_its_size() {
        let root = std::path::Path::new("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(root);
        let bg = files.spr(SHOP_IMG).expect("npcshop_panel.spr missing");
        assert_eq!((bg.width, bg.height), (214, 430));

        for btn in ShopBtn::ALL {
            let spec = btn.spec();
            let spr = files.spr(spec.path).unwrap_or_else(|| panic!("missing {}", spec.path));
            assert!(spr.width > 0 && spr.height > 0, "{} has empty dims", spec.path);
        }

        let confirm_bg = files.spr(CONFIRM_IMG).expect("输入文字条.spr missing");
        assert_eq!((confirm_bg.width as f32, confirm_bg.height as f32), (CONFIRM_W, CONFIRM_H));
        let confirm_hdr = files.spr(CONFIRM_BUY_IMG).expect("输入文字条－买进.spr missing");
        assert!(confirm_hdr.width > 0 && confirm_hdr.height > 0);
        for btn in ConfirmBtn::ALL {
            let spec = btn.spec();
            let spr = files.spr(spec.path).unwrap_or_else(|| panic!("missing {}", spec.path));
            assert!(spr.width > 0 && spr.height > 0, "{} has empty dims", spec.path);
        }
    }

    #[test]
    fn pack_shop_pages_fills_6x10_and_wraps_to_second_page() {
        let sizes = vec![(1u8, 1u8); PAGE_CAP + 5];
        let pages = pack_shop_pages(&sizes);
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].len(), PAGE_CAP);
        assert_eq!(pages[1].len(), 5);
    }
}
