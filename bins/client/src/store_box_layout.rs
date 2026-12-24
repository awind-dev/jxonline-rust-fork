//! Chest window ("Rương chứa đồ") and "Số tiền" box from the VLOFFLINE `UiStoreBox.ini` and
//! `UiGetMoney.ini`, as pure data and functions. Values are in original pixels (800x600 UI);
//! the windows scale them by `bag_layout::SCALE`. `[ItemBox]` is the one of the bag.

use crate::bag_layout::BtnSpec;

pub type Rect4 = (f32, f32, f32, f32);

/// `[Main]`: the art has the title, the grid, the money icon and the two text bars drawn in.
pub const BOX_IMG: &str = r"\spr\Ui3\储物箱\储物箱更新.spr";
pub const BOX_W: f32 = 214.0;
pub const BOX_H: f32 = 454.0;

/// `[Money]` and `[CurPage]`: `Font=14`, centred, `Color=255,217,78`.
pub const MONEY_RECT: Rect4 = (53.0, 353.0, 138.0, 14.0);
pub const PAGE_RECT: Rect4 = (26.0, 376.0, 144.0, 14.0);
pub const TEXT_FONT: f32 = 14.0;
pub const TEXT_RGB: (u8, u8, u8) = (255, 217, 78);

/// Names of the pages in `Game.exe` of VLOFFLINE; the server has 3 of its 6 pages.
pub const PAGE_NAMES: [&str; 3] = ["Rương chứa đồ", "Rương mở rộng 1", "Rương mở rộng 2"];
pub const PAGE_COUNT: u8 = PAGE_NAMES.len() as u8;

/// `[Main]` of `UiGetMoney.ini`.
pub const MONEY_IMG: &str = r"\Spr\Ui3\vltk_vi\money_panel.spr";
pub const MONEY_W: f32 = 122.0;
pub const MONEY_H: f32 = 96.0;
/// `[MoneyInput]`: `Font=12`, centred, with its own outline colour.
pub const INPUT_RECT: Rect4 = (5.0, 41.0, 112.0, 14.0);
pub const INPUT_FONT: f32 = 12.0;
pub const INPUT_RGB: (u8, u8, u8) = (255, 253, 122);
pub const INPUT_BORDER_RGB: (u8, u8, u8) = (255, 0, 0);

/// `UiGetString.ini`: the box of the same size that asks for the points of an attribute.
pub const POINTS_IMG: &str = r"\Spr\Ui3\特殊对话条\输入文字条2.spr";
pub const TITLE_RECT: Rect4 = (5.0, 7.0, 112.0, 14.0);
pub const TITLE_RGB: (u8, u8, u8) = (255, 252, 178);
pub const POINTS_TITLE: &str = "Nhập số điểm";

/// Buttons of the two ini files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxBtn {
    Withdraw,
    Close,
    PrevPage,
    NextPage,
    MoneyOk,
    MoneyCancel,
}

impl BoxBtn {
    pub const CHEST: [BoxBtn; 4] = [BoxBtn::Withdraw, BoxBtn::Close, BoxBtn::PrevPage, BoxBtn::NextPage];
    pub const MONEY: [BoxBtn; 2] = [BoxBtn::MoneyOk, BoxBtn::MoneyCancel];

    /// The ini section. Its size is the part that takes the mouse; `KWndImage` draws the sprite
    /// at the size of the sprite. Art in `vltk_vi` has the name of other art in the original folder.
    pub fn spec(self) -> BtnSpec {
        let b = |path, (left, top, w, h): Rect4, over| BtnSpec { path, left, top, w, h, up: 0, down: 1, over, disable: None };
        match self {
            BoxBtn::Withdraw => b(r"\Spr\Ui3\vltk_vi\box_getmoney.spr", (9.0, 394.0, 85.0, 28.0), Some(2)),
            BoxBtn::Close => b(r"\spr\Ui3\储物箱\储藏箱－关闭.spr", (109.0, 394.0, 80.0, 28.0), Some(2)),
            BoxBtn::PrevPage => b(r"\Spr\Ui3\NewUi\Left.spr", (172.0, 374.0, 15.0, 20.0), None),
            BoxBtn::NextPage => b(r"\Spr\Ui3\NewUi\Right.spr", (191.0, 374.0, 15.0, 20.0), None),
            BoxBtn::MoneyOk => b(r"\Spr\Ui3\vltk_vi\money_ok.spr", (5.0, 73.0, 56.0, 18.0), Some(2)),
            BoxBtn::MoneyCancel => b(r"\Spr\Ui3\vltk_vi\money_cancel.spr", (61.0, 73.0, 56.0, 18.0), Some(2)),
        }
    }
}

