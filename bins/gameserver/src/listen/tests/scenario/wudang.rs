use super::*;

// The expected endpoints below come from the SHXT client wudang.lua and #291,
// independently of the runtime table. Do not replace them with values read back
// from the implementation under test.
#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn scenario_wudang_shxt_values_291() {
    let sc = ScenarioWorld::from_server_data(53).expect("server data must load");
    let client = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client"))
        .expect("client SHXT data");
    let client_tables = PlayerTables::load(&client);
    let root = sc.world.root.lock().unwrap();
    let mut report = ScenarioReport::new("Võ Đang: giá trị SHXT và dữ liệu runtime (#291)");
    // (skill, attribute, tuple component (0/1/2), level-1 value, endpoint, endpoint value)
    let cases = [
        (153, "lightingdamage_v", 0, 1, 20, 5),
        (153, "lightingdamage_v", 2, 1, 20, 75),
        (155, "physicsenhance_p", 0, 5, 20, 75),
        (155, "lightingdamage_v", 0, 6, 20, 12),
        (155, "lightingdamage_v", 2, 6, 20, 115),
        (151, "addphysicsdamage_p", 0, 25, 20, 215),
        (151, "attackratingenhance_p", 0, 15, 20, 72),
        (151, "deadlystrikeenhance_p", 0, 6, 20, 25),
        (152, "addlightingmagic_v", 0, 20, 20, 915),
        (152, "manashield_p", 0, -5, 20, -25),
        (159, "attackratingenhance_p", 0, 24, 20, 450),
        (159, "adddefense_v", 0, 97, 20, 800),
        (164, "lightingdamage_v", 0, 5, 20, 8),
        (164, "lightingdamage_v", 2, 5, 20, 175),
        (164, "stun_p", 0, 20, 20, 55),
        (164, "stun_p", 1, 1, 20, 20),
        (158, "physicsenhance_p", 0, 20, 20, 115),
        (158, "lightingdamage_v", 0, 10, 20, 24),
        (158, "lightingdamage_v", 2, 10, 20, 225),
        (160, "fastwalkrun_p", 0, 18, 20, 60),
        (157, "manashield_p", 0, 25, 20, 99),
        (157, "manashield_p", 1, 2160, 20, 3240),
        (165, "lightingdamage_v", 0, 1, 20, 5),
        (165, "lightingdamage_v", 2, 5, 20, 752),
        (165, "stun_p", 0, 5, 20, 20),
        (165, "skill_misslenum_v", 0, 1, 20, 8),
        (166, "attackspeed_v", 0, 21, 30, 65),
        (166, "castspeed_v", 0, 21, 30, 65),
        (166, "manamax_p", 0, 35, 30, 245),
        (166, "manareplenish_v", 0, 1, 30, 12),
        (166, "lightingenhance_p", 0, 16, 30, 100),
        (267, "physicsenhance_p", 0, 20, 20, 231),
        (267, "lightingdamage_v", 0, 6, 20, 20),
        (267, "lightingdamage_v", 2, 6, 20, 386),
        (267, "attackrating_p", 0, 65, 20, 345),
        (368, "stealmana_p", 0, 1, 20, 5),
        (267, "missle_lifetime_v", 0, 4, 20, 4),
        (365, "lightingdamage_v", 0, 5, 20, 8),
        (365, "lightingdamage_v", 2, 5, 20, 350),
        (365, "stun_p", 0, 10, 20, 20),
        (365, "missle_lifetime_v", 0, 8, 20, 20),
        (368, "physicsenhance_p", 0, 8, 20, 194),
        (368, "lightingdamage_v", 0, 12, 20, 35),
        (368, "lightingdamage_v", 2, 12, 20, 268),
        (368, "attackrating_p", 0, 65, 20, 345),
        (368, "missle_lifetime_v", 0, 4, 20, 4),
    ];
    for (sid, attr, component, start, end_lv, end) in cases {
        for (lv, want) in [(1, start), (end_lv, end)] {
            let eval = |tables: &PlayerTables, data: &DataRoot| {
                let d = tables.skills.get(&sid).expect("skill definition");
                let attrs = crate::lua_vm::eval_skill_script_attribs(
                    data,
                    &d.lvl_set_script,
                    &d.lvl_settings,
                    lv,
                );
                attrs.get(attr).map(|&(a, b, c)| [a, b, c][component])
            };
            let c = eval(&client_tables, &client);
            let s = eval(&sc.world.player_tables, &root);
            report.record(
                format!("{sid} {attr}[{component}] cấp {lv}"),
                want.to_string(),
                format!("client={c:?}, server={s:?}"),
                c == Some(want) && s == Some(want),
                "",
            );
        }
    }
    for (sid, start, end) in [
        (153, 15, 20),
        (155, 10, 15),
        (164, 60, 70),
        (158, 10, 25),
        (157, 60, 160),
        (165, 70, 130),
        (267, 15, 40),
        (365, 60, 150),
        (368, 35, 60),
    ] {
        for (lv, want) in [(1, start), (20, end)] {
            let got = sc.world.player_tables.skills[&sid].skill_cost_at_level(&root, lv);
            report.record(
                format!("Mana {sid} cấp {lv}"),
                format!("(0, {want})"),
                format!("{got:?}"),
                got == (0, want),
                "",
            );
        }
    }
    for (lv, want) in [(1, 1), (20, 5)] {
        let d = &sc.world.player_tables.skills[&267];
        let declared = crate::lua_vm::eval_skill_script_attribs(
            &client,
            &d.lvl_set_script,
            &[("stealmana_p".into(), "sanhuan_taoyue".into())],
            lv,
        );
        assert_eq!(declared.get("stealmana_p").map(|v| v.0), Some(want));
        for (data, tables) in [(&client, &client_tables), (&*root, &sc.world.player_tables)] {
            let d = &tables.skills[&267];
            let active = crate::lua_vm::eval_skill_script_attribs(
                data,
                &d.lvl_set_script,
                &d.lvl_settings,
                lv,
            );
            assert!(
                !active.contains_key("stealmana_p"),
                "SHXT table leaves LvlSetting3 blank; needs a data decision"
            );
        }
        report.record(
            format!("267 hút mana cấp {lv}: chênh lệch bảng/Lua"),
            format!("Lua={want}, bảng SHXT không khai báo"),
            format!("Lua={want}, client/server đều không kích hoạt"),
            true,
            "",
        );
    }
    for (lv, start, collide) in [
        (10, false, false),
        (11, true, false),
        (15, true, false),
        (16, true, true),
        (20, true, true),
    ] {
        let d = sc.world.player_tables.skills[&368].resolved_at_level(&root, lv);
        let ok = d.start_event == start
            && d.collide_event == collide
            && (!start || d.start_skill_id == 371)
            && (!collide || d.collide_skill_id == 162)
            && d.event_skill_level == lv;
        report.record(
            format!("368 ngưỡng chiêu con cấp {lv}"),
            format!("371={start}, 162={collide}, cấp con={lv}"),
            format!(
                "371={}, 162={}, cấp={}",
                d.start_event, d.collide_event, d.event_skill_level
            ),
            ok,
            "",
        );
    }
    report.assert_all_passed();
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_wudang_pve_pvp_291() {
    let mut report = ScenarioReport::new("Võ Đang: thi triển PvE/PvP qua giao thức thật (#291)");
    for sid in [153u16, 155, 164, 158, 165, 267, 365, 368] {
        // A new world per skill prevents a previous missile/buff from making the next case pass.
        let mut sc = ScenarioWorld::from_server_data(53).expect("server data must load");
        let eqt = if [155, 158, 267, 368].contains(&sid) {
            0
        } else {
            -2
        };
        assert_eq!(sc.world.player_tables.skills[&sid].eqt_limit, eqt);
        sc.spawn_player(PlayerCfg {
            faction: "武当派",
            series: 4,
            camp: 1,
            pk_mode: 2,
            weapon_particular: if eqt >= 0 { Some(eqt as u16) } else { None },
            skills: vec![(sid, 20)],
            ..PlayerCfg::new("wd291", "VoDang")
        });
        sc.with_role_mut("wd291", |r| {
            r.stats.dexterity = 250_007;
        });
        let dummy = sc.spawn_dummy(DummyCfg {
            def: 0,
            ..DummyCfg::new(9291, 1032, 1000, 200_000)
        });
        if eqt == 0 {
            let weapon = {
                let mut accounts = sc.world.accounts.lock().unwrap();
                accounts
                    .get_mut("wd291")
                    .unwrap()
                    .role
                    .as_mut()
                    .unwrap()
                    .stats
                    .equipped[2]
                    .take()
            };
            let rejected = sc.exec("wd291", &format!("attack {dummy} {sid}"));
            report.record(
                format!("{sid} thiếu kiếm"),
                "fail wrong_weapon, không trừ mana",
                rejected.trim(),
                rejected.contains("fail wrong_weapon") && sc.role_snapshot("wd291").1 == 5000,
                &rejected,
            );
            sc.with_role_mut("wd291", |r| r.stats.equipped[2] = weapon);
        }
        sc.with_role_mut("wd291", |r| {
            r.stats.fight_state = 0;
            r.last_attack_at = None;
        });
        let rejected = sc.exec("wd291", &format!("attack {dummy} {sid}"));
        report.record(
            format!("{sid} khu an toàn"),
            "fail safe_zone, HP/mana không đổi",
            rejected.trim(),
            rejected.contains("fail safe_zone")
                && sc.role_snapshot("wd291").1 == 5000
                && sc.dummy_hp(dummy) == 200_000,
            &rejected,
        );
        sc.with_role_mut("wd291", |r| {
            r.stats.fight_state = 1;
            r.stats.mana = 0;
            r.last_attack_at = None;
        });
        let rejected = sc.exec("wd291", &format!("attack {dummy} {sid}"));
        report.record(
            format!("{sid} hết mana"),
            "fail no_mana, không gây sát thương",
            rejected.trim(),
            rejected.contains("fail no_mana") && sc.dummy_hp(dummy) == 200_000,
            &rejected,
        );
        sc.with_role_mut("wd291", |r| {
            r.stats.mana = 5000;
            r.last_attack_at = None;
        });
        let out = sc.exec("wd291", &format!("attack {dummy} {sid}"));
        let mana_after_cast = sc.role_snapshot("wd291").1;
        sc.tick(40);
        let hp = sc.dummy_hp(dummy);
        let cost = {
            let root = sc.world.root.lock().unwrap();
            sc.world.player_tables.skills[&sid]
                .skill_cost_at_level(&root, 20)
                .1
        };
        // 368 can steal mana on hit. Check the debit before impacts; the SHXT
        // table does not activate 267 stealmana_p (documented above).
        report.record(
            format!("PvE {sid}"),
            format!("dummy mất HP, trừ {cost} mana lúc cast"),
            format!("HP 200000->{hp}, mana 5000->{mana_after_cast}"),
            !out.contains("fail ") && hp < 200_000 && mana_after_cast == 5000 - cost,
            &out,
        );

        sc.clear_combat_queues();
        sc.world.npcs.lock().unwrap().clear();
        let target = sc.spawn_player(PlayerCfg {
            camp: 2,
            pk_mode: 1,
            life: 200_000,
            x: 1032,
            ..PlayerCfg::new("foe291", "DoiThu")
        });
        sc.with_role_mut("foe291", |r| {
            r.stats.dexterity = 0;
        });
        sc.with_role_mut("wd291", |r| {
            r.stats.mana = 5000;
            r.last_attack_at = None;
        });
        let out = sc.exec("wd291", &format!("attack {target} {sid}"));
        sc.tick(40);
        let hp = sc.role_snapshot("foe291").0;
        report.record(
            format!("PvP {sid}"),
            "đối thủ khác phe mất HP",
            format!("HP 200000->{hp}"),
            !out.contains("fail ") && hp < 200_000,
            &out,
        );
    }
    report.assert_all_passed();
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_wudang_passives_and_shield_291() {
    let mut sc = ScenarioWorld::from_server_data(53).expect("server data must load");
    let mut report = ScenarioReport::new("Võ Đang: bị động và khiên mana (#291)");
    for (sid, lv) in [(151, 20), (152, 20), (160, 20), (166, 30)] {
        sc.spawn_player(PlayerCfg {
            skills: vec![(sid, lv)],
            ..PlayerCfg::new("passive291", "BiDong")
        });
        sc.with_role_mut("passive291", |r| {
            assert!(r.stats.refresh_passives(&sc.world.player_tables, || sc
                .world
                .root
                .lock()
                .unwrap()));
            let b = r.stats.compute_equip_bonuses();
            let ok = match sid {
                151 => b.ar_pct == 72,
                152 => b.mana_shield_pct == -25,
                160 => r.stats.passive_bonuses[0].2.speed_pct == 60,
                166 => {
                    b.attack_speed == 65
                        && b.cast_speed == 65
                        && b.mp_pct == 245
                        && r.stats.passive_bonuses[0].2.mana_regen == 12
                }
                _ => unreachable!(),
            };
            report.record(
                format!("Bị động {sid} cấp {lv}"),
                "áp chỉ số SHXT vào nhân vật",
                format!(
                    "ar={}%, shield={}%, speed={}%, attack={}, cast={}, mp={}%, regen={}",
                    b.ar_pct,
                    b.mana_shield_pct,
                    r.stats.passive_bonuses[0].2.speed_pct,
                    b.attack_speed,
                    b.cast_speed,
                    b.mp_pct,
                    r.stats.passive_bonuses[0].2.mana_regen
                ),
                ok,
                "",
            );
            assert!(
                !r.stats.refresh_passives(&sc.world.player_tables, || sc
                    .world
                    .root
                    .lock()
                    .unwrap()),
                "không cộng bị động lần hai"
            );
        });
    }
    sc.spawn_player(PlayerCfg {
        skills: vec![(159, 20)],
        ..PlayerCfg::new("aura291", "ThatTinh")
    });
    let out = sc.exec("aura291", "aura 159");
    sc.with_role_mut("aura291", |r| {
        let b = r.stats.compute_equip_bonuses();
        report.record(
            "159 chọn vòng sáng",
            "+450% chính xác, +800 né tránh, không trừ mana",
            format!(
                "ar={}%, def={}, mana={}",
                b.ar_pct, b.def_flat, r.stats.mana
            ),
            !out.contains("fail ") && b.ar_pct == 450 && b.def_flat == 800 && r.stats.mana == 5000,
            &out,
        );
    });
    sc.spawn_player(PlayerCfg {
        skills: vec![(157, 20)],
        ..PlayerCfg::new("shield291", "KhienMana")
    });
    let out = sc.exec("shield291", "cast 157");
    sc.with_role_mut("shield291", |r| {
        let b = r.stats.compute_equip_bonuses();
        let frames = r
            .stats
            .skill_states
            .iter()
            .find(|s| s.skill_id == 157)
            .map(|s| s.remaining_frames);
        report.record(
            "157 tạo khiên",
            "99%, 3240 frame, trừ 160 mana, không hồi HP",
            format!(
                "shield={}%, frames={frames:?}, mana={}, life={}",
                b.mana_shield_pct, r.stats.mana, r.stats.life
            ),
            !out.contains("fail ")
                && b.mana_shield_pct == 99
                && frames == Some(3240)
                && r.stats.mana == 4840
                && r.stats.life == 10_000,
            &out,
        );
        for _ in 0..3240 {
            r.stats.tick_skill_states();
        }
        report.record(
            "157 hết hạn",
            "không còn khiên hoặc trạng thái 157",
            format!(
                "shield={}%, states={}",
                r.stats.compute_equip_bonuses().mana_shield_pct,
                r.stats.skill_states.len()
            ),
            r.stats.compute_equip_bonuses().mana_shield_pct == 0
                && r.stats.skill_states.iter().all(|s| s.skill_id != 157),
            "",
        );
    });
    report.assert_all_passed();
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_wudang_child_events_291() {
    let mut report = ScenarioReport::new("Võ Đang: đạn con thực tế 368 → 371/162 (#291)");
    for pvp in [false, true] {
        for (lv, want_start, want_collide) in [
            (10, false, false),
            (11, true, false),
            (15, true, false),
            (16, true, true),
            (20, true, true),
        ] {
            let mut sc = ScenarioWorld::from_server_data(53).expect("server data must load");
            sc.spawn_player(PlayerCfg {
                faction: "武当派",
                series: 4,
                camp: 1,
                pk_mode: 2,
                weapon_particular: Some(0),
                skills: vec![(368, lv)],
                ..PlayerCfg::new("child291", "Kiem")
            });
            let target = if pvp {
                sc.spawn_player(PlayerCfg {
                    camp: 2,
                    pk_mode: 1,
                    life: 200_000,
                    x: 1032,
                    ..PlayerCfg::new("victim291", "Dich")
                })
            } else {
                sc.spawn_dummy(DummyCfg {
                    def: 0,
                    ..DummyCfg::new(9291, 1032, 1000, 200_000)
                })
            };
            let output = sc.exec("child291", &format!("attack {target} 368"));
            let mut seen = std::collections::BTreeSet::new();
            for _ in 0..40 {
                for m in sc.world.missiles.lock().unwrap().iter() {
                    seen.insert((m.skill_id, m.skill_lv));
                }
                sc.tick(1);
            }
            let start = seen.iter().any(|&(sid, _)| sid == 371);
            let collide = seen.iter().any(|&(sid, _)| sid == 162);
            let levels_match = seen.iter().all(|&(sid, child_lv)| ![371, 162].contains(&sid) || child_lv == lv);
            report.record(
                format!("{} 368 cấp {lv}", if pvp { "PvP" } else { "PvE" }),
                format!("371={want_start}, 162={want_collide}, cùng cấp {lv}"),
                format!("371={start}, 162={collide}, seen={seen:?}"),
                !output.contains("fail ") && start == want_start && collide == want_collide && levels_match,
                &output,
            );
        }
    }
    report.assert_all_passed();
}
