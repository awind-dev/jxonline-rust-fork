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
