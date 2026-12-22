//! Kill EXP share (spec R6): `KNpcDeathCalcExp::CalcExp` + `KPlayer::AddExp`.

/// `jx_linux_y` (6.0 Bạch Kim): `0x100000` / `0x100001` (`1024^2`) in `CalcExp` (`0x080b28c0`)
/// and `KPlayer::AddExp` (`0x080c9ba0`).
pub const SHARE_EXP_DISTANCE: i64 = 1024;

/// One party person as the EXP split sees it.
#[derive(Clone, Debug)]
pub struct Sharer {
    pub acct: String,
    pub level: i32,
    pub series: u8,
    pub dead: bool,
    pub world: i32,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShareResult {
    /// Raw EXP per living sharer, before the level-difference penalty of `add_combat_exp`.
    pub exp: Vec<(String, i32)>,
    /// Lead EXP for the leader, when the leader is a sharer.
    pub lead: Option<(String, i64)>,
}

/// Returns `true` when `pos` is in the same world and strictly closer than `SHARE_EXP_DISTANCE`
/// to `npc` (`KNpcDeathCalcExp::CalcExp`: `nDistance < PLAYER_SHARE_EXP_DISTANCE^2`).
pub fn in_share_range(npc: (i32, i32, i32), pos: (i32, i32, i32)) -> bool {
    if pos.0 != npc.0 {
        return false;
    }
    let dx = (pos.1 - npc.1) as i64;
    let dy = (pos.2 - npc.2) as i64;
    dx * dx + dy * dy < SHARE_EXP_DISTANCE * SHARE_EXP_DISTANCE
}

/// Returns the party member nearest to `npc` within `SHARE_EXP_DISTANCE` (strict `<`;
/// first found wins a tie), matching `KNpcDeathCalcExp::CalcExp`.
pub fn nearest_in_range<'a>(npc: (i32, i32, i32), people: &'a [Sharer]) -> Option<&'a Sharer> {
    let mut best = SHARE_EXP_DISTANCE * SHARE_EXP_DISTANCE;
    let mut anchor: Option<&'a Sharer> = None;
    for p in people {
        if p.world != npc.0 {
            continue;
        }
        let dx = (p.x - npc.1) as i64;
        let dy = (p.y - npc.2) as i64;
        let d = dx * dx + dy * dy;
        if d < best {
            best = d;
            anchor = Some(p);
        }
    }
    anchor
}

/// Split `exp` of a monster killed at `npc` (world, x, y). `people` is the party, leader first.
pub fn split_kill_exp(exp: i32, npc: (i32, i32, i32), people: &[Sharer], leader: &str, lead_share: &[i32; 5]) -> ShareResult {
    let dist2 = |w: i32, x: i32, y: i32, p: &Sharer| -> Option<i64> {
        (p.world == w).then(|| {
            let (dx, dy) = ((p.x - x) as i64, (p.y - y) as i64);
            dx * dx + dy * dy
        })
    };
    let max2 = SHARE_EXP_DISTANCE * SHARE_EXP_DISTANCE;
    // CalcExp: nearest person to the NPC with distance < 1024 (strict; first found wins a tie).
    let Some(anchor) = nearest_in_range(npc, people) else {
        return ShareResult::default();
    };
    // AddExp: everyone in the anchor's world within 1024 (inclusive) of the anchor.
    let sharers: Vec<&Sharer> = people
        .iter()
        .filter(|p| dist2(anchor.world, anchor.x, anchor.y, p).is_some_and(|d| d <= max2))
        .collect();
    let n = sharers.len() as i64;
    if n <= 1 {
        let exp = if anchor.dead { Vec::new() } else { vec![(anchor.acct.clone(), exp)] };
        return ShareResult { exp, lead: None };
    }
    let total_level: i64 = sharers.iter().map(|p| p.level.max(0) as i64).sum::<i64>().max(1);
    let k = 100 + n * 15;
    let exp64 = exp as i64;
    let shares = sharers
        .iter()
        .filter(|p| !p.dead)
        .map(|p| {
            let pct = (k * p.level.max(0) as i64 / total_level).max(5);
            (p.acct.clone(), (exp64 * pct / 100) as i32)
        })
        .collect();
    // LeadExp = exp * k * LeadExpShare(anchor series) * (L - anchor level) / (L * 10000).
    let lead = sharers.iter().any(|p| p.acct == leader).then(|| {
        let share = lead_share[(anchor.series as usize).min(4)] as i64;
        let gain = exp64 * k * share * (total_level - anchor.level as i64) / (total_level * 10000);
        (leader.to_string(), gain)
    });
    ShareResult { exp: shares, lead }
}

