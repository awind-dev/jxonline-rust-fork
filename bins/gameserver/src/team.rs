//! Party (Tổ đội) rules, copied from the original `KPlayerTeam.cpp` / `KPlayer.cpp`.
//!
//! This module holds only party state and rules. It does not touch `World`, roles or sockets:
//! every operation returns [`Effect`]s that the caller applies (send a line, change `cur_camp`,
//! send a party snapshot). Players are keyed by account name; the protocol id is `fnv1a(account)`.
//!
//! Spec: docs/spec/to-doi-party-spec.md (R1-R5, R7).

use std::collections::HashMap;
use std::str::SplitWhitespace;
use std::time::{Duration, Instant};

use crate::bot::fnv1a;
use crate::listen::{Account, World};
use crate::player::PlayerTables;

/// `MAX_TEAM_MEMBER` in `GameDataDef.h`: members, leader not included.
pub const MAX_TEAM_MEMBER: usize = 7;

/// Least time between two invites of one inviter. Stops invite spam on nearby players.
pub const INVITE_INTERVAL: Duration = Duration::from_secs(1);

/// Camp value of `camp_begin` (newbie camp).
pub const CAMP_NEWBIE: i32 = 0;

/// What the party rules need to know about one player.
#[derive(Clone, Debug)]
pub struct Facts {
    pub name: String,
    /// Base camp (`RoleData.camp`).
    pub camp: i32,
    /// Members this player can lead (`PlayerTables::lead_member_count(lead_level)`).
    pub lead_cap: i32,
}

/// One change the caller must apply after a party operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Send one protocol line (no trailing newline) to this account.
    Line(String, String),
    /// Set `cur_camp` of this account to the given camp.
    SetCamp(String, i32),
    /// Set `cur_camp` back to the account's own `camp` (RestoreCurrentCamp).
    RestoreCamp(String),
    /// Send the full party snapshot to every person of this party.
    Snapshot(u32),
    /// Send `team_none` to this account.
    NoTeam(String),
}

/// A refused party operation: `code` goes into `fail <code>`, `text` is the Vietnamese message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamError {
    pub code: &'static str,
    pub text: String,
}

fn err(code: &'static str, text: impl Into<String>) -> TeamError {
    TeamError { code, text: text.into() }
}

#[derive(Clone, Debug)]
pub struct Team {
    pub id: u32,
    pub leader: String,
    /// Members in join order (leader not included).
    pub members: Vec<String>,
    /// Ring of the last invites (`m_nInviteList`, size `MAX_TEAM_MEMBER`).
    invites: [Option<String>; MAX_TEAM_MEMBER],
    invite_pos: usize,
}

impl Team {
    /// Leader first, then members in join order.
    pub fn people(&self) -> Vec<String> {
        let mut v = Vec::with_capacity(self.members.len() + 1);
        v.push(self.leader.clone());
        v.extend(self.members.iter().cloned());
        v
    }

    fn has_invite(&self, acct: &str) -> bool {
        self.invites.iter().flatten().any(|a| a == acct)
    }

    fn drop_invite(&mut self, acct: &str) {
        for slot in self.invites.iter_mut() {
            if slot.as_deref() == Some(acct) {
                *slot = None;
            }
        }
    }
}

#[derive(Default)]
pub struct TeamManager {
    next_id: u32,
    pub teams: Vec<Team>,
    /// Last snapshot content per party: leader cap and (account, level, world) of each person.
    /// A change triggers a new snapshot.
    sigs: HashMap<u32, Signature>,
    /// Time of the last accepted `team_invite` per inviter ([`INVITE_INTERVAL`]).
    last_invite: HashMap<String, Instant>,
}

/// Protocol name: spaces become `_`, as in `trade.rs`.
pub fn wire_name(s: &str) -> String {
    s.replace(' ', "_").replace(['\r', '\n'], "_")
}

/// Member cap of a leader: `min(MAX_TEAM_MEMBER, lead_cap)` (KTeam::CalcCaptainPower + CheckFull).
pub fn member_cap(leader: &Facts) -> usize {
    (leader.lead_cap.max(0) as usize).min(MAX_TEAM_MEMBER)
}

impl TeamManager {
    pub fn team_of(&self, acct: &str) -> Option<&Team> {
        self.teams.iter().find(|t| t.leader == acct || t.members.iter().any(|m| m == acct))
    }

    pub fn team_by_id(&self, id: u32) -> Option<&Team> {
        self.teams.iter().find(|t| t.id == id)
    }

    fn index_of(&self, acct: &str) -> Option<usize> {
        self.teams.iter().position(|t| t.leader == acct || t.members.iter().any(|m| m == acct))
    }

    fn led_by(&self, leader: &str) -> Result<usize, TeamError> {
        self.teams
            .iter()
            .position(|t| t.leader == leader)
            .ok_or_else(|| err("team_not_leader", "Chỉ đội trưởng mới làm được việc này."))
    }

