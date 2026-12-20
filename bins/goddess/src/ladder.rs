//! The ranking boards (`CDBBackup::Backup`, `KLadder::GetTopTen`): the ten best of all saved
//! characters, by level and by money, for everyone and for each sect.

use std::cmp::Ordering;

use jx_role::{faction_id_from_str, LadderEntry, RoleData, LADDER_COUNT};

const BOARD_SIZE: usize = 10;

const LEVEL: usize = 1;
const MONEY: usize = 2;
// Board 3 is for the number of players killed, which is not counted yet. It stays empty.
const SECT_LEVEL: usize = 4;
const SECT_MONEY: usize = 15;

/// Highest level first, then most EXP (`CDBBackup::ListSort`). The name makes the order stable.
pub fn by_level(a: &RoleData, b: &RoleData) -> Ordering {
    (b.level, b.exp).cmp(&(a.level, a.exp)).then_with(|| a.name.cmp(&b.name))
}

fn money(role: &RoleData) -> i64 {
    i64::from(role.cash) + i64::from(role.store_cash)
}

/// Offset of a sect in its block of boards, in the order of the titles in `\Ui\排名ID.ini`:
/// Shaolin, no sect, then the other nine. The original put characters without a sect on the
/// Shaolin board and left theirs empty.
fn sect_offset(role: &RoleData) -> usize {
    match faction_id_from_str(&role.faction) {
        Some(0) => 0,
        None => 1,
        Some(id) => usize::from(id) + 1,
    }
}

/// All boards; the board with ID `n` is at `n - 1`.
pub fn boards<'a>(roles: impl Iterator<Item = &'a RoleData>) -> Vec<Vec<LadderEntry>> {
    let mut out = vec![Vec::new(); LADDER_COUNT];
    let mut order: Vec<&RoleData> = roles.collect();

    order.sort_by(|a, b| by_level(a, b));
    for role in &order {
        add(&mut out, [LEVEL, SECT_LEVEL + sect_offset(role)], role, i64::from(role.level));
    }
    order.sort_by(|a, b| money(b).cmp(&money(a)).then_with(|| a.name.cmp(&b.name)));
    for role in &order {
        add(&mut out, [MONEY, SECT_MONEY + sect_offset(role)], role, money(role));
    }
    out
}

/// A character with nothing to show is not ranked.
fn add(out: &mut [Vec<LadderEntry>], ids: [usize; 2], role: &RoleData, value: i64) {
    if value <= 0 {
        return;
    }
    for id in ids {
        let board = &mut out[id - 1];
        if board.len() < BOARD_SIZE {
            board.push(LadderEntry { name: role.name.clone(), value });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(name: &str, faction: &str, level: i32, exp: i32, cash: i32, store_cash: i32) -> RoleData {
        RoleData {
            level,
            exp,
            cash,
            store_cash,
            faction: faction.into(),
            ..jx_role::starter_role_data("a", name, 0, 0, 53)
        }
    }

    fn names(board: &[LadderEntry]) -> Vec<&str> {
        board.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn levels_are_ranked_by_level_then_exp_and_money_counts_the_chest() {
        let roles = [
            role("Low", "", 5, 900, 10, 0),
            role("Mid", "", 80, 5, i32::MAX, i32::MAX),
            role("Top", "", 80, 10, 0, 20),
            role("Poor", "", 1, 0, 0, 0),
        ];
        let out = boards(roles.iter());
        assert_eq!(out.len(), LADDER_COUNT);
        assert_eq!(names(&out[0]), ["Top", "Mid", "Low", "Poor"]);
        assert_eq!(out[0][0].value, 80);
        assert_eq!(names(&out[1]), ["Mid", "Top", "Low"], "no money, no place");
        assert_eq!(out[1][0].value, 2 * i64::from(i32::MAX));
        assert!(out[2].is_empty());
    }

    #[test]
    fn a_board_holds_ten_characters() {
        let roles: Vec<_> = (1..=12).map(|n| role(&format!("R{n}"), "", n, 0, n, 0)).collect();
        let out = boards(roles.iter());
        for id in [LEVEL, MONEY, SECT_LEVEL + 1, SECT_MONEY + 1] {
            assert_eq!(out[id - 1].len(), 10, "board {id}");
            assert_eq!(out[id - 1][0].name, "R12", "board {id}");
        }
    }

    #[test]
    fn each_sect_has_its_own_boards() {
        let sects = [
            ("少林派", 4), ("", 5), ("天王帮", 6), ("唐门", 7), ("五毒教", 8), ("峨嵋派", 9),
            ("翠烟门", 10), ("丐帮", 11), ("天忍教", 12), ("武当派", 13), ("昆仑派", 14),
        ];
        let roles: Vec<_> = sects.iter().map(|(f, id)| role(&format!("R{id}"), f, 10, 0, 10, 0)).collect();
        let out = boards(roles.iter());
        for (faction, id) in sects {
            let want = [format!("R{id}")];
            assert_eq!(names(&out[id - 1]), want, "level of {faction}");
            assert_eq!(names(&out[id + 10]), want, "money of {faction}");
        }
    }
}
