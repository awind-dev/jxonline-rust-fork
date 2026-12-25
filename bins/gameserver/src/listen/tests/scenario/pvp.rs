use super::*;

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_pvp_pk_modes_500() {
    let Some(mut sc) = ScenarioWorld::from_server_data(53) else {
        return;
    };
    let mut report = ScenarioReport::new("PvP / PK hai người chơi (#500)");

    let _p1_hash = sc.spawn_player(PlayerCfg {
        faction: "天忍教",
        series: 3,
        camp: 1,
        pk_mode: 0, // Practice
        pk_value: 0,
        fight_state: 0, // Safe zone first
        x: 1000,
        y: 1000,
        life: 5_000,
        mana: 5_000,
        weapon_particular: Some(3),
        skills: vec![(361, 20)],
        ..PlayerCfg::new("p1", "Attacker")
    });
    let p2_hash = sc.spawn_player(PlayerCfg {
        faction: "少林派",
        series: 0,
        camp: 1, // Start same camp to verify same-color block in Slaughter mode too
        pk_mode: 0,
        pk_value: 0,
        fight_state: 0,
        x: 1040,
        y: 1000,
        life: 1_500,
        mana: 1_000,
        ..PlayerCfg::new("p2", "Defender")
    });

    // 1. Safe zone blocks PvP attack.
    let out_safe = sc.exec("p1", &format!("attack {p2_hash} 361"));
    let (p2_hp, ..) = sc.role_snapshot("p2");
    report.record(
        "PvP ở khu an toàn (fight_state=0)",
        "fail safe_zone, HP không đổi",
        format!("{}, p2_hp={p2_hp}", out_safe.trim()),
        out_safe.contains("fail safe_zone") && p2_hp == 1_500,
        out_safe,
    );

    // 2. Fight zone, both in Practice mode (pk_mode=0) -> blocked.
    sc.with_role_mut("p1", |r| {
        r.stats.fight_state = 1;
        r.last_attack_at = None;
    });
    sc.with_role_mut("p2", |r| {
        r.stats.fight_state = 1;
        r.stats.apply_skill_state(150, 1, 1800);
    });
    let out_practice = sc.exec("p1", &format!("attack {p2_hash} 361"));
    let (p2_hp, ..) = sc.role_snapshot("p2");
    report.record(
        "PvP Luyện công (pk_mode=0)",
        "fail pk_blocked, HP không đổi",
        format!("{}, p2_hp={p2_hp}", out_practice.trim()),
        out_practice.contains("fail pk_blocked") && p2_hp == 1_500,
        out_practice,
    );

    // 3. Switch p1 to Slaughter mode (pk 2) via real protocol command.
    let out_pk = sc.exec("p1", "pk 2");
    let (_, _, p1_pk_mode, ..) = sc.role_snapshot("p1");
    report.record(
        "Chuyển trạng thái Đồ sát (pk 2)",
        "pk_mode=2",
        format!("pk_mode={p1_pk_mode}"),
        p1_pk_mode == 2,
        out_pk,
    );

    // 4. Same camp (camp=1 vs camp=1) is still blocked even in Slaughter mode.
    sc.with_role_mut("p1", |r| {
        r.last_attack_at = None;
    });
    let out_same_camp = sc.exec("p1", &format!("attack {p2_hash} 361"));
    let (p2_hp, ..) = sc.role_snapshot("p2");
    report.record(
        "PvP cùng màu (camp=1 vs camp=1) ở Đồ sát",
        "fail pk_blocked, HP không đổi",
        format!("{}, p2_hp={p2_hp}", out_same_camp.trim()),
        out_same_camp.contains("fail pk_blocked") && p2_hp == 1_500,
        out_same_camp,
    );

    // 5. Switch p2 to opposing camp (camp=2) -> attack succeeds and deals PvP damage.
    sc.with_role_mut("p2", |r| {
        r.stats.camp = 2;
        r.stats.cur_camp = 2;
    });
    sc.with_role_mut("p1", |r| {
        r.last_attack_at = None;
    });
    let hp_before = sc.role_snapshot("p2").0;
    let out_hit = sc.exec("p1", &format!("attack {p2_hash} 361"));
    sc.tick(20);
    let hp_after = sc.role_snapshot("p2").0;
    let hit_ok = !out_hit.contains("fail ") && hp_after < hp_before;
    report.record(
        "Đánh PvP khác phe ở chế độ Đồ sát",
        "gây sát thương, p2 mất HP",
        format!("hp {hp_before}->{hp_after}"),
        hit_ok,
        out_hit,
    );

    // 6. Lethal blow kills defender, clears active skill_states, and increments killer PKValue.
    let pk_before = sc.role_snapshot("p1").3;
    sc.with_role_mut("p1", |r| {
        r.last_attack_at = None;
    });
    sc.with_role_mut("p2", |r| {
        r.stats.life = 1;
    });
    let out_kill = sc.exec("p1", &format!("attack {p2_hash} 361"));
    sc.tick(20);
    let (p2_dead_hp, _, _, _, p2_states) = sc.role_snapshot("p2");
    let pk_after = sc.role_snapshot("p1").3;
    let kill_ok = p2_dead_hp == 0 && p2_states == 0 && pk_after > pk_before;
    report.record(
        "Hạ gục người chơi (PK)",
        "p2 HP=0, skill_states=0, PKValue tăng",
        format!("p2_hp={p2_dead_hp}, states={p2_states}, pk_value {pk_before}->{pk_after}"),
        kill_ok,
        out_kill,
    );

    report.assert_all_passed();
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_set_punish_and_forbid_pk_525() {
    let Some(mut sc) = ScenarioWorld::from_server_data(53) else {
        return;
    };
    let mut report = ScenarioReport::new("SetPunish và ForbidChangePK trong chiến trường (#525)");

    let _p1_hash = sc.spawn_player(PlayerCfg {
        faction: "天忍教",
        series: 3,
        camp: 1,
        pk_mode: 2,
        pk_value: 0,
        fight_state: 1,
        x: 1000,
        y: 1000,
        life: 5_000,
        mana: 5_000,
        weapon_particular: Some(3),
        skills: vec![(361, 20)],
        ..PlayerCfg::new("p1", "Attacker")
    });
    let p2_hash = sc.spawn_player(PlayerCfg {
        faction: "少林派",
        series: 0,
        camp: 2,
        pk_mode: 1,
        pk_value: 0,
        fight_state: 1,
        x: 1040,
        y: 1000,
        life: 1,
        mana: 1_000,
        ..PlayerCfg::new("p2", "Defender")
    });

    // 1. ForbidChangePK blocks client PK mode switch.
    sc.with_role_mut("p2", |r| {
        r.stats.forbid_change_pk = true;
        r.stats.death_punish = false;
        r.stats.exp = 10_000;
        r.stats.next_exp = 100_000;
        r.stats.cash = 50_000;
    });
    let out_forbid = sc.exec("p2", "pk 0");
    let mode_after_forbid = sc.role_snapshot("p2").2;
    report.record(
        "ForbidChangePK(1) chặn đổi PK",
        "fail pk_forbidden, pk_mode giữ nguyên 1",
        format!("{}, pk_mode={mode_after_forbid}", out_forbid.trim()),
        out_forbid.contains("fail pk_forbidden") && mode_after_forbid == 1,
        out_forbid,
    );

    // 2. SetPunish(0): PvP death loses 0 EXP, 0 cash, 0 ground drops.
    let out_kill_np = sc.exec("p1", &format!("attack {p2_hash} 361"));
    sc.tick(20);
    let (hp_np, exp_np, cash_np) = {
        let accounts = sc.world.accounts.lock().unwrap();
        let r = accounts.get("p2").unwrap().role.as_ref().unwrap();
        (r.stats.life, r.stats.exp, r.stats.cash)
    };
    let ground_np = sc.world.ground_items.lock().unwrap().len();
    report.record(
        "Chết PvP khi SetPunish(0)",
        "HP=0, EXP=10000, cash=50000, ground=0",
        format!("HP={hp_np}, EXP={exp_np}, cash={cash_np}, ground={ground_np}"),
        hp_np == 0 && exp_np == 10_000 && cash_np == 50_000 && ground_np == 0,
        out_kill_np,
    );

    // 3. Clear ForbidChangePK and re-enable SetPunish(1).
    sc.with_role_mut("p1", |r| {
        r.last_attack_at = None;
    });
    sc.with_role_mut("p2", |r| {
        r.stats.forbid_change_pk = false;
        r.stats.death_punish = true;
        r.stats.life = 1;
        r.stats.exp = 10_000;
        r.stats.next_exp = 100_000;
        r.stats.cash = 50_000;
    });
    let out_allow = sc.exec("p2", "pk 2");
    let mode_after_allow = sc.role_snapshot("p2").2;
    report.record(
        "ForbidChangePK(0) cho phép đổi PK",
        "pk_mode=2",
        format!("pk_mode={mode_after_allow}"),
        mode_after_allow == 2,
        out_allow,
    );

    // 4. SetPunish(1): PvP death applies normal penalty (cash or EXP reduced).
    let out_kill_p = sc.exec("p1", &format!("attack {p2_hash} 361"));
    sc.tick(20);
    let (hp_p, exp_p, cash_p) = {
        let accounts = sc.world.accounts.lock().unwrap();
        let r = accounts.get("p2").unwrap().role.as_ref().unwrap();
        (r.stats.life, r.stats.exp, r.stats.cash)
    };
    let penalized = hp_p == 0 && (exp_p < 10_000 || cash_p < 50_000);
    report.record(
        "Chết PvP khi SetPunish(1)",
        "HP=0 và bị phạt EXP/tiền",
        format!("HP={hp_p}, EXP={exp_p}, cash={cash_p}"),
        penalized,
        out_kill_p,
    );

    report.assert_all_passed();
}

