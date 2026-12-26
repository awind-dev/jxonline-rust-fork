//! Server glue for parties: apply rule effects to roles, protocol commands, disconnect, tick.

use std::collections::HashMap;
use std::str::SplitWhitespace;
use std::time::Instant;

use crate::listen::{Account, Role, World};
use crate::player::PlayerTables;

use super::*;

/// Online players who can be in a party, keyed by account.
/// Protocol id is `fnv1a(account)`.
pub struct People<'a> {
    pub accounts: &'a mut HashMap<String, Account>,
}

impl<'a> People<'a> {
    pub fn new(accounts: &'a mut HashMap<String, Account>) -> Self {
        Self { accounts }
    }

    fn player(&self, acct: &str) -> Option<&Role> {
        self.accounts.get(acct)?.role.as_ref()
    }

    fn player_mut(&mut self, acct: &str) -> Option<&mut Role> {
        self.accounts.get_mut(acct)?.role.as_mut()
    }

    pub fn role(&self, acct: &str) -> Option<&Role> {
        self.player(acct)
    }

    pub fn role_mut(&mut self, acct: &str) -> Option<&mut Role> {
        self.player_mut(acct)
    }

    fn send(&mut self, acct: &str, line: String) {
        if let Some(r) = self.player_mut(acct) {
            r.pending_events.push(line);
        }
    }

    fn find(&self, hash: u32) -> Option<String> {
        self.accounts
            .iter()
            .find(|(k, a)| a.role.is_some() && fnv1a(k) == hash)
            .map(|(k, _)| k.clone())
    }

    pub fn facts(&self, tables: &PlayerTables, acct: &str) -> Option<Facts> {
        let role = self.role(acct)?;
        Some(Facts {
            name: role.name.clone(),
            camp: role.stats.camp,
            lead_cap: tables.lead_member_count(role.stats.lead_level),
        })
    }
}

/// Leader member cap (it follows the leader's lead level) and what each `team_member` line shows.
fn signature(people: &People, tables: &PlayerTables, team: &Team) -> Signature {
    let cap = people.facts(tables, &team.leader).map(|f| member_cap(&f)).unwrap_or(0);
    let list = team
        .people()
        .into_iter()
        .map(|p| {
            let (level, world) = people.role(&p).map(|r| (r.stats.level, r.world)).unwrap_or((0, 0));
            (p, level, world)
        })
        .collect();
    (cap, list)
}