#[cfg(test)]
mod share_tests {
    use super::*;

    fn p(acct: &str, level: i32, x: i32) -> Sharer {
        Sharer { acct: acct.into(), level, series: 1, dead: false, world: 53, x, y: 0 }
    }

    const NPC: (i32, i32, i32) = (53, 0, 0);
    const SHARE: [i32; 5] = [25; 5];

    fn exp_of(r: &ShareResult, acct: &str) -> Option<i32> {
        r.exp.iter().find(|(a, _)| a == acct).map(|(_, e)| *e)
    }

    #[test]
    fn equal_levels_get_65_percent_each() {
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), p("b", 10, 100)], "a", &SHARE);
        assert_eq!(exp_of(&r, "a"), Some(650));
        assert_eq!(exp_of(&r, "b"), Some(650));
    }

    #[test]
    fn level_weights_and_5_percent_floor() {
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), p("b", 30, 0)], "a", &SHARE);
        assert_eq!((exp_of(&r, "a"), exp_of(&r, "b")), (Some(320), Some(970)));
        let r = split_kill_exp(1000, NPC, &[p("a", 1, 0), p("b", 99, 0)], "a", &SHARE);
        assert_eq!((exp_of(&r, "a"), exp_of(&r, "b")), (Some(50), Some(1280)));
    }

    #[test]
    fn share_range_is_inclusive_1024_from_anchor() {
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), p("b", 10, 1023), p("c", 10, 1024), p("d", 10, 1025)], "a", &SHARE);
        // n = 3 (a, b, c): k = 145, each 145 * 10 / 30 = 48%.
        assert_eq!(exp_of(&r, "a"), Some(480));
        assert_eq!(exp_of(&r, "b"), Some(480));
        assert_eq!(exp_of(&r, "c"), Some(480));
        assert_eq!(exp_of(&r, "d"), None);
    }

    #[test]
    fn other_world_does_not_share() {
        let mut b = p("b", 10, 0);
        b.world = 54;
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), b], "a", &SHARE);
        assert_eq!(r.exp, vec![("a".to_string(), 1000)], "alone in range: full EXP");
        assert_eq!(r.lead, None, "n == 1 gives no lead EXP (AddSelfExp path)");
    }

    #[test]
    fn nobody_near_the_npc_gets_nothing() {
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 1024), p("b", 10, 1200)], "a", &SHARE);
        assert_eq!(r, ShareResult::default());
    }

    #[test]
    fn anchor_is_the_member_nearest_to_the_npc() {
        // b is nearest; a is 950 from b (shares), c is 1050 from b but 100 from a (does not share).
        let r = split_kill_exp(1000, NPC, &[p("a", 10, -900), p("b", 10, 50), p("c", 10, -1000)], "a", &SHARE);
        assert!(exp_of(&r, "a").is_some());
        assert!(exp_of(&r, "b").is_some());
        assert_eq!(exp_of(&r, "c"), None);
    }

    #[test]
    fn dead_sharer_counts_but_gets_nothing() {
        let mut b = p("b", 10, 0);
        b.dead = true;
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), b], "a", &SHARE);
        assert_eq!(r.exp, vec![("a".to_string(), 650)]);
    }

    #[test]
    fn leader_lead_exp_uses_anchor_series_and_level() {
        // Anchor a (leader, level 10): 1000 * 130 * 25 * (20 - 10) / (20 * 10000) = 162.
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), p("b", 10, 100)], "a", &SHARE);
        assert_eq!(r.lead, Some(("a".to_string(), 162)));
        // Anchor b (level 30): 1000 * 130 * 25 * (40 - 30) / (40 * 10000) = 81.
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 300), p("b", 30, 0)], "a", &SHARE);
        assert_eq!(r.lead, Some(("a".to_string(), 81)));
        // Leader out of range: no lead EXP.
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 5000), p("b", 10, 0), p("c", 10, 0)], "a", &SHARE);
        assert_eq!(r.lead, None);
        assert_eq!(exp_of(&r, "a"), None);
    }
}
