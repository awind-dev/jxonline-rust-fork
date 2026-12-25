use super::*;

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_pve_tianren_outer_skills_500() {
    let Some(mut sc) = ScenarioWorld::from_server_data(53) else {
        return;
    };
    let mut report = ScenarioReport::new("PvE Thiên Nhẫn ngoại công 135/141/142/361 (#238/#500)");

    sc.spawn_player(PlayerCfg {
        faction: "天忍教",
        series: 3, // Fire
        camp: 2,
        fight_state: 0,
        skills: vec![(135, 10), (141, 10), (142, 10), (361, 10)],
        ..PlayerCfg::new("tr", "ChienNhan")
    });
    let dummy_id = sc.spawn_dummy(DummyCfg::new(9001, 1048, 1000, 50_000));

    // 1. Weapon gate: EqtLimit=3 (spear required) for all 4 skills.
    for sid in [135u16, 141, 142, 361] {
        let out_none = sc.exec("tr", &format!("cast {sid}"));
        let ok_none = out_none.contains("fail wrong_weapon");
        report.record(
            format!("Skill {sid} không cầm vũ khí"),
            "fail wrong_weapon",
            if ok_none { "fail wrong_weapon" } else { "unexpected" },
            ok_none,
            out_none,
        );
    }

    // Wrong weapon (blade particular=1).
    sc.with_role_mut("tr", |r| {
        let mut w = ItemCatalog::make_sect_gold_weapons("天忍教", &mut || 100).remove(0);
        w.particular = 1;
        r.stats.equipped[2] = Some(w);
    });
    let out_blade = sc.exec("tr", "cast 141");
    report.record(
        "Skill 141 cầm sai vũ khí (đao)",
        "fail wrong_weapon",
        if out_blade.contains("fail wrong_weapon") {
            "fail wrong_weapon"
        } else {
            "unexpected"
        },
        out_blade.contains("fail wrong_weapon"),
        out_blade,
    );

    // Equip spear (particular=3).
    sc.with_role_mut("tr", |r| {
        let mut w = ItemCatalog::make_sect_gold_weapons("天忍教", &mut || 101).remove(0);
        w.particular = 3;
        r.stats.equipped[2] = Some(w);
        r.stats.mana = 5_000;
    });

    // 2. Safe zone check for ring skill 141.
    let out_safe = sc.exec("tr", "cast 141");
    let safe_ok = out_safe == "fail safe_zone\n" && sc.world.missiles.lock().unwrap().is_empty();
    report.record(
        "Skill 141 ở khu an toàn (fight_state=0)",
        "fail safe_zone, 0 đạn",
        format!("{}, {} đạn", out_safe.trim(), sc.world.missiles.lock().unwrap().len()),
        safe_ok,
        out_safe,
    );

    // 3. Fight zone ring cast (141) spawns 16 missiles with uses_ar = false and hits dummy.
    sc.with_role_mut("tr", |r| {
        r.stats.fight_state = 1;
        r.stats.mana = 5_000;
        r.last_attack_at = None;
    });
    let hp_before = sc.dummy_hp(dummy_id);
    let out_ring = sc.exec("tr", "cast 141");
    let (m_count, all_no_ar) = {
        let ms = sc.world.missiles.lock().unwrap();
        (ms.len(), ms.iter().all(|m| !m.uses_ar))
    };
    sc.tick(25);
    let hp_after = sc.dummy_hp(dummy_id);
    let ring_ok = out_ring.contains("ok cast 141") && m_count == 16 && all_no_ar && hp_after < hp_before;
    report.record(
        "Skill 141 tỏa vòng ở khu chiến đấu",
        "16 đạn, uses_ar=false, dummy mất HP",
        format!("{m_count} đạn, no_ar={all_no_ar}, hp {hp_before}->{hp_after}"),
        ring_ok,
        out_ring,
    );

    // 4. Verify IsUseAR metadata on real skills.txt for 135, 141, 142, 361.
    let root = sc.world.root.lock().unwrap();
    for (sid, want_ar) in [(135u16, false), (141, false), (142, true), (361, true)] {
        let base_def = sc.world.player_tables.skills.get(&sid).expect("skill def");
        let def = base_def.resolved_at_level(&root, 10);
        let got_ar = def.is_use_ar;
        report.record(
            format!("IsUseAR của skill {sid}"),
            format!("{want_ar}"),
            format!("{got_ar}"),
            got_ar == want_ar,
            format!("eqt={} form={} num={}", def.eqt_limit, def.missles_form, def.child_skill_num),
        );
    }

    // 5. Level 1 / 10 / 20 damage progression for 135, 141, 142, 361.
    for sid in [135u16, 141, 142, 361] {
        let sdef = sc.world.player_tables.skills.get(&sid);
        let eval_at = |lv: i32| {
            let d = crate::player::SkillDef::evaluate_skill_damage(&root, sdef, sid, 100, lv, 7);
            d.phys_dmg + d.elem_dmg
        };
        let (t1, t10, t20) = (eval_at(1), eval_at(10), eval_at(20));
        let monotonic = t1 <= t10 && t10 <= t20 && t20 > 0;
        report.record(
            format!("Tăng tiến cấp 1/10/20 skill {sid}"),
            "t1 <= t10 <= t20 (>0)",
            format!("lv1={t1}, lv10={t10}, lv20={t20}"),
            monotonic,
            String::new(),
        );
    }
    drop(root);

    sc.clear_combat_queues();
    report.assert_all_passed();
}


