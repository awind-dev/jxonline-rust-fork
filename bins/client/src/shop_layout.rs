//! Authentic NPC Shop window ("Cửa Hàng") layout from SHXT 2006 `Ui/ui3/npc买卖界面.ini`.
//! Values are in original 800x600 UI pixels and scaled by `bag_layout::SCALE`.

use crate::bag_layout::BtnSpec;

pub type Rect4 = (f32, f32, f32, f32);

/// `[Main]` from SHXT 2006 `npc买卖界面.ini` (`买卖面板.spr` native size is `214x430`).
pub const SHOP_IMG: &str = r"\spr\Ui3\买卖\买卖面板.spr";
pub const SHOP_W: f32 = 214.0;
pub const SHOP_H: f32 = 430.0;

/// `[ItemBox]`: 6×10 item grid inside `买卖面板.spr`.
pub const ITEM_BOX_LEFT: f32 = 24.0;
pub const ITEM_BOX_TOP: f32 = 72.0;
pub const GRID_COLS: usize = 6;
pub const GRID_ROWS: usize = 10;
pub const CELL: f32 = 28.0;
pub const ITEM_BOX_W: f32 = GRID_COLS as f32 * CELL; // 168.0
pub const ITEM_BOX_H: f32 = GRID_ROWS as f32 * CELL; // 280.0
pub const PAGE_CAP: usize = GRID_COLS * GRID_ROWS; // 60 items per page (1x1)

/// Heading & page indicator rectangles inside `买卖面板.spr`.
pub const TITLE_RECT: Rect4 = (14.0, 22.0, 186.0, 22.0);
pub const TITLE_FONT: f32 = 13.0;
pub const TITLE_RGB: (u8, u8, u8) = (255, 217, 78);

pub const PAGE_RECT: Rect4 = (56.0, 353.0, 106.0, 16.0);
pub const PAGE_FONT: f32 = 11.5;
pub const PAGE_RGB: (u8, u8, u8) = (255, 217, 78);

pub const CASH_RECT: Rect4 = (14.0, 404.0, 186.0, 18.0);
pub const CASH_FONT: f32 = 11.5;
pub const CASH_RGB: (u8, u8, u8) = (255, 217, 78);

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

    /// Exact coordinates and Vietnamese SPR sizes from SHXT 2006 `Ui/ui3/npc买卖界面.ini`.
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
            ShopBtn::Buy => b(r"\Spr\Ui3\买卖\买卖面板买.spr", (7.0, 370.0, 57.0, 28.0), None),
            ShopBtn::Sell => b(r"\Spr\Ui3\买卖\买卖面板卖.spr", (63.0, 370.0, 36.0, 28.0), None),
            ShopBtn::Repair => b(r"\Spr\Ui3\买卖\买卖面板修.spr", (99.0, 370.0, 43.0, 28.0), None),
            ShopBtn::PrevPage => b(r"\Spr\Ui3\买卖\买卖面板－左.spr", (43.0, 353.0, 10.0, 16.0), Some(2)),
            ShopBtn::NextPage => b(r"\Spr\Ui3\买卖\买卖面板－右.spr", (165.0, 353.0, 10.0, 16.0), Some(2)),
            ShopBtn::Close => b(r"\spr\Ui3\道具\道具－关闭.spr", (142.0, 370.0, 65.0, 28.0), Some(2)),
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

/// Pack items onto 6×10 shop pages row-by-row (first-fit). Returns `(placements_by_page)`.
pub fn pack_shop_pages(sizes: &[(u8, u8)]) -> Vec<Vec<ShopGridPlacement>> {
    let mut pages: Vec<Vec<ShopGridPlacement>> = vec![Vec::new()];
    let mut grids: Vec<[[bool; GRID_COLS]; GRID_ROWS]> = vec![[[false; GRID_COLS]; GRID_ROWS]];

    for (index, &(raw_w, raw_h)) in sizes.iter().enumerate() {
        let w = (raw_w as usize).clamp(1, GRID_COLS);
        let h = (raw_h as usize).clamp(1, GRID_ROWS);
        let mut placed = false;
        for (p_idx, grid) in grids.iter_mut().enumerate() {
            if let Some((gx, gy)) = find_fit(grid, w, h) {
                mark_fit(grid, gx, gy, w, h);
                pages[p_idx].push(ShopGridPlacement { index, gx, gy, w, h });
                placed = true;
                break;
            }
        }
        if !placed {
            let mut grid = [[false; GRID_COLS]; GRID_ROWS];
            mark_fit(&mut grid, 0, 0, w, h);
            grids.push(grid);
            pages.push(vec![ShopGridPlacement { index, gx: 0, gy: 0, w, h }]);
        }
    }
    pages
}

fn find_fit(grid: &[[bool; GRID_COLS]; GRID_ROWS], w: usize, h: usize) -> Option<(usize, usize)> {
    for gy in 0..=GRID_ROWS - h {
        for gx in 0..=GRID_COLS - w {
            let mut free = true;
            'check: for dy in 0..h {
                for dx in 0..w {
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

    #[test]
    fn shop_shxt_2006_art_exists_and_matches_dimensions() {
        let root = std::path::Path::new("../../data/client");
        if !root.is_dir() {
            return;
        }
        let files = Files::scan(root);
        let bg = files.spr(SHOP_IMG).expect("买卖面板.spr missing");
        assert_eq!((bg.width as f32, bg.height as f32), (SHOP_W, SHOP_H));

        for btn in ShopBtn::ALL {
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
