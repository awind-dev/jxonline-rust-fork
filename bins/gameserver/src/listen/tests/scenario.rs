use super::*;
use crate::item::{ItemCatalog, ItemInstance};
use crate::player::{CharacterStats, PlayerSkill};
use std::path::Path;

/// Configuration for spawning a single minimal player inside a scenario world.
#[derive(Clone, Debug)]
struct PlayerCfg {
    acct: &'static str,
    name: &'static str,
    faction: &'static str,
    series: u8,
    camp: i32,
    pk_mode: u8,
    pk_value: i32,
    team_id: u32,
    level: i32,
    x: i32,
    y: i32,
    life: i32,
    mana: i32,
    fight_state: i32,
    weapon_particular: Option<u16>,
    skills: Vec<(u16, i32)>,
}

impl PlayerCfg {
    fn new(acct: &'static str, name: &'static str) -> Self {
        Self {
            acct,
            name,
            faction: "",
            series: 0,
            camp: 1,
            pk_mode: 0,
            pk_value: 0,
            team_id: 0,
            level: 80,
            x: 1000,
            y: 1000,
            life: 10_000,
            mana: 5_000,
            fight_state: 1,
            weapon_particular: None,
            skills: Vec::new(),
        }
    }
}

/// Configuration for spawning a minimal stationary target dummy NPC.
#[derive(Clone, Debug)]
struct DummyCfg {
    id: u32,
    name: &'static str,
    x: i32,
    y: i32,
    hp: i32,
    def: i32,
    phys_res: i32,
    fire_res: i32,
}

impl DummyCfg {
    fn new(id: u32, x: i32, y: i32, hp: i32) -> Self {
        Self {
            id,
            name: "Dummy",
            x,
            y,
            hp,
            def: 10,
            phys_res: 0,
            fire_res: 0,
        }
    }
}

#[derive(Clone, Debug)]
struct StepRecord {
    name: String,
    expected: String,
    actual: String,
    passed: bool,
    output: String,
}

struct ScenarioReport {
    title: String,
    steps: Vec<StepRecord>,
}

impl ScenarioReport {
    fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            steps: Vec::new(),
        }
    }

    fn record(
        &mut self,
        name: impl Into<String>,
        expected: impl Into<String>,
        actual: impl Into<String>,
        passed: bool,
        output: impl Into<String>,
    ) {
        self.steps.push(StepRecord {
            name: name.into(),
            expected: expected.into(),
            actual: actual.into(),
            passed,
            output: output.into(),
        });
    }

    fn to_markdown(&self) -> String {
        let mut s = format!("### Scenario: {}\n\n", self.title);
        s.push_str("| Bước | Kỳ vọng | Thực tế | Kết quả |\n");
        s.push_str("|---|---|---|---|\n");
        for st in &self.steps {
            let status = if st.passed { "PASS" } else { "FAIL" };
            let exp = st.expected.replace('\n', " / ");
            let act = st.actual.replace('\n', " / ");
            s.push_str(&format!("| {} | {} | {} | {} |\n", st.name, exp, act, status));
        }
        let failed: Vec<&StepRecord> = self.steps.iter().filter(|st| !st.passed).collect();
        if !failed.is_empty() {
            s.push_str("\n#### Chi tiết bước FAIL\n");
            for st in failed {
                let snippet = st.output.replace('\n', " | ");
                s.push_str(&format!("- **{}**: `{}`\n", st.name, snippet));
            }
        }
        s
    }

    fn assert_all_passed(&self) {
        let md = self.to_markdown();
        println!("{md}");
        assert!(
            self.steps.iter().all(|s| s.passed),
            "Scenario failed:\n{md}"
        );
    }
}

/// Minimal headless world for deterministic PvE and PvP/PK scenario testing.
struct ScenarioWorld {
    world: World,
    world_id: i32,
    next_session: u64,
}

