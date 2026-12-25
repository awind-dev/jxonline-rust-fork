//! Tests for Đại lao (map 208), PK wash timer, `DisabledTeam`, and `GetExpPercent` (#359).

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use jx_data::DataRoot;

use crate::item::ItemCatalog;
use crate::listen::{Account, Role};
use crate::lua_vm::{run_script_with_arg, ScriptOutcome, ScriptPlayerView};
use crate::player::{CharacterStats, PlayerTables};
use crate::team::{self, TeamManager};

const GUARD: &str = r"\script\global\洗pk的衙役.lua";
const JAILER: &str = r"\script\global\洗pk的牢头.lua";
const TIMER: &str = r"\script\global\洗pk计时器.lua";
const PERIOD_FRAMES: u64 = 12 * 600 * 18;

fn server_root() -> DataRoot {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    DataRoot::open(dir).expect("open data/server")
}

fn client_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client")
}

fn worlds() -> HashMap<i32, (i32, i32)> {
    [(37, (0, 0)), (176, (0, 0)), (208, (0, 0))].into_iter().collect()
}

fn make_pv(
    tbl: &PlayerTables,
    world: i32,
    pk_value: i32,
    cash: i32,
    exp: i32,
    next_exp: i32,
) -> ScriptPlayerView {
    let mut stats = CharacterStats::new_wood(tbl);
    stats.level = 50;
    stats.exp = exp;
    stats.next_exp = next_exp;
    stats.cash = cash;
    stats.set_pk_value(pk_value);
    ScriptPlayerView {
        name: "Prisoner".into(),
        team: Default::default(),
        world,
        x: 0,
        y: 0,
        stats,
    }
}

fn make_role(name: &str, tbl: &PlayerTables, catalog: &ItemCatalog, world: i32) -> Role {
    let mut data = jx_role::starter_role_data("acct", name, 1, 0, world);
    data.level = 20;
    data.x = 1785 * 32;
    data.y = 3062 * 32;
    Role::from_role_data(&data, tbl, catalog, &HashMap::new(), (world, 1785 * 32, 3062 * 32))
}