    fn alloc_id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.next_id
    }

    /// `team_invite`: creates the party when the inviter has none (UiGame.cpp ACTION_INVITETEAM),
    /// then records the invite and asks the target (KPlayerTeam::InviteAdd).
    pub fn invite(
        &mut self,
        inviter: &str,
        target: &str,
        facts: &dyn Fn(&str) -> Option<Facts>,
    ) -> Result<Vec<Effect>, TeamError> {
        if inviter == target {
            return Err(err("team_self", "Không thể tự mời chính mình."));
        }
        let no_target = || err("no_target", "Không tìm thấy người chơi đó.");
        let inviter_facts = facts(inviter).ok_or_else(no_target)?;
        let target_facts = facts(target).ok_or_else(no_target)?;
        let full = || err("team_full", "Đội ngũ đã đủ người.");
        let mut fx = Vec::new();
        let idx = match self.index_of(inviter) {
            Some(i) => {
                let t = &self.teams[i];
                if t.leader != inviter {
                    return Err(err("team_not_leader", "Chỉ đội trưởng mới có thể mời người vào nhóm."));
                }
                if t.members.iter().any(|m| m == target) {
                    return Err(err("team_already", format!("[{}] đã ở trong đội ngũ.", target_facts.name)));
                }
                if t.members.len() >= member_cap(&inviter_facts) {
                    return Err(full());
                }
                i
            }
            None => {
                if member_cap(&inviter_facts) == 0 {
                    return Err(full());
                }
                // KPlayerTeam::CreateTeam: the new leader keeps the own camp.
                let id = self.alloc_id();
                self.teams.push(Team {
                    id,
                    leader: inviter.to_string(),
                    members: Vec::new(),
                    invites: Default::default(),
                    invite_pos: 0,
                });
                fx.push(Effect::RestoreCamp(inviter.to_string()));
                fx.push(Effect::Snapshot(id));
                self.teams.len() - 1
            }
        };
        let t = &mut self.teams[idx];
        t.drop_invite(target);
        t.invites[t.invite_pos] = Some(target.to_string());
        t.invite_pos = (t.invite_pos + 1) % MAX_TEAM_MEMBER;
        fx.push(Effect::Line(
            target.to_string(),
            format!("team_invited {} {}", fnv1a(inviter), wire_name(&inviter_facts.name)),
        ));
        fx.push(Effect::Line(
            inviter.to_string(),
            format!("msg Đã gửi lời mời vào nhóm tới [{}].", target_facts.name),
        ));
        Ok(fx)
    }

    /// `team_reply`: the target answers the invite of `leader` (KPlayerTeam::GetInviteReply).
    pub fn reply(
        &mut self,
        target: &str,
        leader: &str,
        accept: bool,
        facts: &dyn Fn(&str) -> Option<Facts>,
    ) -> Result<Vec<Effect>, TeamError> {
        let no_invite = || err("team_no_invite", "Lời mời vào nhóm không còn hiệu lực.");
        let idx = self
            .teams
            .iter()
            .position(|t| t.leader == leader && t.has_invite(target))
            .ok_or_else(no_invite)?;
        let target_facts = facts(target).ok_or_else(no_invite)?;
        let leader_facts = facts(leader).ok_or_else(no_invite)?;
        if !accept {
            self.teams[idx].drop_invite(target);
            return Ok(vec![Effect::Line(
                leader.to_string(),
                format!("msg [{}] từ chối lời mời vào nhóm.", target_facts.name),
            )]);
        }
        let team_id = self.teams[idx].id;
        if self.teams[idx].members.len() >= member_cap(&leader_facts) {
            return Err(err("team_full", "Đội ngũ đã đủ người."));
        }
        // KTeam::CheckAddCondition.
        if target_facts.camp != CAMP_NEWBIE && leader_facts.camp == CAMP_NEWBIE {
            return Err(err("team_camp", "Không thể gia nhập đội ngũ của người mới nhập giang hồ."));
        }
        let mut fx = Vec::new();
        // Auto-leave the old party (may dismiss it when the target leads it).
        if self.index_of(target).is_some() {
            fx.extend(self.leave(target, facts));
        }
        let idx = self.teams.iter().position(|t| t.id == team_id).ok_or_else(no_invite)?;
        let t = &mut self.teams[idx];
        t.drop_invite(target);
        let joined = format!("msg [{}] đã gia nhập đội ngũ.", target_facts.name);
        for p in t.people() {
            fx.push(Effect::Line(p, joined.clone()));
        }
        t.members.push(target.to_string());
        fx.push(Effect::SetCamp(target.to_string(), leader_facts.camp));
        fx.push(Effect::Line(
            target.to_string(),
            format!("msg Bạn đã gia nhập đội ngũ của [{}].", leader_facts.name),
        ));
        fx.push(Effect::Snapshot(team_id));
        Ok(fx)
    }

    /// `team_leave` or disconnect (KPlayer::LeaveTeam + KTeam::DeleteMember). The leader leaving dismisses.
    pub fn leave(&mut self, acct: &str, facts: &dyn Fn(&str) -> Option<Facts>) -> Vec<Effect> {
        let Some(idx) = self.index_of(acct) else {
            return Vec::new();
        };
        if self.teams[idx].leader == acct {
            return self.dismiss_at(idx);
        }
        let name = facts(acct).map(|f| f.name).unwrap_or_else(|| acct.to_string());
        let t = &mut self.teams[idx];
        t.members.retain(|m| m != acct);
        let mut fx = vec![
            Effect::RestoreCamp(acct.to_string()),
            Effect::NoTeam(acct.to_string()),
            Effect::Line(acct.to_string(), "msg Bạn đã rời khỏi đội ngũ.".to_string()),
        ];
        let left = format!("msg [{name}] đã rời khỏi đội ngũ.");
        for p in t.people() {
            fx.push(Effect::Line(p, left.clone()));
        }
        fx.push(Effect::Snapshot(t.id));
        fx
    }

    fn dismiss_at(&mut self, idx: usize) -> Vec<Effect> {
        let t = self.teams.remove(idx);
        let mut fx = Vec::new();
        for p in t.people() {
            fx.push(Effect::Line(p.clone(), "msg Đội ngũ đã giải tán.".to_string()));
            fx.push(Effect::RestoreCamp(p.clone()));
            fx.push(Effect::NoTeam(p));
        }
        fx
    }

    /// `team_dismiss` (KPlayer::TeamDismiss).
    pub fn dismiss(&mut self, leader: &str) -> Result<Vec<Effect>, TeamError> {
        let idx = self.led_by(leader)?;
        Ok(self.dismiss_at(idx))
    }

    /// `team_kick` (KPlayer::TeamKickOne).
    pub fn kick(
        &mut self,
        leader: &str,
        target: &str,
        facts: &dyn Fn(&str) -> Option<Facts>,
    ) -> Result<Vec<Effect>, TeamError> {
        let idx = self.led_by(leader)?;
        let t = &mut self.teams[idx];
        if !t.members.iter().any(|m| m == target) {
            return Err(err("team_not_member", "Người này không ở trong đội ngũ."));
        }
        let name = facts(target).map(|f| f.name).unwrap_or_else(|| target.to_string());
        let msg = format!("msg [{name}] bị trục xuất khỏi đội ngũ.");
        let mut fx = vec![Effect::Line(target.to_string(), msg.clone())];
        t.members.retain(|m| m != target);
        for p in t.people() {
            fx.push(Effect::Line(p, msg.clone()));
        }
        fx.push(Effect::RestoreCamp(target.to_string()));
        fx.push(Effect::NoTeam(target.to_string()));
        fx.push(Effect::Snapshot(t.id));
        Ok(fx)
    }

    /// `team_captain` (KPlayer::TeamChangeCaptain).
    pub fn change_leader(
        &mut self,
        leader: &str,
        target: &str,
        facts: &dyn Fn(&str) -> Option<Facts>,
    ) -> Result<Vec<Effect>, TeamError> {
        let idx = self.led_by(leader)?;
        let Some(slot) = self.teams[idx].members.iter().position(|m| m == target) else {
            return Err(err("team_not_member", "Người này không ở trong đội ngũ."));
        };
        let no_target = || err("no_target", "Không tìm thấy người chơi đó.");
        let leader_facts = facts(leader).ok_or_else(no_target)?;
        let target_facts = facts(target).ok_or_else(no_target)?;
        if target_facts.camp == CAMP_NEWBIE && leader_facts.camp != CAMP_NEWBIE {
            return Err(err("team_camp", "Không thể giao quyền đội trưởng cho người mới nhập giang hồ."));
        }
        let t = &mut self.teams[idx];
        if t.members.len() > member_cap(&target_facts) {
            return Err(err(
                "team_cap_low",
                format!("[{}] không đủ thống lĩnh để làm đội trưởng.", target_facts.name),
            ));
        }
        t.members[slot] = leader.to_string();
        t.leader = target.to_string();
        t.invites = Default::default();
        t.invite_pos = 0;
        let mut fx = vec![Effect::RestoreCamp(target.to_string())];
        for m in &t.members {
            fx.push(Effect::SetCamp(m.clone(), target_facts.camp));
        }
        let msg = format!("msg [{}] trở thành đội trưởng.", target_facts.name);
        for p in t.people() {
            fx.push(Effect::Line(p, msg.clone()));
        }
        fx.push(Effect::Snapshot(t.id));
        Ok(fx)
    }
}