/// The page after a click on an arrow: it stops at the first and the last page.
pub fn turn_page(page: u8, forward: bool) -> u8 {
    if forward { (page + 1).min(PAGE_COUNT - 1) } else { page.saturating_sub(1) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoneyMove {
    /// "Gửi tiền" of the bag.
    Deposit,
    /// "Rút tiền" of the chest.
    Withdraw,
    /// The server asks for a number (`Input` of the scripts). It needs no open chest.
    Ask,
    /// `Ctrl` + click on a "+" of the status window, with the name of the attribute for `addstat`.
    Stat(&'static str),
}

impl MoneyMove {
    pub fn needs_chest(self) -> bool {
        matches!(self, MoneyMove::Deposit | MoneyMove::Withdraw)
    }
}

/// The open "Số tiền" box (`KUiGetMoney`): it starts at 0 and never holds more than `max`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoneyPrompt {
    pub kind: MoneyMove,
    pub amount: i32,
    pub max: i32,
}

impl MoneyPrompt {
    pub fn new(kind: MoneyMove, max: i32) -> Self {
        Self { kind, amount: 0, max: max.max(0) }
    }

    /// `OnCheckInput` after a typed digit.
    pub fn push_digit(&mut self, digit: u32) {
        let next = self.amount as i64 * 10 + digit as i64;
        self.amount = next.min(self.max as i64) as i32;
    }

    pub fn backspace(&mut self) {
        self.amount /= 10;
    }

    /// The command of "Xác nhận"; nothing for 0 (`KUiStoreBox::OnGetMoney`).
    pub fn command(&self) -> Option<String> {
        let verb = match self.kind {
            MoneyMove::Deposit => "box_deposit",
            MoneyMove::Withdraw => "box_withdraw",
            MoneyMove::Ask => "dlg_number",
            MoneyMove::Stat(stat) => &format!("addstat {stat}"),
        };
        (self.amount > 0).then(|| format!("{verb} {}", self.amount)).or_else(|| self.cancel_command())
    }

    /// The server waits for an answer only when it asked for the number.
    pub fn cancel_command(&self) -> Option<String> {
        (self.kind == MoneyMove::Ask).then(|| "dialog_close".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bag_layout::{CELL, GRID_COLS, GRID_LEFT, GRID_ROWS, GRID_TOP, GRID_W};
    use crate::files::Files;
    use crate::ui::Ini;

    fn client_files() -> Option<Files> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        root.is_dir().then(|| Files::scan(&root))
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn the_layout_is_the_one_of_the_ini_files() {
        let Some(files) = client_files() else { return };
        let (chest, money) = (Ini::load(&files, "UiStoreBox"), Ini::load(&files, "UiGetMoney"));
        let rect = |ini: &Ini, s: &str| {
            let r = ini.rect(s);
            (r.x, r.y, r.w, r.h)
        };
        let main = chest.rect("Main");
        assert_eq!((main.w, main.h), (BOX_W, BOX_H));
        assert_eq!(rect(&chest, "ItemBox"), (GRID_LEFT, GRID_TOP, GRID_W, GRID_ROWS as f32 * CELL));
        assert_eq!((chest.num("ItemBox", "HUnits"), chest.num("ItemBox", "VUnits")), (GRID_COLS as f32, GRID_ROWS as f32));
        assert_eq!((rect(&chest, "Money"), rect(&chest, "CurPage")), (MONEY_RECT, PAGE_RECT));
        let main = money.rect("Main");
        assert_eq!((main.w, main.h), (MONEY_W, MONEY_H));
        assert_eq!(rect(&money, "MoneyInput"), INPUT_RECT);
        for (btn, ini, section) in [
            (BoxBtn::Withdraw, &chest, "GetMoneyBtn"),
            (BoxBtn::Close, &chest, "CloseBtn"),
            (BoxBtn::PrevPage, &chest, "LeftBtn"),
            (BoxBtn::NextPage, &chest, "RightBtn"),
            (BoxBtn::MoneyOk, &money, "OkBtn"),
            (BoxBtn::MoneyCancel, &money, "CancelBtn"),
        ] {
            let s = btn.spec();
            assert_eq!((s.left, s.top, s.w, s.h), rect(ini, section), "{section}");
            assert_eq!(s.over.is_some(), ini.num(section, "Over") > 0.0, "{section}");
        }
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
        assert_eq!(art(BOX_IMG), (214, 454, 1));
        assert_eq!(art(MONEY_IMG), (122, 96, 1));
        assert_eq!(art(POINTS_IMG), (122, 96, 1));
        let sizes = BoxBtn::CHEST.into_iter().chain(BoxBtn::MONEY).map(|b| art(b.spec().path));
        assert!(sizes.eq([(100, 28, 3), (98, 28, 3), (18, 18, 3), (18, 18, 3), (56, 18, 3), (56, 18, 3)]));
    }

    #[test]
    fn the_arrows_stop_at_the_first_and_the_last_page() {
        assert_eq!(turn_page(0, false), 0);
        assert_eq!(turn_page(0, true), 1);
        assert_eq!(turn_page(1, true), 2);
        assert_eq!(turn_page(2, true), 2);
        assert_eq!(turn_page(2, false), 1);
    }

    #[test]
    fn the_amount_starts_at_zero_and_stops_at_the_money_that_is_there() {
        let mut m = MoneyPrompt::new(MoneyMove::Withdraw, 1234);
        assert_eq!((m.amount, m.command()), (0, None));
        for d in [0, 5, 6] {
            m.push_digit(d);
        }
        assert_eq!(m.amount, 56);
        m.backspace();
        assert_eq!(m.command().as_deref(), Some("box_withdraw 5"));
        for _ in 0..12 {
            m.push_digit(9);
        }
        assert_eq!(m.amount, 1234);

        let mut ask = MoneyPrompt::new(MoneyMove::Ask, 100);
        assert_eq!(ask.command().as_deref(), Some("dialog_close"));
        ask.push_digit(7);
        assert_eq!(ask.command().as_deref(), Some("dlg_number 7"));

        let mut stat = MoneyPrompt::new(MoneyMove::Stat("dex"), 30);
        assert_eq!((stat.command(), stat.cancel_command()), (None, None));
        [4, 5].into_iter().for_each(|d| stat.push_digit(d));
        assert_eq!(stat.command().as_deref(), Some("addstat dex 30"));

        let mut none = MoneyPrompt::new(MoneyMove::Deposit, 0);
        none.push_digit(7);
        assert_eq!(none.command(), None);
        let mut all = MoneyPrompt::new(MoneyMove::Deposit, i32::MAX);
        (0..12).for_each(|_| all.push_digit(9));
        assert_eq!(all.command(), Some(format!("box_deposit {}", i32::MAX)));
    }
}