impl ScenarioWorld {
    fn from_server_data(world_id: i32) -> Option<Self> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        if !path.is_dir() {
            return None;
        }
        let root = DataRoot::open(path).ok()?;
        let tables = PlayerTables::load(&root);
        let catalog = ItemCatalog::load(&root);
        let mut obstacles = HashMap::new();
        let ((rx, ry), _, _, _) = jx_data::locate_with_offset(1000, 1000);
        for dx in -1..=1 {
            for dy in -1..=1 {
                obstacles.insert((world_id, rx + dx, ry + dy), Box::new([0u8; 512]));
            }
        }
        let world = World {
            accounts: Default::default(),
            admin_card_accounts: Default::default(),
            spawn_world: world_id,
            spawn_x: 1000,
            spawn_y: 1000,
            frames: AtomicU64::new(100),
            next_session: Default::default(),
            push_txs: Mutex::new(HashMap::new()),
            goddess: None,
            ladder: Default::default(),
            save_tx: None,
            tickets: Default::default(),
            online_count: Default::default(),
            bishop_tx: None,
            player_tables: tables,
            item_catalog: catalog,
            quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
            root: Mutex::new(root),
            loaded_worlds: Default::default(),
            indoor_worlds: Default::default(),
            revive_positions: Default::default(),
            default_revive: Default::default(),
            npcs: Default::default(),
            map_objs: Default::default(),
            gold_templates: Default::default(),
            repair_params: Default::default(),
            ground_items: Default::default(),
            next_uid: AtomicU32::new(1),
            obstacles,
            trades: Default::default(),
            teams: Default::default(),
            missions: Default::default(),
            projectiles: Default::default(),
            missiles: Default::default(),
            pending_melee: Default::default(),
            pending_casts: Default::default(),
            laid_traps: Default::default(),
            traps: Default::default(),
            trap_scripts: Default::default(),
            safe_zones: Default::default(),
            toggle_gate_tids: Default::default(),
        };
        Some(Self {
            world,
            world_id,
            next_session: 1,
        })
    }

    fn spawn_player(&mut self, cfg: PlayerCfg) -> u32 {
        let mut stats = CharacterStats::new_wood(&self.world.player_tables);
        stats.faction = cfg.faction.into();
        stats.series = cfg.series;
        stats.camp = cfg.camp;
        stats.cur_camp = cfg.camp;
        stats.pk_mode = cfg.pk_mode;
        stats.pk_value = cfg.pk_value;
        stats.level = cfg.level;
        stats.fight_state = cfg.fight_state;
        stats.life_max = cfg.life;
        stats.life = cfg.life;
        stats.mana_max = cfg.mana;
        stats.mana = cfg.mana;
        stats.skills = cfg
            .skills
            .into_iter()
            .map(|(id, level)| PlayerSkill { id, level, exp: 0 })
            .collect();
        if let Some(particular) = cfg.weapon_particular {
            let mut weapon: ItemInstance =
                ItemCatalog::make_sect_gold_weapons("天忍教", &mut || self.world.next_uid.fetch_add(1, Ordering::Relaxed))
                    .remove(0);
            weapon.particular = particular;
            stats.equipped[2] = Some(weapon);
            stats.recalc_equip_bonuses(&self.world.player_tables);
            stats.life = cfg.life;
            stats.life_max = cfg.life;
            stats.mana = cfg.mana;
            stats.mana_max = cfg.mana;
        }
        let role = Role {
            name: cfg.name.into(),
            world: self.world_id,
            x: cfg.x,
            y: cfg.y,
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
            team_id: cfg.team_id,
        };
        let sid = self.next_session;
        self.next_session += 1;
        self.world.accounts.lock().unwrap().insert(
            cfg.acct.into(),
            Account {
                password: String::new(),
                role: Some(role),
                active_session: Some(sid),
            },
        );
        crate::team::fnv1a(cfg.acct)
    }

    fn spawn_dummy(&self, cfg: DummyCfg) -> u32 {
        let mut npc = test_npc(self.world_id, cfg.id, cfg.x, cfg.y, cfg.name);
        npc.hp = cfg.hp;
        npc.hp_max = cfg.hp;
        npc.base_hp_max = cfg.hp;
        npc.def = cfg.def;
        npc.base_def = cfg.def;
        npc.phys_res = cfg.phys_res;
        npc.base_phys_res = cfg.phys_res;
        npc.fire_res = cfg.fire_res;
        npc.base_fire_res = cfg.fire_res;
        self.world.npcs.lock().unwrap().push(npc);
        cfg.id
    }

    fn with_role_mut<F: FnOnce(&mut Role)>(&self, acct: &str, f: F) {
        let mut accounts = self.world.accounts.lock().unwrap();
        let role = accounts
            .get_mut(acct)
            .and_then(|a| a.role.as_mut())
            .expect("role exists");
        f(role);
    }

    fn role_snapshot(&self, acct: &str) -> (i32, i32, u8, i32, usize) {
        let accounts = self.world.accounts.lock().unwrap();
        let r = accounts[acct].role.as_ref().unwrap();
        (
            r.stats.life,
            r.stats.mana,
            r.stats.pk_mode,
            r.stats.pk_value,
            r.stats.skill_states.len(),
        )
    }

    fn dummy_hp(&self, id: u32) -> i32 {
        self.world
            .npcs
            .lock()
            .unwrap()
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.hp)
            .unwrap_or(0)
    }

    fn exec(&self, acct: &str, cmd: &str) -> String {
        let sid = self
            .world
            .accounts
            .lock()
            .unwrap()
            .get(acct)
            .and_then(|a| a.active_session)
            .unwrap_or(1);
        let mut acc = Some(acct.to_string());
        command(cmd, &mut acc, sid, &self.world)
    }

    fn tick(&self, frames: u64) {
        for _ in 0..frames {
            let now = self.world.frames.fetch_add(1, Ordering::Relaxed) + 1;
            tick_pending_casts(&self.world, now);
            tick_pending_melee(&self.world, now);
            tick_projectiles(&self.world, now);
            tick_missiles(&self.world, now);
            let mut accounts = self.world.accounts.lock().unwrap();
            crate::pk::tick(&mut accounts, now);
        }
    }

    fn clear_combat_queues(&self) {
        self.world.missiles.lock().unwrap().clear();
        self.world.projectiles.lock().unwrap().clear();
        self.world.pending_casts.lock().unwrap().clear();
        self.world.pending_melee.lock().unwrap().clear();
    }
}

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