#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_pve_tianren_238_full() {
    let Some(mut sc) = ScenarioWorld::from_server_data(53) else {
        return;
    };
    let mut report = ScenarioReport::new("Kiểm chứng toàn diện Thiên Nhẫn Chiến Nhẫn 135/141/142/361 (#238)");

    sc.spawn_player(PlayerCfg {
        faction: "天忍教",
        series: 3, // Fire
        camp: 2,
        fight_state: 1,
        level: 80,
        x: 1000,
        y: 1000,
        life: 10_000,
        mana: 10_000,
        weapon_particular: Some(3), // Spear (EqtLimit=3)
        skills: vec![(135, 20), (141, 20), (142, 20), (361, 20)],
        ..PlayerCfg::new("tr238", "ChienNhanFull")
    });

    // 1. Direct in-world hit verification for ALL 4 skills against dummy NPCs at valid range.
    let cases: &[(u16, i32, &str)] = &[
        (135, 1080, "Tàn Dương Như Huyết (Rad=270)"),
        (141, 1048, "Liệt Hỏa Tình Thiên (vòng 16 viên)"),
        (142, 1036, "Thâu Thiên Hoán Nhật (Rad=60)"),
        (361, 1036, "Vân Long Kích (Rad=60)"),
    ];
    for (idx, &(sid, dx, label)) in cases.iter().enumerate() {
        sc.clear_combat_queues();
        sc.world.npcs.lock().unwrap().clear();
        let did = sc.spawn_dummy(DummyCfg {
            def: 0,
            ..DummyCfg::new(9100 + idx as u32, dx, 1000, 50_000)
        });
        sc.with_role_mut("tr238", |r| {
            r.stats.mana = 10_000;
            r.stats.fight_state = 1;
            r.last_attack_at = None;
        });
        let hp_before = sc.dummy_hp(did);
        let cmd = if sid == 141 {
            format!("cast {sid}")
        } else {
            format!("attack {did} {sid}")
        };
        let mut out = String::new();
        let mut ring_count = 0usize;
        let mut attempts = 0usize;
        let mut hp_after = hp_before;
        while attempts < 10 && hp_after == hp_before {
            attempts += 1;
            sc.clear_combat_queues();
            sc.with_role_mut("tr238", |r| {
                r.stats.mana = 10_000;
                r.stats.fight_state = 1;
                r.last_attack_at = None;
            });
            out = sc.exec("tr238", &cmd);
            if sid == 141 {
                ring_count = sc.world.missiles.lock().unwrap().len();
            }
            sc.tick(30);
            hp_after = sc.dummy_hp(did);
        }
        let ok = if sid == 141 {
            !out.contains("fail ") && ring_count == 16 && hp_after < hp_before
        } else {
            !out.contains("fail ") && hp_after < hp_before
        };
        report.record(
            format!("Đánh trúng dummy: {sid} {label}"),
            if sid == 141 {
                "16 đạn, dummy mất HP"
            } else {
                "trúng mục tiêu, dummy mất HP"
            },
            if sid == 141 {
                format!("{ring_count} đạn, hp {hp_before}->{hp_after} ({attempts} lần)")
            } else {
                format!("hp {hp_before}->{hp_after} ({attempts} lần)")
            },
            ok,
            out,
        );
    }

    // 2. Real IsUseAR hit/miss roll check against a high-defense dummy (def=10_000).
    sc.world.npcs.lock().unwrap().clear();
    let ar_dummy = sc.spawn_dummy(DummyCfg {
        id: 9200,
        name: "HighDefDummy",
        x: 1036,
        y: 1000,
        hp: 200_000,
        def: 10_000,
        phys_res: 0,
        fire_res: 0,
    });
    for (sid, expect_can_miss) in [(135u16, false), (141, false), (142, true), (361, true)] {
        let trials = 40usize;
        let mut hits = 0usize;
        for _ in 0..trials {
            sc.clear_combat_queues();
            sc.world.npcs.lock().unwrap().iter_mut().for_each(|n| {
                if n.id == ar_dummy {
                    n.hp = 200_000;
                }
            });
            sc.with_role_mut("tr238", |r| {
                r.stats.mana = 10_000;
                r.last_attack_at = None;
            });
            let cmd = if sid == 141 {
                format!("cast {sid}")
            } else {
                format!("attack {ar_dummy} {sid}")
            };
            let _ = sc.exec("tr238", &cmd);
            sc.tick(30);
            if sc.dummy_hp(ar_dummy) < 200_000 {
                hits += 1;
            }
        }
        let ok = if expect_can_miss {
            hits < trials
        } else {
            hits == trials
        };
        report.record(
            format!("Tỉ lệ trúng thực tế (def=10000): skill {sid}"),
            if expect_can_miss {
                "có trượt (hits < 40/40)"
            } else {
                "không trượt AR (40/40)"
            },
            format!("{hits}/{trials} đòn trúng"),
            ok,
            String::new(),
        );
    }

    // 3. Evaluate crit / life-steal / mana-steal & damage scaling at levels 1 / 10 / 20.
    let root = sc.world.root.lock().unwrap();
    for sid in [135u16, 141, 142, 361] {
        let sdef = sc.world.player_tables.skills.get(&sid);
        let d1 = crate::player::SkillDef::evaluate_skill_damage(&root, sdef, sid, 100, 1, 7);
        let d10 = crate::player::SkillDef::evaluate_skill_damage(&root, sdef, sid, 100, 10, 7);
        let d20 = crate::player::SkillDef::evaluate_skill_damage(&root, sdef, sid, 100, 20, 7);
        let t1 = d1.phys_dmg + d1.elem_dmg;
        let t10 = d10.phys_dmg + d10.elem_dmg;
        let t20 = d20.phys_dmg + d20.elem_dmg;
        let ok = t1 <= t10 && t10 <= t20 && t20 > 0;
        report.record(
            format!("Cấp 1/10/20 + thuộc tính phụ skill {sid}"),
            "t1<=t10<=t20 (>0)",
            format!(
                "dmg {t1}/{t10}/{t20}, deadly={}%, steal_hp={}%/{}%, steal_mp={}%/{}%",
                d20.fatally_strike_pct,
                d1.steal_life,
                d20.steal_life,
                d1.steal_mana,
                d20.steal_mana
            ),
            ok,
            String::new(),
        );
    }
    drop(root);

    sc.clear_combat_queues();
    report.assert_all_passed();
}