fn call(
    root: &DataRoot,
    tbl: &PlayerTables,
    script: &str,
    func: &str,
    pv: &mut ScriptPlayerView,
) -> ScriptOutcome {
    run_script_with_arg(root, tbl, &worlds(), script, func, 0, pv)
        .unwrap_or_else(|e| panic!("{script}:{func} failed: {e}"))
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn surrender_with_2_pk_clears_after_two_timer_ticks_and_leaves() {
    let root = server_root();
    let tbl = PlayerTables::load(&root);
    let mut pv = make_pv(&tbl, 176, 2, 1234, 0, 1000);
    pv.stats.tasks.insert(93, 1); // Lâm An

    let out = call(&root, &tbl, GUARD, "go_atone", &mut pv);
    assert_eq!(pv.stats.cash, 0, "all cash should be confiscated");
    assert!(pv.stats.disabled_team, "DisabledTeam(1) must be set on surrender");
    assert_eq!(pv.world, 208);
    assert_eq!(pv.stats.timer_task_id, 9);
    assert_eq!(pv.stats.timer_rest_frames, PERIOD_FRAMES);
    assert_eq!(pv.stats.tasks.get(&96), Some(&102));
    assert!(out.timer_changed);

    // Tick 1: PK 2 -> 1 and timer restarts.
    call(&root, &tbl, TIMER, "OnTimer", &mut pv);
    assert_eq!(pv.stats.pk_value, 1);
    assert_eq!(pv.stats.timer_task_id, 9);
    assert_eq!(pv.stats.timer_rest_frames, PERIOD_FRAMES);
    assert_eq!(pv.stats.tasks.get(&96), Some(&101));

    // Tick 2: PK 1 -> 0 and timer stops.
    call(&root, &tbl, TIMER, "OnTimer", &mut pv);
    assert_eq!(pv.stats.pk_value, 0);
    assert_eq!(pv.stats.timer_task_id, 0);
    assert_eq!(pv.stats.timer_rest_frames, 0);
    assert_eq!(pv.stats.tasks.get(&96), Some(&100));

    // Jailer sees PK cleared and releases back to Lâm An (176).
    let out = call(&root, &tbl, JAILER, "main", &mut pv);
    assert!(out.dialog.is_some());
    call(&root, &tbl, JAILER, "PKclear", &mut pv);
    assert_eq!(pv.world, 176);
    assert_eq!(pv.stats.tasks.get(&96), Some(&0));
    assert!(!pv.stats.disabled_team, "DisabledTeam(0) must be cleared on leave");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn bail_out_early_and_visit_then_leave() {
    let root = server_root();
    let tbl = PlayerTables::load(&root);

    // Bail out early: PK = 2 -> bail = 2 * 2 * 10000 = 40000.
    let mut pv = make_pv(&tbl, 208, 2, 50_000, 0, 1000);
    pv.stats.disabled_team = true;
    pv.stats.timer_task_id = 9;
    pv.stats.timer_rest_frames = 12345;
    pv.stats.tasks.insert(96, 102);

    let out = call(&root, &tbl, JAILER, "main", &mut pv);
    assert!(out.dialog.is_some(), "jailer main must run without NW_* globals");
    let out = call(&root, &tbl, JAILER, "pay_yes", &mut pv);
    assert_eq!(pv.stats.cash, 10_000);
    assert_eq!(pv.stats.pk_value, 2, "bailing out does not clear PK value");
    assert!(out.dialog.is_some(), "pay_yes opens confirmation dialog for leave_prison");
    call(&root, &tbl, JAILER, "leave_prison", &mut pv);
    assert_eq!(pv.stats.timer_task_id, 0);
    assert!(!pv.stats.disabled_team);
    assert_eq!(pv.world, 37, "default return town is Biện Kinh");

    // Visit jail (5000 cash), then leave.
    let mut visitor = make_pv(&tbl, 37, 0, 6_000, 0, 1000);
    call(&root, &tbl, GUARD, "go_visit", &mut visitor);
    assert_eq!(visitor.stats.cash, 1_000);
    assert_eq!(visitor.stats.tasks.get(&96), Some(&1));
    assert!(visitor.stats.disabled_team);
    assert_eq!(visitor.world, 208);

    call(&root, &tbl, JAILER, "visit_leave", &mut visitor);
    assert_eq!(visitor.stats.tasks.get(&96), Some(&0));
    assert!(!visitor.stats.disabled_team);
    assert_eq!(visitor.world, 37);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn refuses_surrender_below_minus_50_exp_percent() {
    let root = server_root();
    let tbl = PlayerTables::load(&root);
    let mut pv = make_pv(&tbl, 176, 2, 500, -510, 1000);

    let out = call(&root, &tbl, GUARD, "atone", &mut pv);
    assert_eq!(pv.world, 176, "must not enter jail when exp% < -50");
    assert_eq!(pv.stats.cash, 500);
    assert_eq!(pv.stats.pk_value, 2);
    assert_eq!(pv.stats.timer_task_id, 0);
    let joined = out.messages.join(" ");
    assert!(
        joined.contains("50%"),
        "expected refusal message mentioning 50%, got: {joined:?}"
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn get_exp_percent_and_disabled_team_lua_api() {
    let root = server_root();
    let tbl = PlayerTables::load(&root);
    let dir = std::env::temp_dir().join(format!("jx_jail_probe_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("script")).unwrap();
    std::fs::write(
        dir.join("script").join("probe.lua"),
        "function main()\n\
         SetTask(1, GetExpPercent())\n\
         SetTask(2, DisabledTeam())\n\
         SetTask(3, IsDisabledTeam())\n\
         SetTask(4, DisabledTeam(1))\n\
         SetTask(5, IsDisabledTeam())\n\
         SetTask(6, DisabledTeam(0))\n\
         SetTask(7, IsDisabledTeam())\n\
         end\n",
    )
    .unwrap();
    let probe_root = DataRoot::open(&dir).unwrap();
    let mut pv = make_pv(&tbl, 37, 0, 0, -510, 1000);
    call(&probe_root, &tbl, r"\script\probe.lua", "main", &mut pv);
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(pv.stats.tasks.get(&1), Some(&-51));
    assert_eq!(pv.stats.tasks.get(&2), Some(&0), "DisabledTeam() with no arg returns 0");
    assert_eq!(pv.stats.tasks.get(&3), Some(&0));
    assert_eq!(pv.stats.tasks.get(&4), Some(&1));
    assert_eq!(pv.stats.tasks.get(&5), Some(&1));
    assert_eq!(pv.stats.tasks.get(&6), Some(&1));
    assert_eq!(pv.stats.tasks.get(&7), Some(&0));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn disabled_team_blocks_team_invite() {
    let root = server_root();
    let tbl = PlayerTables::load(&root);
    let catalog = ItemCatalog::load(&root);
    let mut role_a = make_role("A", &tbl, &catalog, 208);
    role_a.stats.disabled_team = true;
    let role_b = make_role("B", &tbl, &catalog, 208);

    let mut accounts = HashMap::new();
    accounts.insert(
        "a".into(),
        Account { password: String::new(), role: Some(role_a), active_session: None },
    );
    accounts.insert(
        "b".into(),
        Account { password: String::new(), role: Some(role_b), active_session: None },
    );
    let mut teams = TeamManager::default();
    let mut people = team::People::new(&mut accounts);
    let args = format!("{}", team::fnv1a("b"));
    let mut parts = args.split_whitespace();
    let reply = team::handle(&mut people, &mut teams, &tbl, "a", "team_invite", &mut parts, Instant::now());
    assert!(reply.contains("fail team_disabled"), "expected team_disabled, got: {reply:?}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn disconnect_and_reload_in_jail_preserves_timer_and_disabled_team() {
    let root = server_root();
    let tbl = PlayerTables::load(&root);
    let catalog = ItemCatalog::load(&root);
    let mut role = make_role("Prisoner", &tbl, &catalog, 208);
    role.stats.timer_task_id = 9;
    role.stats.timer_rest_frames = 54321;
    role.stats.disabled_team = true;
    role.stats.set_pk_value(2);

    let saved = role.to_role_data("acct");
    assert_eq!(saved.timer_task_id, 9);
    assert_eq!(saved.timer_rest_frames, 54321);

    let ((rx, ry), ..) = jx_data::locate_with_offset(saved.x, saved.y);
    let mut obs = HashMap::new();
    obs.insert((208, rx, ry), Box::new([0u8; 512]));
    let reloaded = Role::from_role_data(
        &saved,
        &tbl,
        &catalog,
        &obs,
        (53, 50432, 100864),
    );
    assert_eq!(reloaded.world, 208);
    assert_eq!(reloaded.stats.timer_task_id, 9);
    assert_eq!(reloaded.stats.timer_rest_frames, 54321);
    assert!(reloaded.stats.disabled_team);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn map_208_loads_on_server_and_client() {
    let root = server_root();
    let ws = root.read_text("maps/WorldSet.ini").expect("WorldSet.ini");
    assert!(
        ws.lines().any(|l| l.trim().ends_with("=208")),
        "map 208 must be registered in WorldSet.ini"
    );
    let ml = root.read_text("settings/MapList.ini").expect("MapList.ini");
    assert!(ml.lines().any(|l| l.trim().starts_with("208=")));
    assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server/maps/中原南区/大牢").is_dir());
    assert!(client_dir().join("maps/中原南区/大牢").is_dir());

    let slots = crate::boot::boot(&root).worlds;
    let slot_208 = slots.iter().find(|s| s.id == 208).expect("world 208 slot in boot");
    let maps = crate::region::load_all(&root, std::slice::from_ref(slot_208));
    assert_eq!(maps.len(), 1, "map 208 should load on server");
    assert!(maps[0].cells > 0, "map 208 should contain cells");
}