// ---------------------------------------------------------------------------
// Kill EXP share (spec R6): KNpcDeathCalcExp::CalcExp + KPlayer::AddExp.
// ---------------------------------------------------------------------------

/// `PLAYER_SHARE_EXP_DISTANCE` in `GameDataDef.h`, in scene units.
pub const SHARE_EXP_DISTANCE: i64 = 768;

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

/// Split `exp` of a monster killed at `npc` (world, x, y). `people` is the party, leader first.
pub fn split_kill_exp(exp: i32, npc: (i32, i32, i32), people: &[Sharer], leader: &str, lead_share: &[i32; 5]) -> ShareResult {
    let dist2 = |w: i32, x: i32, y: i32, p: &Sharer| -> Option<i64> {
        (p.world == w).then(|| {
            let (dx, dy) = ((p.x - x) as i64, (p.y - y) as i64);
            dx * dx + dy * dy
        })
    };
    let max2 = SHARE_EXP_DISTANCE * SHARE_EXP_DISTANCE;
    // CalcExp: nearest person to the NPC with distance < 768 (strict; first found wins a tie).
    let mut anchor: Option<&Sharer> = None;
    let mut best = max2;
    for p in people {
        if let Some(d) = dist2(npc.0, npc.1, npc.2, p) {
            if d < best {
                best = d;
                anchor = Some(p);
            }
        }
    }
    let Some(anchor) = anchor else {
        return ShareResult::default();
    };
    // AddExp: everyone in the anchor's world within 768 (inclusive) of the anchor.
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
    fn share_range_is_inclusive_768_from_anchor() {
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 0), p("b", 10, 767), p("c", 10, 768), p("d", 10, 769)], "a", &SHARE);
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
        let r = split_kill_exp(1000, NPC, &[p("a", 10, 768), p("b", 10, 900)], "a", &SHARE);
        assert_eq!(r, ShareResult::default());
    }

    #[test]
    fn anchor_is_the_member_nearest_to_the_npc() {
        // b is nearest; a is 700 from b (shares), c is 800 from b but 100 from a (does not share).
        let r = split_kill_exp(1000, NPC, &[p("a", 10, -650), p("b", 10, 50), p("c", 10, -750)], "a", &SHARE);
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

// ---------------------------------------------------------------------------
// Server glue: apply effects to roles, protocol commands, disconnect, tick.
// ---------------------------------------------------------------------------

/// Rules facts of an online player.
pub fn facts_of(accounts: &HashMap<String, Account>, tables: &PlayerTables, acct: &str) -> Option<Facts> {
    let role = accounts.get(acct)?.role.as_ref()?;
    Some(Facts {
        name: role.name.clone(),
        camp: role.stats.camp,
        lead_cap: tables.lead_member_count(role.stats.lead_level),
    })
}

type Signature = (usize, Vec<(String, i32, i32)>);

/// Leader member cap (it follows the leader's lead level) and what each `team_member` line shows.
fn signature(accounts: &HashMap<String, Account>, tables: &PlayerTables, team: &Team) -> Signature {
    let cap = facts_of(accounts, tables, &team.leader).map(|f| member_cap(&f)).unwrap_or(0);
    let people = team
        .people()
        .into_iter()
        .map(|p| {
            let (level, world) = accounts
                .get(&p)
                .and_then(|a| a.role.as_ref())
                .map(|r| (r.stats.level, r.world))
                .unwrap_or((0, 0));
            (p, level, world)
        })
        .collect();
    (cap, people)
}

/// `team_begin` .. `team_end` lines of `team`, and the signature they show.
fn snapshot_lines(accounts: &HashMap<String, Account>, tables: &PlayerTables, team: &Team) -> (Signature, Vec<String>) {
    let sig = signature(accounts, tables, team);
    let mut lines = vec![format!("team_begin {} {}", team.id, sig.0)];
    for p in team.people() {
        if let Some(r) = accounts.get(&p).and_then(|a| a.role.as_ref()) {
            lines.push(format!(
                "team_member {} {} {} {} {}",
                fnv1a(&p),
                r.stats.level,
                u8::from(p == team.leader),
                r.world,
                wire_name(&r.name)
            ));
        }
    }
    lines.push("team_end".to_string());
    (sig, lines)
}

/// Send the full snapshot of party `id` to every person in it.
fn send_snapshot(accounts: &mut HashMap<String, Account>, teams: &mut TeamManager, tables: &PlayerTables, id: u32) {
    let Some(team) = teams.team_by_id(id).cloned() else {
        return;
    };
    let (sig, lines) = snapshot_lines(accounts, tables, &team);
    teams.sigs.insert(id, sig);
    for p in team.people() {
        if let Some(r) = accounts.get_mut(&p).and_then(|a| a.role.as_mut()) {
            r.team_id = id;
            r.pending_events.extend(lines.iter().cloned());
        }
    }
}

/// Apply rule effects to roles: queue lines, change camps, send snapshots.
pub fn apply(accounts: &mut HashMap<String, Account>, teams: &mut TeamManager, tables: &PlayerTables, fx: Vec<Effect>) {
    for e in fx {
        match e {
            Effect::Snapshot(id) => send_snapshot(accounts, teams, tables, id),
            Effect::Line(acct, line) => {
                if let Some(r) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) {
                    r.pending_events.push(line);
                }
            }
            Effect::SetCamp(acct, camp) => {
                if let Some(r) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) {
                    r.stats.cur_camp = camp;
                    r.stat_dirty = true;
                }
            }
            Effect::RestoreCamp(acct) => {
                if let Some(r) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) {
                    r.stats.cur_camp = r.stats.camp;
                    r.stat_dirty = true;
                }
            }
            Effect::NoTeam(acct) => {
                if let Some(r) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) {
                    r.team_id = 0;
                    r.pending_events.push("team_none".to_string());
                }
            }
        }
    }
    teams.sigs.retain(|id, _| teams.teams.iter().any(|t| t.id == *id));
}

fn find_player(accounts: &HashMap<String, Account>, hash: u32) -> Option<String> {
    accounts
        .iter()
        .find(|(k, a)| a.role.is_some() && fnv1a(k) == hash)
        .map(|(k, _)| k.clone())
}

