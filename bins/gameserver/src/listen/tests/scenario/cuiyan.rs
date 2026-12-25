use super::*;

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn scenario_pve_pvp_cuiyan_skills_131() {
    let Some(mut sc) = ScenarioWorld::from_server_data(53) else {
        return;
    };
    let mut report = ScenarioReport::new("PvE & PvP Thúy Yên đến 9x (#131)");

    let cy_hash = sc.spawn_player(PlayerCfg {
        faction: "翠烟门",
        series: 2, // Water
        camp: 1,
        pk_mode: 2, // Slaughter
        fight_state: 1,
        x: 1000,
        y: 1000,
        life: 10_000,
        mana: 10_000,
        weapon_particular: Some(1), // Đao (blade) for 99/105/108/336
        skills: vec![
            (99, 20),
            (100, 20),
            (102, 20),
            (105, 20),
            (108, 20),
            (109, 20),
            (111, 20),
            (113, 20),
            (269, 20),
            (336, 20),
            (337, 20),
        ],
        ..PlayerCfg::new("cy", "ThuyYen")
    });
    let foe_hash = sc.spawn_player(PlayerCfg {
        faction: "少林派",
        series: 0,
        camp: 2,
        pk_mode: 0,
        fight_state: 1,
        x: 1000,
        y: 1140,
        life: 50_000,
        mana: 1_000,
        ..PlayerCfg::new("foe", "DoiThu")
    });
    let dummy_id = sc.spawn_dummy(DummyCfg::new(9101, 1120, 1000, 200_000));
    let _ = cy_hash;

    // 1. ReqLevel 80 for 336, 337, 338.
    for sid in [336u16, 337, 338] {
        let req = sc.world.player_tables.skill_def(sid).map(|d| d.req_level).unwrap_or(-1);
        report.record(
            format!("ReqLevel skill {sid}"),
            "80",
            format!("{req}"),
            req == 80,
            String::new(),
        );
    }

    // 2. Lv 1 / 10 / 20 damage progression for all offensive skills in the #131 table.
    {
        let root = sc.world.root.lock().unwrap();
        for sid in [99u16, 102, 105, 108, 111, 113, 336, 337] {
            let sdef = sc.world.player_tables.skill_def(sid);
            let eval_at = |lv: i32| {
                let d = crate::player::SkillDef::evaluate_skill_damage(&root, sdef, sid, 100, lv, 7);
                d.phys_dmg + d.elem_dmg
            };
            let (t1, t10, t20) = (eval_at(1), eval_at(10), eval_at(20));
            let ok = t1 <= t10 && t10 <= t20 && t20 > 0;
            report.record(
                format!("Tăng tiến cấp 1/10/20 skill {sid}"),
                "t1 <= t10 <= t20 (>0)",
                format!("lv1={t1}, lv10={t10}, lv20={t20}"),
                ok,
                String::new(),
            );
        }

        // 3. Inner physics+cold split for 111 and 337 under 50% cold resist.
        let mut npc = test_npc(53, 9199, 1000, 1000, "ResDummy");
        npc.phys_res = 0;
        npc.cold_res = 50;
        for sid in [111u16, 337] {
            let sdef = sc.world.player_tables.skill_def(sid).expect("skill def");
            let ev = crate::player::SkillDef::evaluate_skill_damage_with_passives_and_energy(
                &root,
                Some(&sc.world.player_tables),
                &[],
                Some(sdef),
                sid,
                100,
                1,
                0,
                1,
            );
            let (_, m_dmg) = npc.apply_split_resist_eval(
                ev.phys_dmg,
                ev.elem_dmg,
                ev.elem,
                ev.elem_channels,
                ev.series,
                ev.series_damage_p,
            );
            let want = ev.elem_channels[0] + (ev.elem_channels[1] * 50 / 100).max(1);
            report.record(
                format!("Tách kháng vật lý/băng skill {sid} (cold_res=50%)"),
                format!("dmg={want} (phys={} + 50% cold={})", ev.elem_channels[0], ev.elem_channels[1]),
                format!("dmg={m_dmg}"),
                m_dmg == want && ev.elem_channels[0] > 0 && ev.elem_channels[1] > 0,
                String::new(),
            );
        }
    }

    // Helper: capture server push lines for `cy`.
    let rx = {
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let sid = sc.world.accounts.lock().unwrap()["cy"].active_session.unwrap();
        sc.world.push_txs.lock().unwrap().insert(sid, tx);
        rx
    };
    let drain = |rx: &std::sync::mpsc::Receiver<String>| -> Vec<String> {
        let mut out = Vec::new();
        while let Ok(l) = rx.try_recv() {
            out.push(l);
        }
        out
    };

    // 4. Cast every offensive skill at the dummy and verify HP drops.
    for sid in [99u16, 102, 105, 108, 111, 113, 336, 337] {
        sc.clear_combat_queues();
        let _ = drain(&rx);
        sc.with_role_mut("cy", |r| {
            r.stats.mana = 10_000;
            r.last_attack_at = None;
        });
        let hp_before = sc.dummy_hp(dummy_id);
        let out = sc.exec("cy", &format!("cast {sid} 1120 1000"));
        // Skill 105 uses SKILL_MGS_RANDONORDER (gen_data=10) over 16 cells + 30-tick fall.
        let ticks = if sid == 105 { 210 } else { 60 };
        sc.tick(ticks);
        let events = drain(&rx);
        let hp_after = sc.dummy_hp(dummy_id);
        let mnew_count = events
            .iter()
            .filter(|l| l.starts_with("mnew ") && l.contains(&format!(" {sid} ")))
            .count();
        let extra_ok = match sid {
            105 => {
                let mut xs = Vec::new();
                let mut ys = Vec::new();
                for l in events.iter().filter(|l| l.starts_with("mnew ") && l.contains(" 105 ")) {
                    let p: Vec<&str> = l.split_whitespace().collect();
                    if p.len() > 6 {
                        xs.push(p[5].parse::<i32>().unwrap_or(0));
                        ys.push(p[6].parse::<i32>().unwrap_or(0));
                    }
                }
                xs.sort_unstable();
                xs.dedup();
                ys.sort_unstable();
                ys.dedup();
                mnew_count == 16
                    && xs.len() == 4
                    && ys.len() == 4
                    && xs.windows(2).chain(ys.windows(2)).all(|w| w[1] - w[0] == 32)
            }
            111 => events.iter().any(|l| l.starts_with("mnew ") && l.contains(" 112 ")),
            336 => {
                mnew_count == 5
                    && events.iter().any(|l| l.starts_with("mnew ") && l.contains(" 382 "))
            }
            337 => events.iter().any(|l| l.starts_with("mnew ") && l.contains(" 338 ")),
            _ => mnew_count >= 1,
        };
        let passed = !out.contains("fail ") && hp_after < hp_before && extra_ok;
        let expected = match sid {
            105 => "16 mnew lưới 4x4 (32px), dummy mất HP",
            111 => "gọi chiêu con 112, dummy mất HP",
            336 => "5 mnew + gọi chiêu con 382, dummy mất HP",
            337 => "gọi chiêu con 338, dummy mất HP",
            _ => ">=1 mnew, dummy mất HP",
        };
        report.record(
            format!("PvE cast skill {sid} Lv.20"),
            expected,
            format!("mnew={mnew_count}, hp {hp_before}->{hp_after}, extra_ok={extra_ok}"),
            passed,
            out,
        );
    }

    // 5. Buff / heal skills: 269 (heal via tick_life_replenish), 100 (reflect state), 109 (speed state).
    sc.clear_combat_queues();
    sc.with_role_mut("cy", |r| {
        r.stats.life = 2_000;
        r.stats.mana = 10_000;
        r.last_attack_at = None;
    });
    let out_269 = sc.exec("cy", "cast 269 1000 1000");
    {
        let start = sc.world.frames.load(Ordering::Relaxed);
        let mut accounts = sc.world.accounts.lock().unwrap();
        let role = accounts.get_mut("cy").and_then(|a| a.role.as_mut()).unwrap();
        for now in start + 1..=start + 60 {
            tick_life_replenish(role, now);
        }
        sc.world.frames.store(start + 60, Ordering::Relaxed);
    }
    let hp_269 = sc.role_snapshot("cy").0;
    report.record(
        "Buff/hồi máu skill 269 (Băng Tâm Trái Ảnh)",
        "HP tăng (>2000)",
        format!("hp 2000->{hp_269}"),
        !out_269.contains("fail ") && hp_269 > 2_000,
        out_269,
    );

    for sid in [100u16, 109] {
        sc.with_role_mut("cy", |r| {
            r.stats.skill_states.clear();
            r.stats.mana = 10_000;
            r.last_attack_at = None;
        });
        let out = sc.exec("cy", &format!("cast {sid}"));
        let states = sc.role_snapshot("cy").4;
        report.record(
            format!("Buff skill {sid}"),
            "tạo skill_state (>=1)",
            format!("states={states}"),
            !out.contains("fail ") && states >= 1,
            out,
        );
    }

    // 6. PvP via missile system: 336 and 337 hit enemy player and emit mnew + mend.
    for sid in [336u16, 337] {
        sc.clear_combat_queues();
        let _ = drain(&rx);
        sc.with_role_mut("cy", |r| {
            r.stats.mana = 10_000;
            r.last_attack_at = None;
        });
        let hp_before = sc.role_snapshot("foe").0;
        let out = sc.exec("cy", &format!("attack {foe_hash} {sid}"));
        sc.tick(60);
        let events = drain(&rx);
        let hp_after = sc.role_snapshot("foe").0;
        let has_mnew = events.iter().any(|l| l.starts_with("mnew ") && l.contains(&format!(" {sid} ")));
        let has_mend = events.iter().any(|l| l.starts_with("mend "));
        report.record(
            format!("PvP skill {sid} qua hệ thống đạn"),
            "có mnew + mend, đối thủ mất HP",
            format!("mnew={has_mnew}, mend={has_mend}, foe_hp {hp_before}->{hp_after}"),
            !out.contains("fail ") && has_mnew && has_mend && hp_after < hp_before,
            out,
        );
    }

    report.assert_all_passed();
}
