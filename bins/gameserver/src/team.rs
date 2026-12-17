//! Party (Tổ đội) rules, copied from the original `KPlayerTeam.cpp` / `KPlayer.cpp`.
//!
//! This module holds only party state and rules. It does not touch `World`, roles or sockets:
//! every operation returns [`Effect`]s that the caller applies (send a line, change `cur_camp`,
//! send a party snapshot). Players are keyed by account name; the protocol id is `fnv1a(account)`.
//!
//! Spec: docs/spec/to-doi-party-spec.md (R1-R5, R7).

use crate::bot::fnv1a;

/// `MAX_TEAM_MEMBER` in `GameDataDef.h`: members, leader not included.
pub const MAX_TEAM_MEMBER: usize = 7;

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

    pub fn size(&self) -> usize {
        self.members.len() + 1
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
    /// Last snapshot content per party: (account, level, world). A change triggers a new snapshot.
    sigs: HashMap<u32, Vec<(String, i32, i32)>>,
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
// Server glue: apply effects to roles, protocol commands, disconnect, tick.
// ---------------------------------------------------------------------------

use std::collections::HashMap;
use std::str::SplitWhitespace;

use crate::listen::{Account, World};
use crate::player::PlayerTables;

/// Rules facts of an online player.
pub fn facts_of(accounts: &HashMap<String, Account>, tables: &PlayerTables, acct: &str) -> Option<Facts> {
    let role = accounts.get(acct)?.role.as_ref()?;
    Some(Facts {
        name: role.name.clone(),
        camp: role.stats.camp,
        lead_cap: tables.lead_member_count(role.stats.lead_level),
    })
}

fn signature(accounts: &HashMap<String, Account>, team: &Team) -> Vec<(String, i32, i32)> {
    team.people()
        .into_iter()
        .map(|p| {
            let (level, world) = accounts
                .get(&p)
                .and_then(|a| a.role.as_ref())
                .map(|r| (r.stats.level, r.world))
                .unwrap_or((0, 0));
            (p, level, world)
        })
        .collect()
}

/// Send the full snapshot of party `id` to every person in it.
fn send_snapshot(accounts: &mut HashMap<String, Account>, teams: &mut TeamManager, tables: &PlayerTables, id: u32) {
    let Some(team) = teams.team_by_id(id).cloned() else {
        return;
    };
    let cap = facts_of(accounts, tables, &team.leader).map(|f| member_cap(&f)).unwrap_or(0);
    let mut lines = vec![format!("team_begin {id} {cap}")];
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
    teams.sigs.insert(id, signature(accounts, &team));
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

fn fail(code: &str, text: &str) -> String {
    format!("fail {code}\nmsg {text}\n")
}

/// One `team_*` command from `name`. Lock-free core of [`command`].
pub fn handle(
    accounts: &mut HashMap<String, Account>,
    teams: &mut TeamManager,
    tables: &PlayerTables,
    name: &str,
    verb: &str,
    parts: &mut SplitWhitespace,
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
            let target = match target_of(parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let t = accounts[&target].role.as_ref().map(|r| (r.world, r.x, r.y)).unwrap_or_default();
            if !around(my_pos, t) {
                return fail("team_too_far", "Người chơi đó ở quá xa.");
            }
            teams.invite(name, &target, &|a| facts_of(accounts, tables, a))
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
    handle(&mut accounts, &mut teams, &world.player_tables, name, verb, parts)
}

/// Disconnect or role switch: same as leave (spec R5).
pub fn leave_all(accounts: &mut HashMap<String, Account>, teams: &mut TeamManager, tables: &PlayerTables, acct: &str) {
    let fx = teams.leave(acct, &|a| facts_of(accounts, tables, a));
    apply(accounts, teams, tables, fx);
}

pub fn on_disconnect(world: &World, acct: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut teams = world.teams.lock().expect("teams");
    leave_all(&mut accounts, &mut teams, &world.player_tables, acct);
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
        .filter(|t| teams.sigs.get(&t.id) != Some(&signature(accounts, t)))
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

#[cfg(test)]
mod glue_tests {
    use super::*;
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
        handle(acc, teams, tables, name, verb, &mut args.split_whitespace())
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
        assert!(!reply.starts_with("fail"), "{reply}");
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
        assert!(!reply.starts_with("fail"), "{reply}");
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
            assert!(reply.starts_with("fail team_too_far"), "{who}: {reply}");
        }
        assert!(teams.team_of("a").is_none(), "a failed invite creates no party");
        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("near").to_string());
        assert!(!reply.starts_with("fail"), "{reply}");
        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", "12345");
        assert!(reply.starts_with("fail no_target"), "{reply}");
        let reply = run(&mut acc, &mut teams, &t, "a", "team_invite", "");
        assert!(reply.starts_with("fail team_invite"), "{reply}");
    }

    #[test]
    fn rule_errors_reply_fail_and_message() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 0), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        let reply = run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        assert!(reply.starts_with("fail team_camp\n"), "{reply}");
        assert!(reply.contains("msg Không thể gia nhập đội ngũ của người mới nhập giang hồ."), "{reply}");
        let reply = run(&mut acc, &mut teams, &t, "b", "team_dismiss", "");
        assert!(reply.starts_with("fail team_not_leader"), "{reply}");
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
        assert_eq!(teams.team_of("a").unwrap().size(), 2);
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
        assert_eq!(teams.team_of("a").unwrap().size(), 1);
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
        assert_eq!(m.team_of("a").unwrap().size(), 3);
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
        assert_eq!(m.team_by_id(id).unwrap().size(), 1);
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