/// `team_begin` .. `team_end` lines of `team`, and the signature they show.
fn snapshot_lines(people: &People, tables: &PlayerTables, team: &Team) -> (Signature, Vec<String>) {
    let sig = signature(people, tables, team);
    let mut lines = vec![format!("team_begin {} {}", team.id, sig.0)];
    for p in team.people() {
        if let Some(r) = people.role(&p) {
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
fn send_snapshot(people: &mut People, teams: &mut TeamManager, tables: &PlayerTables, id: u32) {
    let Some(team) = teams.team_by_id(id).cloned() else {
        return;
    };
    let (sig, lines) = snapshot_lines(people, tables, &team);
    teams.sigs.insert(id, sig);
    for p in team.people() {
        if let Some(r) = people.role_mut(&p) {
            r.team_id = id;
        }
        for l in &lines {
            people.send(&p, l.clone());
        }
    }
}

/// Apply rule effects to roles: queue lines, change camps, send snapshots.
pub fn apply(people: &mut People, teams: &mut TeamManager, tables: &PlayerTables, fx: Vec<Effect>) {
    for e in fx {
        match e {
            Effect::Snapshot(id) => send_snapshot(people, teams, tables, id),
            Effect::Line(acct, line) => people.send(&acct, line),
            Effect::SetCamp(acct, camp) => {
                if let Some(r) = people.role_mut(&acct) {
                    r.stats.cur_camp = camp;
                    r.stat_dirty = true;
                }
            }
            Effect::RestoreCamp(acct) => {
                if let Some(r) = people.role_mut(&acct) {
                    r.stats.cur_camp = r.stats.camp;
                    r.stat_dirty = true;
                }
            }
            Effect::NoTeam(acct) => {
                if let Some(r) = people.role_mut(&acct) {
                    r.team_id = 0;
                }
                people.send(&acct, "team_none".to_string());
            }
        }
    }
    teams.sigs.retain(|id, _| teams.teams.iter().any(|t| t.id == *id));
}

/// `FindAroundPlayer`: same world and within the 3x3 regions around the inviter.
pub(crate) fn around(a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
    let ((ax, ay), ..) = jx_data::locate_with_offset(a.1, a.2);
    let ((bx, by), ..) = jx_data::locate_with_offset(b.1, b.2);
    a.0 == b.0 && (ax - bx).abs() <= 1 && (ay - by).abs() <= 1
}

/// The `msg` line comes first: the client stops reading a reply at `fail`.
fn fail(code: &str, text: &str) -> String {
    format!("msg {text}\nfail {code}\n")
}

/// Most lines in a `team_nearby` reply: the 8 rows of the panel `NearbyList`.
pub const NEARBY_MAX: usize = 8;

/// `team_nearby`: players that `name` can invite by place (R2), not `name` and not
/// `name`'s party, nearest first, at most [`NEARBY_MAX`].
fn nearby_lines(people: &People, teams: &TeamManager, name: &str, me: (i32, i32, i32)) -> Vec<String> {
    let mine = teams.team_of(name).map(|t| t.people()).unwrap_or_default();
    let mut near: Vec<(i64, &str, &Role)> = people
        .accounts
        .iter()
        .filter_map(|(k, a)| Some((k.as_str(), a.role.as_ref()?)))
        .filter(|(k, r)| *k != name && !mine.iter().any(|m| m == k) && around(me, (r.world, r.x, r.y)))
        .map(|(k, r)| {
            let (dx, dy) = ((r.x - me.1) as i64, (r.y - me.2) as i64);
            (dx * dx + dy * dy, k, r)
        })
        .collect();
    near.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    let mut lines = vec!["team_near_begin".to_string()];
    for (_, k, r) in near.into_iter().take(NEARBY_MAX) {
        lines.push(format!("team_near {} {} {}", fnv1a(k), r.stats.level, wire_name(&r.name)));
    }
    lines.push("team_near_end".to_string());
    lines
}

/// `team_invite`.
fn invite(
    people: &mut People,
    teams: &mut TeamManager,
    tables: &PlayerTables,
    name: &str,
    target: &str,
) -> Result<Vec<Effect>, TeamError> {
    teams.invite(name, target, &|a| people.facts(tables, a))
}

/// One `team_*` command from `name`. Lock-free core of [`command`].
pub fn handle(
    people: &mut People,
    teams: &mut TeamManager,
    tables: &PlayerTables,
    name: &str,
    verb: &str,
    parts: &mut SplitWhitespace,
    now: Instant,
) -> String {
    let Some(me) = people.player(name) else {
        return "fail enter first\n".to_string();
    };
    let my_pos = (me.world, me.x, me.y);
    let target_of = |people: &People, parts: &mut SplitWhitespace| -> Result<String, String> {
        let Some(hash) = parts.next().and_then(|v| v.parse::<u32>().ok()) else {
            return Err(format!("fail {verb} <player_id>\n"));
        };
        people.find(hash).ok_or_else(|| fail("no_target", "Không tìm thấy người chơi đó."))
    };
    let result = match verb {
        "team_nearby" => {
            let mut out = nearby_lines(people, teams, name, my_pos).join("\n");
            out.push_str("\nok team_nearby\n");
            return out;
        }
        "team_invite" => {
            if me.stats.disabled_team || !me.stats.allow_create_team {
                return fail("team_disabled", "Hiện tại không thể tổ đội.");
            }
            if teams.last_invite.get(name).is_some_and(|&at| now < at + INVITE_INTERVAL) {
                return fail("team_wait", "Thao tác quá nhanh, hãy đợi một giây.");
            }
            let target = match target_of(people, parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let t = people.role(&target).map(|r| (r.world, r.x, r.y)).unwrap_or_default();
            if !around(my_pos, t) {
                return fail("team_too_far", "Người chơi đó ở quá xa.");
            }
            let result = invite(people, teams, tables, name, &target);
            if result.is_ok() {
                teams.last_invite.insert(name.to_string(), now);
            }
            result
        }
        "team_reply" => {
            let leader = match target_of(people, parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let accept = parts.next() == Some("1");
            teams.reply(name, &leader, accept, &|a| people.facts(tables, a))
        }
        "team_leave" => Ok(teams.leave(name, &|a| people.facts(tables, a))),
        "team_dismiss" => teams.dismiss(name),
        "team_kick" | "team_captain" => {
            let target = match target_of(people, parts) {
                Ok(t) => t,
                Err(reply) => return reply,
            };
            let facts = |a: &str| people.facts(tables, a);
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
            apply(people, teams, tables, fx);
            let mut out = String::new();
            if let Some(r) = people.player_mut(name) {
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

/// Lock order: `accounts` -> `teams`.
pub fn command(world: &World, name: &str, verb: &str, parts: &mut SplitWhitespace) -> String {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut teams = world.teams.lock().expect("teams");
    let mut people = People::new(&mut accounts);
    handle(&mut people, &mut teams, &world.player_tables, name, verb, parts, Instant::now())
}

/// Disconnect or role switch: same as leave (spec R5).
pub fn leave_all(people: &mut People, teams: &mut TeamManager, tables: &PlayerTables, acct: &str) {
    let fx = teams.leave(acct, &|a| people.facts(tables, a));
    apply(people, teams, tables, fx);
    teams.last_invite.remove(acct);
}

/// Disconnect, role switch or Lua `LeaveTeam()`: leave the party (spec R5).
pub fn leave_party(world: &World, acct: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let mut teams = world.teams.lock().expect("teams");
    leave_all(&mut People::new(&mut accounts), &mut teams, &world.player_tables, acct);
}

/// Queue the snapshot of `acct`'s party for `acct` only (same role entered again on a new socket).
pub fn resend_snapshot(people: &mut People, teams: &TeamManager, tables: &PlayerTables, acct: &str) {
    let Some(team) = teams.team_of(acct) else {
        return;
    };
    let (_, lines) = snapshot_lines(people, tables, team);
    if let Some(r) = people.player_mut(acct) {
        r.team_id = team.id;
        r.pending_events.extend(lines);
    }
}

/// [`resend_snapshot`] with the locks (`accounts` -> `teams`).
pub fn on_enter_same_role(world: &World, acct: &str) {
    let mut accounts = world.accounts.lock().expect("accounts");
    let teams = world.teams.lock().expect("teams");
    resend_snapshot(&mut People::new(&mut accounts), &teams, &world.player_tables, acct);
}

/// Once per second: drop people who are gone (offline players), resend snapshots
/// on level/map change, send member HP.
pub fn tick_once(people: &mut People, teams: &mut TeamManager, tables: &PlayerTables) {
    let gone: Vec<String> = teams
        .teams
        .iter()
        .flat_map(|t| t.people())
        .filter(|p| people.role(p).is_none())
        .collect();
    for p in gone {
        leave_all(people, teams, tables, &p);
    }
    let changed: Vec<u32> = teams
        .teams
        .iter()
        .filter(|t| teams.sigs.get(&t.id) != Some(&signature(people, tables, t)))
        .map(|t| t.id)
        .collect();
    for id in changed {
        send_snapshot(people, teams, tables, id);
    }
    for t in &teams.teams {
        let list = t.people();
        let hp: Vec<(String, String)> = list
            .iter()
            .filter_map(|p| {
                let r = people.role(p)?;
                Some((
                    p.clone(),
                    format!("team_hp {} {} {} {}", fnv1a(p), r.stats.life.max(0), r.stats.life_max, r.world),
                ))
            })
            .collect();
        for p in &list {
            for (q, l) in &hp {
                if q != p {
                    people.send(p, l.clone());
                }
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
    tick_once(&mut People::new(&mut accounts), &mut teams, &world.player_tables);
}

/// Party EXP for a kill by `killer` (spec R6). `None` when the killer has
/// no party (solo path). Otherwise gives every sharer the EXP, queues the players' messages and the
/// leader's `lead` line, and returns the killer's own `(gained, levels)` (`(0, 0)` when the killer
/// got nothing).
pub fn share_kill_exp(
    people: &mut People,
    teams: &TeamManager,
    tables: &PlayerTables,
    killer: &str,
    exp: i32,
    npc_level: i32,
    npc: (i32, i32, i32),
) -> Option<(i32, i32)> {
    share_team_exp(people, teams, tables, killer, killer, exp, npc_level, npc)
        .map(|(res, _)| res)
}

/// Distributes `exp` to the party containing `team_acct` (`KNpcDeathCalcExp::CalcExp` + `KPlayer::AddExp`).
/// Skips queueing the `msg` line for `msg_skip` (the last-hit killer, whose `kill` line is emitted
/// by `apply_npc_death_rewards`), returning `Some(((gained, levels), nearest_anchor))` when `team_acct`
/// belongs to a party.
pub fn share_team_exp(
    people: &mut People,
    teams: &TeamManager,
    tables: &PlayerTables,
    team_acct: &str,
    msg_skip: &str,
    exp: i32,
    npc_level: i32,
    npc: (i32, i32, i32),
) -> Option<((i32, i32), Option<String>)> {
    let team = teams.team_of(team_acct)?;
    let sharers: Vec<Sharer> = team
        .people()
        .into_iter()
        .filter_map(|p| {
            let r = people.role(&p)?;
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
    let anchor = nearest_in_range(npc, &sharers).map(|p| p.acct.clone());
    let split = split_kill_exp(exp, npc, &sharers, &team.leader, &tables.lead_exp_share);
    let mut killer_result = (0, 0);
    for (acct, raw) in split.exp {
        let Some(r) = people.role_mut(&acct) else {
            continue;
        };
        let exp_mult = r.stats.exp_multiplier();
        let exp_pct = r.stats.exp_bonus_pct();
        let (gained, levels) = r.stats.add_combat_exp_boosted(
            raw,
            npc_level,
            exp_mult,
            exp_pct,
            tables,
        );
        r.stat_dirty = true;
        let level = r.stats.level;
        if acct == msg_skip {
            killer_result = (gained, levels);
            continue;
        }
        if gained > 0 {
            people.send(&acct, format!("msg Nhận được {gained} điểm kinh nghiệm."));
        }
        if levels > 0 {
            people.send(&acct, format!("msg Chúc mừng bạn đã lên cấp {level}!"));
        }
    }
    if let Some((leader, gain)) = split.lead {
        if let Some(r) = people.player_mut(&leader) {
            if r.stats.add_lead_exp(gain, tables) {
                r.pending_events.push(r.stats.lead_line(tables).trim_end().to_string());
            }
        }
    }
    Some((killer_result, anchor))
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
            status: crate::combat::CombatStatus::default(),
            last_move_at: None,
            last_attack_at: None,
            last_chat_tick: None,
            pk_switch_at: None,
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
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
        handle(&mut People::new(acc), teams, tables, name, verb, &mut args.split_whitespace(), clock())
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn nearby_lists_who_can_be_invited_nearest_first() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(
            &t,
            &[
                ("a", 53, 1000, 2000, 1),
                ("m", 53, 1010, 2000, 1),
                ("near", 53, 1000 + 512, 2000 + 1024, 1),
                ("close", 53, 1100, 2000, 1),
                ("far", 53, 1000 + 2 * 512, 2000, 1),
                ("other", 54, 1000, 2000, 1),
            ],
        );
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("m").to_string());
        run(&mut acc, &mut teams, &t, "m", "team_reply", &format!("{} 1", fnv1a("a")));
        let reply = run(&mut acc, &mut teams, &t, "a", "team_nearby", "");
        let lv = r(&acc, "a").stats.level;
        let near = |acct: &str, name: &str| format!("team_near {} {lv} {name}", fnv1a(acct));
        let want = [
            "team_near_begin".to_string(),
            near("close", "Role_close"),
            near("near", "Role_near"),
            "team_near_end".to_string(),
            "ok team_nearby".to_string(),
        ];
        assert_eq!(reply.lines().collect::<Vec<_>>(), want, "not a, not the member m, not far or other world");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn nearby_sends_at_most_eight() {
        let Some(t) = tables() else { return };
        let list: Vec<(String, i32, i32, i32, i32)> =
            (0..10).map(|i| (format!("p{i}"), 53, 1000 + i * 10, 2000, 1)).collect();
        let list: Vec<(&str, i32, i32, i32, i32)> = list.iter().map(|(a, w, x, y, c)| (a.as_str(), *w, *x, *y, *c)).collect();
        let mut acc = accounts(&t, &list);
        let mut teams = TeamManager::default();
        let reply = run(&mut acc, &mut teams, &t, "p0", "team_nearby", "");
        let names: Vec<&str> = reply.lines().filter(|l| l.starts_with("team_near ")).map(|l| l.rsplit(' ').next().unwrap()).collect();
        assert_eq!(names, ["Role_p1", "Role_p2", "Role_p3", "Role_p4", "Role_p5", "Role_p6", "Role_p7", "Role_p8"]);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn leader_disconnect_dismisses_and_member_disconnect_removes_only_member() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1), ("c", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        for who in ["b", "c"] {
            run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a(who).to_string());
            run(&mut acc, &mut teams, &t, who, "team_reply", &format!("{} 1", fnv1a("a")));
        }
        leave_all(&mut People::new(&mut acc), &mut teams, &t, "c");
        assert_eq!(teams.team_of("a").unwrap().people().len(), 2);
        assert_eq!(r(&acc, "c").team_id, 0);
        drain(&mut acc, "b");
        leave_all(&mut People::new(&mut acc), &mut teams, &t, "a");
        assert!(teams.team_of("b").is_none());
        assert!(drain(&mut acc, "b").contains(&"team_none".to_string()));
        assert_eq!(r(&acc, "b").team_id, 0);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn tick_sends_hp_and_resnapshots_on_level_or_map_change() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "a");
        drain(&mut acc, "b");

        tick_once(&mut People::new(&mut acc), &mut teams, &t);
        let b = r(&acc, "b");
        let hp_line = format!("team_hp {} {} {} 53", fnv1a("b"), b.stats.life, b.stats.life_max);
        let a_lines = drain(&mut acc, "a");
        assert_eq!(a_lines, vec![hp_line], "only HP, no snapshot when nothing changed");

        acc.get_mut("b").unwrap().role.as_mut().unwrap().stats.level = 2;
        tick_once(&mut People::new(&mut acc), &mut teams, &t);
        let a_lines = drain(&mut acc, "a");
        assert!(a_lines.iter().any(|l| l == &format!("team_member {} 2 0 53 Role_b", fnv1a("b"))), "{a_lines:?}");

        // An account without a role (offline) is removed.
        acc.get_mut("b").unwrap().role = None;
        tick_once(&mut People::new(&mut acc), &mut teams, &t);
        assert_eq!(teams.team_of("a").unwrap().people().len(), 1);
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn invites_are_limited_to_one_per_second_per_inviter() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1), ("c", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        let t0 = clock();
        let invite = |acc: &mut HashMap<String, Account>, teams: &mut TeamManager, who: &str, at: Instant| {
            handle(&mut People::new(acc), teams, &t, "a", "team_invite", &mut fnv1a(who).to_string().split_whitespace(), at)
        };
        assert_eq!(last(&invite(&mut acc, &mut teams, "b", t0)), "ok team_invite");
        let reply = invite(&mut acc, &mut teams, "c", t0 + Duration::from_millis(500));
        assert_eq!(reply, "msg Thao tác quá nhanh, hãy đợi một giây.\nfail team_wait\n");
        assert!(drain(&mut acc, "c").is_empty(), "no prompt for c");
        assert_eq!(last(&invite(&mut acc, &mut teams, "c", t0 + INVITE_INTERVAL)), "ok team_invite");
        // Leaving forgets the inviter's time.
        leave_all(&mut People::new(&mut acc), &mut teams, &t, "a");
        assert!(teams.last_invite.is_empty());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn resend_snapshot_gives_one_player_the_party() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "a");
        drain(&mut acc, "b");
        // Same role entered again on a new socket: only that client needs the party.
        resend_snapshot(&mut People::new(&mut acc), &teams, &t, "b");
        let id = r(&acc, "b").team_id;
        let b_lines = drain(&mut acc, "b");
        assert_eq!(b_lines.first(), Some(&format!("team_begin {id} {}", t.lead_member_count(1))));
        assert_eq!(b_lines.last().map(String::as_str), Some("team_end"));
        assert!(drain(&mut acc, "a").is_empty());
        // No party: nothing to send.
        let mut solo = accounts(&t, &[("z", 53, 0, 0, 1)]);
        resend_snapshot(&mut People::new(&mut solo), &teams, &t, "z");
        assert!(drain(&mut solo, "z").is_empty());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn tick_resnapshots_when_the_leader_cap_changes() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1)]);
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "b");
        // Lead level 6 raises the member cap from 3 to 4 (level_lead_exp.txt).
        acc.get_mut("a").unwrap().role.as_mut().unwrap().stats.lead_level = 6;
        tick_once(&mut People::new(&mut acc), &mut teams, &t);
        let id = r(&acc, "b").team_id;
        let b_lines = drain(&mut acc, "b");
        assert!(b_lines.contains(&format!("team_begin {id} 4")), "{b_lines:?}");
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn share_kill_exp_gives_members_exp_and_leader_lead_exp() {
        let Some(t) = tables() else { return };
        let mut acc = accounts(&t, &[("a", 53, 1000, 2000, 1), ("b", 53, 1000, 2000, 1), ("solo", 53, 1000, 2000, 1)]);
        for who in ["a", "b"] {
            let st = &mut acc.get_mut(who).unwrap().role.as_mut().unwrap().stats;
            st.level = 50;
            st.next_exp = t.next_exp(50);
            st.fight_state = 1;
        }
        let mut teams = TeamManager::default();
        run(&mut acc, &mut teams, &t, "a", "team_invite", &fnv1a("b").to_string());
        run(&mut acc, &mut teams, &t, "b", "team_reply", &format!("{} 1", fnv1a("a")));
        drain(&mut acc, "a");
        drain(&mut acc, "b");
        let a_exp = r(&acc, "a").stats.exp;
        let b_exp = r(&acc, "b").stats.exp;

        assert_eq!(share_kill_exp(&mut People::new(&mut acc), &teams, &t, "solo", 1000, 50, (53, 1000, 2000)), None);
        let res = share_kill_exp(&mut People::new(&mut acc), &teams, &t, "b", 1000, 50, (53, 1000, 2000));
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
        assert_eq!(share_kill_exp(&mut People::new(&mut acc), &teams, &t, "b", 1000, 50, (53, 1000, 2000)), Some((0, 0)));
    }
}