/// `FindAroundPlayer`: same world and within the 3x3 regions around the inviter.
fn around(a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
    let ((ax, ay), ..) = jx_data::locate_with_offset(a.1, a.2);
    let ((bx, by), ..) = jx_data::locate_with_offset(b.1, b.2);
    a.0 == b.0 && (ax - bx).abs() <= 1 && (ay - by).abs() <= 1
}

/// The `msg` line comes first: the client stops reading a reply at `fail`.
fn fail(code: &str, text: &str) -> String {
    format!("msg {text}\nfail {code}\n")
}

/// One `team_*` command from `name`. Lock-free core of [`command`].
pub fn handle(
    accounts: &mut HashMap<String, Account>,
    teams: &mut TeamManager,
    tables: &PlayerTables,
    name: &str,
    verb: &str,
    parts: &mut SplitWhitespace,
    now: Instant,
) -> String {
    let Some(me) = accounts.get(name).and_then(|a| a.role.as_ref()) else {
        return "fail enter first\n".to_string();
    };
    let my_pos = (me.world, me.x, me.y);
    let target_of = |parts: &mut SplitWhitespace| -> Result<String, String> {
        let Some(hash) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
            return Err(format!("fail {verb} <player_id>\n"));
        };
        find_player(accounts, hash).ok_or_else(|| fail("no_target", "Không tìm thấy người chơi đó."))
    };
    let result = match verb {
        "team_invite" => {
            if teams.last_invite.get(name).is_some_and(|&at| now < at + INVITE_INTERVAL) {
                return fail("team_wait", "Thao tác quá nhanh, hãy đợi một giây.");
            }
            let target = match target_of(parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let t = accounts[&target].role.as_ref().map(|r| (r.world, r.x, r.y)).unwrap_or_default();
            if !around(my_pos, t) {
                return fail("team_too_far", "Người chơi đó ở quá xa.");
            }
            let result = teams.invite(name, &target, &|a| facts_of(accounts, tables, a));
            if result.is_ok() {
                teams.last_invite.insert(name.to_string(), now);
            }
            result
        }
        "team_reply" => {
            let leader = match target_of(parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let accept = parts.next() == Some("1");
            teams.reply(name, &leader, accept, &|a| facts_of(accounts, tables, a))
        }
        "team_leave" => Ok(teams.leave(name, &|a| facts_of(accounts, tables, a))),
        "team_dismiss" => teams.dismiss(name),
        "team_kick" | "team_captain" => {
            let target = match target_of(parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let facts = |a: &str| facts_of(accounts, tables, a);
            if verb == "team_kick" {
                teams.kick(name, &target, &facts)
            } else {
                teams.change_leader(name, &target, &facts)
            }
        }
        _ => return format!("fail unknown {verb}\n"),
    };
    match result {
        Err(e) => fail(e.code, &e.text),
        Ok(fx) => {
            apply(accounts, teams, tables, fx);
            let mut out = String::new();
            if let Some(r) = accounts.get_mut(name).and_then(|a| a.role.as_mut()) {
                for l in r.pending_events.drain(..) {
                    out.push_str(&l);
                    out.push('\n');
                }
            }
            out.push_str(&format!("ok {verb}\n"));
            out
        }
    }
}

pub fn command(world: &World, name: &str, verb: &str, parts: &mut SplitWhitespace) -> String {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut teams = world.teams.lock().expect("teams");
    handle(&mut accounts, &mut teams, &world.player_tables, name, verb, parts, Instant::now())
}

/// Disconnect or role switch: same as leave (spec R5).
pub fn leave_all(accounts: &mut HashMap<String, Account>, teams: &mut TeamManager, tables: &PlayerTables, acct: &str) {
    let fx = teams.leave(acct, &|a| facts_of(accounts, tables, a));
    apply(accounts, teams, tables, fx);
    teams.last_invite.remove(acct);
}

/// Disconnect, role switch or Lua `LeaveTeam()`: leave the party (spec R5).
pub fn leave_party(world: &World, acct: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut teams = world.teams.lock().expect("teams");
    leave_all(&mut accounts, &mut teams, &world.player_tables, acct);
}

/// Queue the snapshot of `acct`'s party for `acct` only (same role entered again on a new socket).
pub fn resend_snapshot(accounts: &mut HashMap<String, Account>, teams: &TeamManager, tables: &PlayerTables, acct: &str) {
    let Some(team) = teams.team_of(acct) else {
        return;
    };
    let (_, lines) = snapshot_lines(accounts, tables, team);
    if let Some(r) = accounts.get_mut(acct).and_then(|a| a.role.as_mut()) {
        r.team_id = team.id;
        r.pending_events.extend(lines);
    }
}

/// [`resend_snapshot`] with the locks (`accounts` -> `teams`).
pub fn on_enter_same_role(world: &World, acct: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let teams = world.teams.lock().expect("teams");
    resend_snapshot(&mut accounts, &teams, &world.player_tables, acct);
}

/// Once per second: drop offline people, resend snapshots on level/map change, send member HP.
pub fn tick_once(accounts: &mut HashMap<String, Account>, teams: &mut TeamManager, tables: &PlayerTables) {
    let offline: Vec<String> = teams
        .teams
        .iter()
        .flat_map(|t| t.people())
        .filter(|p| accounts.get(p).and_then(|a| a.role.as_ref()).is_none())
        .collect();
    for p in offline {
        leave_all(accounts, teams, tables, &p);
    }
    let changed: Vec<u32> = teams
        .teams
        .iter()
        .filter(|t| teams.sigs.get(&t.id) != Some(&signature(accounts, tables, t)))
        .map(|t| t.id)
        .collect();
    for id in changed {
        send_snapshot(accounts, teams, tables, id);
    }
    for t in &teams.teams {
        let people = t.people();
        let hp: Vec<(String, String)> = people
            .iter()
            .filter_map(|p| {
                let r = accounts.get(p)?.role.as_ref()?;
                Some((
                    p.clone(),
                    format!("team_hp {} {} {} {}", fnv1a(p), r.stats.life.max(0), r.stats.life_max, r.world),
                ))
            })
            .collect();
        for p in &people {
            if let Some(r) = accounts.get_mut(p).and_then(|a| a.role.as_mut()) {
                r.pending_events.extend(hp.iter().filter(|(q, _)| q != p).map(|(_, l)| l.clone()));
            }
        }
    }
}

pub fn tick(world: &World, now: u64) {
    if now % 18 != 0 {
        return;
    }
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut teams = world.teams.lock().expect("teams");
    tick_once(&mut accounts, &mut teams, &world.player_tables);
}

/// Party EXP for a kill by `killer` (spec R6). `None` when the killer has no party (solo path).
/// Otherwise gives every sharer the EXP, queues their messages and the leader's `lead` line,
/// and returns the killer's own `(gained, levels)` (`(0, 0)` when the killer got nothing).
pub fn share_kill_exp(
    accounts: &mut HashMap<String, Account>,
    teams: &TeamManager,
    tables: &PlayerTables,
    killer: &str,
    exp: i32,
    npc_level: i32,
    npc: (i32, i32, i32),
) -> Option<(i32, i32)> {
    let team = teams.team_of(killer)?;
    let people: Vec<Sharer> = team
        .people()
        .into_iter()
        .filter_map(|p| {
            let r = accounts.get(&p)?.role.as_ref()?;
            Some(Sharer {
                level: r.stats.level,
                series: r.stats.series,
                dead: r.stats.is_dead(),
                world: r.world,
                x: r.x,
                y: r.y,
                acct: p,
            })
        })
        .collect();
    let split = split_kill_exp(exp, npc, &people, &team.leader, &tables.lead_exp_share);
    let mut killer_result = (0, 0);
    for (acct, raw) in split.exp {
        let Some(r) = accounts.get_mut(&acct).and_then(|a| a.role.as_mut()) else {
            continue;
        };
        let (gained, levels) = r.stats.add_combat_exp(raw, npc_level, tables);
        if acct == killer {
            killer_result = (gained, levels);
            continue;
        }
        if gained > 0 {
            r.pending_events.push(format!("msg Nhận được {gained} điểm kinh nghiệm."));
        }
        if levels > 0 {
            r.pending_events.push(format!("msg Chúc mừng bạn đã lên cấp {}!", r.stats.level));
        }
        r.stat_dirty = true;
    }
    if let Some((leader, gain)) = split.lead {
        if let Some(r) = accounts.get_mut(&leader).and_then(|a| a.role.as_mut()) {
            if r.stats.add_lead_exp(gain, tables) {
                r.pending_events.push(r.stats.lead_line(tables).trim_end().to_string());
            }
        }
    }
    Some(killer_result)
}

#[cfg(test)]
mod glue_tests {
    use super::*;
    use std::time::{Duration, Instant};
    use crate::listen::Role;
    use crate::player::CharacterStats;
    use jx_data::DataRoot;
    use std::path::Path;

    fn tables() -> Option<PlayerTables> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok().map(|r| PlayerTables::load(&r))
    }

    fn role(name: &str, tables: &PlayerTables, world: i32, x: i32, y: i32, camp: i32) -> Role {
        let mut stats = CharacterStats::new_wood(tables);
        stats.camp = camp;
        stats.cur_camp = camp;
        stats.life = stats.life_max;
        Role {
            name: name.into(),
            world,
            x,
            y,
            stats,
            stat_dirty: false,
            inv_dirty: false,
            last_combat_tick: 0,
            last_trap_id: 0,
            dialog: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            open_box_at: None,
            open_shop_at: None,
            open_shop_id: 0,
            open_ktc: false,
            active_aura: None,
            last_move_at: None,
            last_attack_at: None,
            team_id: 0,
        }
    }

    fn accounts(tables: &PlayerTables, list: &[(&str, i32, i32, i32, i32)]) -> HashMap<String, Account> {
        list.iter()
            .map(|&(acct, world, x, y, camp)| {
                (
                    acct.to_string(),
                    Account {
                        password: String::new(),
                        role: Some(role(&format!("Role {acct}"), tables, world, x, y, camp)),
                        active_session: Some(1),
                    },
                )
            })
            .collect()
    }

    fn run(
        acc: &mut HashMap<String, Account>,
        teams: &mut TeamManager,
        tables: &PlayerTables,
        name: &str,
        verb: &str,
        args: &str,
    ) -> String {
        handle(acc, teams, tables, name, verb, &mut args.split_whitespace(), clock())
    }

    /// Test clock that moves 2 s on each call, so the invite interval blocks only where a test asks.
    fn clock() -> Instant {
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        static STEP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = STEP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        *START.get_or_init(Instant::now) + Duration::from_secs(2 * n)
    }

    /// Last reply line: `ok <verb>` or `fail <code>`.
    fn last(reply: &str) -> &str {
        reply.lines().last().unwrap_or("")
    }

    fn drain(acc: &mut HashMap<String, Account>, who: &str) -> Vec<String> {
        acc.get_mut(who).unwrap().role.as_mut().unwrap().pending_events.drain(..).collect()
    }

    fn r<'a>(acc: &'a HashMap<String, Account>, who: &str) -> &'a Role {
        acc.get(who).unwrap().role.as_ref().unwrap()
    }

    #[test]
    fn invite_accept_kick_flow_sends_lines_and_moves_camps() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 2), ("b", 53, 1300, 2300, 3)]);
        let mut teams = TeamManager::default();
        let (ida, idb) = (fnv1a("a"), fnv1a("b"));

        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", &idb.to_string());
        assert!(!last(&reply).starts_with("fail"), "{reply}");
        assert!(reply.contains("team_begin "), "leader gets the new party snapshot: {reply}");
        assert_eq!(drain(&mut acc, "b"), vec![format!("team_invited {ida} Role_a")]);

        let reply = run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{ida} 1"));
        assert!(reply.contains(&format!("team_member {ida} 1 1 53 Role_a")), "{reply}");
        assert!(reply.contains(&format!("team_member {idb} 1 0 53 Role_b")), "{reply}");
        assert!(reply.contains("team_end"));
        let a_lines = drain(&mut acc, "a");
        let cap = t.lead_member_count(1);
        assert!(a_lines.contains(&format!("team_begin {} {cap}", r(&acc, "a").team_id)), "{a_lines:?}");
        assert_ne!(r(&acc, "b").team_id, 0);
        assert_eq!(r(&acc, "b").team_id, r(&acc, "a").team_id);
        assert_eq!(r(&acc, "b").stats.cur_camp, 2);
        // Save while in a party writes the own camp.
        assert_eq!(r(&acc, "b").to_role_data("b").cur_camp, 3);

        let reply = run(&mut acc, &mut teams, &t, "a", "team_kick", &idb.to_string());
        assert!(!last(&reply).starts_with("fail"), "{reply}");
        let b_lines = drain(&mut acc, "b");
        assert!(b_lines.contains(&"team_none".to_string()), "{b_lines:?}");
        assert_eq!(r(&acc, "b").team_id, 0);
        assert_eq!(r(&acc, "b").stats.cur_camp, 3);
    }

    #[test]
    fn invite_needs_target_in_3x3_regions_of_same_world() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(
            &t,
            &[
                ("a", 53, 1000, 2000, 1),
                ("near", 53, 1000 + 512, 2000 + 1024, 1),
                ("far", 53, 1000 + 2 * 512, 2000, 1),
                ("other", 54, 1000, 2000, 1),
            ],
        );
        let mut teams = TeamManager::default();
        for who in ["far", "other"] {
            let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a(who).to_string());
            assert_eq!(last(&reply), "fail team_too_far", "{who}: {reply}");
        }
        assert!(teams.team_of("a").is_none(), "a failed invite creates no party");
        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("near").to_string());
        assert!(!last(&reply).starts_with("fail"), "{reply}");
        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", "12345");
        assert_eq!(last(&reply), "fail no_target", "{reply}");
        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", "");
        assert_eq!(last(&reply), "fail team_invite <player_id>", "{reply}");
    }

    #[test]
    fn rule_errors_reply_fail_and_message() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 0), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        let reply = run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        assert_eq!(
            reply,
            "msg Không thể gia nhập đội ngũ của người mới nhập giang hồ.\nfail team_camp\n",
            "the message comes before fail, so the client reads it with this reply"
        );
        let reply = run(&mut acc, &mut teams, &t, "b", "team_dismiss", "");
        assert_eq!(last(&reply), "fail team_not_leader", "{reply}");
    }

    #[test]
    fn leader_disconnect_dismisses_and_member_disconnect_removes_only_member() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1), ("c", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        for who in ["b", "c"] {
            run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a(who).to_string());
            run(&mut acc, &mut teams, &t, who, "team_reply", &format!("{} 1", fnv1a("a")));
        }
        leave_all(&mut acc, &mut teams, &t, "c");
        assert_eq!(teams.team_of("a").unwrap().people().len(), 2);
        assert_eq!(r(&acc, "c").team_id, 0);
        drain(&mut acc, "b");
        leave_all(&mut acc, &mut teams, &t, "a");
        assert!(teams.team_of("b").is_none());
        assert!(drain(&mut acc, "b").contains(&"team_none".to_string()));
        assert_eq!(r(&acc, "b").team_id, 0);
    }

    #[test]
    fn tick_sends_hp_and_resnapshots_on_level_or_map_change() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "a");
        drain(&mut acc, "b");

        tick_once(&mut acc, &mut teams, &t);
        let b = r(&acc, "b");
        let hp_line = format!("team_hp {} {} {} 53", fnv1a("b"), b.stats.life, b.stats.life_max);
        let a_lines = drain(&mut acc, "a");
        assert_eq!(a_lines, vec![hp_line], "only HP, no snapshot when nothing changed");

        acc.get_mut("b").unwrap().role.as_mut().unwrap().stats.level = 2;
        tick_once(&mut acc, &mut teams, &t);
        let a_lines = drain(&mut acc, "a");
        assert!(a_lines.iter().any(|l| l == &format!("team_member {} 2 0 53 Role_b", fnv1a("b"))), "{a_lines:?}");

        // An account without a role (offline) is removed.
        acc.get_mut("b").unwrap().role = None;
        tick_once(&mut acc, &mut teams, &t);
        assert_eq!(teams.team_of("a").unwrap().people().len(), 1);
    }

    #[test]
    fn invites_are_limited_to_one_per_second_per_inviter() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1), ("c", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        let t0 = clock();
        let invite = |acc: &mut HashMap<String, Account>, teams: &mut TeamManager, who: &str, at: Instant| {
            handle(acc, teams, &t, "a", "team_invite", &mut fnv1a(who).to_string().split_whitespace(), at)
        };
        assert_eq!(last(&invite(&mut acc, &mut teams, "b", t0)), "ok team_invite");
        let reply = invite(&mut acc, &mut teams, "c", t0 + Duration::from_millis(500));
        assert_eq!(reply, "msg Thao tác quá nhanh, hãy đợi một giây.\nfail team_wait\n");
        assert!(drain(&mut acc, "c").is_empty(), "no prompt for c");
        assert_eq!(last(&invite(&mut acc, &mut teams, "c", t0 + INVITE_INTERVAL)), "ok team_invite");
        // Leaving forgets the inviter's time.
        leave_all(&mut acc, &mut teams, &t, "a");
        assert!(teams.last_invite.is_empty());
    }

    #[test]
    fn resend_snapshot_gives_one_player_the_party() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "a");
        drain(&mut acc, "b");
        // Same role entered again on a new socket: only that client needs the party.
        resend_snapshot(&mut acc, &teams, &t, "b");
        let id = r(&acc, "b").team_id;
        let b_lines = drain(&mut acc, "b");
        assert_eq!(b_lines.first(), Some(&format!("team_begin {id} {}", t.lead_member_count(1))));
        assert_eq!(b_lines.last().map(String::as_str), Some("team_end"));
        assert!(drain(&mut acc, "a").is_empty());
        // No party: nothing to send.
        let mut solo = accounts(&t, &[("z", 53, 0, 0, 1)]);
        resend_snapshot(&mut solo, &teams, &t, "z");
        assert!(drain(&mut solo, "z").is_empty());
    }

    #[test]
    fn tick_resnapshots_when_the_leader_cap_changes() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "b");
        // Lead level 6 raises the member cap from 3 to 4 (level_lead_exp.txt).
        acc.get_mut("a").unwrap().role.as_mut().unwrap().stats.lead_level = 6;
        tick_once(&mut acc, &mut teams, &t);
        let id = r(&acc, "b").team_id;
        let b_lines = drain(&mut acc, "b");
        assert!(b_lines.contains(&format!("team_begin {id} 4")), "{b_lines:?}");
    }

    #[test]
    fn share_kill_exp_gives_members_exp_and_leader_lead_exp() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1), ("solo", 53, 1000, 2000, 1)]);
        for who in ["a", "b"] {
            let st = &mut acc.get_mut(who).unwrap().role.as_mut().unwrap().stats;
            st.level = 50;
            st.next_exp = t.next_exp(50);
        }
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "a");
        drain(&mut acc, "b");
        let a_exp = r(&acc, "a").stats.exp;
        let b_exp = r(&acc, "b").stats.exp;

        assert_eq!(share_kill_exp(&mut acc, &teams, &t, "solo", 1000, 50, (53, 1000, 2000)), None);
        let res = share_kill_exp(&mut acc, &teams, &t, "b", 1000, 50, (53, 1000, 2000));
        assert_eq!(res, Some((650, 0)));
        assert_eq!(r(&acc, "a").stats.exp, a_exp + 650);
        assert_eq!(r(&acc, "b").stats.exp, b_exp + 650);
        // 1000 * 130 * 25 * (100 - 50) / (100 * 10000) = 162 -> lead level 2 (threshold 100).
        assert_eq!((r(&acc, "a").stats.lead_level, r(&acc, "a").stats.lead_exp), (2, 162));
        let a_lines = drain(&mut acc, "a");
        assert!(a_lines.contains(&"msg Nhận được 650 điểm kinh nghiệm.".to_string()), "{a_lines:?}");
        assert!(a_lines.contains(&format!("lead 2 162 {}", t.lead_threshold(2))), "{a_lines:?}");
        assert!(r(&acc, "a").stat_dirty);
        // The killer's message comes from apply_npc_death_rewards, not from here.
        assert!(drain(&mut acc, "b").is_empty());

        // Killer far from the NPC and from the party: nobody near the NPC gets EXP.
        acc.get_mut("a").unwrap().role.as_mut().unwrap().x = 9000;
        acc.get_mut("b").unwrap().role.as_mut().unwrap().x = 9000;
        assert_eq!(share_kill_exp(&mut acc, &teams, &t, "b", 1000, 50, (53, 1000, 2000)), Some((0, 0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world(entries: &[(&str, i32, i32)]) -> HashMap<String, Facts> {
        entries
            .iter()
            .map(|&(acct, camp, lead_cap)| {
                (acct.to_string(), Facts { name: format!("N {acct}"), camp, lead_cap })
            })
            .collect()
    }

    fn lookup(w: &HashMap<String, Facts>) -> impl Fn(&str) -> Option<Facts> + '_ {
        move |a| w.get(a).cloned()
    }

    fn lines_to<'a>(effects: &'a [Effect], acct: &str) -> Vec<&'a str> {
        effects
            .iter()
            .filter_map(|e| match e {
                Effect::Line(a, l) if a == acct => Some(l.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Party of `a` (leader) and `b`.
    fn party_ab(m: &mut TeamManager, w: &HashMap<String, Facts>) -> u32 {
        m.invite("a", "b", &lookup(w)).unwrap();
        m.reply("b", "a", true, &lookup(w)).unwrap();
        m.team_of("a").unwrap().id
    }

    #[test]
    fn first_invite_creates_party_and_asks_target() {
        let w = world(&[("a", 1, 3), ("b", 1, 3)]);
        let mut m = TeamManager::default();
        let fx = m.invite("a", "b", &lookup(&w)).unwrap();
        let t = m.team_of("a").expect("party created");
        assert_eq!(t.leader, "a");
        assert!(t.members.is_empty());
        assert!(m.team_of("b").is_none());
        assert!(fx.contains(&Effect::RestoreCamp("a".into())));
        assert!(fx.contains(&Effect::Snapshot(t.id)));
        assert_eq!(lines_to(&fx, "b"), vec![format!("team_invited {} N_a", fnv1a("a")).as_str()]);
    }

    #[test]
    fn invite_rejects_self_member_and_non_leader() {
        let w = world(&[("a", 1, 3), ("b", 1, 3), ("c", 1, 3)]);
        let mut m = TeamManager::default();
        assert_eq!(m.invite("a", "a", &lookup(&w)).unwrap_err().code, "team_self");
        assert!(m.team_of("a").is_none(), "failed invite must not create a party");
        party_ab(&mut m, &w);
        assert_eq!(m.invite("a", "b", &lookup(&w)).unwrap_err().code, "team_already");
        assert_eq!(m.invite("b", "c", &lookup(&w)).unwrap_err().code, "team_not_leader");
        assert_eq!(m.invite("a", "zz", &lookup(&w)).unwrap_err().code, "no_target");
    }

    #[test]
    fn full_party_rejects_invite_and_accept() {
        // Lead cap 1: one member only.
        let w = world(&[("a", 1, 1), ("b", 1, 3), ("c", 1, 3)]);
        let mut m = TeamManager::default();
        m.invite("a", "b", &lookup(&w)).unwrap();
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("b", "a", true, &lookup(&w)).unwrap();
        assert_eq!(m.reply("c", "a", true, &lookup(&w)).unwrap_err().code, "team_full");
        assert_eq!(m.invite("a", "c", &lookup(&w)).unwrap_err().code, "team_full");
    }

    #[test]
    fn member_cap_never_exceeds_seven() {
        let f = Facts { name: "x".into(), camp: 1, lead_cap: 99 };
        assert_eq!(member_cap(&f), MAX_TEAM_MEMBER);
        let f = Facts { lead_cap: 3, ..f };
        assert_eq!(member_cap(&f), 3);
    }

    #[test]
    fn decline_tells_leader_and_drops_invite() {
        let w = world(&[("a", 1, 3), ("b", 1, 3)]);
        let mut m = TeamManager::default();
        m.invite("a", "b", &lookup(&w)).unwrap();
        let fx = m.reply("b", "a", false, &lookup(&w)).unwrap();
        assert_eq!(lines_to(&fx, "a"), vec!["msg [N b] từ chối lời mời vào nhóm."]);
        assert!(m.team_of("b").is_none());
        assert_eq!(m.reply("b", "a", true, &lookup(&w)).unwrap_err().code, "team_no_invite");
    }

    #[test]
    fn accept_joins_and_sets_member_camp_to_leader_camp() {
        let w = world(&[("a", 2, 3), ("b", 3, 3)]);
        let mut m = TeamManager::default();
        m.invite("a", "b", &lookup(&w)).unwrap();
        let fx = m.reply("b", "a", true, &lookup(&w)).unwrap();
        let t = m.team_of("b").unwrap();
        assert_eq!(t.people(), vec!["a".to_string(), "b".to_string()]);
        assert!(fx.contains(&Effect::SetCamp("b".into(), 2)));
        assert!(fx.contains(&Effect::Snapshot(t.id)));
        // Accept without a pending invite fails.
        assert_eq!(m.reply("b", "a", true, &lookup(&w)).unwrap_err().code, "team_no_invite");
    }

    #[test]
    fn accept_leaves_old_party_first() {
        let w = world(&[("a", 1, 3), ("b", 1, 3), ("c", 1, 3), ("d", 1, 3)]);
        let mut m = TeamManager::default();
        // c leads a party with d.
        m.invite("c", "d", &lookup(&w)).unwrap();
        m.reply("d", "c", true, &lookup(&w)).unwrap();
        let old = m.team_of("c").unwrap().id;
        // d accepts an invite from a: d leaves c's party.
        m.invite("a", "d", &lookup(&w)).unwrap();
        let fx = m.reply("d", "a", true, &lookup(&w)).unwrap();
        assert_eq!(m.team_of("d").unwrap().leader, "a");
        assert!(m.team_by_id(old).unwrap().members.is_empty());
        assert!(fx.contains(&Effect::Snapshot(old)));
        // Leader c accepts an invite from a: c's party is dismissed.
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();
        assert!(m.team_by_id(old).is_none());
        assert_eq!(m.team_of("a").unwrap().people().len(), 3);
    }

    #[test]
    fn newbie_leader_rejects_non_newbie_join() {
        let w = world(&[("a", CAMP_NEWBIE, 3), ("b", 1, 3), ("c", CAMP_NEWBIE, 3)]);
        let mut m = TeamManager::default();
        m.invite("a", "b", &lookup(&w)).unwrap();
        let e = m.reply("b", "a", true, &lookup(&w)).unwrap_err();
        assert_eq!(e.code, "team_camp");
        assert_eq!(e.text, "Không thể gia nhập đội ngũ của người mới nhập giang hồ.");
        // Newbie into newbie is fine.
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();
        // Non-newbie leader can take a newbie member.
        let w2 = world(&[("x", 1, 3), ("y", CAMP_NEWBIE, 3)]);
        let mut m2 = TeamManager::default();
        m2.invite("x", "y", &lookup(&w2)).unwrap();
        m2.reply("y", "x", true, &lookup(&w2)).unwrap();
    }

    #[test]
    fn kick_removes_member_and_restores_camp() {
        let w = world(&[("a", 1, 3), ("b", 2, 3), ("c", 3, 3)]);
        let mut m = TeamManager::default();
        let id = party_ab(&mut m, &w);
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();
        assert_eq!(m.kick("b", "c", &lookup(&w)).unwrap_err().code, "team_not_leader");
        assert_eq!(m.kick("a", "a", &lookup(&w)).unwrap_err().code, "team_not_member");
        let fx = m.kick("a", "b", &lookup(&w)).unwrap();
        assert!(m.team_of("b").is_none());
        assert!(fx.contains(&Effect::RestoreCamp("b".into())));
        assert!(fx.contains(&Effect::NoTeam("b".into())));
        assert!(fx.contains(&Effect::Snapshot(id)));
        let msg = "msg [N b] bị trục xuất khỏi đội ngũ.";
        for who in ["a", "b", "c"] {
            assert_eq!(lines_to(&fx, who), vec![msg], "kick message for {who}");
        }
    }

    #[test]
    fn change_leader_swaps_and_moves_camps() {
        let w = world(&[("a", 1, 3), ("b", 2, 3), ("c", 3, 3)]);
        let mut m = TeamManager::default();
        let id = party_ab(&mut m, &w);
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();
        assert_eq!(m.change_leader("b", "c", &lookup(&w)).unwrap_err().code, "team_not_leader");
        let fx = m.change_leader("a", "b", &lookup(&w)).unwrap();
        let t = m.team_by_id(id).unwrap();
        assert_eq!(t.leader, "b");
        // Original swaps the two slots: old leader takes the new leader's place.
        assert_eq!(t.members, vec!["a".to_string(), "c".to_string()]);
        assert!(fx.contains(&Effect::RestoreCamp("b".into())));
        assert!(fx.contains(&Effect::SetCamp("a".into(), 2)));
        assert!(fx.contains(&Effect::SetCamp("c".into(), 2)));
        assert!(fx.contains(&Effect::Snapshot(id)));
        // Old invites belong to the old leader and are gone.
        assert!(!m.team_by_id(id).unwrap().has_invite("c"));
    }

    #[test]
    fn change_leader_fails_on_low_cap_and_newbie_camp() {
        // b can lead only 1 member, the party has 2.
        let w = world(&[("a", 1, 3), ("b", 1, 1), ("c", CAMP_NEWBIE, 3)]);
        let mut m = TeamManager::default();
        party_ab(&mut m, &w);
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();
        let e = m.change_leader("a", "b", &lookup(&w)).unwrap_err();
        assert_eq!(e.code, "team_cap_low");
        assert_eq!(e.text, "[N b] không đủ thống lĩnh để làm đội trưởng.");
        assert_eq!(m.change_leader("a", "c", &lookup(&w)).unwrap_err().code, "team_camp");
        assert_eq!(m.team_of("a").unwrap().leader, "a");
    }

    #[test]
    fn change_leader_accepts_cap_equal_to_member_count() {
        // b can lead 2 members and the party has exactly 2 (b, c): R4 fails only when cap < count.
        let w = world(&[("a", 1, 3), ("b", 1, 2), ("c", 1, 3)]);
        let mut m = TeamManager::default();
        let id = party_ab(&mut m, &w);
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();
        m.change_leader("a", "b", &lookup(&w)).unwrap();
        assert_eq!(m.team_by_id(id).unwrap().leader, "b");
    }

    #[test]
    fn member_leave_keeps_party_and_leader_leave_dismisses() {
        let w = world(&[("a", 1, 3), ("b", 2, 3), ("c", 3, 3)]);
        let mut m = TeamManager::default();
        let id = party_ab(&mut m, &w);
        m.invite("a", "c", &lookup(&w)).unwrap();
        m.reply("c", "a", true, &lookup(&w)).unwrap();

        let fx = m.leave("c", &lookup(&w));
        assert!(m.team_of("c").is_none());
        assert_eq!(m.team_by_id(id).unwrap().people(), vec!["a".to_string(), "b".to_string()]);
        assert!(fx.contains(&Effect::RestoreCamp("c".into())));
        assert!(fx.contains(&Effect::NoTeam("c".into())));
        assert!(fx.contains(&Effect::Snapshot(id)));
        assert_eq!(lines_to(&fx, "a"), vec!["msg [N c] đã rời khỏi đội ngũ."]);

        let fx = m.leave("a", &lookup(&w));
        assert!(m.team_by_id(id).is_none());
        for who in ["a", "b"] {
            assert_eq!(lines_to(&fx, who), vec!["msg Đội ngũ đã giải tán."]);
            assert!(fx.contains(&Effect::RestoreCamp(who.into())));
            assert!(fx.contains(&Effect::NoTeam(who.into())));
        }
        // Leaving with no party does nothing.
        assert!(m.leave("a", &lookup(&w)).is_empty());
    }

    #[test]
    fn dismiss_is_leader_only_and_party_of_one_stays() {
        let w = world(&[("a", 1, 3), ("b", 1, 3)]);
        let mut m = TeamManager::default();
        let id = party_ab(&mut m, &w);
        assert_eq!(m.dismiss("b").unwrap_err().code, "team_not_leader");
        // b leaves: a party of one (leader only) stays, as in the original.
        m.leave("b", &lookup(&w));
        assert_eq!(m.team_by_id(id).unwrap().people().len(), 1);
        let fx = m.dismiss("a").unwrap();
        assert!(m.team_by_id(id).is_none());
        assert!(fx.contains(&Effect::NoTeam("a".into())));
    }

    #[test]
    fn invite_ring_keeps_last_seven() {
        let mut entries = vec![("a", 1, 7)];
        let names: Vec<String> = (0..9).map(|i| format!("t{i}")).collect();
        for n in &names {
            entries.push((n.as_str(), 1, 3));
        }
        let w = world(&entries);
        let mut m = TeamManager::default();
        for n in &names {
            m.invite("a", n, &lookup(&w)).unwrap();
        }
        // t0 and t1 were overwritten by t7 and t8.
        assert_eq!(m.reply("t0", "a", true, &lookup(&w)).unwrap_err().code, "team_no_invite");
        assert_eq!(m.reply("t1", "a", true, &lookup(&w)).unwrap_err().code, "team_no_invite");
        m.reply("t8", "a", true, &lookup(&w)).unwrap();
    }
}
