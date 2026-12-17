//! Server glue for parties: apply rule effects to roles, protocol commands, disconnect, tick.

use std::collections::HashMap;
use std::str::SplitWhitespace;
use std::time::Instant;

use crate::listen::{Account, World};
use crate::player::PlayerTables;

use super::*;

/// Rules facts of an online player.
pub fn facts_of(accounts: &HashMap<String, Account>, tables: &PlayerTables, acct: &str) -> Option<Facts> {
    let role = accounts.get(acct)?.role.as_ref()?;
    Some(Facts {
        name: role.name.clone(),
        camp: role.stats.camp,
        lead_cap: tables.lead_member_count(role.stats.lead_level),
    })
}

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
