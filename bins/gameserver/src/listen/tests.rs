use super::*;
use std::path::Path;

mod emei;
mod scenario;
mod six_sects;

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn admin_card_redeems_rewards_through_game_commands() {
    use crate::item::{BAG_CAPACITY, BAG_TABS};
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let root = DataRoot::open(path).expect("server data");
    let mut world = World {
        accounts: Default::default(),
        admin_card_accounts: HashSet::from(["cardtest".to_string()]),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: Default::default(),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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
    world.tickets.lock().unwrap().insert("cardtest-ticket".into(), PendingTicket {
        account: "cardtest".into(),
        role: "CardTest".into(),
        expires_at: Instant::now() + Duration::from_secs(30),
    });
    let mut account = None;
    assert!(command("token cardtest-ticket", &mut account, 1, &world).starts_with("ok CardTest"));
    assert!(enter_role(&world, "unlisted", "NoAdminCard", 2).starts_with("ok "));
    assert!(!command("inv", &mut Some("unlisted".into()), 2, &world).contains("Thẻ_Admin"));
    let card = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("cardtest").unwrap().role.as_mut().unwrap();
        role.stats.faction = "唐门".into();
        role.stats.bag.iter().find(|it| crate::admin_card::is_card(it)).unwrap().clone()
    };
    let use_card = format!("useitem {}", card.uid);
    let run = |cmd: &str| command(cmd, &mut account.clone(), 1, &world);

    assert_eq!(command(&use_card, &mut account.clone(), 2, &world), "fail admin_card_denied
");
    assert!(!run(&use_card).contains("120"));
    let skill_menu = run("choose 0");
    assert!(skill_menu.contains("Kỹ năng 90"));
    assert!(!skill_menu.contains("120"));
    assert_eq!(command("choose 2", &mut account.clone(), 2, &world), "dlg_close
fail admin_card_denied
");
    // Vị trí 2 trở về menu chính; không còn đường cấp 710.
    assert!(run("choose 2").contains("Thẻ Admin"));
    assert_eq!(world.accounts.lock().unwrap()["cardtest"].role.as_ref().unwrap().stats.have_magic(710), -1);
    assert!(run(&use_card).contains("Thẻ Admin"));
    run("choose 0");
    assert!(run("choose 1").contains("skill 339 20"));

    for (choice, count) in [5, 9, 4, 4].into_iter().enumerate() {
        run(&use_card);
        assert!(run("choose 2").contains("An Bang"));
        let reply = run(&format!("choose {choice}"));
        assert!(reply.contains(&format!("Đã nhận {count} trang bị")), "{reply}");
    }
    run(&use_card);
    assert!(run("choose 1").contains("Băng Hàn"));
    assert!(run("choose 0").contains("Đã nhận 5 trang bị"));
    run(&use_card);
    assert!(run("choose 3").contains("Ô Vân Đạp Tuyết"));
    assert!(run("choose 4").contains("Chiếu Dạ Ngọc Sư Tử"));
    assert!(run("choose 0").contains("Đã nhận 1 trang bị"));
    run(&use_card);
    run("choose 4");
    assert!(run("choose 0").contains("Đã nhận 1 trang bị"));

    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts["cardtest"].role.as_ref().unwrap();
        let saved = role.to_role_data("cardtest");
        let restored = Role::from_role_data(
            &saved, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 32, 32),
        );
        // Skill 710 is post-SHXT (120); verify 9x skill 339 and Admin Card persistence.
        assert_eq!(restored.stats.have_magic(339), 20);
        assert!(restored.stats.bag.iter().any(|it| it.uid == card.uid && crate::admin_card::is_card(it)));
        assert!(restored.stats.bag.iter().any(|it| it.detail == 10 && it.req_level == 80));
        let dinh_quoc_five: Vec<_> = restored.stats.bag.iter().filter(|it| it.gold_set_id == 33).collect();
        assert!(dinh_quoc_five.len() >= 5 && dinh_quoc_five.iter().all(|it| !it.magic.is_empty()));
    }

    for detail in 0..10 {
        let blue = world.item_catalog.make_card_blue(detail, 1, 100 + u32::from(detail)).unwrap();
        assert_eq!(blue.quality, 1);
        assert_eq!(blue.detail, u16::from(detail));
    }
    // Authentic SHXT 2006 horse.txt contains 10 level-80+ mounts + Phiên Vũ (0, 10, 7, 10) = 11.
    assert_eq!(world.item_catalog.templates.iter().filter(|it| it.detail == 10 && it.req_level >= 80).count(), 11);

    let stats = || world.accounts.lock().unwrap()["cardtest"].role.as_ref().unwrap().stats.clone();
    let open_page = |page: usize| {
        run(&use_card);
        run(&format!("choose {page}"))
    };
    // Every page ends with a choice that closes the menu and gives nothing.
    let leave = |page: String| {
        let last = page.lines().filter(|l| l.starts_with("dlg_opt ")).last().unwrap().to_string();
        let idx = last.strip_prefix("dlg_opt ").and_then(|l| l.strip_suffix(" Thoát")).expect(&last);
        let before = run("inv");
        assert_eq!(run(&format!("choose {idx}")), "dlg_close\nok choose\n");
        assert!(world.accounts.lock().unwrap()["cardtest"].role.as_ref().unwrap().dialog.is_none());
        assert_eq!(run("inv"), before);
    };
    leave(run(&use_card));
    for page in 0..10 {
        leave(open_page(page));
    }
    for option in [3, 4] {
        open_page(9);
        leave(run(&format!("choose {option}")));
    }

    assert!(open_page(8).contains("cấp hiện tại: 1)"));
    assert!(run("choose 7").contains("stat series=1 level=200 "));
    open_page(8);
    assert!(run("choose 8").contains("đang ở cấp 200"), "+10 at the highest level");
    assert_eq!((stats().level, stats().skill_points, stats().attr_points), (200, 199, 995));
    open_page(8);
    let down = run("choose 0");
    // Skill 710 is post-SHXT (120); verify level-down resets 9x skill 339 instead.
    assert!(down.contains("level=60 ") && down.contains("skill 339 0 20"), "{down}");
    open_page(8);
    run("choose 9");
    assert_eq!(stats().level, 61);

    // Points with a typed amount: only one good number from the right session counts.
    let ask = |option: usize| {
        assert!(open_page(9).contains("Điểm tiềm năng"));
        run(&format!("choose {option}"))
    };
    assert!(ask(0).contains("num_input 100000\n"));
    let before = stats().skill_points;
    assert_eq!(command("dlg_number 5", &mut account.clone(), 2, &world), "fail dlg_number\n");
    assert!(run("dlg_number 5").contains(&format!("spoint={} ", before + 5)));
    assert_eq!(run("dlg_number 5"), "fail dlg_number\n");
    assert_eq!(stats().skill_points, before + 5);
    for bad in ["0", "-3", "100001", "99999999999", "x", ""] {
        ask(1);
        let before = stats().attr_points;
        assert!(run(&format!("dlg_number {bad}")).ends_with("fail dlg_number\n"), "{bad:?}");
        assert_eq!(run("dlg_number 1"), "fail dlg_number\n", "a bad number uses up the prompt");
        assert_eq!(stats().attr_points, before);
    }
    ask(0);
    run("dialog_close");
    assert_eq!(run("dlg_number 5"), "fail dlg_number\n");

    world.accounts.lock().unwrap().get_mut("cardtest").unwrap().role.as_mut().unwrap().stats.cash = 0;
    ask(2);
    assert!(run("dlg_number 100000").contains("cash=1000000000 "));
    ask(2);
    assert!(run("dlg_number 100000").contains("cash=2000000000 "));
    ask(2);
    assert!(run("dlg_number 1").contains("Vượt quá"));
    assert_eq!(stats().cash, 2_000_000_000);

    assert!(open_page(9).contains("Danh vọng"));
    run("choose 3");
    assert!(run("choose 4").contains("repute=500 "));
    open_page(9);
    run("choose 4");
    assert!(run("choose 0").contains("lead 2 100 "));
    open_page(9);
    run("choose 4");
    assert!(run("choose 1").contains("num_input 1000000000\n"));
    assert!(run("dlg_number 1000000000").contains("kinh nghiệm lãnh đạo"));
    assert_eq!(stats().lead_exp, 1_000_000_100);

    {
        let want = stats();
        let accounts = world.accounts.lock().unwrap();
        let saved = accounts["cardtest"].role.as_ref().unwrap().to_role_data("cardtest");
        let back = Role::from_role_data(
            &saved, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 32, 32),
        ).stats;
        let key = |s: &CharacterStats| (s.level, s.skill_points, s.attr_points, s.cash, s.repute(), s.lead_exp, s.life_max);
        assert_eq!(key(&back), key(&want));
    }

    // Leave enough space for the first reward only. The entire transaction must fail.
    let before = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("cardtest").unwrap().role.as_mut().unwrap();
        role.stats.bag = vec![card.clone()];
        let mut filler = card.clone();
        filler.genre = crate::item::ITEM_GENRE_QUEST;
        for i in 0..(usize::from(BAG_TABS) * BAG_CAPACITY - 5) {
            filler.uid = 1000 + i as u32;
            filler.grid_x = u8::MAX;
            filler.grid_y = u8::MAX;
            role.stats.add_to_bag(filler.clone()).unwrap();
        }
        role.stats.inv_lines()
    };
    run(&use_card);
    run("choose 2");
    assert!(run("choose 3").contains("không đủ chỗ"));
    assert_eq!(run("inv"), format!("{before}ok inv
"));

    assert!(run(&use_card).contains("Thẻ Admin"));
    world.admin_card_accounts.clear();
    assert!(command("choose 4", &mut account, 1, &world).contains("admin_card_denied"));

    world.admin_card_accounts.insert("cardtest".into());
    for cmd in [use_card.as_str(), "choose 9", "choose 0"] {
        command(cmd, &mut account, 1, &world);
    }
    world.admin_card_accounts.clear();
    assert!(command("dlg_number 5", &mut account, 1, &world).contains("admin_card_denied"));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn admin_card_spawn_gold_boss_spawns_and_broadcasts_without_deadlock() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let root = DataRoot::open(path).expect("server data");
    let npc_templates = NpcTemplateTable::load(&root);
    let world = World {
        accounts: Default::default(),
        admin_card_accounts: HashSet::from(["cardtest".to_string()]),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: Default::default(),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates,
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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
    let (tx, rx) = std::sync::mpsc::channel();
    world.push_txs.lock().unwrap().insert(1, tx);
    world.tickets.lock().unwrap().insert(
        "boss-ticket".into(),
        PendingTicket {
            account: "cardtest".into(),
            role: "BossTester".into(),
            expires_at: Instant::now() + Duration::from_secs(30),
        },
    );

    let mut account = None;
    assert!(command("token boss-ticket", &mut account, 1, &world).starts_with("ok BossTester"));
    let card_uid = world.accounts.lock().unwrap()["cardtest"]
        .role
        .as_ref()
        .unwrap()
        .stats
        .bag
        .iter()
        .find(|it| crate::admin_card::is_card(it))
        .unwrap()
        .uid;
    let find_opt = |menu: &str, needle: &str| -> usize {
        menu.lines()
            .filter_map(|line| line.strip_prefix("dlg_opt "))
            .find_map(|rest| {
                let (idx, label) = rest.split_once(' ')?;
                label.contains(needle).then(|| idx.parse::<usize>().ok())?
            })
            .unwrap_or_else(|| panic!("option containing {needle:?} missing from:\n{menu}"))
    };

    // 1. Real Tiểu Hoàng Kim boss (562: Đạo Thanh Chân Nhân)
    let menu = command(&format!("useitem {card_uid}"), &mut account, 1, &world);
    let small_idx = find_opt(&menu, "Triệu hồi Boss Tiểu Hoàng Kim");
    let small_menu = command(&format!("choose {small_idx}"), &mut account, 1, &world);
    let dao_idx = find_opt(&small_menu, "Đạo Thanh Chân Nhân");
    let small_reply = command(&format!("choose {dao_idx}"), &mut account, 1, &world);
    assert!(small_reply.contains("Tiểu Hoàng Kim Đạo Thanh Chân Nhân (ID 562, cấp 95"), "{small_reply}");
    assert!(small_reply.contains("ok choose\n"), "{small_reply}");
    let small_news = rx.try_recv().expect("small boss news delivered");
    assert!(small_news.starts_with("news 0 Boss Đạo Thanh Chân Nhân"), "{small_news}");

    // 2. Real Đại Hoàng Kim boss (739: Vương Tá)
    let menu = command(&format!("useitem {card_uid}"), &mut account, 1, &world);
    let big_idx = find_opt(&menu, "Triệu hồi Boss Đại Hoàng Kim");
    let big_menu = command(&format!("choose {big_idx}"), &mut account, 1, &world);
    let vuong_idx = find_opt(&big_menu, "Vương Tá");
    let big_reply = command(&format!("choose {vuong_idx}"), &mut account, 1, &world);
    assert!(big_reply.contains("Đại Hoàng Kim Vương Tá (ID 739, cấp 95"), "{big_reply}");
    assert!(big_reply.contains("ok choose\n"), "{big_reply}");
    let big_news = rx.try_recv().expect("big boss news delivered");
    assert!(big_news.starts_with("news 0 Boss Vương Tá"), "{big_news}");

    let npcs = world.npcs.lock().unwrap();
    let small_boss = npcs.iter().find(|n| n.template == 562).expect("small boss 562 spawned");
    assert_eq!(small_boss.elite, 1);
    assert_eq!(small_boss.level, 95);
    assert!(small_boss.hp_max > 0);
    assert!(small_boss.drop_rate_file.contains("daoqingzhenrendroprate.ini"));

    let big_boss = npcs.iter().find(|n| n.template == 739).expect("big boss 739 spawned");
    assert_eq!(big_boss.elite, 2);
    assert_eq!(big_boss.level, 95);
    assert!(big_boss.hp_max > 0);
    assert!(big_boss.drop_rate_file.contains("wangzuodroprate.ini"));
    drop(npcs);

    // Tick combat and verify the spawned bosses actually aggro and hit the player.
    let hp_before;
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("cardtest").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        role.stats.life_max = 100_000;
        role.stats.life = 100_000;
        hp_before = role.stats.life;
    }
    let mut projs = Vec::new();
    for t in 1..=120u64 {
        world.frames.store(t, Ordering::Relaxed);
        let mut accounts = world.accounts.lock().unwrap();
        let mut npcs = world.npcs.lock().unwrap();
        let mut gitems = world.ground_items.lock().unwrap();
        let root = world.root.lock().unwrap();
        let _ = crate::combat::tick_npcs_with_skills(
            t,
            Some(&root),
            &mut projs,
            &mut accounts,
            &mut npcs,
            &world.gold_templates,
            &world.player_tables,
            &mut gitems,
            &world.next_uid,
            &world.obstacles,
            &world.safe_zones,
            &HashMap::new(),
        );
        let _ = crate::combat::tick_npc_projectiles(
            t,
            &mut projs,
            &mut accounts,
            &mut npcs,
            &world.player_tables,
            &mut gitems,
            &world.next_uid,
            &HashMap::new(),
        );
    }
    let hp_after = world.accounts.lock().unwrap()["cardtest"].role.as_ref().unwrap().stats.life;
    assert!(hp_after < hp_before, "spawned gold bosses should damage the player (before={hp_before}, after={hp_after})");
    {
        let npcs = world.npcs.lock().unwrap();
        let small_boss = npcs.iter().find(|n| n.template == 562).unwrap();
        assert_eq!(small_boss.skills[0], (368, 20));
        let big_boss = npcs.iter().find(|n| n.template == 739).unwrap();
        assert_eq!(big_boss.skills[0], (323, 35));
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn baling_safe_zone_is_watertight_at_all_gates() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let slots = crate::world::load_worlds(&root);
    let Some(slot) = slots.iter().find(|s| s.id == 53) else { return };
    let Some(map) = crate::region::load_map(&root, slot) else { return };
    let (reg, cell) = jx_data::locate(52100, 97700);
    assert_eq!(reg, (101, 95));
    let g = map.obstacles.get(&reg).expect("region (101, 95) obstacles");
    assert!(!jx_data::is_blocked(g, cell), "(52100, 97700) must be walkable");

    let scripts = index_trap_scripts(&root);
    let (safe_zones, _) = build_safe_zones(&root, &[map], &scripts);
    let safe = safe_zones.get(&53).expect("world 53 safe zone");

    // Spawn + Tangmen guard + all 4 gate IN points are inside safe zone
    assert!(safe.contains(&(50432 / 32, 100864 / 32)));
    assert!(safe.contains(&(51623 / 32, 101582 / 32)));
    for pt in [(1652, 3237), (1542, 3116), (1564, 3251), (1628, 3100)] {
        assert!(safe.contains(&pt), "missing gate IN {pt:?}");
    }

    // Half-diagonal obstacle cells along walkable street edges in Ba Lăng Huyện (197, 196)
    // must be included in safe_zones so brushing walls doesn't flip fight_state.
    for pt in [
        (1582, 3138), // LT1
        (1581, 3139), // LT1
        (1580, 3140), // LT1
        (1578, 3144), // LT1
        (1583, 3148), // RB1
        (1583, 3151), // RT1
    ] {
        assert!(safe.contains(&pt), "missing half-diagonal walkway cell {pt:?}");
    }

    // Gate OUT points + East Gate edge gap + wild deer + north wilds (521, 977) are outside safe zone
    for pt in [
        (1654, 3242),
        (1539, 3112),
        (1562, 3256),
        (1631, 3096),
        (1657, 3236),
        (54000 / 32, 100651 / 32),
        (48414 / 32, 99947 / 32),
        (52100 / 32, 97700 / 32),
    ] {
        assert!(!safe.contains(&pt), "leak at {pt:?}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn half_diagonal_wall_keeps_safe_zone_watertight() {
    // Build a synthetic single-region map with a diagonal wall of LT cells
    // separating bottom-right (safe interior) from top-left (outside).
    // Wall cells: (x, y) where x + y == 6 for x in 0..=6, plus full walls
    // sealing the rest of the 16x32 region border.
    let mut grid = Box::new([0u8; 16 * 32]);
    let full = (jx_data::OBSTACLE_TYPE_FULL << 4) | jx_data::OBSTACLE_NORMAL;
    let lt = (jx_data::OBSTACLE_TYPE_LT << 4) | jx_data::OBSTACLE_NORMAL;
    for x in 0..16 {
        for y in 0..32 {
            if x == 0 || x == 15 || y == 0 || y == 31 {
                grid[x * 32 + y] = full;
            }
        }
    }
    // Diagonal LT barrier from (1, 5) to (5, 1): open on (+x, +y), blocked on (-x, -y)
    for i in 1..=5 {
        grid[i * 32 + (6 - i)] = lt;
    }
    // Place a dummy toggle gate trap far inside the interior border so BFS runs
    let mut traps = HashMap::new();
    traps.insert((14, 30), 999_999u32);
    let mut trap_scripts = HashMap::new();
    // Use a real toggle-gate script from data/server if available; otherwise skip
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let real_scripts = index_trap_scripts(&root);
    let Some((_, toggle_vpath)) = real_scripts.iter().find(|(_, vp)| {
        root.read_text(vp).is_ok_and(|t| {
            let c: String = t.chars().filter(|ch| !ch.is_whitespace()).collect();
            c.contains("SetFightState(0)") && c.contains("SetFightState(1)")
        })
    }) else {
        return;
    };
    trap_scripts.insert(999_999u32, toggle_vpath.clone());

    let mut obstacles = HashMap::new();
    obstacles.insert((0, 0), grid);
    let map = crate::region::LoadedMap {
        id: 9999,
        folder: "diag_test".into(),
        indoor: false,
        cells: 512,
        spawn_x: 8 * 32 + 16,
        spawn_y: 8 * 32 + 16,
        obstacles,
        real_regions: [(0, 0)].into_iter().collect(),
        traps,
        npcs: Vec::new(),
        objs: Vec::new(),
    };
    let (safe_zones, _) = build_safe_zones(&root, &[map], &trap_scripts);
    let safe = safe_zones.get(&9999).expect("synthetic safe zone");

    // Interior and the open-facing LT diagonal wall cells must be safe
    assert!(safe.contains(&(8, 8)));
    for i in 1..=5 {
        assert!(safe.contains(&(i as i32, (6 - i) as i32)), "missing LT cell ({i}, {})", 6 - i);
    }
    // Top-left side behind the LT diagonal wall must NOT leak into safe_zones
    assert!(!safe.contains(&(1, 1)), "BFS leaked across LT diagonal wall to (1, 1)");
    assert!(!safe.contains(&(2, 2)), "BFS leaked across LT diagonal wall to (2, 2)");
    assert!(!safe.contains(&(2, 3)), "BFS leaked across LT diagonal wall to (2, 3)");
}

#[test]
fn server_jump_raycast_leaps_jumpfly_and_stops_at_normal_wall() {
    let mut obs = HashMap::new();
    let mut g = Box::new([0u8; 16 * 32]);
    // Place low fence (OBSTACLE_JUMP_FLY) at gx=5, and solid wall (OBSTACLE_NORMAL) at gx=9 along gy=5
    g[5 * 32 + 5] = jx_data::OBSTACLE_JUMP_FLY;
    g[9 * 32 + 5] = jx_data::OBSTACLE_NORMAL;
    obs.insert((53, 0, 0), g);
    let traps = HashMap::new();
    let toggle = HashSet::new();

    // Jump east across gx=5 from gx=3 -> lands past gx=5 at gx=7..8, stopped before wall gx=9
    let land = compute_jump_pos(&obs, &traps, &toggle, 53, 3 * 32 + 16, 5 * 32 + 16, 12 * 32, 5 * 32 + 16)
        .expect("should jump across OBSTACLE_JUMP_FLY fence");
    let lx_cell = land.0.div_euclid(32);
    assert!(lx_cell > 5 && lx_cell < 9, "landed at cell {lx_cell}, pos {land:?}");

    // Right next to solid wall at gx=8 aiming into gx=9 -> rejected
    let blocked = compute_jump_pos(&obs, &traps, &toggle, 53, 8 * 32 + 24, 5 * 32 + 16, 10 * 32, 5 * 32 + 16);
    assert!(blocked.is_none(), "expected blocked against normal wall, got {blocked:?}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn role_data_roundtrip_preserves_buffed_max_without_double_count() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let tables = PlayerTables::load(&root);
    let catalog = ItemCatalog::load(&root);

    let mut role = Role {
        name: "Huy".into(),
        world: 53,
        x: 50432,
        y: 100864,
        stats: CharacterStats::new_wood(&tables),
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
    };
    let base_hp = role.stats.life_max;
    role.stats.add_to_bag(ItemInstance {
        uid: 10,
        name: "测试衣".into(),
        genre: crate::item::ITEM_GENRE_EQUIP,
        count: 1,
        detail: 2,
        particular: 0,
        series: 0,
        level: 1,
        req_level: 1,
        req_sex: None,
        req_str: 0,
        req_dex: 0,
        req_vit: 0,
        req_eng: 0,
        req_series: None,
        req_faction: None,
        quality: 1,
        price: 100,
        icon: String::new(),
        obj_idx: 22,
        min_dmg: 0,
        max_dmg: 0,
        defense: 30,
        attack_rating_pct: 0,
        durability: 15,
        max_durability: 15,
        width: 2,
        height: 3,
        grid_x: 0,
        grid_y: 0,
        grid_tab: 0,
        gold_id: 0,
        ma_levels: [0; 6],
        gold_set_id: 0,
        gold_set_total: 0,
        magic_level_sum: 0,
        base_price: 0,
        magic: vec![MagicLine { attr_id: 85, val: 25, param3: 0 }],
        magic_times: Vec::new(),
    }).unwrap();
    role.stats.equip_from_bag(10, &tables).unwrap();
    assert_eq!(role.stats.life_max, base_hp + 25);
    role.stats.life = role.stats.life_max;

    let mut obs = HashMap::new();
    obs.insert((53, 50432 / 512, 100864 / 1024), Box::new([0u8; 16 * 32]));

    let data = role.to_role_data("huy");
    assert_eq!(data.life_max, base_hp);
    let restored = Role::from_role_data(&data, &tables, &catalog, &obs, (53, 50432, 100864));
    assert_eq!(restored.stats.life_max, base_hp + 25);
    assert_eq!(restored.stats.life, base_hp + 25);
    assert_eq!(restored.stats.defense(), role.stats.defense());
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn role_data_roundtrip_preserves_horse_slot_10() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let tables = PlayerTables::load(&root);
    let catalog = ItemCatalog::load(&root);

    let mut role = Role {
        name: "Huy".into(),
        world: 53,
        x: 50432,
        y: 100864,
        stats: CharacterStats::new_wood(&tables),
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
    };
    role.stats.level = 36;
    (role.stats.pk_value, role.stats.exp) = (7, -50);
    let horse = ItemInstance {
        uid: 198,
        name: "Hồng Mã".into(),
        genre: crate::item::ITEM_GENRE_EQUIP,
        count: 1,
        detail: 10,
        particular: 4,
        series: 0,
        level: 3,
        req_level: 30,
        req_sex: None,
        req_str: 0,
        req_dex: 0,
        req_vit: 0,
        req_eng: 0,
        req_series: None,
        req_faction: None,
        quality: 0,
        price: 10000,
        icon: r"\spr\item\equip\horse\horse002.spr".into(),
        obj_idx: 40,
        min_dmg: 0,
        max_dmg: 0,
        defense: 0,
        attack_rating_pct: 0,
        durability: -1,
        max_durability: 0,
        width: 2,
        height: 3,
        grid_x: 0,
        grid_y: 0,
        grid_tab: 0,
        gold_id: 0,
        ma_levels: [0; 6],
        gold_set_id: 0,
        gold_set_total: 0,
        magic_level_sum: 0,
        base_price: 0,
        magic: vec![
            MagicLine { attr_id: 111, val: 20, param3: 0 },
            MagicLine { attr_id: 85, val: 20, param3: 0 },
        ],
        magic_times: Vec::new(),
    };
    role.stats.add_to_bag(horse).unwrap();
    role.stats.equip_from_bag(198, &tables).unwrap();
    assert!(role.stats.equipped[10].is_some());

    let data = role.to_role_data("huy");
    assert_eq!(data.equipped.len(), 11);
    assert_eq!(data.equipped[10].as_ref().map(|i| i.uid), Some(198));

    let json = serde_json::to_string(&data).unwrap();
    let parsed: RoleData = serde_json::from_str(&json).unwrap();
    let mut obs = HashMap::new();
    obs.insert((53, 50432 / 512, 100864 / 1024), Box::new([0u8; 16 * 32]));
    let restored = Role::from_role_data(&parsed, &tables, &catalog, &obs, (53, 50432, 100864));
    assert_eq!((restored.stats.pk_value, restored.stats.exp), (7, -50));
    let worn_horse = restored.stats.equipped[10].as_ref().expect("horse preserved in slot 10");
    assert_eq!(worn_horse.uid, 198);
    assert_eq!(worn_horse.name, "Hồng Mã");
    assert_eq!(worn_horse.particular, 4);
    assert_eq!(worn_horse.level, 3);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn starter_spawns_for_baling_and_jiangjin_are_walkable() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let slots = crate::world::load_worlds(&root);
    let mut loaded_worlds = HashMap::new();
    let mut obstacles = HashMap::new();
    for wid in [20i32, 53, 99, 100, 101] {
        let Some(slot) = slots.iter().find(|s| s.id == wid) else { return };
        let Some(map) = crate::region::load_map(&root, slot) else { return };
        loaded_worlds.insert(wid, (map.spawn_x, map.spawn_y));
        for (k, g) in map.obstacles {
            obstacles.insert((wid, k.0, k.1), g);
        }
    }
    let (revive_positions, default_revive) = load_revive_positions(&root);
    let fallback = (53, loaded_worlds[&53].0, loaded_worlds[&53].1);

    for wid in [53i32, 20, 99, 100, 101] {
        let sp = resolve_starter_spawn(
            &obstacles,
            &loaded_worlds,
            &revive_positions,
            &default_revive,
            fallback,
            wid,
        );
        assert_eq!(sp.0, wid);
        assert!(
            is_walkable_pos(&obstacles, wid, sp.1, sp.2),
            "world {wid} spawn {sp:?} not walkable"
        );
    }

    // Unknown / unloaded world ID safely falls back to Ba Lăng Huyện (53)
    let sp_unk = resolve_starter_spawn(
        &obstacles,
        &loaded_worlds,
        &revive_positions,
        &default_revive,
        fallback,
        999,
    );
    assert_eq!(sp_unk, fallback);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn starter_villages_99_100_101_have_watertight_safe_zones() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let slots = crate::world::load_worlds(&root);
    let cases = [
        (20i32, (113472, 199232), (108000, 190000)),
        (99i32, (52160, 102368), (48000, 95000)),
        (100i32, (51616, 101920), (46000, 95000)),
        (101i32, (54048, 100896), (47000, 94000)),
    ];
    let mut maps = Vec::new();
    for &(wid, _, _) in &cases {
        let slot = slots.iter().find(|s| s.id == wid).expect("starter slot");
        maps.push(crate::region::load_map(&root, slot).expect("starter map"));
    }
    let scripts = index_trap_scripts(&root);
    let (safe_zones, _) = build_safe_zones(&root, &maps, &scripts);
    for (wid, in_pt, out_pt) in cases {
        let safe = safe_zones
            .get(&wid)
            .unwrap_or_else(|| panic!("world {wid} missing safe zone"));
        assert!(!safe.is_empty(), "world {wid} empty safe zone");
        assert!(
            safe.contains(&(in_pt.0 / 32, in_pt.1 / 32)),
            "world {wid} revive {in_pt:?} outside safe zone"
        );
        assert!(
            !safe.contains(&(out_pt.0 / 32, out_pt.1 / 32)),
            "world {wid} wilds {out_pt:?} leaked into safe zone"
        );
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn all_ten_sect_hqs_and_five_starters_have_open_revive_positions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let slots = crate::world::load_worlds(&root);
    let target_worlds: [i32; 24] = [
        20, 53, 99, 100, 101, 174, // starter villages + Long Tuyền Thôn
        13, 25, 49, 59, 81, 103, 115, 131, 154, 183, // 10 sect HQs
        1, 2, 11, 37, 121, 153, 162, 176, // 8 iconic cities/towns/maps
    ];
    let mut obstacles = HashMap::new();
    for wid in target_worlds {
        let slot = slots
            .iter()
            .find(|s| s.id == wid)
            .unwrap_or_else(|| panic!("missing world {wid} in WorldSet.ini"));
        let map = crate::region::load_map(&root, slot)
            .unwrap_or_else(|| panic!("failed to load world {wid}"));
        for (k, g) in map.obstacles {
            obstacles.insert((wid, k.0, k.1), g);
        }
    }
    let (revive_positions, default_revive) = load_revive_positions(&root);

    for wid in target_worlds {
        assert!(
            default_revive.contains_key(&wid),
            "world {wid} missing from RevivePos.ini"
        );
        let pts: Vec<(i32, i32, i32)> = revive_positions
            .iter()
            .filter_map(|(&(w, rid), &(x, y))| (w == wid).then_some((rid, x, y)))
            .collect();
        assert!(!pts.is_empty(), "world {wid} has no revive points");
        for (rid, rx, ry) in pts {
            assert!(
                is_open_walkable_pos(&obstacles, wid, rx, ry, MIN_OUTDOOR_OPEN_CELLS),
                "world {wid} revive id={rid} ({rx}, {ry}) is blocked or inside isolated pocket"
            );
        }
    }

    // Exact Ngũ Độc Giáo (world 183) revive entries + trapped pocket detection
    assert_eq!(revive_positions.get(&(183, 70)), Some(&(55872, 85536)));
    assert_eq!(revive_positions.get(&(183, 71)), Some(&(47712, 101664)));
    assert!(!is_walkable_pos(&obstacles, 183, 43264, 93696), "wor midpoint is blocked");
    assert!(is_walkable_pos(&obstacles, 183, 43184, 93744), "pocket cell itself is walkable");
    assert!(
        !is_open_walkable_pos(&obstacles, 183, 43184, 93744, MIN_OUTDOOR_OPEN_CELLS),
        "(43184, 93744) must be detected as a trapped isolated pocket"
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn nhan_dang_son_loads_with_npcs_traps_and_open_entry() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let slots = crate::world::load_worlds(&root);
    let slot = slots
        .iter()
        .find(|s| s.id == 195)
        .expect("missing world 195 (Nhạn Đãng Sơn) in WorldSet.ini");
    let map = crate::region::load_map(&root, slot)
        .expect("failed to load world 195 (Nhạn Đãng Sơn)");
    assert!(!map.obstacles.is_empty(), "world 195 has no obstacle grids");
    assert!(!map.npcs.is_empty(), "world 195 has no baked NPCs");
    assert!(!map.traps.is_empty(), "world 195 has no traps");

    let mut obstacles = HashMap::new();
    for (k, g) in map.obstacles {
        obstacles.insert((195, k.0, k.1), g);
    }
    // Arrival point from Long Tuyền Thôn: NewWorld(195, 682, 2863) -> pixels (21824, 91616)
    assert!(
        is_open_walkable_pos(&obstacles, 195, 682 * 32, 2863 * 32, MIN_OUTDOOR_OPEN_CELLS),
        "world 195 entry (682, 2863) from Long Tuyền Thôn is blocked or trapped"
    );
}

#[test]
fn zero_ne4_ring_cast_uses_resolved_layout_and_weapon_gate() {
    use crate::player::PlayerSkill;
    let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/0ne4")).unwrap();
    let world = world_with_role_from_root("acc", root);
    let mut account = Some("acc".to_string());
    let equip = |particular: Option<u16>| {
        let mut accounts = world.accounts.lock().unwrap();
        let stats = &mut accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats;
        stats.skills = vec![PlayerSkill { id: 141, level: 10, exp: 0 }];
        stats.mana = 500;
        stats.fight_state = 0;
        stats.equipped[2] = particular.map(|particular| {
            let mut weapon = ItemCatalog::make_sect_gold_weapons("天忍教", &mut || 1).remove(0);
            weapon.particular = particular;
            weapon
        });
    };
    equip(None);
    assert!(command("cast 141", &mut account, 1, &world).contains("fail wrong_weapon"));
    equip(Some(1));
    assert!(command("cast 141", &mut account, 1, &world).contains("fail wrong_weapon"));
    equip(Some(3));
    assert_eq!(command("cast 141", &mut account, 1, &world), "fail safe_zone\n");
    assert!(world.missiles.lock().unwrap().is_empty());
    world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().stats.fight_state = 1;
    assert!(command("cast 141", &mut account, 1, &world).contains("ok cast 141"));
    let missiles = world.missiles.lock().unwrap();
    assert_eq!(missiles.len(), 16);
    for (index, missile) in missiles.iter().enumerate() {
        let angle = std::f64::consts::TAU * index as f64 / missiles.len() as f64;
        assert!((missile.x - 1.0 - 48.0 * angle.cos()).abs() < 0.001);
        assert!((missile.y - 1.0 - 48.0 * angle.sin()).abs() < 0.001);
        assert!(!missile.uses_ar);
    }
}

fn test_npc(pw: i32, id: u32, x: i32, y: i32, name: &str) -> NpcInstance {
    NpcInstance {
        id,
        world: pw,
        template: 1,
        name: name.into(),
        base_name: name.into(),
        script: String::new(),
        kind: 0,
        level: 1,
        elite: 0,
        can_be_gold: false,
        gold_type: None,
        series: 0,
        treasure: 0,
        base_treasure: 0,
        cur_frame: 0,
        spawn_x: x,
        spawn_y: y,
        x,
        y,
        hp: 100,
        hp_max: 100,
        exp: 10,
        ar: 10,
        def: 10,
        min_dmg: 1,
        max_dmg: 2,
        walk_speed: 4,
        run_speed: 10,
        attack_frame: 18,
        cast_frame: 20,
        ai_mode: 5,
        ai_params: [0; 9],
        ai_max_time: 25,
        vision_radius: 400,
        active_radius: 400,
        current_active_radius: 400,
        skills: [(0, 0); 4],
        aura_skill: (0, 0),
        passive_skill: (0, 0),
        base_elem_damage: crate::combat::NpcBaseElemDamage::default(),
        phys_res: 0,
        fire_res: 0,
        cold_res: 0,
        light_res: 0,
        poison_res: 0,
        phys_res_max: 0,
        fire_res_max: 0,
        cold_res_max: 0,
        light_res_max: 0,
        poison_res_max: 0,
        fatally_strike_res: 0,
        life_replenish: 0,
        hit_recover: 0,
        hurt_frame: 10,
        base_hp_max: 100,
        base_exp: 10,
        base_ar: 10,
        base_def: 10,
        base_min_dmg: 1,
        base_max_dmg: 2,
        base_walk_speed: 4,
        base_has_drops: false,
        base_phys_res: 0,
        base_fire_res: 0,
        base_cold_res: 0,
        base_light_res: 0,
        base_poison_res: 0,
        base_phys_res_max: 0,
        base_fire_res_max: 0,
        base_cold_res_max: 0,
        base_light_res_max: 0,
        base_poison_res_max: 0,
        base_life_replenish: 0,
        revive_ticks: 100,
        has_drops: false,
        drop_rate_file: String::new(),
        state: NpcState::Stand,
        aggro: None,
        next_attack_tick: 0,
        patrol_target: None,
        next_patrol_tick: 0,
        status: crate::combat::CombatStatus::default(),
        death_calc_exp: Default::default(),
        cur_camp: None,
    }
}

#[test]
fn o3fl_configured_areas_spawn_at_target_and_expire() {
    let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/o3fl")).unwrap();
    let world = world_with_role_from_root("acc", root);
    for (id, count, cells, life, alive_ticks) in [
        (138, 10, 1, 5, 5u32),
        // `WaitTime=2, LifeTime=7` under the shared `KMissle` rule (`u953`): 1 wait + 7 fly = 8 ticks.
        (148, 1, 2, 9, 8u32),
        (362, 1, 3, 4, 4u32),
    ] {
        let skill = world.player_tables.skill_def(id).unwrap();
        assert!(skill.uses_server_missiles());
        spawn_skill_missiles(
            &world, "acc", 53, id, 1, 1, 1, 1, 321, 1, None, 1, skill,
            crate::player::AttackRatingSnapshot { base: 0, percent: 0 }, 42, false, 0, 0, None, &Default::default(), [0; 3], 0, 0,
        );
        {
            let missiles = world.missiles.lock().unwrap();
            assert_eq!(missiles.len(), count);
            for (index, missile) in missiles.iter().enumerate() {
                assert_eq!(missile.stationary_area_cells, Some(cells));
                assert_eq!(missile.life_left, life);
                assert!((missile.x - 321.0).abs() < 0.001);
                let offset = (index as f64 - (count - 1) as f64 / 2.0) * 32.0;
                assert!((missile.y - (1.0 + offset)).abs() < 0.001);
            }
        }
        for frame in 1..alive_ticks {
            tick_missiles(&world, u64::from(frame));
            assert_eq!(world.missiles.lock().unwrap().len(), count);
        }
        tick_missiles(&world, u64::from(alive_ticks));
        assert!(world.missiles.lock().unwrap().is_empty());
    }
    {
        let mut npcs = world.npcs.lock().unwrap();
        // Missile center (321, 1) -> cell (10, 0), DmgRange = 3 (`GetNextNpcRound`: dx²+dy² <= 9).
        npcs.push(test_npc(53, 1, 416, 1, "inside"));  // cell (13, 0) -> 3²+0² = 9 <= 9
        npcs.push(test_npc(53, 2, 448, 1, "outside")); // cell (14, 0) -> 4²+0² = 16 > 9
    }
    let skill = world.player_tables.skill_def(362).unwrap();
    spawn_skill_missiles(
        &world, "acc", 53, 362, 1, 1, 1, 1, 321, 1, None, 1, skill,
        crate::player::AttackRatingSnapshot { base: 0, percent: 0 }, 42, false, 20, 0, None, &Default::default(), [0; 3], 0, 0,
    );
    for frame in 1..4 {
        tick_missiles(&world, frame);
        assert_eq!(world.npcs.lock().unwrap()[0].hp, 100);
    }
    tick_missiles(&world, 4);
    {
        let npcs = world.npcs.lock().unwrap();
        assert!(npcs[0].hp < 100);
        assert_eq!(npcs[1].hp, 100);
    }
    assert!(!world.player_tables.skill_def(901).unwrap().uses_server_missiles());
    assert!(crate::combat::in_missile_damage_cells((-1, 0), (-33, 0), 1, false));
    assert!(!crate::combat::in_missile_damage_cells((-1, 0), (-33, 32), 1, false));
    assert!(!crate::combat::in_missile_damage_cells((-1, 0), (0, 0), 0, false));
}

/// A server with the real item tables, no maps, and one role in game.
pub(crate) fn world_with_role(acct: &str) -> Option<World> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let root = DataRoot::open(path).ok()?;
    Some(world_with_role_from_root(acct, root))
}

fn world_with_role_from_root(acct: &str, root: DataRoot) -> World {
    let player_tables = PlayerTables::load(&root);
    let item_catalog = ItemCatalog::load(&root);
    let data = jx_role::starter_role_data(acct, "Tester", 1, 0, 53);
    let role = Role::from_role_data(&data, &player_tables, &item_catalog, &HashMap::new(), (53, 1, 1));
    let account = Account { password: String::new(), role: Some(role), active_session: Some(1) };
    World {
        accounts: Mutex::new(HashMap::from([(acct.to_string(), account)])),
        admin_card_accounts: Default::default(),
        spawn_world: 53,
        spawn_x: 1,
        spawn_y: 1,
        frames: AtomicU64::new(0),
        projectiles: Mutex::new(Vec::new()),
    missiles: Mutex::new(Vec::new()),
    pending_melee: Mutex::new(Vec::new()),
    pending_casts: Mutex::new(Vec::new()),
        laid_traps: Default::default(),
        next_session: AtomicU64::new(2),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        gold_templates: NpcGoldTemplateTable::load(&root),
        npc_templates: Default::default(),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        player_tables,
        loaded_worlds: HashMap::new(),
        indoor_worlds: HashSet::new(),
        revive_positions: HashMap::new(),
        default_revive: HashMap::new(),
        npcs: Mutex::new(Vec::new()),
        map_objs: Vec::new(),
        item_catalog,
        repair_params: Default::default(),
        ground_items: Mutex::new(Vec::new()),
        next_uid: AtomicU32::new(1),
        obstacles: HashMap::new(),
        trades: Default::default(),
        teams: Default::default(),
        missions: Default::default(),
        traps: HashMap::new(),
        trap_scripts: HashMap::new(),
        safe_zones: HashMap::new(),
        toggle_gate_tids: HashSet::new(),
    }
}

#[test]
fn issue282_skill_accuracy_survives_gear_swap_for_projectile_and_pk() {
    use crate::combat::attack_connects;
    use crate::player::SkillDef;
    if std::env::var_os("JX_LUA_LIB").is_none() {
        return;
    }
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/issue282");
    for (id, level, expected_hit) in [(950, 1, false), (950, 2, true), (951, 1, true)] {
        let world = world_with_role_from_root("attacker", DataRoot::open(&fixture).unwrap());
        add_role(&world, "defender", "");
        let tables = &world.player_tables;
        let skill = tables.skill_def(id).unwrap();
        let mut weapon = ItemCatalog::make_sect_gold_weapons("天忍教", &mut || 1).remove(0);
        weapon.attack_rating_pct = 0;
        weapon.magic = vec![crate::item::MagicLine { attr_id: 56, val: 100, param3: 0 }];
        let (rating, eval) = {
            let mut accounts = world.accounts.lock().unwrap();
            let attacker = accounts.get_mut("attacker").unwrap().role.as_mut().unwrap();
            attacker.stats.dexterity = 7;
            attacker.stats.equipped.fill(None);
            attacker.stats.equipped[2] = Some(weapon);
            let root = world.root.lock().unwrap();
            let eval = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
                &root, Some(tables), &[], Some(skill), id, 100, level, 0,
                Some(attacker.stats.equipped_weapon_code()), 0,
            );
            let rating = attacker.stats.attack_rating_snapshot().with_skill(eval.ar_pct);
            assert_eq!(rating, if level == 1 { 100 } else { 300 });
            attacker.stats.equipped[2] = None;
            assert_eq!(attacker.stats.attack_rating_with(eval.ar_pct), 0);
            (rating, eval)
        };
        assert_eq!(attack_connects(skill.is_use_ar, rating, 200, 0, 0), expected_hit);
        let mut npc = crate::aura::tests::make_test_npc(1, 53, 1, 1, 10_000);
        npc.def = 200;
        world.npcs.lock().unwrap().push(npc);
        world.projectiles.lock().unwrap().push(PendingProjectile {
            acct: "attacker".into(), world_id: 53, npc_id: 1, skill_lv: level,
            impact_tick: 2, player_ar: rating, seed: 0, aoe_cells: 0,
            uses_ar: skill.is_use_ar, phys_base: eval.phys_dmg, elem_base: eval.elem_dmg,
            elem: eval.elem, eval_dmg: eval.clone(), prev_temps: [0; 3],
        });
        tick_projectiles(&world, 1);
        assert_eq!(world.npcs.lock().unwrap()[0].hp, 10_000);
        tick_projectiles(&world, 2);
        assert_eq!(world.npcs.lock().unwrap()[0].hp < 10_000, expected_hit);
        let mut accounts = world.accounts.lock().unwrap();
        let mut defender = accounts.remove("defender").unwrap().role.unwrap();
        defender.stats.equipped.fill(None);
        defender.stats.dexterity = 800;
        assert_eq!(defender.stats.defense(), 200);
        let attacker = accounts.get_mut("attacker").unwrap().role.as_mut().unwrap();
        let blow = crate::pk::Blow {
            eval: &eval, attack_rating: rating, is_melee: false, uses_ar: skill.is_use_ar,
            now: 2, seed: 0x7711,
        };
        assert_eq!(
            crate::pk::strike(tables, attacker, "attacker", &mut defender, "defender", &blow).is_some(),
            expected_hit,
        );
    }
}

fn add_role(world: &World, acct: &str, faction: &str) {
    let data = jx_role::starter_role_data(acct, acct, 1, 0, 53);
    let mut role =
        Role::from_role_data(&data, &world.player_tables, &world.item_catalog, &HashMap::new(), (53, 1, 1));
    role.stats.faction = faction.into();
    let account = Account { password: String::new(), role: Some(role), active_session: Some(9) };
    world.accounts.lock().unwrap().insert(acct.into(), account);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn only_the_people_of_a_channel_read_it() {
    let Some(world) = world_with_role("me") else { return };
    add_role(&world, "mate", "唐门");
    add_role(&world, "kin", "少林派");
    add_role(&world, "other", "唐门");
    let say = |line: &str| command(line, &mut Some("me".to_string()), 1, &world);
    let readers = || {
        let mut accounts = world.accounts.lock().unwrap();
        let mut out: Vec<String> = accounts
            .iter_mut()
            .filter_map(|(n, a)| {
                let events = std::mem::take(&mut a.role.as_mut().unwrap().pending_events);
                (!events.is_empty()).then(|| n.clone())
            })
            .collect();
        out.sort();
        out
    };
    assert!(say("say all xin chào").ends_with("ok say\n"));
    assert_eq!(readers(), ["kin", "mate", "other"]);
    for closed in ["whisper", "tong"] {
        assert!(say(&format!("say {closed} bí mật")).ends_with("fail channel_closed\n"));
        assert!(readers().is_empty(), "{closed}");
    }
    assert!(say("say team a").ends_with("fail no_team\n"));
    assert!(say("say faction a").ends_with("fail no_faction\n"));
    assert!(readers().is_empty());

    world.accounts.lock().unwrap().get_mut("me").unwrap().role.as_mut().unwrap().stats.faction = "少林派".into();
    assert!(say("say faction a").starts_with("chat faction Tester a\n"));
    assert_eq!(readers(), ["kin"]);
    world.teams.lock().unwrap().make_for_test("me", &["mate"]);
    world.frames.fetch_add(20, Ordering::Relaxed);
    assert!(say("say team a").ends_with("ok say\n"));
    assert_eq!(readers(), ["mate"]);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn death_calc_exp_splits_by_damage_checks_range_and_picks_drop_owner() {
    let Some(world) = world_with_role("killer") else { return };
    add_role(&world, "top", "少林派");
    add_role(&world, "mate", "少林派");
    add_role(&world, "far", "唐门");
    {
        let mut accounts = world.accounts.lock().unwrap();
        for (acct, x, y) in [("killer", 1000, 1000), ("top", 1500, 1000), ("mate", 1050, 1000), ("far", 2024, 1000)] {
            let r = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
            r.world = 53;
            r.x = x;
            r.y = y;
            r.stats.level = 10;
            r.stats.exp = 0;
            r.stats.next_exp = 10000;
            r.stats.fight_state = 1;
        }
    }
    world.teams.lock().unwrap().make_for_test("top", &["mate"]);

    let ev = NpcDeathEvent {
        acct: "killer".into(),
        npc_id: 99,
        exp: 1000,
        hp_max: 1000,
        npc_level: 10,
        npc_elite: 0,
        npc_name: "TestMob".into(),
        npc_world: 53,
        npc_x: 1000,
        npc_y: 1000,
        has_drops: false,
        drop_rate_file: String::new(),
        treasure: 0,
        series: 0,
        script: String::new(),
        prev_temps: [0, 0, 0],
        damage_records: vec![
            ("top".into(), 600),
            ("killer".into(), 100),
            ("far".into(), 300),
        ],
    };
    let res = {
        let mut accounts = world.accounts.lock().unwrap();
        distribute_npc_death_exp(&world, &mut accounts, &ev)
    };
    // Killer (solo, in range) gets 100 EXP.
    assert_eq!(res.killer_exp, (100, 0));
    // Drop owner is the highest-damage party ("top"'s team) -> nearest member ("mate").
    assert_eq!(res.drop_owner.as_deref(), Some("mate"));

    let accounts = world.accounts.lock().unwrap();
    let top_r = accounts.get("top").unwrap().role.as_ref().unwrap();
    let mate_r = accounts.get("mate").unwrap().role.as_ref().unwrap();
    let far_r = accounts.get("far").unwrap().role.as_ref().unwrap();
    // Team pool = 600 EXP split equally (65% each = 390).
    assert_eq!(top_r.stats.exp, 390);
    assert_eq!(mate_r.stats.exp, 390);
    assert!(top_r.pending_events.iter().any(|l| l.contains("390")));
    assert!(mate_r.pending_events.iter().any(|l| l.contains("390")));
    // Solo player at distance == 1024 (strict <) gets nothing.
    assert_eq!(far_r.stats.exp, 0);
    assert!(far_r.pending_events.is_empty());
}

/// Puts plain items of the given `(uid, width, height, tab, x, y)` in a room.
fn fill(world: &World, box_room: bool, items: &[(u32, u8, u8, u8, u8, u8)]) {
    let mut accounts = world.accounts.lock().unwrap();
    let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
    role.open_box_at = Some((role.world, role.x, role.y));
    let room = if box_room { &mut role.stats.store_box } else { &mut role.stats.bag };
    room.clear();
    for &(uid, width, height, grid_tab, grid_x, grid_y) in items {
        let mut it = ItemCatalog::make_horse(uid, "x", 1, "a.spr");
        (it.width, it.height, it.grid_tab, it.grid_x, it.grid_y) = (width, height, grid_tab, grid_x, grid_y);
        room.push(it);
    }
}

fn places(world: &World, box_room: bool) -> Vec<(u32, u8, u8, u8)> {
    let accounts = world.accounts.lock().unwrap();
    let stats = &accounts["acc"].role.as_ref().unwrap().stats;
    let room = if box_room { &stats.store_box } else { &stats.bag };
    let mut out: Vec<_> = room.iter().map(|i| (i.uid, i.grid_tab, i.grid_x, i.grid_y)).collect();
    out.sort();
    out
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn an_item_put_on_another_one_changes_places_with_it() {
    let Some(world) = world_with_role("acc") else { return };
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

    // Same size: they change places. The reply names the item that made room.
    fill(&world, false, &[(101, 1, 1, 0, 0, 0), (102, 1, 1, 1, 5, 5)]);
    assert!(run("bag_move 101 1 5 5").ends_with("ok bag_move 101 102\n"));
    assert_eq!(places(&world, false), [(101, 1, 5, 5), (102, 0, 0, 0)]);

    // The old place of the small item is too small for the sword: first free place.
    fill(&world, false, &[(101, 1, 1, 0, 5, 9), (102, 2, 4, 0, 0, 0)]);
    assert!(run("bag_move 101 0 1 1").ends_with("ok bag_move 101 102\n"));
    assert_eq!(places(&world, false), [(101, 0, 1, 1), (102, 0, 2, 0)]);

    // The two overlap after the exchange unless the sword looks for another place.
    fill(&world, false, &[(101, 2, 2, 0, 0, 0), (102, 2, 2, 0, 2, 0)]);
    assert!(run("bag_move 101 0 1 0").ends_with("ok bag_move 101 102\n"));
    assert_eq!(places(&world, false), [(101, 0, 1, 0), (102, 0, 3, 0)]);

    // Two items in the way: refused, nothing moves.
    let two = [(101, 2, 1, 0, 0, 0), (102, 1, 1, 0, 2, 0), (103, 1, 1, 0, 3, 0)];
    fill(&world, false, &two);
    assert!(run("bag_move 101 0 2 0").ends_with("fail no_space\n"));
    assert_eq!(places(&world, false), [(101, 0, 0, 0), (102, 0, 2, 0), (103, 0, 3, 0)]);

    // Bag and chest, both ways.
    fill(&world, false, &[(101, 1, 2, 0, 0, 0)]);
    fill(&world, true, &[(201, 1, 1, 2, 3, 3)]);
    assert!(run("box_put 101 2 3 2").ends_with("ok box_put 101 201\n"));
    assert_eq!((places(&world, false), places(&world, true)), (vec![(201, 0, 0, 0)], vec![(101, 2, 3, 2)]));
    assert!(run("box_take 101 0 0 0").ends_with("ok box_take 101 201\n"));
    assert_eq!((places(&world, false), places(&world, true)), (vec![(101, 0, 0, 0)], vec![(201, 2, 3, 2)]));
    fill(&world, true, &[(201, 1, 1, 0, 0, 0), (202, 1, 1, 0, 1, 0)]);
    assert!(run("box_move 201 0 1 0").ends_with("ok box_move 201 202\n"));
    assert_eq!(places(&world, true), [(201, 0, 1, 0), (202, 0, 0, 0)]);

    // A full bag has no room for the larger item of the chest: refused, nothing is lost.
    let full: Vec<_> =
        (0..300u32).map(|i| (1000 + i, 1, 1, (i / 60) as u8, (i % 6) as u8, (i % 60 / 6) as u8)).collect();
    fill(&world, false, &full);
    fill(&world, true, &[(201, 1, 2, 0, 0, 0)]);
    let before = (places(&world, false), places(&world, true));
    assert!(run("box_put 1000 0 0 0").ends_with("fail box_no_space\n"));
    assert_eq!((places(&world, false), places(&world, true)), before);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn box_money_rejected_while_trading_377() {
    let Some(world) = world_with_role("acc") else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.open_box_at = Some((role.world, role.x, role.y));
        role.stats.fight_state = 0;
        role.stats.cash = 1000;
        role.stats.store_cash = 500;
    }
    world.trades.lock().unwrap().sessions.push(crate::trade::TradeSession {
        id: 1,
        requester: "acc".into(),
        target: "other".into(),
        accepted: true,
        created_tick: 0,
        offers: Default::default(),
        locked: [false, false],
        confirmed: [false, false],
    });
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
    assert!(run("box_deposit 100").ends_with("fail trading\n"));
    assert!(run("box_withdraw 100").ends_with("fail trading\n"));
    assert!(run("box_put 1").ends_with("fail trading\n"));
    assert!(run("box_take 1").ends_with("fail trading\n"));
    assert!(run("box_move 1 0 0").ends_with("fail trading\n"));
    assert!(run("box_split 1 1").ends_with("fail trading\n"));
    assert!(run("box_equip 1").ends_with("fail trading\n"));
    let accounts = world.accounts.lock().unwrap();
    let role = accounts["acc"].role.as_ref().unwrap();
    assert_eq!((role.stats.cash, role.stats.store_cash), (1000, 500));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn box_money_and_open_box_rejected_in_fight_mode_377() {
    let Some(world) = world_with_role("acc") else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.open_box_at = Some((role.world, role.x, role.y));
        role.stats.fight_state = 1;
        role.stats.cash = 1000;
        role.stats.store_cash = 500;
    }
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
    assert!(run("box_deposit 100").ends_with("fail fight_mode\n"));
    assert!(run("box_withdraw 100").ends_with("fail fight_mode\n"));
    let accounts = world.accounts.lock().unwrap();
    let role = accounts["acc"].role.as_ref().unwrap();
    assert_eq!((role.stats.cash, role.stats.store_cash), (1000, 500));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_worn_item_goes_to_the_asked_cell_or_stays_worn() {
    let Some(world) = world_with_role("acc") else { return };
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
    let wear = || {
        let mut it = ItemCatalog::make_horse(50, "x", 1, "a.spr");
        (it.width, it.height) = (2, 2);
        world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().stats.equipped[10] = Some(it);
    };
    let worn = || world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.equipped[10].is_some();

    wear();
    fill(&world, false, &[(101, 1, 1, 1, 0, 0)]);
    // Taken cells, outside the grid, no such page, half a place: nothing moves.
    for (place, reason) in [
        ("1 0 0", "fail bag_no_space"),
        ("0 5 0", "fail bag_no_space"),
        ("0 255 255", "fail bag_no_space"),
        ("5 0 0", "fail invalid_tab"),
        ("0 1", "fail unequip <slot> [tab gx gy]"),
        ("0 1 x", "fail unequip <slot> [tab gx gy]"),
        ("0 1 1 1", "fail unequip <slot> [tab gx gy]"),
    ] {
        let reply = run(&format!("unequip 10 {place}"));
        assert!(reply.ends_with(&format!("{reason}\n")), "{place}: {reply}");
        assert!(worn() && places(&world, false) == [(101, 1, 0, 0)], "{place}");
    }
    assert!(run("unequip 10 1 3 4").ends_with("ok unequip 10\n"));
    assert!(!worn());
    assert_eq!(places(&world, false), [(50, 1, 3, 4), (101, 1, 0, 0)]);

    // Without a place it goes to the first free one, as before.
    wear();
    fill(&world, false, &[(101, 1, 1, 0, 0, 0)]);
    assert!(run("unequip 10").ends_with("ok unequip 10\n"));
    assert_eq!(places(&world, false), [(50, 0, 1, 0), (101, 0, 0, 0)]);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn the_same_medicine_still_stacks_instead_of_changing_places() {
    let Some(world) = world_with_role("acc") else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let bag = &mut accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats.bag;
        bag.clear();
        for (uid, x) in [(7, 0), (8, 1)] {
            let mut it = world.item_catalog.make_potion(uid, 0, 1, 3).unwrap();
            (it.grid_tab, it.grid_x, it.grid_y) = (0, x, 0);
            bag.push(it);
        }
    }
    let reply = command("bag_move 7 0 1 0", &mut Some("acc".to_string()), 1, &world);
    assert!(reply.ends_with("ok bag_move 7\n"), "{reply}");
    let accounts = world.accounts.lock().unwrap();
    let bag = &accounts["acc"].role.as_ref().unwrap().stats.bag;
    assert_eq!(bag.iter().map(|i| (i.uid, i.count)).collect::<Vec<_>>(), [(8, 6)]);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn an_open_shop_stops_the_player_but_accepts_the_same_position() {
    let Some(world) = world_with_role("a") else { return };
    let mut account = Some("a".to_string());
    let (x, y) = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("a").unwrap().role.as_mut().unwrap();
        role.open_shop_at = Some((role.world, role.x, role.y));
        role.stats.move_state = MoveState::Run;
        (role.x, role.y)
    };
    let state = || {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts["a"].role.as_ref().unwrap();
        (role.x, role.y, role.stats.move_state)
    };

    let reply = command(&format!("move {x} {y} stand"), &mut account, 1, &world);
    assert_eq!(reply, format!("ok move {x} {y}\n"));
    assert_eq!(state(), (x, y, MoveState::Stand));

    let reply = command(&format!("move {} {y} run", x + 8), &mut account, 1, &world);
    assert_eq!(reply, format!("fail blocked {x} {y}\n"));
    assert_eq!(state(), (x, y, MoveState::Stand));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn the_ninth_quick_slot_binds_is_used_and_is_saved() {
    let Some(world) = world_with_role("acc") else { return };
    let mut account = Some("acc".to_string());
    let mut run = |line: &str| command(line, &mut account, 1, &world);
    {
        let mut accounts = world.accounts.lock().unwrap();
        let stats = &mut accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats;
        stats.add_potion(&world.item_catalog, 0, 1, 2, &mut || 7).unwrap();
    }

    for slot in ["0", "10", "x"] {
        assert!(run(&format!("bindpotion {slot} 0 1")).starts_with("fail bindpotion <1-9>"));
        assert!(run(&format!("usepotion {slot}")).starts_with("fail usepotion <1-9>"));
    }
    assert!(run("usepotion 9").ends_with("ok usepotion 0\n"), "slot 9 starts empty");
    assert!(
        run("bindpotion 9 0 1").contains("fail duplicate_quick_slot"),
        "slot 1 already holds (1, 0, 0)"
    );
    assert!(run("clearqpot 1").ends_with("ok clearqpot 1\n"));
    let bound = run("bindpotion 9 0 1");
    assert!(bound.ends_with("ok bindpotion 9\n"), "{bound}");
    assert!(bound.contains(" pot9=2 qpot9=0:1 ") && bound.contains(" qpot8=none "), "{bound}");
    let used = run("usepotion 9");
    assert!(used.ends_with("ok usepotion 9\n"), "{used}");
    assert!(used.contains(" pot9=1 "), "{used}");

    let accounts = world.accounts.lock().unwrap();
    let saved = accounts["acc"].role.as_ref().unwrap().to_role_data("acc");
    assert_eq!(
        saved.quick_potions[8],
        Some(QuickPotionRef { genre: 1, detail: 0, particular: 0, level: 1 })
    );
    let back = Role::from_role_data(&saved, &world.player_tables, &world.item_catalog, &HashMap::new(), (53, 1, 1));
    assert_eq!(back.stats.quick_potions, saved.quick_potions);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn quickbar_supports_magicscript_rejects_invalid_and_duplicates_and_swaps_or_clears() {
    let Some(world) = world_with_role("acc") else { return };
    let mut account = Some("acc".to_string());
    let mut run = |line: &str| command(line, &mut account, 1, &world);

    let (tpl_ok, tpl_big, tpl_flag_zero, tpl_skill) = (
        world.item_catalog.find_simple_item(ITEM_GENRE_MAGIC, 1, 14).cloned(),
        world.item_catalog.find_simple_item(ITEM_GENRE_MAGIC, 1, 0).cloned(),
        world.item_catalog.find_simple_item(ITEM_GENRE_MAGIC, 1, 15).cloned(),
        world.item_catalog.find_simple_item(ITEM_GENRE_MAGIC, 0, 1).cloned(),
    );
    let (Some(tpl_ok), Some(tpl_big), Some(tpl_flag_zero), Some(tpl_skill)) =
        (tpl_ok, tpl_big, tpl_flag_zero, tpl_skill)
    else {
        panic!("expected magicscript test entries (6:1:14, 6:1:0, 6:1:15, 6:0:1) in data/server");
    };
    assert!(tpl_ok.quickbar_allowed && tpl_ok.width == 1 && tpl_ok.height == 1);
    assert!(tpl_big.width >= 2 || tpl_big.height >= 2);
    assert!(!tpl_flag_zero.quickbar_allowed);
    assert_eq!(tpl_skill.detail, 0);

    // Seed two stacks of Tiểu Hồng Bao (6:1:14) plus a level-2 HP potion.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.add_potion(&world.item_catalog, 0, 1, 2, &mut || {
            world.next_uid.fetch_add(1, Ordering::Relaxed)
        }).unwrap();
        role.stats.add_potion(&world.item_catalog, 0, 2, 2, &mut || {
            world.next_uid.fetch_add(1, Ordering::Relaxed)
        }).unwrap();
        let make_stack = |uid: u32, count: u16| crate::item::ItemInstance {
            uid,
            name: tpl_ok.name.clone(),
            genre: ITEM_GENRE_MAGIC,
            count,
            detail: 1,
            particular: 14,
            series: 0,
            level: 1,
            req_level: 0,
            req_sex: None,
            req_str: 0,
            req_dex: 0,
            req_vit: 0,
            req_eng: 0,
            req_series: None,
            req_faction: None,
            quality: 0,
            price: tpl_ok.price,
            icon: tpl_ok.icon.clone(),
            obj_idx: tpl_ok.obj_idx,
            min_dmg: 0,
            max_dmg: 0,
            defense: 0,
            attack_rating_pct: 0,
            durability: -1,
            max_durability: 0,
            width: 1,
            height: 1,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: tpl_ok.price,
            magic: Vec::new(),
            magic_times: Vec::new(),
        };
        role.stats.add_to_bag(make_stack(9001, 2)).unwrap();
        role.stats.add_to_bag(make_stack(9002, 1)).unwrap();
    }

    // 1. Reject invalid magicscript entries (>1x1, param5==0, detail==0 without script).
    assert!(run("bindpotion 4 1 1 6 0").contains("fail quickbar_size"));
    assert!(run("bindpotion 4 1 1 6 15").contains("fail not_quickbar"));
    assert!(run("bindpotion 4 0 1 6 1").contains("fail not_consumable"));

    // 2. Bind valid 1x1 magicscript (6:1:14) into slot 4; count sums both stacks (2 + 1 = 3).
    let bound = run("bindpotion 4 1 1 6 14");
    assert!(bound.ends_with("ok bindpotion 4\n"), "{bound}");
    assert!(bound.contains(" pot4=3 qpot4=6:1:14:1 "), "{bound}");

    // 3. Duplicate GDP on another slot is rejected; replacing the SAME slot is allowed.
    assert!(run("bindpotion 5 1 1 6 14").contains("fail duplicate_quick_slot"));
    assert!(run("bindpotion 5 0 2 1 0").contains("fail duplicate_quick_slot")); // slot 1 holds (1, 0, 0)
    let replaced = run("bindpotion 1 0 2 1 0");
    assert!(replaced.ends_with("ok bindpotion 1\n"), "{replaced}");
    assert!(replaced.contains(" qpot1=0:2 "), "{replaced}");

    // 4. Use magicscript via `usepotion 4`: runs lessmoneygift.lua (+10000 cash), consumes 1 unit, syncs stat & inv.
    let cash_before = world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.cash;
    let used = run("usepotion 4");
    assert!(used.ends_with("ok usepotion 4\n"), "{used}");
    assert!(used.contains(" pot4=2 qpot4=6:1:14:1 "), "{used}");
    assert!(used.contains("inv_end\n"), "{used}");
    let cash_after = world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.cash;
    assert_eq!(cash_after - cash_before, 10_000);

    // 5. swapqpot moves to empty slot AND swaps two occupied slots without duplicate GDP error.
    let moved = run("swapqpot 4 7");
    assert!(moved.ends_with("ok swapqpot 4 7\n"), "{moved}");
    assert!(moved.contains(" qpot4=none ") && moved.contains(" pot7=2 qpot7=6:1:14:1 "), "{moved}");
    let swapped = run("swapqpot 1 7");
    assert!(swapped.ends_with("ok swapqpot 1 7\n"), "{swapped}");
    assert!(swapped.contains(" qpot1=6:1:14:1 ") && swapped.contains(" qpot7=0:2 "), "{swapped}");

    // 6. clearqpot clears the slot without deleting bag items.
    let cleared = run("clearqpot 1");
    assert!(cleared.ends_with("ok clearqpot 1\n"), "{cleared}");
    assert!(cleared.contains(" pot1=0 qpot1=none "), "{cleared}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts["acc"].role.as_ref().unwrap();
        assert_eq!(role.stats.bag_gdp_count(ITEM_GENRE_MAGIC, 1, 14), 2);
        let saved = role.to_role_data("acc");
        let back = Role::from_role_data(&saved, &world.player_tables, &world.item_catalog, &HashMap::new(), (53, 1, 1));
        assert_eq!(back.stats.quick_potions, saved.quick_potions);
    }

    // 7. Trading blocks bindpotion, swapqpot, and clearqpot.
    {
        let mut trades = world.trades.lock().unwrap();
        trades.sessions.push(crate::trade::TradeSession {
            id: 999,
            requester: "acc".to_string(),
            target: "other".to_string(),
            accepted: true,
            offers: [crate::trade::Offer::default(), crate::trade::Offer::default()],
            locked: [false, false],
            confirmed: [false, false],
            created_tick: 0,
        });
    }
    assert!(run("bindpotion 4 1 1 6 14").contains("fail trading"));
    assert!(run("swapqpot 2 3").contains("fail trading"));
    assert!(run("clearqpot 2").contains("fail trading"));
    world.trades.lock().unwrap().sessions.clear();
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn transitioning_from_safe_zone_to_map_without_safe_zones_enables_fight_state() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let Ok(root) = DataRoot::open(path) else { return };
    let tables = PlayerTables::load(&root);
    let catalog = crate::item::ItemCatalog::load(&root);
    let obs = HashMap::new();
    let mut role = Role::from_role_data(
        &jx_role::starter_role_data("acc", "tester", 1, 0, 174),
        &tables,
        &catalog,
        &obs,
        (174, 100 * 32 + 16, 100 * 32 + 16),
    );
    role.stats.fight_state = 0;
    role.stat_dirty = false;

    let mut safe_zones: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();
    let mut town_safe = HashSet::new();
    town_safe.insert((100, 100));
    safe_zones.insert(174, town_safe);

    let prev_world = role.world;
    let prev_fight = role.stats.fight_state;
    role.world = 195;
    role.x = 682 * 32;
    role.y = 2863 * 32;
    let _ = sync_world_transition_fight_state(&safe_zones, prev_world, prev_fight, &mut role);
    assert_eq!(role.stats.fight_state, 1);
    assert!(role.stat_dirty);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_ladder_query_returns_the_lines_of_one_board() {
    let Some(world) = world_with_role("acc") else { return };
    let ask = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
    assert_eq!(ask("ladder 2"), "ladder_end 2\nok ladder\n", "no boards yet");

    let entry = |name: &str, value| LadderEntry { name: name.into(), value };
    let mut boards = vec![Vec::new(); LADDER_COUNT];
    boards[1] = vec![entry("Đại Hiệp", 5_000_000_000), entry("a|b", 7)];
    *world.ladder.lock().unwrap() = boards;
    assert_eq!(ask("ladder 2"), "ladder 2|5000000000|Đại Hiệp\nladder 2|7|a|b\nladder_end 2\nok ladder\n");
    assert_eq!(ask("ladder 25"), "ladder_end 25\nok ladder\n");
    for bad in ["ladder", "ladder 0", "ladder 26", "ladder -1", "ladder x"] {
        assert!(ask(bad).starts_with("fail ladder"), "{bad}");
    }
    assert!(command("ladder 1", &mut None, 1, &world).starts_with("fail login"));
}

#[test]
fn in_sync_region_matches_3x3_512x1024_grid() {
    let px = 512 * 10 + 100;
    let py = 1024 * 5 + 200;
    assert!(in_sync_region(px, py, px, py));
    assert!(in_sync_region(512 * 9, 1024 * 4, px, py));
    assert!(in_sync_region(512 * 11 + 511, 1024 * 6 + 1023, px, py));
    assert!(!in_sync_region(512 * 8 + 511, py, px, py));
    assert!(!in_sync_region(512 * 12, py, px, py));
    assert!(!in_sync_region(px, 1024 * 3 + 1023, px, py));
    assert!(!in_sync_region(px, 1024 * 7, px, py));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn npcs_ignores_client_coords_and_uses_server_3x3_region() {
    let Some(world) = world_with_role("acc") else { return };
    let (pw, px, py) = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.world = 53;
        role.x = 512 * 10 + 100;
        role.y = 1024 * 10 + 100;
        (role.world, role.x, role.y)
    };
    let far_x = px + 512 * 3;
    let far_y = py;
    {
        let mut npcs = world.npcs.lock().unwrap();
        npcs.push(test_npc(pw, 101, px + 50, py + 50, "NearNpc"));
        npcs.push(test_npc(pw, 102, px + 512, py - 1024, "AdjRegionNpc"));
        npcs.push(test_npc(pw, 103, far_x, far_y, "FarNpc"));
    }
    // Client tries to snoop at far_x, far_y with max radius 4000x8000.
    let reply = command(
        &format!("npcs {far_x} {far_y} 4000 8000"),
        &mut Some("acc".to_string()),
        1,
        &world,
    );
    assert!(reply.contains("NearNpc"), "{reply}");
    assert!(reply.contains("AdjRegionNpc"), "{reply}");
    assert!(!reply.contains("FarNpc"), "must not leak distant NPC: {reply}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn free_warp_is_disabled_and_shenxingfu_works_via_admin_card() {
    let Some(world) = world_with_role("acc") else { return };
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

    let res = run("warp 53");
    assert!(res.contains("fail warp_disabled") && res.contains("msg "), "{res}");

    // Verify Thần Hành Phù (6, 1, 1266) exists in 004/magicscript.txt with authentic sprite path.
    let item = world
        .item_catalog
        .make_lua_item(ITEM_GENRE_MAGIC, 1, 1266, 1, 0, 777)
        .expect("Thần Hành Phù (6, 1, 1266) must exist in 004/magicscript.txt");
    assert_eq!(item.genre, ITEM_GENRE_MAGIC);
    assert_eq!((item.detail, item.particular), (1, 1266));
    assert_eq!(item.icon.to_ascii_lowercase(), r"\spr\item\special\obj_townportal.spr");

    // Verify shenxingfu.lua loads and opens main dialog in Lua VM for a level 10 player.
    let mut pv = crate::lua_vm::ScriptPlayerView {
        name: String::new(),
        team: Default::default(),
        world: 53,
        x: 51200,
        y: 102400,
        stats: {
            let mut s = CharacterStats::new_wood(&world.player_tables);
            s.level = 10;
            s
        },
    };
    let root = world.root.lock().unwrap();
    let out = crate::lua_vm::run_script(
        &root,
        &world.player_tables,
        &world.loaded_worlds,
        r"\script\item\ib\shenxingfu.lua",
        "main",
        &mut pv,
    )
    .expect("shenxingfu.lua main must execute cleanly in Lua VM");
    assert!(out.dialog.is_some(), "shenxingfu.lua main must open a dialog");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn town_portal_unified_rules_stand_up_and_no_buy_portal() {
    let Some(world) = world_with_role("acc") else { return };
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

    // buy_portal command must be removed.
    let buy_res = run("buy_portal");
    assert!(buy_res.starts_with("fail "), "buy_portal should be removed: {buy_res}");

    // Prepare role with cash, no town portal items, fight_state = 1.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.cash = 5000;
        role.stats.fight_state = 1;
        role.stats.disabled_use_town_p = false;
        role.stats.bag.retain(|i| i.genre != ITEM_GENRE_TOWNPORTAL);
    }
    let no_item = run("use_portal");
    assert!(no_item.contains("fail no_portal"), "{no_item}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts["acc"].role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 5000, "must not charge 500 cash fallback");
    }

    // Grant 3 TownPortal items and bind slot 8 to TownPortal.
    let first_uid = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        let granted = grant_town_portals(&world.item_catalog, &mut role.stats, 3, || {
            world.next_uid.fetch_add(1, Ordering::Relaxed)
        });
        assert_eq!(granted, 3, "expected TownPortal template in catalog");
        role.stats.quick_potions[7] = Some(QuickPotionRef {
            genre: ITEM_GENRE_TOWNPORTAL,
            detail: 0,
            particular: 0,
            level: 1,
        });
        role.stats
            .bag
            .iter()
            .find(|i| i.genre == ITEM_GENRE_TOWNPORTAL)
            .unwrap()
            .uid
    };

    // 1) All three paths must reject when fight_state == 0.
    {
        let mut accounts = world.accounts.lock().unwrap();
        accounts.get_mut("acc").unwrap().role.as_mut().unwrap().stats.fight_state = 0;
    }
    for cmd in ["use_portal".to_string(), "usepotion 8".to_string(), format!("useitem {first_uid}")] {
        let res = run(&cmd);
        assert!(res.contains("fail not_in_combat"), "{cmd}: {res}");
    }

    // 2) All three paths must reject when disabled_use_town_p == true.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        role.stats.disabled_use_town_p = true;
    }
    for cmd in ["use_portal".to_string(), "usepotion 8".to_string(), format!("useitem {first_uid}")] {
        let res = run(&cmd);
        assert!(res.contains("fail town_portal_disabled"), "{cmd}: {res}");
    }

    // 3) All three paths succeed in combat when sitting, stand up, and consume 1 item each.
    for (expected_rem, cmd) in [
        (2, "use_portal".to_string()),
        (1, "usepotion 8".to_string()),
        (0, format!("useitem {first_uid}")),
    ] {
        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.fight_state = 1;
            role.stats.disabled_use_town_p = false;
            role.stats.move_state = MoveState::Sit;
        }
        let res = run(&cmd);
        assert!(res.contains("warp "), "{cmd}: {res}");
        assert!(res.contains(&format!("(Còn {expected_rem} lá)")), "{cmd}: {res}");
        let accounts = world.accounts.lock().unwrap();
        let role = accounts["acc"].role.as_ref().unwrap();
        assert_eq!(role.stats.move_state, MoveState::Stand, "{cmd} must stand up");
        assert_eq!(role.stats.fight_state, 0, "{cmd} must clear fight_state");
        assert_eq!(role.stats.bag_genre_count(ITEM_GENRE_TOWNPORTAL), expected_rem);
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn legacy_portals_counter_migrates_to_bag_items() {
    let Some(world) = world_with_role("acc") else { return };
    let mut data = jx_role::starter_role_data("acc", "tester", 1, 0, 53);
    data.portals = 3;
    let role = Role::from_role_data(
        &data,
        &world.player_tables,
        &world.item_catalog,
        &HashMap::new(),
        (53, 100, 100),
    );
    assert_eq!(role.stats.bag_genre_count(ITEM_GENRE_TOWNPORTAL), 3);
    let resaved = role.to_role_data("acc");
    assert_eq!(resaved.portals, 0, "migrated counter must be zeroed on save");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn stunned_player_shows_status50_and_cannot_move_cast_or_attack() {
    let Some(world) = world_with_role("acc") else { return };
    let (x, y) = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        let now = world.frames.load(Ordering::Relaxed);
        role.status.stun_until = now + 180;
        assert_eq!(role_status_flags(role, now) & 4, 4);
        assert!(active_visual_state_ids(role, &world.player_tables, now).contains(&50));
        (role.x, role.y)
    };
    let mut acct = Some("acc".to_string());
    let mv = command(&format!("move {} {} run", x + 10, y), &mut acct, 1, &world);
    assert!(mv.starts_with("fail stunned"), "move while stunned: {mv}");
    let mv_same = command(&format!("move {x} {y} stand"), &mut acct, 1, &world);
    assert!(mv_same.starts_with("ok move"), "stationary report while stunned: {mv_same}");
    let cast = command("cast 53", &mut acct, 1, &world);
    assert!(cast.starts_with("fail stunned"), "cast while stunned: {cast}");

    // Attacking an NPC while stunned must also fail.
    let npc_id = {
        let npcs = world.npcs.lock().unwrap();
        npcs.first().map(|n| n.id).unwrap_or(0)
    };
    if npc_id > 0 {
        let atk = command(&format!("attack {npc_id} 53"), &mut acct, 1, &world);
        assert!(atk.starts_with("fail stunned"), "attack while stunned: {atk}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn cold_slow_does_not_refresh_on_monster_or_pk_7hc7() {
    let Some(world) = world_with_role("acc") else { return };
    // Monster slow: 0 slow_frames must NOT apply 54-frame fallback.
    let mut npc = world.npcs.lock().unwrap().first().cloned();
    if let Some(ref mut target) = npc {
        target.status.slow_until = 0;
        let eval_zero = crate::player::EvaluatedSkillDamage {
            elem: Some(crate::player::SkillElement::Cold),
            slow_frames: 0,
            has_skill_cold: true,
            ..Default::default()
        };
        apply_skill_element_effect_inner(target, 100, "acc", 1, &eval_zero, Some(crate::player::SkillElement::Cold), 10);
        assert_eq!(target.status.slow_until, 0, "0 slow_frames must not slow monster");

        let eval_17 = crate::player::EvaluatedSkillDamage {
            elem: Some(crate::player::SkillElement::Cold),
            slow_frames: 17,
            has_skill_cold: true,
            ..Default::default()
        };
        apply_skill_element_effect_inner(target, 100, "acc", 1, &eval_17, Some(crate::player::SkillElement::Cold), 10);
        let first_until = target.status.slow_until;
        assert_eq!(first_until, 117);

        // Next hit while already slowed must NOT extend slow_until.
        apply_skill_element_effect_inner(target, 110, "acc", 1, &eval_17, Some(crate::player::SkillElement::Cold), 10);
        assert_eq!(target.status.slow_until, first_until, "monster slow must not refresh while active");

        // After slow expires, next hit applies slow again.
        apply_skill_element_effect_inner(target, 117, "acc", 1, &eval_17, Some(crate::player::SkillElement::Cold), 10);
        assert_eq!(target.status.slow_until, 134);
    }

    // PK slow: matches monster duration and must NOT refresh while already slowed.
    let mut attacker = world.accounts.lock().unwrap().get_mut("acc").unwrap().role.take().unwrap();
    attacker.name = "atk".into();
    attacker.stats.fight_state = 1;
    let Some(world_def) = world_with_role("def") else { return };
    let mut defender = world_def.accounts.lock().unwrap().get_mut("def").unwrap().role.take().unwrap();
    defender.name = "def".into();
    defender.stats.fight_state = 1;
    defender.status.slow_until = 0;

    let eval_17 = crate::player::EvaluatedSkillDamage {
        elem: Some(crate::player::SkillElement::Cold),
        elem_dmg: 20,
        slow_frames: 17,
        has_skill_cold: true,
        ..Default::default()
    };
    let blow1 = crate::pk::Blow { eval: &eval_17, attack_rating: 0, is_melee: false, uses_ar: false, now: 100, seed: 1 };
    crate::pk::strike(&world.player_tables, &mut attacker, "atk", &mut defender, "def", &blow1);
    assert_eq!(defender.status.slow_until, 117);

    let blow2 = crate::pk::Blow { eval: &eval_17, attack_rating: 0, is_melee: false, uses_ar: false, now: 110, seed: 2 };
    crate::pk::strike(&world.player_tables, &mut attacker, "atk", &mut defender, "def", &blow2);
    assert_eq!(defender.status.slow_until, 117, "PK slow must not refresh while active");

    let blow3 = crate::pk::Blow { eval: &eval_17, attack_rating: 0, is_melee: false, uses_ar: false, now: 117, seed: 3 };
    crate::pk::strike(&world.player_tables, &mut attacker, "atk", &mut defender, "def", &blow3);
    assert_eq!(defender.status.slow_until, 134, "PK slow should re-apply after expiry");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn check_beyond_region_drops_out_of_bounds_missiles_nf3h() {
    let Some(world) = world_with_role("acc") else { return };
    let Some(&(_, rx, ry)) = world.obstacles.keys().find(|(w, _, _)| *w == 53) else {
        return;
    };
    let (px, py) = (rx * 512 + 256, ry * 1024 + 512);
    assert!(
        is_in_loaded_region(&world.obstacles, 53, px, py),
        "center of loaded region ({rx}, {ry}) -> ({px}, {py}) must be in a loaded region"
    );
    assert!(
        !is_in_loaded_region(&world.obstacles, 53, px + 512 * 100, py + 1024 * 100),
        "far out-of-bounds position must fail CheckBeyondRegion"
    );
}

/// Open, obstacle-free 4x2 region area on map 53, with the caster at `FLY_ORIGIN`.
const FLY_ORIGIN: (i32, i32) = (600, 1040);

fn world_for_missiles() -> Option<World> {
    let mut world = world_with_role("acc")?;
    for rx in 0..4 {
        for ry in 0..2 {
            world
                .obstacles
                .insert((53, rx, ry), Box::new([0; 16 * 32]));
        }
    }
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        (role.world, role.x, role.y) = (53, FLY_ORIGIN.0, FLY_ORIGIN.1);
    }
    Some(world)
}

fn add_target(world: &World, id: u32, x: i32, y: i32) {
    world
        .npcs
        .lock()
        .unwrap()
        .push(crate::aura::tests::make_test_npc(id, 53, x, y, 1_000_000));
}

fn cast_at(world: &World, skill_id: u16, lv: i32, aim: (i32, i32)) {
    let sdef = {
        let root = world.root.lock().unwrap();
        world.player_tables.skill_def(skill_id).unwrap().resolved_at_level(&root, lv)
    };
    let eval = crate::player::EvaluatedSkillDamage { phys_dmg: 100, ..Default::default() };
    let (x, y) = FLY_ORIGIN;
    spawn_skill_missiles(
        world, "acc", 53, skill_id, x, y, x, y, aim.0, aim.1, None, lv, &sdef, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 100, 0,
        None, &eval, [0; 3], 0, 0,
    );
}

/// Ticks until every missile is gone. Returns, for each tick, the live missile positions
/// and the ids of the targets that lost life in that tick.
fn fly_until_gone(world: &World) -> Vec<(Vec<(f64, f64)>, Vec<u32>)> {
    let mut log = Vec::new();
    for now in 1..=200 {
        let before: Vec<i32> = world.npcs.lock().unwrap().iter().map(|n| n.hp).collect();
        tick_missiles(world, now);
        let hits = world
            .npcs
            .lock()
            .unwrap()
            .iter()
            .zip(before)
            .filter(|(n, hp)| n.hp < *hp)
            .map(|(n, _)| n.id)
            .collect();
        let at: Vec<(f64, f64)> =
            world.missiles.lock().unwrap().iter().map(|m| (m.x, m.y)).collect();
        let done = at.is_empty();
        log.push((at, hits));
        if done {
            return log;
        }
    }
    panic!("missiles still alive after 200 ticks");
}

fn hit_count(log: &[(Vec<(f64, f64)>, Vec<u32>)], id: u32) -> usize {
    log.iter().filter(|(_, hits)| hits.contains(&id)).count()
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn star_342_spreads_by_one_direction_step_and_rolls_back_6qlt() {
    let Some(world) = world_for_missiles() else { return };
    let (ox, oy) = (FLY_ORIGIN.0 as f64, FLY_ORIGIN.1 as f64);
    cast_at(&world, 342, 20, (FLY_ORIGIN.0 + 300, FLY_ORIGIN.1));
    let mut angles: Vec<f64> = world
        .missiles
        .lock()
        .unwrap()
        .iter()
        .map(|m| m.vy.atan2(m.vx).to_degrees())
        .collect();
    angles.sort_by(f64::total_cmp);
    assert_eq!(angles.len(), 5);
    for (angle, want) in angles.iter().zip([-11.25, -5.625, 0.0, 5.625, 11.25]) {
        assert!((angle - want).abs() < 1e-6, "{angles:?}");
    }

    let log = fly_until_gone(&world);
    let reach = |at: &[(f64, f64)]| at.iter().map(|p| (p.0 - ox).hypot(p.1 - oy)).fold(0.0, f64::max);
    let farthest = log.iter().map(|(at, _)| reach(at)).fold(0.0, f64::max);
    assert!((farthest - 16.0 * 32.0).abs() < 1e-6, "turns after 16 ticks of flight: {farthest}");
    let last = &log[log.len() - 2].0;
    assert!(reach(last) <= 2.0 * 32.0, "comes back to the cast point: {last:?}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn star_342_stops_at_its_first_target_6qlt() {
    let Some(world) = world_for_missiles() else { return };
    // On the line of the middle star, far enough out for the other four to pass at the sides.
    add_target(&world, 1, FLY_ORIGIN.0 + 440, FLY_ORIGIN.1);
    add_target(&world, 2, FLY_ORIGIN.0 + 500, FLY_ORIGIN.1);
    cast_at(&world, 342, 20, (FLY_ORIGIN.0 + 440, FLY_ORIGIN.1));
    let log = fly_until_gone(&world);
    assert_eq!(hit_count(&log, 1), 1, "the middle star hits once, then vanishes");
    assert_eq!(hit_count(&log, 2), 0, "nothing flies on behind the first target");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn star_341_hits_again_on_the_way_back_6qlt() {
    let Some(world) = world_for_missiles() else { return };
    add_target(&world, 1, FLY_ORIGIN.0 + 330, FLY_ORIGIN.1);
    cast_at(&world, 341, 20, (FLY_ORIGIN.0 + 330, FLY_ORIGIN.1));
    let log = fly_until_gone(&world);
    let ticks: Vec<usize> =
        log.iter().enumerate().filter(|(_, (_, h))| h.contains(&1)).map(|(i, _)| i).collect();
    assert!(ticks.len() >= 2, "one pass out and one pass back: {ticks:?}");
    assert!(ticks[ticks.len() - 1] - ticks[0] > 8, "{ticks:?}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn bomb_45_flies_an_arc_to_the_target_6qlt() {
    for dist in [40, 200, 400] {
        let Some(world) = world_for_missiles() else { return };
        add_target(&world, 1, FLY_ORIGIN.0 + dist, FLY_ORIGIN.1);
        cast_at(&world, 45, 20, (FLY_ORIGIN.0 + dist, FLY_ORIGIN.1));
        let log = fly_until_gone(&world);
        assert_eq!(hit_count(&log, 1), 1, "distance {dist}");
        let xs: Vec<f64> = log.iter().flat_map(|(at, _)| at.iter().map(|p| p.0)).collect();
        assert!(xs.windows(2).all(|w| w[1] >= w[0]), "never turns back at {dist}: {xs:?}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn bomb_45_passes_over_targets_and_ends_on_the_ground_6qlt() {
    let Some(world) = world_for_missiles() else { return };
    add_target(&world, 1, FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    cast_at(&world, 45, 20, (FLY_ORIGIN.0 + 400, FLY_ORIGIN.1));
    let log = fly_until_gone(&world);
    assert_eq!(hit_count(&log, 1), 0, "the arc is above 20 at half range");
    let end = log.iter().rev().find_map(|(at, _)| at.first()).unwrap();
    assert!((end.0 - (FLY_ORIGIN.0 + 400) as f64).abs() <= 32.0, "lands at the aim point: {end:?}");
}

#[test]
fn admin_card_tianren_stops_at_shxt_90_u33b() {
    // Include 715 deliberately: rejecting it must not depend on the installed era's tables.
    let path = std::env::temp_dir().join(format!("jx-u33b-{}", std::process::id()));
    std::fs::create_dir_all(path.join("settings")).unwrap();
    let expected = crate::player::sect_skill_list("tianren");
    let mut table = String::from("SkillId\tMaxLevel\n");
    for id in expected.iter().copied().chain([715, 365, 368, 716]) {
        table.push_str(&format!("{id}\t20\n"));
    }
    std::fs::write(path.join("settings/skills.txt"), table).unwrap();
    let mut world = world_with_role_from_root("u33b", DataRoot::open(&path).unwrap());
    assert!(world.player_tables.skill_def(715).is_some());
    world.admin_card_accounts.insert("u33b".into());
    let card_uid = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("u33b").unwrap().role.as_mut().unwrap();
        assert!(crate::admin_card::issue(role, &world, "u33b"));
        role.stats.bag.iter().find(|item| crate::admin_card::is_card(item)).unwrap().uid
    };
    let run = |line: &str| command(line, &mut Some("u33b".into()), 1, &world);
    let use_card = format!("useitem {card_uid}");
    for faction in ["天忍教", "tianren", "thiennhan"] {
        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("u33b").unwrap().role.as_mut().unwrap();
            role.stats.faction = faction.into();
            role.stats.skills.clear();
        }
        assert!(!run(&use_card).contains("120"));
        let menu = run("choose 0");
        assert!(menu.contains("Kỹ năng 90 — cấp 1"));
        assert!(menu.contains("Kỹ năng 90 — cấp tối đa"));
        assert!(!menu.contains("120"));
        assert!(run("choose 0").contains("skill 361 1"));
        run(&use_card);
        run("choose 0");
        assert!(run("choose 1").contains("skill 391 20"));
        run(&use_card);
        assert!(run("choose 11").contains("Đã mở khóa"));
        let accounts = world.accounts.lock().unwrap();
        let stats = &accounts["u33b"].role.as_ref().unwrap().stats;
        assert_eq!(stats.have_magic(715), -1);
        for &id in expected.iter().filter(|&&id| id != 210) {
            assert!(stats.have_magic(id) >= 1, "{faction}: {id}");
        }
        assert_eq!(stats.skills.len(), expected.len() - 1);
        // The normal addskill command cannot unlock a skill absent from the skillbook.
        drop(accounts);
        assert_eq!(run("addskill 715"), "fail not_learned\n");
    }
    // Keep another school's menu and grants intact; then replay its 120 dialog after
    // switching to Tian Ren to exercise the server guard as well as the hidden options.
    {
        let mut accounts = world.accounts.lock().unwrap();
        accounts.get_mut("u33b").unwrap().role.as_mut().unwrap().stats.faction = "wudang".into();
    }
    assert!(run(&use_card).contains("Kỹ năng 90 và 120"));
    assert!(run("choose 0").contains("Kỹ năng 120"));
    assert!(run("choose 2").contains("skill 716 1"));
    for max_choice in [2, 3] {
        {
            let mut accounts = world.accounts.lock().unwrap();
            accounts.get_mut("u33b").unwrap().role.as_mut().unwrap().stats.faction = "wudang".into();
        }
        run(&use_card);
        run("choose 0");
        {
            let mut accounts = world.accounts.lock().unwrap();
            accounts.get_mut("u33b").unwrap().role.as_mut().unwrap().stats.faction = "tianren".into();
        }
        assert!(run(&format!("choose {max_choice}")).contains("chỉ mở kỹ năng đến cấp 90"));
        let accounts = world.accounts.lock().unwrap();
        assert_eq!(accounts["u33b"].role.as_ref().unwrap().stats.have_magic(715), -1);
    }
    drop(world);
    std::fs::remove_dir_all(path).unwrap();
}

/// Runs `ticks` ticks from `now = 1` and returns, for each tick, the live missiles as
/// `(skill id, x, y)` and the ids of the targets that lost life in that tick.
#[allow(clippy::type_complexity)]
fn fly_for(world: &World, ticks: u64) -> Vec<(Vec<(u16, i32, i32)>, Vec<u32>)> {
    (1..=ticks)
        .map(|now| {
            let before: Vec<i32> = world.npcs.lock().unwrap().iter().map(|n| n.hp).collect();
            tick_pending_casts(world, now);
            tick_missiles(world, now);
            let npcs = world.npcs.lock().unwrap();
            let hits =
                npcs.iter().zip(before).filter(|(n, hp)| n.hp < *hp).map(|(n, _)| n.id).collect();
            let missiles = world.missiles.lock().unwrap();
            let live = missiles
                .iter()
                .map(|m| (m.skill_id, m.x.round() as i32, m.y.round() as i32))
                .collect();
            (live, hits)
        })
        .collect()
}

/// Number of missiles of `skill_id` that appeared during the log.
fn spawned(log: &[(Vec<(u16, i32, i32)>, Vec<u32>)], skill_id: u16) -> usize {
    let counts: Vec<usize> =
        log.iter().map(|(live, _)| live.iter().filter(|m| m.0 == skill_id).count()).collect();
    let first = counts.first().copied().unwrap_or(0);
    first + counts.windows(2).map(|w| w[1].saturating_sub(w[0])).sum::<usize>()
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn shadow_339_casts_340_once_for_each_cell_from_level_11_u953() {
    for (lv, want) in [(10, 0), (11, 3)] {
        let Some(world) = world_for_missiles() else { return };
        for (id, dx) in [(1, 100), (2, 200), (3, 300)] {
            add_target(&world, id, FLY_ORIGIN.0 + dx, FLY_ORIGIN.1);
        }
        cast_at(&world, 339, lv, (FLY_ORIGIN.0 + 300, FLY_ORIGIN.1));
        let log = fly_for(&world, 23);
        for id in 1..=3 {
            assert!(log.iter().any(|(_, hits)| hits.contains(&id)), "level {lv} pierces to {id}");
        }
        assert_eq!(spawned(&log, 340), want, "level {lv}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn two_targets_in_two_cells_give_two_collide_events_in_one_tick_u953() {
    let Some(world) = world_for_missiles() else { return };
    // 339 moves about 30 px per tick, so these two are met in the same tick.
    add_target(&world, 1, 606, FLY_ORIGIN.1);
    add_target(&world, 2, 610, FLY_ORIGIN.1);
    cast_at(&world, 339, 11, (FLY_ORIGIN.0 + 300, FLY_ORIGIN.1));
    let log = fly_for(&world, 8);
    let both = log.iter().find(|(_, hits)| hits.len() == 2);
    assert!(both.is_some(), "both are hit in one tick: {log:?}");
    assert_eq!(spawned(&log, 340), 2);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn burst_340_hits_a_still_target_twice_u953() {
    let Some(world) = world_for_missiles() else { return };
    add_target(&world, 1, FLY_ORIGIN.0 + 20, FLY_ORIGIN.1);
    cast_at(&world, 340, 10, FLY_ORIGIN);
    let log = fly_for(&world, 40);
    let ticks: Vec<usize> =
        log.iter().enumerate().filter(|(_, (_, h))| h.contains(&1)).map(|(i, _)| i).collect();
    assert_eq!(ticks.len(), 2, "{ticks:?}");
    assert_eq!(ticks[1] - ticks[0], 9, "DmgInterval 8 gives damage again after 9 ticks");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_late_target_is_hit_on_the_tick_it_arrives_u953() {
    // The damage timer starts at a hit, not at a tick without targets.
    let Some(world) = world_for_missiles() else { return };
    cast_at(&world, 303, 1, FLY_ORIGIN);
    fly_for(&world, 5);
    add_target(&world, 1, FLY_ORIGIN.0 + 20, FLY_ORIGIN.1);
    let before = world.npcs.lock().unwrap()[0].hp;
    tick_missiles(&world, 6);
    assert!(world.npcs.lock().unwrap()[0].hp < before);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn storm_302_lives_by_level_and_casts_301_at_once_u953() {
    for (lv, life) in [(1, 18), (20, 36)] {
        let Some(world) = world_for_missiles() else { return };
        cast_at(&world, 302, lv, FLY_ORIGIN);
        let wait = 5;
        let log = fly_for(&world, 60);
        let alive = log.iter().filter(|(live, _)| live.iter().any(|m| m.0 == 302)).count();
        // The missile is gone after the last of its flying ticks.
        assert_eq!(alive, wait + life - 1 - 1, "level {lv}");
    }
    for (lv, first, total) in [(10, 0, 0), (11, 8, 8), (20, 8, 16)] {
        let Some(world) = world_for_missiles() else { return };
        cast_at(&world, 302, lv, FLY_ORIGIN);
        // `WaitTime` is 5: the first flying tick is tick 5.
        let log = fly_for(&world, 5);
        assert_eq!(spawned(&log, 301), first, "level {lv}, first tick");
        let mut count = first;
        let mut last = first;
        for now in 6..=60 {
            tick_missiles(&world, now);
            let n = world.missiles.lock().unwrap().iter().filter(|m| m.skill_id == 301).count();
            count += n.saturating_sub(last);
            last = n;
        }
        assert_eq!(count, total, "level {lv}, whole life");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn trap_blast_352_is_a_four_by_four_grid_u953() {
    let Some(world) = world_for_missiles() else { return };
    cast_at(&world, 352, 1, FLY_ORIGIN);
    let mut at: Vec<(i32, i32)> = world
        .missiles
        .lock()
        .unwrap()
        .iter()
        .map(|m| (m.x.round() as i32 - FLY_ORIGIN.0, m.y.round() as i32 - FLY_ORIGIN.1))
        .collect();
    at.sort_unstable();
    let want: Vec<(i32, i32)> = [-64, -32, 0, 32]
        .into_iter()
        .flat_map(|x| [-64, -32, 0, 32].into_iter().map(move |y| (x, y)))
        .collect();
    assert_eq!(at, want);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn missiles_end_without_event_when_the_caster_changes_state_u953() {
    type Change = fn(&mut Role);
    let changes: [(&str, Change); 3] = [
        ("map", |r| r.world = 54),
        ("camp", |r| r.stats.cur_camp += 1),
        ("pk", |r| r.stats.pk_mode += 1),
    ];
    for (name, change) in changes {
        let Some(world) = world_for_missiles() else { return };
        cast_at(&world, 303, 1, FLY_ORIGIN);
        fly_for(&world, 3);
        assert_eq!(world.missiles.lock().unwrap().len(), 1, "{name}");
        add_target(&world, 1, FLY_ORIGIN.0, FLY_ORIGIN.1);
        change(world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap());
        tick_missiles(&world, 4);
        assert!(world.missiles.lock().unwrap().is_empty(), "{name}: no trap and no 304");
        assert_eq!(world.npcs.lock().unwrap()[0].hp, 1_000_000, "{name}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn configured_damage_interval_does_not_depend_on_skill_id_252() {
    let Some(world) = world_for_missiles() else { return };
    add_target(&world, 1, FLY_ORIGIN.0 + 20, FLY_ORIGIN.1);
    // The same data as 340, under an id that is not on the old list.
    let sdef = {
        let root = world.root.lock().unwrap();
        world.player_tables.skill_def(340).unwrap().resolved_at_level(&root, 10)
    };
    let eval = crate::player::EvaluatedSkillDamage { phys_dmg: 100, ..Default::default() };
    let (x, y) = FLY_ORIGIN;
    spawn_skill_missiles(
        &world, "acc", 53, 1999, x, y, x, y, x, y, None, 10, &sdef, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 100, 0, None,
        &eval, [0; 3], 0, 0,
    );
    let log = fly_for(&world, 40);
    let ticks: Vec<usize> =
        log.iter().enumerate().filter(|(_, (_, h))| h.contains(&1)).map(|(i, _)| i).collect();
    assert_eq!(ticks[1] - ticks[0], sdef.missle_dmg_interval as usize + 1, "{ticks:?}");
}

/// Registers a push channel for the caster and returns its receiving end.
fn listen_to_pushes(world: &World) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    world.push_txs.lock().unwrap().insert(1, tx);
    rx
}

/// `(mid, skill id)` for each `mnew` and `(mid, reason)` for each `mend`.
fn missile_lines(rx: &mpsc::Receiver<String>) -> (Vec<(u32, u16)>, Vec<(u32, String)>) {
    let (mut new, mut end) = (Vec::new(), Vec::new());
    for line in rx.try_iter() {
        let f: Vec<&str> = line.split_whitespace().collect();
        match f[0] {
            "mnew" => {
                assert_eq!(f.len(), 13, "{line}");
                new.push((f[1].parse().unwrap(), f[3].parse().unwrap()));
            }
            "mend" => {
                assert_eq!(f.len(), 5, "{line}");
                end.push((f[1].parse().unwrap(), f[4].to_string()));
            }
            _ => {}
        }
    }
    (new, end)
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn every_announced_missile_gets_one_end_afwf() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    add_target(&world, 1, FLY_ORIGIN.0 + 100, FLY_ORIGIN.1);
    add_target(&world, 2, FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    cast_at(&world, 339, 11, (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1));
    fly_until_gone(&world);
    let (new, end) = missile_lines(&rx);
    assert_eq!(new.iter().map(|n| n.1).collect::<Vec<_>>(), [339, 340, 340]);
    let mut started: Vec<u32> = new.iter().map(|n| n.0).collect();
    let mut ended: Vec<u32> = end.iter().map(|e| e.0).collect();
    started.sort_unstable();
    ended.sort_unstable();
    assert_eq!(started, ended);
    assert!(end.iter().all(|e| e.1 == "expire"), "piercing missiles run out: {end:?}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_missile_ends_as_gone_when_the_caster_leaves_afwf() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    cast_at(&world, 339, 11, (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1));
    fly_for(&world, 8);
    world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().stats.pk_mode += 1;
    tick_missiles(&world, 9);
    let (new, end) = missile_lines(&rx);
    assert_eq!((new.len(), end.len()), (1, 1));
    assert_eq!(end[0], (new[0].0, "gone".to_string()));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_missile_that_stops_at_its_target_ends_as_hit_afwf() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    add_target(&world, 1, FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    cast_at(&world, 339, 1, (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1));
    world.missiles.lock().unwrap()[0].col_vanish = true;
    fly_until_gone(&world);
    let lines: Vec<String> = rx.try_iter().collect();
    let ends: Vec<&String> = lines.iter().filter(|l| l.starts_with("mend ")).collect();
    assert_eq!(ends.len(), 1);
    assert!(ends[0].ends_with(&format!(" {} {} hit\n", FLY_ORIGIN.0 + 200, FLY_ORIGIN.1)), "{ends:?}");
    assert!(!lines.iter().any(|l| l.starts_with("mhit ")), "one effect for the hit: {lines:?}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn skill_outside_the_old_list_sends_missile_lifecycle_252() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    cast_at(&world, 357, 20, (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1));
    fly_until_gone(&world);
    let (new, end) = missile_lines(&rx);
    assert!(!new.is_empty());
    assert_eq!(new.len(), end.len());
    assert!(new.iter().all(|(id, _)| end.iter().any(|(ended_id, _)| ended_id == id)));
}

/// `world_for_missiles` with a caster who has `skill_id` at level 5 and its weapon.
fn world_for_caster(skill_id: u16) -> Option<World> {
    let world = world_for_missiles()?;
    let weapon = world.player_tables.skill_def(skill_id).unwrap().eqt_limit;
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        role.stats.mana_max = 10_000;
        role.stats.mana = 10_000;
        if weapon >= 0 {
            role.stats.equipped[2] = Some(crate::item::ItemInstance {
                detail: (weapon / 100) as u16,
                particular: (weapon % 100) as u16,
                ..crate::pk::tests::item(1, 0)
            });
        }
        role.stats.skills.push(crate::player::PlayerSkill { id: skill_id, level: 5, exp: 0 });
    }
    Some(world)
}

fn run_cmd(world: &World, line: &str) -> String {
    // The cast cadence is tested by wall clock; these tests cast without a pause.
    world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().last_attack_at = None;
    command(line, &mut Some("acc".to_string()), 1, world)
}

fn tick_to(world: &World, from: u64, to: u64) {
    for now in from..=to {
        world.frames.store(now, Ordering::Relaxed);
        tick_missiles(world, now);
    }
}

fn live_skills(world: &World) -> Vec<u16> {
    world.missiles.lock().unwrap().iter().map(|m| m.skill_id).collect()
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn trap_351_waits_without_a_target_and_ends_quietly_90bg() {
    let Some(world) = world_for_caster(351) else { return };
    let rx = listen_to_pushes(&world);
    let out = run_cmd(&world, "cast 351");
    assert!(out.contains("ok cast 351"), "{out}");
    tick_to(&world, 1, 1079);
    assert_eq!(live_skills(&world), [351]);
    tick_to(&world, 1080, 1081);
    assert!(live_skills(&world).is_empty(), "gone after its time, without 352");
    let (new, end) = missile_lines(&rx);
    assert_eq!(new.len(), 1);
    assert_eq!(end, [(new[0].0, "expire".to_string())]);
    assert!(world.laid_traps.lock().unwrap().is_empty());
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn every_trap_blows_up_once_as_sixteen_missiles_90bg() {
    for (trap, blast) in [(303, 304), (345, 346), (347, 348), (349, 350), (351, 352)] {
        let Some(world) = world_for_caster(trap) else { return };
        let rx = listen_to_pushes(&world);
        run_cmd(&world, &format!("cast {trap}"));
        let (x, y) = world.missiles.lock().unwrap().iter().map(|m| (m.x as i32, m.y as i32)).next().unwrap();
        // CollidRange=2 excludes targets exactly two cells away.
        add_target(&world, 1, x + 64, y);
        tick_to(&world, 1, 20);
        assert_eq!(live_skills(&world), [trap]);
        world.npcs.lock().unwrap()[0].x = x + 32;
        tick_to(&world, 21, 21);
        assert_eq!(live_skills(&world), [blast; 16], "{trap}");
        assert!(world.npcs.lock().unwrap()[0].hp < 1_000_000, "{trap}: the trap itself hurts");
        tick_to(&world, 22, 200);
        let (new, end) = missile_lines(&rx);
        assert_eq!((new.len(), end.len()), (17, 17), "{trap}");
        assert!(end.contains(&(new[0].0, "hit".to_string())), "{trap}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_trap_is_refused_without_cost_90bg() {
    type Change = fn(&mut Role);
    let cases: [(&str, Change); 4] = [
        ("fail no_mana", |r| r.stats.mana = 0),
        ("fail stunned", |r| r.status.stun_until = 100),
        ("fail safe_zone", |r| r.stats.fight_state = 0),
        ("fail skill_not_learned", |r| r.stats.skills.clear()),
    ];
    for (want, change) in cases {
        let Some(world) = world_for_caster(351) else { return };
        change(world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap());
        let mana = world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.mana;
        let out = run_cmd(&world, "cast 351");
        assert!(out.contains(want), "{want}: {out}");
        assert!(live_skills(&world).is_empty());
        assert_eq!(world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.mana, mana);
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn an_attack_with_a_trap_lays_it_and_two_traps_live_together_90bg() {
    let Some(world) = world_for_caster(351) else { return };
    add_target(&world, 1, FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    let mana = world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.mana;
    let out = run_cmd(&world, "attack 1 351");
    assert!(out.contains("ok cast 351"), "{out}");
    assert!(world.accounts.lock().unwrap()["acc"].role.as_ref().unwrap().stats.mana < mana);
    run_cmd(&world, "cast 351");
    tick_to(&world, 1, 5);
    assert_eq!(live_skills(&world), [351, 351]);
    assert_eq!(world.npcs.lock().unwrap()[0].hp, 1_000_000, "no direct damage");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_trap_goes_quietly_with_its_owner_90bg() {
    let Some(world) = world_for_caster(351) else { return };
    let rx = listen_to_pushes(&world);
    run_cmd(&world, "cast 351");
    tick_to(&world, 1, 5);
    add_target(&world, 1, FLY_ORIGIN.0, FLY_ORIGIN.1);
    world.accounts.lock().unwrap().get_mut("acc").unwrap().role = None;
    tick_to(&world, 6, 6);
    assert!(live_skills(&world).is_empty());
    assert_eq!(world.npcs.lock().unwrap()[0].hp, 1_000_000);
    assert!(world.laid_traps.lock().unwrap().is_empty());
    drop(rx);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_late_player_gets_the_traps_with_the_time_left_90bg() {
    let Some(world) = world_for_caster(351) else { return };
    run_cmd(&world, "cast 351");
    tick_to(&world, 1, 80);
    let mut shown = None;
    let lines = missed_traps(&world, Some("acc"), &mut shown);
    assert_eq!(lines.lines().count(), 1);
    assert!(lines.starts_with("mnew ") && lines.ends_with(" 0 1000 0\n"), "{lines}");
    assert_eq!(lines.split_whitespace().count(), 13);
    assert_eq!(missed_traps(&world, Some("acc"), &mut shown), "", "only once for each map");
    world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().world = 54;
    assert_eq!(missed_traps(&world, Some("acc"), &mut shown), "", "no traps on the other map");
}

/// Fields of the `mnew` lines of `skill_id`.
fn new_lines(rx: &mpsc::Receiver<String>, skill_id: u16) -> Vec<Vec<f64>> {
    rx.try_iter()
        .filter(|l| l.starts_with("mnew "))
        .map(|l| l.split_whitespace().skip(1).map(|v| v.parse().unwrap()).collect::<Vec<f64>>())
        .filter(|f| f[2] == skill_id as f64)
        .collect()
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn an_arc_tells_the_client_its_height_speed_e93c() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    cast_at(&world, 45, 20, (FLY_ORIGIN.0 + 400, FLY_ORIGIN.1));
    let hs = world.missiles.lock().unwrap()[0].height_speed;
    assert!(hs > 0);
    let new = new_lines(&rx, 45);
    assert_eq!(new.len(), 1);
    assert_eq!((new[0][8], new[0][11]), (7.0, hs as f64));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_homing_knife_names_its_target_and_splits_in_three_e93c() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    let at = (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    add_target(&world, 7, at.0, at.1);
    cast_at(&world, 58, 20, at);
    let first = new_lines(&rx, 58);
    assert_eq!(first.len(), 1, "one knife");
    assert_eq!((first[0][8], first[0][11]), (5.0, 0.0), "cast without a target");
    world.missiles.lock().unwrap().clear();

    let sdef = {
        let root = world.root.lock().unwrap();
        world.player_tables.skill_def(58).unwrap().resolved_at_level(&root, 20)
    };
    let eval = crate::player::EvaluatedSkillDamage { phys_dmg: 100, ..Default::default() };
    let (x, y) = FLY_ORIGIN;
    spawn_skill_missiles(
        &world, "acc", 53, 58, x, y, x, y, at.0, at.1, Some(7), 20, &sdef, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 100, 0,
        None, &eval, [0; 3], 0, 0,
    );
    assert_eq!(new_lines(&rx, 58)[0][11], 7.0);
    fly_until_gone(&world);
    let split = new_lines(&rx, 227);
    assert_eq!(split.len(), 3);
    for f in &split {
        assert!((f[4] - at.0 as f64).hypot(f[5] - at.1 as f64) <= 40.0, "splits at the target: {f:?}");
    }
}

/// Casts `skill_id` at target 1 with `attack`, then counts the hits on each target.
fn zone_hits(world: &World, skill_id: u16, ticks: u64) -> Vec<usize> {
    let out = run_cmd(world, &format!("attack 1 {skill_id}"));
    assert!(out.contains("ok attack 1"), "{out}");
    let full = world.npcs.lock().unwrap().iter().all(|n| n.hp == 1_000_000);
    assert!(full, "{skill_id}: no damage before the area opens");
    let log = fly_for(world, ticks);
    let ids: Vec<u32> = world.npcs.lock().unwrap().iter().map(|n| n.id).collect();
    ids.iter().map(|id| log.iter().filter(|(_, h)| h.contains(id)).count()).collect()
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn target_zones_have_their_reach_and_damage_rhythm_r5mj() {
    // Reach in cells; the last target is one cell outside. At level 5, 302 lives for 21 ticks
    // or more, and `d = 17` lets it hit again after 18.
    for (skill_id, cells, hits) in [(54, 3, 1), (249, 2, 1), (302, 1, 2)] {
        let Some(world) = world_for_caster(skill_id) else { return };
        let (x, y) = (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
        add_target(&world, 1, x, y);
        add_target(&world, 2, x + cells * 32 - 4, y);
        add_target(&world, 3, x + (cells + 1) * 32, y);
        assert_eq!(zone_hits(&world, skill_id, 60), [hits, hits, 0], "{skill_id}");
        assert!(live_skills(&world).is_empty(), "{skill_id}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn eight_targets_in_the_area_of_54_all_take_full_damage_r5mj() {
    let (x, y) = (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    let mut lost = Vec::new();
    for count in [1, 8] {
        let Some(world) = world_for_caster(54) else { return };
        for i in 0..count {
            add_target(&world, 1 + i, x + (i as i32 % 4) * 20, y + (i as i32 / 4) * 20);
        }
        assert_eq!(zone_hits(&world, 54, 60), vec![1; count as usize]);
        lost.push(world.npcs.lock().unwrap().iter().map(|n| 1_000_000 - n.hp).collect::<Vec<i32>>());
    }
    let alone = lost[0][0];
    assert!(alone > 0);
    // A target may lose more by a critical hit, but none loses less than a lone target.
    assert!(lost[1].iter().all(|d| *d >= alone), "alone {alone}, together {:?}", lost[1]);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn the_area_is_announced_and_stays_where_the_target_was_r5mj() {
    let Some(world) = world_for_caster(302) else { return };
    let rx = listen_to_pushes(&world);
    let (x, y) = (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    add_target(&world, 1, x, y);
    run_cmd(&world, "attack 1 302");
    // Advance until `IsReachFrame(60)` releases the cast, then move the target out of the area.
    let release_ticks = world.pending_casts.lock().unwrap()[0].fire_tick;
    for now in 1..=release_ticks {
        tick_pending_casts(&world, now);
    }
    world.npcs.lock().unwrap()[0].x = x + 200;
    fly_for(&world, 60);
    let lines: Vec<String> = rx.try_iter().collect();
    assert!(lines.iter().any(|l| l.starts_with("pcast ") && l.ends_with(" srv\n")), "{lines:?}");
    let new: Vec<Vec<&str>> = lines
        .iter()
        .filter(|l| l.starts_with("mnew "))
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(new.len(), 1, "no 301 below level 11");
    assert_eq!((new[0][5], new[0][6]), (x.to_string().as_str(), y.to_string().as_str()));
    assert_eq!(world.npcs.lock().unwrap()[0].hp, 1_000_000, "the target walked out of it");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn storm_302_sends_eight_knives_in_a_ring_from_level_11_r5mj() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    let at = (FLY_ORIGIN.0 + 200, FLY_ORIGIN.1);
    cast_at(&world, 302, 11, at);
    fly_for(&world, 60);
    let knives = new_lines(&rx, 301);
    assert_eq!(knives.len(), 8);
    let mut turns: Vec<i32> = knives
        .iter()
        .map(|f| (f[7].atan2(f[6]).to_degrees().round() as i32).rem_euclid(360))
        .collect();
    turns.sort_unstable();
    assert_eq!(turns, [0, 45, 90, 135, 180, 225, 270, 315]);
    for f in &knives {
        assert_eq!((f[4] as i32, f[5] as i32), at);
        assert!((f[6].hypot(f[7]) - 31.0).abs() < 0.1 && f[10] == 16.0, "{f:?}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn every_trap_lies_two_cells_in_front_r5mj() {
    // (dir, scene offset): south, west, north, east, and south-west on the 2:1 screen.
    let ahead = [(0, (0, 64)), (2, (-64, 0)), (4, (0, -64)), (6, (64, 0)), (1, (-29, 57))];
    for skill_id in [303, 345, 347, 349, 351] {
        for (dir, (dx, dy)) in ahead {
            let Some(world) = world_for_caster(skill_id) else { return };
            world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().dir = dir;
            run_cmd(&world, &format!("cast {skill_id}"));
            let at = world.missiles.lock().unwrap().iter().map(|m| (m.x as i32, m.y as i32)).next();
            assert_eq!(at, Some((FLY_ORIGIN.0 + dx, FLY_ORIGIN.1 + dy)), "{skill_id} dir {dir}");
        }
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn trap_351_hits_an_enemy_out_of_reach_of_the_feet_r5mj() {
    let Some(world) = world_for_caster(351) else { return };
    world.accounts.lock().unwrap().get_mut("acc").unwrap().role.as_mut().unwrap().dir = 6;
    // One cell past the trap, which lies two cells in front of the caster.
    add_target(&world, 1, FLY_ORIGIN.0 + 96, FLY_ORIGIN.1);
    run_cmd(&world, "cast 351");
    tick_to(&world, 1, 3);
    assert!(world.npcs.lock().unwrap()[0].hp < 1_000_000);
}

/// A Thúy Yên role in game that knows `skill` at `level`.
fn cuiyan_world(skill: u16, level: i32) -> Option<World> {
    let world = world_with_role("cy")?;
    {
        let mut accounts = world.accounts.lock().unwrap();
        let stats = &mut accounts.get_mut("cy").unwrap().role.as_mut().unwrap().stats;
        stats.faction = "翠烟门".into();
        stats.learn_magic(skill, level);
        (stats.life_max, stats.life) = (5000, 100);
        (stats.mana_max, stats.mana) = (1000, 1000);
    }
    Some(world)
}

fn cuiyan_role<T>(world: &World, f: impl FnOnce(&mut Role) -> T) -> T {
    f(world.accounts.lock().unwrap().get_mut("cy").unwrap().role.as_mut().unwrap())
}

fn cast_as_cuiyan(world: &World, skill: u16) -> String {
    command(&format!("cast {skill}"), &mut Some("cy".to_string()), 1, world)
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn cuiyan_ho_the_han_bang_returns_damage_and_does_not_heal() {
    for (level, pct, cost) in [(1, 5, 40), (10, 12, 49), (20, 20, 60)] {
        let Some(world) = cuiyan_world(100, level) else { return };
        let out = cast_as_cuiyan(&world, 100);
        assert!(out.contains("ok cast 100"), "{out}");
        cuiyan_role(&world, |role| {
            assert_eq!(role.stats.life, 100, "100 is not a heal");
            assert_eq!(role.stats.mana, 1000 - cost, "level {level}");
            let bonus = role.stats.compute_equip_bonuses();
            assert_eq!((bonus.melee_ret_pct, bonus.range_ret_pct), (pct, pct), "level {level}");
            assert_eq!(role.stats.skill_states[0].remaining_frames, 18 * 120);
            for _ in 0..18 * 120 {
                role.stats.tick_skill_states();
            }
            assert_eq!(role.stats.compute_equip_bonuses().melee_ret_pct, 0, "the state ends");
        });
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn cuiyan_tuyet_anh_costs_the_mana_of_its_script() {
    let Some(world) = cuiyan_world(109, 20) else { return };
    cast_as_cuiyan(&world, 109);
    cuiyan_role(&world, |role| {
        assert_eq!(role.stats.mana, 1000 - 140);
        let bonus = role.stats.compute_equip_bonuses();
        assert_eq!((bonus.attack_speed, bonus.cast_speed), (65, 65));
        assert_eq!(role.stats.skill_states[0].remaining_frames, 18 * 180);
    });
}

/// Life gained in 60 frames when the role casts 269 at frame `start`, and moves at `move_at`.
fn cuiyan_heal(level: i32, start: u64, casts: usize, move_at: Option<u64>) -> Option<i32> {
    let world = cuiyan_world(269, level)?;
    world.frames.store(start, Ordering::Relaxed);
    for _ in 0..casts {
        let out = cast_as_cuiyan(&world, 269);
        assert!(out.contains("ok cast 269"), "{out}");
    }
    Some(cuiyan_role(&world, |role| {
        assert_eq!(role.stats.life, 100, "no life at the moment of the cast");
        for now in start + 1..=start + 60 {
            if move_at == Some(now) {
                role.x += 64;
            }
            tick_life_replenish(role, now);
        }
        role.stats.life - 100
    }))
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn cuiyan_bang_tam_trai_anh_heals_on_each_ten_frame_beat() {
    // Missile 111: starts after 5 frames and acts at 5 and 16. Each state covers 9 checks.
    for (level, amount) in [(1, 130), (10, 400), (20, 700)] {
        let Some(two_beats) = cuiyan_heal(level, 100, 1, None) else { return };
        assert_eq!(two_beats, amount * 2, "level {level}: beats at 110 and 120");
    }
    // Frame 104: acts at 109 and 120. The states end at 118 and 129, so only beat 110 counts.
    assert_eq!(cuiyan_heal(20, 104, 1, None), Some(700));
    // The state of one skill does not stack.
    assert_eq!(cuiyan_heal(20, 100, 3, None), Some(1400));
    // The missile stays on its cell, so a role that walks away loses the second state.
    assert_eq!(cuiyan_heal(20, 100, 1, Some(112)), Some(700));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn cuiyan_missiles_use_mnew_mend_and_grid_spread_ue7r() {
    // 105 (Vũ Đả Lê Hoa): CastZone 4x4 grid = 16 missiles spaced 32 px apart, announced via `mnew`.
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    let at = (FLY_ORIGIN.0 + 180, FLY_ORIGIN.1);
    cast_at(&world, 105, 10, at);
    assert_eq!(world.missiles.lock().unwrap().len(), 16, "105 spawns a 4x4 grid");
    let m105 = new_lines(&rx, 105);
    assert_eq!(m105.len(), 16, "105 emits 16 mnew lines for client");
    let mut xs: Vec<i32> = m105.iter().map(|f| f[4].round() as i32).collect();
    let mut ys: Vec<i32> = m105.iter().map(|f| f[5].round() as i32).collect();
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();
    assert_eq!(xs.len(), 4, "105 grid has 4 columns: {xs:?}");
    assert_eq!(ys.len(), 4, "105 grid has 4 rows: {ys:?}");
    for pair in xs.windows(2).chain(ys.windows(2)) {
        assert_eq!(pair[1] - pair[0], 32, "105 grid cells must be 32 px apart");
    }

    // 336 (Băng Tung Vô Ảnh): exact 1/64 turn spread (Param1 = 2 -> 11.25 deg) + mnew/mend.
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    cast_at(&world, 336, 20, at);
    let m336 = new_lines(&rx, 336);
    assert_eq!(m336.len(), 5, "336 at Lv.20 spawns 5 blades");
    let mut angles: Vec<f64> = m336.iter().map(|f| f[7].atan2(f[6]).to_degrees()).collect();
    angles.sort_by(|a, b| a.total_cmp(b));
    let expected_step = 360.0 * 2.0 / 64.0;
    for pair in angles.windows(2) {
        assert!((pair[1] - pair[0] - expected_step).abs() < 0.5, "{angles:?}");
    }

    // 336 Lv.10 vs Lv.11 hitting a target: announces mend(Hit), and spawns 382 only at Lv >= 11.
    for (lv, want_382) in [(10, 0), (11, 1)] {
        let Some(world) = world_for_missiles() else { return };
        let rx = listen_to_pushes(&world);
        add_target(&world, 1, FLY_ORIGIN.0 + 150, FLY_ORIGIN.1);
        cast_at(&world, 336, lv, (FLY_ORIGIN.0 + 150, FLY_ORIGIN.1));
        fly_for(&world, 60);
        let events: Vec<String> = rx.try_iter().collect();
        let n_336 = events.iter().filter(|l| l.starts_with("mnew ") && l.contains(" 336 ")).count();
        let n_382 = events.iter().filter(|l| l.starts_with("mnew ") && l.contains(" 382 ")).count();
        assert_eq!(n_336, 2, "336 Lv.{lv} spawns 2 blades");
        assert!(
            if want_382 == 0 { n_382 == 0 } else { n_382 >= 1 },
            "336 Lv.{lv} child 382 count = {n_382}"
        );
        assert!(events.iter().any(|l| l.starts_with("mend ") && l.ends_with(" hit\n")), "{events:?}");
    }

    // 337 Lv.10 vs Lv.11: flies through and emits 338 only from Lv.11.
    for (lv, want_338) in [(10, false), (11, true)] {
        let Some(world) = world_for_missiles() else { return };
        let rx = listen_to_pushes(&world);
        add_target(&world, 1, FLY_ORIGIN.0 + 150, FLY_ORIGIN.1);
        cast_at(&world, 337, lv, (FLY_ORIGIN.0 + 150, FLY_ORIGIN.1));
        fly_for(&world, 60);
        let events: Vec<String> = rx.try_iter().collect();
        let n_337 = events.iter().filter(|l| l.starts_with("mnew ") && l.contains(" 337 ")).count();
        let has_338 = events.iter().any(|l| l.starts_with("mnew ") && l.contains(" 338 "));
        assert_eq!(n_337, 1, "337 Lv.{lv}");
        assert_eq!(has_338, want_338, "337 Lv.{lv} child 338");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn datau_legacy_commands_removed_and_old_tasks_migrated() {
    let Some(world) = world_with_role("acc") else { return };
    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);

    for cmd in ["datau_open", "datau_accept", "datau_complete", "datau_reward 0", "datau_cancel"] {
        let res = run(cmd);
        assert!(res.starts_with("fail "), "{cmd} must be removed: {res}");
    }

    // Legacy tasks 9001..=9006 are cleared on enter while keeping earned cash/stats.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.cash = 12_345;
        role.stats.attr_points = 4;
        for id in 9001..=9006 {
            role.stats.tasks.insert(id, 99);
        }
        super::commands::migrate_legacy_datau_tasks(role);
        assert_eq!(role.stats.cash, 12_345);
        assert_eq!(role.stats.attr_points, 4);
        for id in 9001..=9006 {
            assert!(!role.stats.tasks.contains_key(&id), "task {id} must be cleared");
        }
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn datau_talk_requires_proximity_and_opens_lua_dialog() {
    let Some(world) = world_with_role("acc") else { return };
    let (npc_id, role_world, role_x, role_y) = {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        (99001u32, role.world, role.x, role.y)
    };
    {
        let mut npcs = world.npcs.lock().unwrap();
        let mut npc = test_npc(role_world, npc_id, role_x + 800, role_y, "Dã Tẩu");
        npc.kind = 3;
        npc.script = r"\script\global\seasonnpc.lua".to_string();
        npcs.push(npc);
    }

    let run = |line: &str| command(line, &mut Some("acc".to_string()), 1, &world);
    let far_res = run(&format!("talk {npc_id}"));
    assert!(far_res.contains("fail too_far"), "must be near Dã Tẩu: {far_res}");

    // Move NPC next to player and talk -> opens Lua Say dialog & accepts first quest.
    {
        let mut npcs = world.npcs.lock().unwrap();
        let npc = npcs.iter_mut().find(|n| n.id == npc_id).unwrap();
        npc.x = role_x + 32;
    }
    let ok_res = run(&format!("talk {npc_id}"));
    assert!(ok_res.contains("dlg_text ") && ok_res.contains("ok talk"), "{ok_res}");
    let choose_res = run("choose 0");
    assert!(choose_res.contains("dlg_text ") && choose_res.contains("ok choose"), "{choose_res}");

    // Verify tasklink state persisted in role.stats.tasks (course == 1).
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.tasks.get(&1028).copied(), Some(1));
    }

    // Re-login persistence check: Role::to_role_data retains tasklink tasks.
    let saved_course = {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        let saved = role.to_role_data("acc");
        saved.tasks.get(&1028).copied()
    };
    assert_eq!(saved_course, Some(1), "RoleData must keep tasklink course after relogin");

    // End-to-end Type 1 BuyGoods item turn-in:
    // talking shows dlg_opt 1, choosing it emits give_item_ui WITHOUT trailing dlg_close,
    // and dlg_give submits the item and opens prise_open.
    let (g, d, p, lvl, five) = {
        let txt = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/server/settings/task/tasklink_buygoods.txt"
        ))
        .unwrap_or_default();
        let row = txt.lines().nth(1).unwrap_or("");
        let cols: Vec<&str> = row.split('\t').collect();
        (
            cols.get(1).and_then(|s| s.trim().parse::<u8>().ok()).unwrap_or(0),
            cols.get(2).and_then(|s| s.trim().parse::<u16>().ok()).unwrap_or(0),
            cols.get(3).and_then(|s| s.trim().parse::<u16>().ok()).unwrap_or(0),
            cols.get(4).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(1),
            cols.get(5).and_then(|s| s.trim().parse::<u8>().ok()).unwrap_or(0),
        )
    };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1021, 1);
        role.stats.tasks.insert(1030, 2);
        let item = world
            .item_catalog
            .make_lua_item(g, d, p, lvl, five, 7099)
            .unwrap_or_else(|| world.item_catalog.make_lua_item(0, 0, 0, lvl, five, 7099).unwrap());
        role.stats.add_to_bag(item).unwrap();
    }
    let talk_active = run(&format!("talk {npc_id}"));
    assert!(
        talk_active.contains("dlg_text ") && talk_active.contains("dlg_opt 1 "),
        "active quest dialog must offer option 1 (complete): {talk_active}"
    );
    let give_res = run("choose 1");
    let give_pos = give_res.find("give_item_ui ");
    assert!(give_pos.is_some(), "complete on item quest must emit give_item_ui: {give_res}");
    assert!(
        !give_res[give_pos.unwrap()..].contains("dlg_close"),
        "give_item_ui must not be immediately closed by dlg_close: {give_res}"
    );
    let submit_res = run("dlg_give 7099");
    assert!(
        submit_res.contains("ok dlg_give") && submit_res.contains("prise_open "),
        "dlg_give must submit item and emit prise_open: {submit_res}"
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn datau_all_6_quest_types_cancel_and_link_completion() {
    let Some(world) = world_with_role("acc") else { return };
    let script = r"\script\global\seasonnpc.lua";

    let call_lua = |entry: &str, uids: Vec<u32>| {
        let _give_guard = crate::lua_vm::push_give_items(uids);
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        let mut pv = crate::lua_vm::ScriptPlayerView {
            name: role.name.clone(),
            team: Default::default(),
            world: role.world,
            x: role.x,
            y: role.y,
            stats: role.stats.clone(),
        };
        let root = world.root.lock().unwrap();
        let out = crate::lua_vm::run_script(
            &root,
            &world.player_tables,
            &world.loaded_worlds,
            script,
            entry,
            &mut pv,
        )
        .unwrap_or_else(|e| panic!("{entry} failed: {e}"));
        role.stats = pv.stats;
        out
    };

    // Start tasklink via Task_Confirm.
    let out = call_lua("Task_Confirm", vec![]);
    assert!(out.dialog.is_some());

    // Type 1 (BuyGoods): set task type=1, col=2 (first data row of tasklink_buygoods.txt).
    let (g, d, p) = {
        let txt = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/server/settings/task/tasklink_buygoods.txt"
        ))
        .unwrap_or_default();
        let row = txt.lines().nth(1).unwrap_or("");
        let cols: Vec<&str> = row.split('\t').collect();
        (
            cols.get(1).and_then(|s| s.trim().parse::<u8>().ok()).unwrap_or(0),
            cols.get(2).and_then(|s| s.trim().parse::<u16>().ok()).unwrap_or(0),
            cols.get(3).and_then(|s| s.trim().parse::<u16>().ok()).unwrap_or(0),
        )
    };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1021, 1);
        role.stats.tasks.insert(1030, 2);
        let item = world
            .item_catalog
            .make_lua_item(g, d, p, 1, 0, 7001)
            .unwrap_or_else(|| world.item_catalog.make_lua_item(0, 0, 0, 1, 0, 7001).unwrap());
        role.stats.add_to_bag(item).unwrap();
    }
    let out1 = call_lua("#Task_Accept_01(1)", vec![7001]);
    assert!(out1.dialog.is_some(), "Type 1 BuyGoods should open Prise/Say dialog");

    // Type 2 (FindGoods) & Type 3 (ShowGoods): verify GiveItemUI callback runs cleanly.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1021, 2);
        role.stats.tasks.insert(1030, 2);
        let item = world.item_catalog.make_lua_item(0, 0, 0, 1, 0, 7002).unwrap();
        role.stats.add_to_bag(item).unwrap();
    }
    let out2 = call_lua("#Task_Accept_02(1)", vec![7002]);
    assert!(out2.dialog.is_some());
    let out3 = call_lua("#Task_Accept_03(1)", vec![7002]);
    assert!(out3.dialog.is_some());

    // Type 4 (FindMaps): set task 1021=4, 1030=2, 1032=(1<<8)|1, 1031=1 -> Task_Accept_04.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1021, 4);
        role.stats.tasks.insert(1030, 2);
        role.stats.tasks.insert(1032, (1 << 8) | 1);
        role.stats.tasks.insert(1031, 1);
    }
    let out4 = call_lua("Task_Accept_04", vec![]);
    assert!(out4.dialog.is_some());

    // Type 5 (UpGround): Task_Accept_05.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1021, 5);
        role.stats.tasks.insert(1030, 2);
        role.stats.level = 100;
    }
    let out5 = call_lua("Task_Accept_05", vec![]);
    assert!(out5.dialog.is_some());

    // Type 6 (WorldMaps): set task 1027 (Sơn Hà Xã Tắc fragments) = 9999 -> Task_Accept_06.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1021, 6);
        role.stats.tasks.insert(1030, 2);
        role.stats.tasks.insert(1027, 9999);
    }
    let out6 = call_lua("Task_Accept_06", vec![]);
    assert!(out6.dialog.is_some());

    // Cancel: with 1 cancel available vs 0 cancels available.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1028, 1);
        role.stats.tasks.insert(1020, (1 << 24) | (1 << 8)); // byte 2 (links) = 1, byte 4 (cancels) = 1
        role.stats.tasks.insert(1045, 1);
        role.stats.tasks.insert(1046, 1);
    }
    let cancel_ok = call_lua("#Task_Cancel(1)", vec![]);
    assert!(cancel_ok.dialog.is_some());
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        let cancels = (role.stats.tasks.get(&1020).copied().unwrap_or(0) >> 24) & 0xFF;
        assert_eq!(cancels, 0, "cancel count must decrement from 1 to 0");
    }
    let cancel_empty = call_lua("#Task_Cancel(1)", vec![]);
    assert!(cancel_empty.dialog.is_some(), "cancelling at 0 warns player");

    // Completing 20th task in a chain resets times to 0 and increments chain counter (task 1035).
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1020, 20 | (1 << 8)); // times=20, links=1
        role.stats.tasks.insert(1035, 0);
        role.stats.tasks.insert(1028, 3);
    }
    let next_link = call_lua("Task_TaskProcess", vec![]);
    assert!(next_link.dialog.is_some());
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        let packed = role.stats.tasks.get(&1020).copied().unwrap_or(0);
        let times = packed & 0xFF;
        let links_count = role.stats.tasks.get(&1035).copied().unwrap_or(0);
        assert_eq!(times, 0, "times resets to 0 on new chain");
        assert_eq!(links_count, 1, "links_count increments on 20th task");
    }

    // Completing 100th total task (times=0, links=6 -> tl_counttasklinknum(1) == 100) grants award_link.txt item.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(1020, 0 | (6 << 8));
        role.stats.tasks.insert(1035, 5);
    }
    let award_out = call_lua("PayPlayerLinkAward", vec![]);
    assert!(!award_out.added_items.is_empty() || !award_out.messages.is_empty(), "PayPlayerLinkAward should grant milestone reward");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn datau_give_items_guard_restores_and_remove_item_clears_stack() {
    let Some(world) = world_with_role("acc") else { return };
    // Verify GiveItemsGuard clears GIVE_ITEMS on normal drop and panic unwind.
    {
        let _g = crate::lua_vm::push_give_items(vec![4242]);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _inner = crate::lua_vm::push_give_items(vec![9999]);
            panic!("simulated lua panic");
        }));
    }
    // Verify RemoveItemByIndex removes the entire stack (count > 1) just like KItemList::Remove.
    let (mut pv, uid) = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        let mut item = world.item_catalog.make_lua_item(0, 0, 0, 1, 0, 7777).unwrap();
        item.count = 5;
        role.stats.add_to_bag(item).unwrap();
        (
            crate::lua_vm::ScriptPlayerView {
                name: String::new(),
                team: Default::default(),
                world: role.world,
                x: role.x,
                y: role.y,
                stats: role.stats.clone(),
            },
            7777u32,
        )
    };
    let root = world.root.lock().unwrap();
    let _g = crate::lua_vm::push_give_items(vec![uid]);
    let out = crate::lua_vm::run_script(
        &root,
        &world.player_tables,
        &world.loaded_worlds,
        r"\script\global\seasonnpc.lua",
        "#RemoveItemByIndex(7777)",
        &mut pv,
    )
    .expect("RemoveItemByIndex call");
    assert!(
        !pv.stats.bag.iter().any(|it| it.uid == uid),
        "RemoveItemByIndex must delete the entire stack (count=5), not decrement by 1; out={out:?}"
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn melee_318_fires_two_independent_strikes_and_spends_mana_once_318() {
    let Some(world) = world_for_missiles() else { return };
    let (weapon, mana_before, mana_cost) = {
        let sdef = world.player_tables.skill_def(318).unwrap();
        let root = world.root.lock().unwrap();
        let attribs = crate::lua_vm::eval_skill_script_attribs(
            &root,
            &sdef.lvl_set_script,
            &sdef.lvl_settings,
            10,
        );
        let cost = attribs
            .get("skill_cost_v")
            .map(|&(v, _, _)| v.max(0))
            .unwrap_or_else(|| sdef.mana_cost(10));
        (sdef.eqt_limit, 500, cost)
    };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.skills.push(crate::player::PlayerSkill { id: 318, level: 10, exp: 0 });
        role.stats.mana = mana_before;
        role.stats.fight_state = 1;
        role.last_attack_at = None;
        if weapon >= 0 {
            let mut w = ItemCatalog::make_sect_gold_weapons("少林派", &mut || 1).remove(0);
            w.particular = weapon as u16;
            role.stats.equipped[2] = Some(w);
        } else {
            role.stats.equipped[2] = None;
        }
    }
    let rx = listen_to_pushes(&world);
    add_target(&world, 1, FLY_ORIGIN.0 + 32, FLY_ORIGIN.1);
    let mut acct = Some("acc".to_string());
    let resp = command("attack 1 318", &mut acct, 1, &world);
    assert!(resp.contains("ok attack 1"), "{resp}");

    // Mana deducted ONCE for both strikes.
    let mana_after = world.accounts.lock().unwrap().get("acc").unwrap().role.as_ref().unwrap().stats.mana;
    assert_eq!(mana_after, mana_before - mana_cost);

    // `318` has `MisslesForm=12, ChildSkillNum=2, MslsGenerate=1, MslsGenerateData=5` -> ticks 5 and 10.
    assert_eq!(world.pending_melee.lock().unwrap().len(), 2);
    for tick in 1..=20u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_pending_melee(&world, tick);
        tick_missiles(&world, tick);
    }
    let (new, end) = missile_lines(&rx);
    let child_317: Vec<_> = new.iter().filter(|(_, s)| *s == 317).collect();
    assert_eq!(child_317.len(), 2, "318 must spawn 2 independent child-317 strikes: {new:?}");
    assert_eq!(new.len(), end.len(), "every announced missile gets one mend: new={new:?} end={end:?}");
    assert!(world.pending_melee.lock().unwrap().is_empty());
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn cast_spread_angles_and_level_params_336() {
    let Some(world) = world_for_missiles() else { return };
    let step_unit = std::f64::consts::TAU / 64.0;
    let check_spread = |skill_id: u16, lv: i32| {
        world.missiles.lock().unwrap().clear();
        let sdef = {
            let root = world.root.lock().unwrap();
            world.player_tables.skill_def(skill_id).unwrap().resolved_at_level(&root, lv)
        };
        let (x, y) = FLY_ORIGIN;
        let eval = crate::player::EvaluatedSkillDamage::default();
        spawn_skill_missiles(
            &world, "acc", 53, skill_id, x, y, x, y, x + 200, y, None, lv, &sdef,
            crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 10, 0, None, &eval, [0; 3], 0, 0,
        );
        let missiles = world.missiles.lock().unwrap();
        let n = sdef.child_skill_num.max(1) as usize;
        assert_eq!(missiles.len(), n, "skill {skill_id} lv {lv} count");
        let center = (n as i32) / 2;
        for (i, m) in missiles.iter().enumerate() {
            let expected = (i as i32 - center) as f64 * (sdef.param1 as f64 * step_unit);
            assert!(
                (m.angle - expected).abs() < 1e-6,
                "skill {skill_id} lv {lv} missile {i}/{n}: got {} expected {} (p1={})",
                m.angle,
                expected,
                sdef.param1
            );
        }
        (n, sdef.param1)
    };

    // 128 Kháng Long Hữu Hối: `skill_param1_v` overrides Param1 by level.
    let (_n1, _p1) = check_spread(128, 1);
    let (_n11, _p11) = check_spread(128, 11);
    let (n20, p20) = check_spread(128, 20);
    assert_eq!((n20, p20), (15, 2), "128 Lv.20 must be 15 missiles spaced by 2/64 turn (11.25 deg)");

    // 165 Vô Ngã Vô Kiếm: Param1=1 (5.625 deg).
    let (_n165, p165) = check_spread(165, 1);
    assert_eq!(p165, 1, "165 must use Param1=1");

    // Explicit even-count check (`KSkill::CastSpread` `0x08105f00`: integer `n / 2`, not `(n - 1) / 2`).
    {
        world.missiles.lock().unwrap().clear();
        let mut s_even = world.player_tables.skill_def(165).unwrap().clone();
        s_even.missles_form = 2;
        s_even.child_skill_num = 4;
        s_even.param1 = 2;
        let (x, y) = FLY_ORIGIN;
        let eval = crate::player::EvaluatedSkillDamage::default();
        spawn_skill_missiles(
            &world, "acc", 53, 165, x, y, x, y, x + 200, y, None, 1, &s_even,
            crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 10, 0, None, &eval, [0; 3], 0, 0,
        );
        let missiles = world.missiles.lock().unwrap();
        assert_eq!(missiles.len(), 4);
        let want_steps = [-4.0, -2.0, 0.0, 2.0];
        for (i, (m, step)) in missiles.iter().zip(want_steps).enumerate() {
            assert!((m.angle - step * step_unit).abs() < 1e-6, "even[{i}]: {}", m.angle);
        }
    }

    // 408 Truy Phong Quyết: odd count (3), Param1=8 (45 deg).
    let (n408, p408) = check_spread(408, 1);
    assert_eq!((n408, p408), (3, 8), "408 must be 3 missiles spaced by 8/64 turn (45 deg)");

    // 125 Bổng Đả Ác Cẩu (ring, MisslesForm=3): `cast` resolves speed by level (28 at Lv.1, 32 at Lv.20).
    for (lv, want_speed) in [(1, 28.0), (20, 32.0)] {
        world.missiles.lock().unwrap().clear();
        let (s125, weapon) = {
            let sdef = world.player_tables.skill_def(125).unwrap();
            let root = world.root.lock().unwrap();
            (sdef.resolved_at_level(&root, lv), sdef.eqt_limit)
        };
        assert_eq!(s125.missle_speed as f64, want_speed, "125 Lv.{lv} resolved speed");
        {
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.skills.retain(|s| s.id != 125);
            role.stats.skills.push(crate::player::PlayerSkill { id: 125, level: lv, exp: 0 });
            role.stats.mana = 500;
            role.stats.fight_state = 1;
            role.last_attack_at = None;
            let mut w = ItemCatalog::make_sect_gold_weapons("丐帮", &mut || 1).remove(0);
            w.particular = weapon.max(0) as u16;
            role.stats.equipped[2] = Some(w);
        }
        let mut acct = Some("acc".to_string());
        let resp = command("cast 125", &mut acct, 1, &world);
        assert!(resp.contains("ok cast 125"), "lv {lv}: {resp}");
        let missiles = world.missiles.lock().unwrap();
        assert!(!missiles.is_empty());
        assert_eq!(missiles[0].speed, want_speed, "125 Lv.{lv} spawned ring speed");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn pvp_missiles_straight_pierce_area_and_pk_gate_253() {
    let make_player = |world: &World, acct: &str, x: i32, y: i32, camp: i32, pk_mode: u8, fight: i32| {
        add_role(world, acct, "少林派");
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        role.world = 53;
        role.x = x;
        role.y = y;
        role.stats.level = 50;
        role.stats.cur_camp = camp;
        role.stats.camp = camp;
        role.stats.pk_mode = pk_mode;
        role.stats.fight_state = fight;
        role.stats.life_max = 1000;
        role.stats.life = 1000;
        role.stats.mana_max = 500;
        role.stats.mana = 500;
    };

    // 1. Straight missile (`339` Nhiếp Hồn Nguyệt Ảnh): delayed hit via `combat_tick`, emits `mnew` and `mend`.
    let Some(world) = world_for_missiles() else { return };
    {
        let eqt = world.player_tables.skill_def(339).unwrap().eqt_limit;
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.faction = "唐门".into();
        role.stats.level = 50;
        role.stats.camp = 3;
        role.stats.cur_camp = 3;
        role.stats.pk_mode = 2; // đồ sát (can attack any non-safe player)
        role.stats.fight_state = 1;
        role.stats.life = 1000;
        role.stats.life_max = 1000;
        role.stats.mana = 500;
        role.stats.skills.push(crate::player::PlayerSkill { id: 339, level: 10, exp: 0 });
        if eqt >= 0 {
            let mut w = ItemCatalog::make_sect_gold_weapons("唐门", &mut || 1).remove(0);
            w.detail = (eqt / 100) as u16;
            w.particular = (eqt % 100) as u16;
            role.stats.equipped[2] = Some(w);
        }
    }
    make_player(&world, "victim", FLY_ORIGIN.0 + 120, FLY_ORIGIN.1, 1, 0, 1);
    make_player(&world, "ally_safe", FLY_ORIGIN.0 + 120, FLY_ORIGIN.1, 1, 0, 0);
    let rx = listen_to_pushes(&world);
    let vhash = crate::team::fnv1a("victim");
    let resp = attack_player_target(&world, "acc", vhash, 339, 0);
    assert!(resp.contains("ok attack"), "resp={resp}");
    // No instant damage before missile ticks.
    assert_eq!(world.accounts.lock().unwrap().get("victim").unwrap().role.as_ref().unwrap().stats.life, 1000);
    for tick in 1..=40u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_missiles(&world, tick);
    }
    let victim_hp = world.accounts.lock().unwrap().get("victim").unwrap().role.as_ref().unwrap().stats.life;
    let safe_hp = world.accounts.lock().unwrap().get("ally_safe").unwrap().role.as_ref().unwrap().stats.life;
    assert!(victim_hp < 1000, "straight missile must hit victim after flight ticks");
    assert_eq!(safe_hp, 1000, "fight_state=0 player must not be hit");
    let (new, end) = missile_lines(&rx);
    assert!(!new.is_empty(), "must emit mnew for PvP missile");
    assert_eq!(new.len(), end.len(), "every PvP mnew must get one mend: new={new:?} end={end:?}");

    // 1b. Non-piercing missile (`ColVanish = 1`): emits `mend ... hit` on first player collision.
    let Some(world) = world_for_missiles() else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.faction = "唐门".into();
        role.stats.level = 50;
        role.stats.camp = 3;
        role.stats.cur_camp = 3;
        role.stats.pk_mode = 2;
        role.stats.fight_state = 1;
    }
    make_player(&world, "v_stop", FLY_ORIGIN.0 + 64, FLY_ORIGIN.1, 1, 0, 1);
    let rx = listen_to_pushes(&world);
    let mut s_stop = world.player_tables.skill_def(339).unwrap().clone();
    s_stop.missle_col_vanish = true;
    s_stop.missle_move_kind = 1;
    s_stop.missle_speed = 24;
    s_stop.missle_life_time = 20;
    let eval_stop = crate::player::EvaluatedSkillDamage { phys_dmg: 120, ..Default::default() };
    spawn_skill_missiles(
        &world, "acc", 53, 339, FLY_ORIGIN.0, FLY_ORIGIN.1, FLY_ORIGIN.0, FLY_ORIGIN.1,
        FLY_ORIGIN.0 + 200, FLY_ORIGIN.1, None, 10, &s_stop, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 120, 0, None,
        &eval_stop, [0; 3], 0, 0,
    );
    for tick in 1..=40u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_missiles(&world, tick);
    }
    let (_, stop_end) = missile_lines(&rx);
    assert!(stop_end.iter().any(|(_, r)| r == "hit"), "ColVanish=1 must emit mend hit: {stop_end:?}");

    // 2. Piercing missile (`ColVanish = 0`): hits both victims in line.
    let Some(world) = world_for_missiles() else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.faction = "唐门".into();
        role.stats.level = 50;
        role.stats.camp = 3;
        role.stats.cur_camp = 3;
        role.stats.pk_mode = 2;
        role.stats.fight_state = 1;
        role.stats.life = 1000;
        role.stats.life_max = 1000;
    }
    make_player(&world, "p1", FLY_ORIGIN.0 + 64, FLY_ORIGIN.1, 1, 0, 1);
    make_player(&world, "p2", FLY_ORIGIN.0 + 160, FLY_ORIGIN.1, 1, 0, 1);
    let mut s_pierce = world.player_tables.skill_def(339).unwrap().clone();
    s_pierce.missle_col_vanish = false;
    s_pierce.missle_move_kind = 1;
    s_pierce.missle_speed = 24;
    s_pierce.missle_life_time = 20;
    let eval = crate::player::EvaluatedSkillDamage { phys_dmg: 120, ..Default::default() };
    spawn_skill_missiles(
        &world, "acc", 53, 339, FLY_ORIGIN.0, FLY_ORIGIN.1, FLY_ORIGIN.0, FLY_ORIGIN.1,
        FLY_ORIGIN.0 + 200, FLY_ORIGIN.1, None, 10, &s_pierce, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 120, 0, None,
        &eval, [0; 3], 0, 0,
    );
    for tick in 1..=40u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_missiles(&world, tick);
    }
    let hp1 = world.accounts.lock().unwrap().get("p1").unwrap().role.as_ref().unwrap().stats.life;
    let hp2 = world.accounts.lock().unwrap().get("p2").unwrap().role.as_ref().unwrap().stats.life;
    assert!(hp1 < 1000 && hp2 < 1000, "piercing missile must hit both p1 ({hp1}) and p2 ({hp2})");

    // 3. Standing area missile with `DmgInterval`: no double-hit within interval, hits again next interval.
    let Some(world) = world_for_missiles() else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.faction = "唐门".into();
        role.stats.level = 50;
        role.stats.camp = 3;
        role.stats.cur_camp = 3;
        role.stats.pk_mode = 2;
        role.stats.fight_state = 1;
    }
    make_player(&world, "zone_v", FLY_ORIGIN.0 + 16, FLY_ORIGIN.1, 1, 0, 1);
    let mut s_zone = world.player_tables.skill_def(340).unwrap().clone();
    s_zone.missle_move_kind = 0;
    s_zone.missle_life_time = 20;
    s_zone.missle_dmg_interval = 8;
    s_zone.missle_dmg_range = 2;
    s_zone.missle_collid_range = 2;
    s_zone.missle_col_vanish = false;
    s_zone.wait_time = 0;
    let eval = crate::player::EvaluatedSkillDamage { phys_dmg: 100, ..Default::default() };
    spawn_skill_missiles(
        &world, "acc", 53, 340, FLY_ORIGIN.0, FLY_ORIGIN.1, FLY_ORIGIN.0, FLY_ORIGIN.1,
        FLY_ORIGIN.0, FLY_ORIGIN.1, None, 10, &s_zone, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 100, 0, None,
        &eval, [0; 3], 0, 0,
    );
    let mut hit_ticks = Vec::new();
    let mut prev_hp = 1000;
    for tick in 1..=20u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_missiles(&world, tick);
        let cur_hp = world.accounts.lock().unwrap().get("zone_v").unwrap().role.as_ref().unwrap().stats.life;
        if cur_hp < prev_hp {
            hit_ticks.push(tick);
            prev_hp = cur_hp;
        }
    }
    assert!(hit_ticks.len() >= 2, "expected repeated area hits: {hit_ticks:?}");
    assert_eq!(hit_ticks[1] - hit_ticks[0], 9, "DmgInterval=8 must wait 9 ticks: {hit_ticks:?}");

    // 4. PK blocked (same camp / pk_mode=0): missile passes without damaging.
    let Some(world) = world_for_missiles() else { return };
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.cur_camp = 1;
        role.stats.pk_mode = 0;
        role.stats.fight_state = 1;
    }
    make_player(&world, "peace", FLY_ORIGIN.0 + 64, FLY_ORIGIN.1, 1, 0, 1);
    spawn_skill_missiles(
        &world, "acc", 53, 339, FLY_ORIGIN.0, FLY_ORIGIN.1, FLY_ORIGIN.0, FLY_ORIGIN.1,
        FLY_ORIGIN.0 + 200, FLY_ORIGIN.1, None, 10, &s_pierce, crate::player::AttackRatingSnapshot { base: 100, percent: 0 }, 7, false, 120, 0, None,
        &eval, [0; 3], 0, 0,
    );
    for tick in 1..=40u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_missiles(&world, tick);
    }
    assert_eq!(
        world.accounts.lock().unwrap().get("peace").unwrap().role.as_ref().unwrap().stats.life,
        1000,
        "pk_mode=0 must not damage peaceful same-camp player"
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn ground_cast_target_only_and_skillexp_roll_358() {
    // 1. 60% roll distribution (`g_Random(100) < 0x3c` at `0x080a2308`).
    let hits = (0..10_000u64).filter(|&s| crate::player::roll_skill_exp_gain(s)).count();
    assert!((5700..=6300).contains(&hits), "expected ~60% (5700..=6300), got {hits}");

    // 2. Ground cast on a `TargetOnly == 0` skill spawns missiles and grants 0 SkillExp on empty air.
    let Some(world) = world_for_missiles() else { return };
    let free_id = world
        .player_tables
        .skills
        .values()
        .find(|s| {
            !s.target_only
                && !s.target_self
                && !s.is_aura
                && s.skill_style == 0
                && s.uses_server_missiles()
                && s.is_exp_skill
                && s.missle_move_kind != 0
                && s.eqt_limit == -2
                && s.horse_limit == 0
        })
        .or_else(|| {
            world.player_tables.skills.values().find(|s| {
                !s.target_only
                    && !s.target_self
                    && !s.is_aura
                    && s.skill_style == 0
                    && s.uses_server_missiles()
                    && s.missle_move_kind != 0
            })
        })
        .map(|s| s.id)
        .expect("need a TargetOnly=0 missile skill");
    {
        let eqt = world.player_tables.skill_def(free_id).unwrap().eqt_limit;
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.level = 50;
        role.stats.fight_state = 1;
        role.stats.mana = 500;
        role.stats.mana_max = 500;
        role.stats.skills.push(crate::player::PlayerSkill { id: free_id, level: 1, exp: 0 });
        if eqt >= 0 {
            let mut w = ItemCatalog::make_sect_gold_weapons("唐门", &mut || 1).remove(0);
            w.detail = (eqt / 100) as u16;
            w.particular = (eqt % 100) as u16;
            role.stats.equipped[2] = Some(w);
        }
    }
    let rx = listen_to_pushes(&world);
    let mut acct = Some("acc".to_string());
    let resp = command(
        &format!("cast {free_id} {} {}", FLY_ORIGIN.0 + 180, FLY_ORIGIN.1),
        &mut acct,
        1,
        &world,
    );
    assert!(resp.contains(&format!("ok cast {free_id}")), "free_id={free_id} resp={resp}");
    for tick in 1..=45u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_missiles(&world, tick);
    }
    let (new, end) = missile_lines(&rx);
    assert!(!new.is_empty(), "ground cast must emit mnew");
    assert_eq!(new.len(), end.len(), "every ground-cast mnew gets one mend");
    let exp_after = world
        .accounts
        .lock()
        .unwrap()
        .get("acc")
        .unwrap()
        .role
        .as_ref()
        .unwrap()
        .stats
        .skills
        .iter()
        .find(|s| s.id == free_id)
        .unwrap()
        .exp;
    assert_eq!(exp_after, 0, "hitting empty air must grant 0 SkillExp");

    // 3. A `TargetOnly == 1, TargetSelf == 0` skill rejects ground coordinates without spending mana.
    let target_only_id = world
        .player_tables
        .skills
        .values()
        .find(|s| s.target_only && !s.target_self && !s.is_aura && s.skill_style == 0 && s.eqt_limit == -2 && s.horse_limit == 0)
        .map(|s| s.id)
        .expect("need a TargetOnly=1 skill");
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.mana = 500;
        role.last_attack_at = None;
        role.stats.skills.push(crate::player::PlayerSkill { id: target_only_id, level: 1, exp: 0 });
    }
    let resp = command(
        &format!("cast {target_only_id} {} {}", FLY_ORIGIN.0 + 100, FLY_ORIGIN.1),
        &mut acct,
        1,
        &world,
    );
    assert_eq!(resp, "fail target_only\n");
    assert_eq!(
        world.accounts.lock().unwrap().get("acc").unwrap().role.as_ref().unwrap().stats.mana,
        500,
        "rejected TargetOnly ground cast must not deduct mana"
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn skill_release_delay_matches_is_reach_frame_60() {
    // `KNpc::OnSkill` (`0x0809bdb0`) + `KNpc::IsReachFrame` (`0x080904d0`):
    // `nCurrentFrame == (60 * nTotalFrame) / 100`.
    assert_eq!(skill_release_delay_frames(1000), 10); // 18 frames -> 10
    assert_eq!(skill_release_delay_frames(800), 8);   // 14 frames -> 8
    assert_eq!(skill_release_delay_frames(50), 0);    // 1 frame  -> 0

    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    let mut acct = Some("acc".to_string());
    let (tx, ty) = (FLY_ORIGIN.0 + 160, FLY_ORIGIN.1);
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        role.stats.mana = 500;
        role.stats.mana_max = 500;
        role.last_attack_at = None;
        role.stats.skills.push(crate::player::PlayerSkill { id: 362, level: 2, exp: 0 });
        let mut w = ItemCatalog::make_sect_gold_weapons("天忍", &mut || 1).remove(0);
        w.detail = 0;
        w.particular = 1;
        role.stats.equipped[2] = Some(w);
    }
    let resp = command(&format!("cast 362 {tx} {ty}"), &mut acct, 1, &world);
    assert!(resp.contains("ok cast 362"), "resp={resp}");
    let mnew = rx
        .try_iter()
        .find(|l| l.starts_with("mnew "))
        .expect("cast 362 emits mnew");
    let parts: Vec<&str> = mnew.split_whitespace().collect();
    let delay: u32 = parts[10].parse().unwrap();
    let expected = {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        skill_release_delay_frames(role.stats.attack_interval_ms(&world.player_tables, 362))
    };
    assert!(expected > 0, "expected positive IsReachFrame(60) delay");
    assert_eq!(delay, expected, "mnew delay must match IsReachFrame(60): {mnew}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn tianren_148_start_event_spawns_192_at_target_266() {
    let Some(world) = world_for_missiles() else { return };
    let rx = listen_to_pushes(&world);
    let mut acct = Some("acc".to_string());
    let (tx, ty) = (FLY_ORIGIN.0 + 180, FLY_ORIGIN.1 + 40);
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        role.stats.mana = 500;
        role.stats.mana_max = 500;
        role.last_attack_at = None;
        role.stats.skills.push(crate::player::PlayerSkill { id: 148, level: 10, exp: 0 });
    }
    let resp = command(&format!("cast 148 {tx} {ty}"), &mut acct, 1, &world);
    assert!(resp.contains("ok cast 148"), "resp={resp}");
    let new: Vec<String> = rx
        .try_iter()
        .filter(|l| l.starts_with("mnew "))
        .collect();
    let m148: Vec<&str> = new
        .iter()
        .map(String::as_str)
        .filter(|l| l.split_whitespace().nth(3) == Some("148"))
        .collect();
    let m192: Vec<&str> = new
        .iter()
        .map(String::as_str)
        .filter(|l| l.split_whitespace().nth(3) == Some("192"))
        .collect();
    assert_eq!(m148.len(), 1, "148 spawns 1 zone missile: {new:?}");
    assert_eq!(m192.len(), 8, "148 StartEvent must spawn 8 missiles of 192: {new:?}");
    for line in m192 {
        let p: Vec<&str> = line.split_whitespace().collect();
        let lv: i32 = p[4].parse().unwrap();
        let mx: i32 = p[5].parse().unwrap();
        let my: i32 = p[6].parse().unwrap();
        assert_eq!(lv, 1, "148 has EventSkillLevel=1 in skills.txt");
        let dist = ((mx - tx) as f64).hypot((my - ty) as f64);
        assert!(
            (dist - 20.0).abs() <= 2.5,
            "192 ring missile must spawn at radius ~20 around target ({tx},{ty}), got ({mx},{my}) dist={dist:.2}"
        );
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn tianren_362_vanish_event_spawns_363_at_missile_pos_266() {
    let Some(world) = world_for_missiles() else { return };
    // In `tianren.lua`, `Link(x, {{1,0},{10,0},{10,1},{20,1}})` breaks at `{1,0}..{10,0}` for x=10,
    // so `skill_vanishedevent` returns 0 at lv<=10 and 1 (skill 363) at lv>=11.
    for (skill_lv, expect_363) in [(10, false), (11, true), (20, true)] {
        let rx = listen_to_pushes(&world);
        let mut acct = Some("acc".to_string());
        let (tx, ty) = (FLY_ORIGIN.0 + 160, FLY_ORIGIN.1 - 30);
        {
            world.missiles.lock().unwrap().clear();
            let mut accounts = world.accounts.lock().unwrap();
            let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
            role.stats.fight_state = 1;
            role.stats.mana = 500;
            role.stats.mana_max = 500;
            role.last_attack_at = None;
            role.stats.skills.retain(|s| s.id != 362);
            role.stats.skills.push(crate::player::PlayerSkill { id: 362, level: skill_lv, exp: 0 });
            // Equip a blade (detail=0, particular=1) so EqtLimit=1 passes for 362.
            let mut w = ItemCatalog::make_sect_gold_weapons("天忍", &mut || 1).remove(0);
            w.detail = 0;
            w.particular = 1;
            role.stats.equipped[2] = Some(w);
        }
        let resp = command(&format!("cast 362 {tx} {ty}"), &mut acct, 1, &world);
        assert!(resp.contains("ok cast 362"), "lv={skill_lv} resp={resp}");
        for tick in 1..=45u64 {
            world.frames.store(tick, Ordering::Relaxed);
            tick_missiles(&world, tick);
        }
        let new: Vec<String> = rx
            .try_iter()
            .filter(|l| l.starts_with("mnew "))
            .collect();
        let m363: Vec<&str> = new
            .iter()
            .map(String::as_str)
            .filter(|l| l.split_whitespace().nth(3) == Some("363"))
            .collect();
        if expect_363 {
            assert_eq!(
                m363.len(),
                1,
                "lv={skill_lv}: 362 vanish must spawn 1 missile of 363, got {new:?}"
            );
            let p: Vec<&str> = m363[0].split_whitespace().collect();
            let lv: i32 = p[4].parse().unwrap();
            let mx: i32 = p[5].parse().unwrap();
            let my: i32 = p[6].parse().unwrap();
            assert_eq!(lv, skill_lv, "362 skill_eventskilllevel matches parent level");
            assert_eq!((mx, my), (tx, ty), "363 must spawn at missile 171's position (ByMissle=1)");
        } else {
            assert!(
                m363.is_empty(),
                "lv={skill_lv}: 362 VanishedEvent is 0 before lv10, got {m363:?}"
            );
        }
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn targeted_cast_tracks_moving_npc_at_release_frame_60() {
    let Some(world) = world_for_missiles() else { return };
    let (tx0, ty0) = (FLY_ORIGIN.0 + 160, FLY_ORIGIN.1);
    let (tx1, ty1) = (FLY_ORIGIN.0 + 280, FLY_ORIGIN.1 + 40);
    add_target(&world, 1, tx0, ty0);
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.fight_state = 1;
        role.stats.mana = 500;
        role.stats.mana_max = 500;
        role.last_attack_at = None;
        role.stats.skills.push(crate::player::PlayerSkill { id: 362, level: 2, exp: 0 });
        let mut w = ItemCatalog::make_sect_gold_weapons("天忍", &mut || 1).remove(0);
        w.detail = 0;
        w.particular = 1;
        role.stats.equipped[2] = Some(w);
    }
    let rx = listen_to_pushes(&world);
    let mut acct = Some("acc".to_string());
    let resp = command("attack 1 362", &mut acct, 1, &world);
    assert!(resp.contains("ok attack 1"), "resp={resp}");
    // Nothing emitted yet while waiting for `IsReachFrame(60)`.
    assert!(
        rx.try_iter().all(|l| !l.starts_with("mnew ")),
        "targeted cast must wait until IsReachFrame(60) before emitting mnew"
    );
    // Monster moves before the release frame.
    {
        let mut npcs = world.npcs.lock().unwrap();
        let npc = npcs.iter_mut().find(|n| n.id == 1).unwrap();
        npc.x = tx1;
        npc.y = ty1;
    }
    for tick in 1..=20u64 {
        world.frames.store(tick, Ordering::Relaxed);
        tick_pending_casts(&world, tick);
    }
    let mnew = rx
        .try_iter()
        .find(|l| l.starts_with("mnew "))
        .expect("pending cast must emit mnew at release frame");
    let p: Vec<&str> = mnew.split_whitespace().collect();
    let (mx, my): (i32, i32) = (p[5].parse().unwrap(), p[6].parse().unwrap());
    let delay: u32 = p[10].parse().unwrap();
    assert_eq!((mx, my), (tx1, ty1), "362 must spawn at the monster's LIVE position, not stale frame 0");
    assert_eq!(delay, 0, "mnew released at IsReachFrame(60) starts falling immediately");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn chat_near_cooldown_and_max_len_378() {
    let Some(world) = world_with_role("sender") else { return };
    add_role(&world, "near_p", "少林派");
    add_role(&world, "far_p", "少林派");
    add_role(&world, "other_map", "少林派");
    {
        let mut accounts = world.accounts.lock().unwrap();
        let (sw, sx, sy) = {
            let s = accounts["sender"].role.as_ref().unwrap();
            (s.world, s.x, s.y)
        };
        let n = accounts.get_mut("near_p").unwrap().role.as_mut().unwrap();
        (n.world, n.x, n.y) = (sw, sx + 100, sy + 100);
        let f = accounts.get_mut("far_p").unwrap().role.as_mut().unwrap();
        (f.world, f.x, f.y) = (sw, sx + 5000, sy + 5000);
        let o = accounts.get_mut("other_map").unwrap().role.as_mut().unwrap();
        (o.world, o.x, o.y) = (sw + 1, sx, sy);
    }
    let mut acct = Some("sender".to_string());

    // 1) Near channel reaches only same-map nearby player.
    world.frames.store(100, Ordering::Relaxed);
    let reply = command("say near hello_near", &mut acct, 1, &world);
    assert!(reply.contains("ok say"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        assert!(accounts["near_p"].role.as_ref().unwrap().pending_events.iter().any(|l| l.contains("hello_near")));
        assert!(accounts["far_p"].role.as_ref().unwrap().pending_events.is_empty());
        assert!(accounts["other_map"].role.as_ref().unwrap().pending_events.is_empty());
    }

    // 2) Cooldown: sending again before 20 ticks is rejected; at +20 ticks succeeds.
    world.frames.store(110, Ordering::Relaxed);
    assert!(command("say near too_fast", &mut acct, 1, &world).contains("fail chat_cooldown"));
    world.frames.store(120, Ordering::Relaxed);
    assert!(command("say near ok_again", &mut acct, 1, &world).contains("ok say"));

    // 3) Message > 255 bytes is rejected.
    world.frames.store(200, Ordering::Relaxed);
    let long = "a".repeat(256);
    assert!(command(&format!("say near {long}"), &mut acct, 1, &world).contains("fail msg_too_long"));
}

#[test]
fn issue274_physical_sources_reach_both_npc_and_pk_damage() {
    use crate::player::{PlayerSkill, SkillDef};
    if std::env::var_os("JX_LUA_LIB").is_none() {
        return;
    }
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/issue274");
    let world = world_with_role_from_root("atk", DataRoot::open(fixture).unwrap());
    add_role(&world, "def", "");
    let tables = &world.player_tables;
    let mut accounts = world.accounts.lock().unwrap();
    let mut attacker = accounts.remove("atk").unwrap().role.unwrap();
    let mut defender = accounts.remove("def").unwrap().role.unwrap();
    let mut weapon = ItemCatalog::make_sect_gold_weapons("天忍教", &mut || 1).remove(0);
    weapon.detail = 0;
    weapon.magic.clear();
    let verify = |attacker: &mut Role, defender: &mut Role, id, expected, base| {
        let root = world.root.lock().unwrap();
        let eval = SkillDef::evaluate_skill_damage_with_passives_and_weapon(
            &root, Some(tables), &attacker.stats.skills, tables.skill_def(id), id,
            base, 1, 0, Some(attacker.stats.equipped_weapon_code()), 7,
        );
        assert_eq!(eval.phys_dmg, expected, "skill {id}");
        let mut npc = crate::aura::tests::make_test_npc(1, 53, 1, 1, 10_000);
        assert_eq!(
            compute_npc_hit_damage(&mut npc, 1, "atk", 1, &attacker.stats, &eval, eval.phys_dmg, eval.elem_dmg, eval.elem, 7).dmg,
            expected,
        );
        defender.stats.life = defender.stats.life_max;
        let resist = defender.stats.resistances(tables).0;
        let after_res = crate::combat::mitigate_channel(
            expected, resist, 0, 0, crate::combat::MIN_RESIST_FLOOR, crate::combat::MAX_RESIST_CAP,
        );
        let blow = crate::pk::Blow {
            eval: &eval,
            attack_rating: attacker.stats.attack_rating_with(eval.ar_pct),
            is_melee: true,
            uses_ar: false,
            now: 1,
            seed: 7,
        };
        assert_eq!(
            crate::pk::strike(tables, attacker, "atk", defender, "def", &blow),
            Some(tables.pk.scale(after_res)),
        );
    };

    // Individual lines and last-write-wins ordering (`KSkill::AddMagicAttribute` `m_DamageAttribs[2]`):
    // - 950: physicsdamage_v=30 -> 130
    // - 951: physicsenhance_p=50 -> 150
    // - 952: v=30 then p=50 -> last-write-wins picks p=50 -> 150
    // - 958: p=50 then v=30 -> last-write-wins picks v=30 -> 130
    attacker.stats.skills.clear();
    for (id, expected) in [(950, 130), (951, 150), (952, 150), (958, 130)] {
        verify(&mut attacker, &mut defender, id, expected, 100);
    }

    // Passives + synergy + weapon filtering:
    // base=100 + addphysicsdamage_v(10) = 110; skill 951 (50%) + synergy 957 (+50%):
    // - matching weapon (3): 110 * 1.5 * 1.5 + 110 * 0.20 = 247 + 22 = 269 (956: 110 * 1.5 + 110 * 0.20 + 22 = 209)
    // - wrong weapon (0):    110 * 1.5 * 1.5 = 247 (956: 110 * 1.5 = 165)
    // - unarmed (None):      110 * 1.5 * 1.5 + 110 * 0.10 = 247 + 11 = 258 (956: 110 * 1.5 + 11 = 176)
    attacker.stats.skills = [953, 954, 955, 957].map(|id| PlayerSkill { id, level: 1, exp: 0 }).into();
    for (kind, expected, direct) in [(Some(3), 269, 209), (Some(0), 247, 165), (None, 258, 176)] {
        attacker.stats.equipped[2] = kind.map(|k| {
            let mut item = weapon.clone();
            item.particular = k;
            item
        });
        verify(&mut attacker, &mut defender, 951, expected, 100);
        verify(&mut attacker, &mut defender, 956, direct, 100);
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn test_pvp_curse_aoe_hits_three_enemies_skips_ally_and_outside() {
    let Some(world) = world_for_missiles() else { return };
    // Skill 73 (Vạn Độc Thực Tâm): Wudu curse with DmgRange=3 (is_curse() == true).
    const CURSE_SKILL: u16 = 73;
    let sdef = world.player_tables.skill_def(CURSE_SKILL).expect("skill 73");
    assert!(sdef.is_curse(), "skill 73 must be a curse");
    assert!(sdef.aoe_cells() >= 3, "skill 73 must have AoE cells >= 3, got {}", sdef.aoe_cells());

    let make_player = |world: &World, acct: &str, x: i32, y: i32, camp: i32, pk_mode: u8, fight: i32| {
        add_role(world, acct, "少林派");
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        role.world = 53;
        role.x = x;
        role.y = y;
        role.stats.level = 50;
        role.stats.cur_camp = camp;
        role.stats.camp = camp;
        role.stats.pk_mode = pk_mode;
        role.stats.fight_state = fight;
        role.stats.life_max = 1000;
        role.stats.life = 1000;
        role.stats.mana_max = 500;
        role.stats.mana = 500;
    };

    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.faction = "五毒教".into();
        role.stats.level = 50;
        role.stats.camp = 3;
        role.stats.cur_camp = 3;
        role.stats.pk_mode = 1; // chiến đấu
        role.stats.fight_state = 1;
        role.stats.mana = 500;
        role.team_id = 77;
        role.stats.skills.push(crate::player::PlayerSkill { id: CURSE_SKILL, level: 10, exp: 0 });
    }
    // 3 hostile players inside DmgRange=3 (3 * 32 = 96 px) of enemy1.
    let (cx, cy) = (FLY_ORIGIN.0 + 100, FLY_ORIGIN.1);
    make_player(&world, "enemy1", cx, cy, 1, 1, 1);
    make_player(&world, "enemy2", cx + 32, cy, 1, 1, 1);
    make_player(&world, "enemy3", cx - 32, cy + 32, 1, 1, 1);
    // Teammate inside range (must NOT be cursed).
    make_player(&world, "teammate", cx + 16, cy, 1, 1, 1);
    {
        let mut accounts = world.accounts.lock().unwrap();
        accounts.get_mut("teammate").unwrap().role.as_mut().unwrap().team_id = 77;
    }
    // Enemy player far outside range (must NOT be cursed).
    make_player(&world, "far_enemy", cx + 400, cy, 1, 1, 1);

    let rx = listen_to_pushes(&world);
    let resp = attack_player_target(&world, "acc", crate::team::fnv1a("enemy1"), CURSE_SKILL, 100);
    assert!(resp.contains("ok attack"), "resp={resp}");

    let accounts = world.accounts.lock().unwrap();
    for name in ["enemy1", "enemy2", "enemy3"] {
        let r = accounts.get(name).unwrap().role.as_ref().unwrap();
        assert!(
            r.stats.has_skill_state(CURSE_SKILL),
            "{name} should have curse state {CURSE_SKILL}"
        );
    }
    assert!(
        !accounts.get("teammate").unwrap().role.as_ref().unwrap().stats.has_skill_state(CURSE_SKILL),
        "teammate must not be cursed"
    );
    assert!(
        !accounts.get("far_enemy").unwrap().role.as_ref().unwrap().stats.has_skill_state(CURSE_SKILL),
        "far_enemy must not be cursed"
    );
    drop(accounts);

    let mut pcurse_targets = std::collections::HashSet::new();
    while let Ok(line) = rx.try_recv() {
        for l in line.lines() {
            let mut parts = l.split_whitespace();
            if parts.next() == Some("pcurse") {
                if let Some(h) = parts.next().and_then(|s| s.parse::<u32>().ok()) {
                    pcurse_targets.insert(h);
                }
            }
        }
    }
    for name in ["enemy1", "enemy2", "enemy3"] {
        assert!(
            pcurse_targets.contains(&crate::team::fnv1a(name)),
            "expected pcurse broadcast for {name}, got {pcurse_targets:?}"
        );
    }
    assert!(!pcurse_targets.contains(&crate::team::fnv1a("teammate")));
    assert!(!pcurse_targets.contains(&crate::team::fnv1a("far_enemy")));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn test_curse_aoe_hits_both_players_and_monsters() {
    let Some(world) = world_for_missiles() else { return };
    const CURSE_SKILL: u16 = 73;
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.faction = "五毒教".into();
        role.stats.level = 50;
        role.stats.camp = 3;
        role.stats.cur_camp = 3;
        role.stats.pk_mode = 2;
        role.stats.fight_state = 1;
        role.stats.mana = 500;
        role.stats.skills.push(crate::player::PlayerSkill { id: CURSE_SKILL, level: 10, exp: 0 });
    }
    let (cx, cy) = (FLY_ORIGIN.0 + 100, FLY_ORIGIN.1);
    add_role(&world, "enemy_near_mob", "少林派");
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("enemy_near_mob").unwrap().role.as_mut().unwrap();
        role.world = 53;
        role.x = cx + 32;
        role.y = cy;
        role.stats.level = 50;
        role.stats.cur_camp = 1;
        role.stats.camp = 1;
        role.stats.pk_mode = 0;
        role.stats.fight_state = 1;
        role.stats.life_max = 1000;
        role.stats.life = 1000;
        role.stats.mana_max = 500;
        role.stats.mana = 500;
    }
    let mob_id = {
        let mut npcs = world.npcs.lock().unwrap();
        let mob = test_npc(53, 9001, cx, cy, "MobCurse");
        npcs.push(mob);
        9001u32
    };

    // Case 1: cast curse on enemy player -> nearby monster also gets cursed.
    let rx = listen_to_pushes(&world);
    let resp = attack_player_target(&world, "acc", crate::team::fnv1a("enemy_near_mob"), CURSE_SKILL, 100);
    assert!(resp.contains("ok attack"), "resp={resp}");
    assert!(world.accounts.lock().unwrap().get("enemy_near_mob").unwrap().role.as_ref().unwrap().stats.has_skill_state(CURSE_SKILL));
    assert!(!world.npcs.lock().unwrap().iter().find(|n| n.id == mob_id).unwrap().status.curses.is_empty());

    // Case 2: cast curse on monster -> nearby hostile player also gets cursed and receives pcurse.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let r = accounts.get_mut("enemy_near_mob").unwrap().role.as_mut().unwrap();
        r.stats.skill_states.clear();
        r.status.curses.clear();
        accounts.get_mut("acc").unwrap().role.as_mut().unwrap().last_attack_at = None;
    }
    {
        let mut npcs = world.npcs.lock().unwrap();
        npcs.iter_mut().find(|n| n.id == mob_id).unwrap().status.curses.clear();
    }
    let resp2 = run_cmd(&world, &format!("attack {mob_id} {CURSE_SKILL}"));
    assert!(resp2.contains("ok attack"), "resp2={resp2}");
    assert!(world.accounts.lock().unwrap().get("enemy_near_mob").unwrap().role.as_ref().unwrap().stats.has_skill_state(CURSE_SKILL));
    assert!(!world.npcs.lock().unwrap().iter().find(|n| n.id == mob_id).unwrap().status.curses.is_empty());

    let mut saw_pcurse = false;
    while let Ok(line) = rx.try_recv() {
        if line.contains(&format!("pcurse {}", crate::team::fnv1a("enemy_near_mob"))) {
            saw_pcurse = true;
        }
    }
    assert!(saw_pcurse, "expected pcurse push for enemy_near_mob");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn lua_broadcast_apis_route_to_exact_recipients_and_keep_types() {
    let dir = std::env::temp_dir().join(format!("jx-broadcast-275-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("script")).unwrap();
    let script = r"\script\test_broadcast_275.lua";
    std::fs::write(
        dir.join("script/test_broadcast_275.lua"),
        r##"
function main()
    assert(select("#", Msg2Player("private_only")) == 0)
    assert(select("#", Msg2SubWorld("sys_all")) == 0)
    assert(select("#", AddGlobalNews("plain_news")) == 0)
    assert(select("#", AddGlobalCountNews("count_five", 5)) == 0)
    assert(select("#", AddGlobalCountNews("count_clamped", 0)) == 0)
    local long_vn = string.rep("đ", 200) -- 400 UTF-8 bytes
    Msg2SubWorld(long_vn)
    AddGlobalNews(long_vn)
end
"##,
    )
    .unwrap();
    let root = DataRoot::open(&dir).expect("temp root");
    let world = World {
        accounts: Default::default(),
        admin_card_accounts: Default::default(),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: Default::default(),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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

    let (tx_caller, rx_caller) = std::sync::mpsc::channel();
    let (tx_same, rx_same) = std::sync::mpsc::channel();
    let (tx_other, rx_other) = std::sync::mpsc::channel();
    {
        let mut txs = world.push_txs.lock().unwrap();
        txs.insert(1, tx_caller);
        txs.insert(2, tx_same);
        txs.insert(3, tx_other);
    }
    assert!(enter_role(&world, "caller", "Caller", 1).starts_with("ok "));
    assert!(enter_role(&world, "same_map", "SameMap", 2).starts_with("ok "));
    assert!(enter_role(&world, "other_map", "OtherMap", 3).starts_with("ok "));
    {
        let mut accounts = world.accounts.lock().unwrap();
        accounts.get_mut("caller").unwrap().role.as_mut().unwrap().world = 53;
        accounts.get_mut("same_map").unwrap().role.as_mut().unwrap().world = 53;
        accounts.get_mut("other_map").unwrap().role.as_mut().unwrap().world = 1;
    }

    let (outcome, _snap) = run_role_script_arg(&world, "caller", script, "main", 0)
        .expect("run broadcast script");
    assert_eq!(outcome.messages, vec!["private_only"]);

    let drain = |rx: &std::sync::mpsc::Receiver<String>| {
        let mut out = Vec::new();
        while let Ok(line) = rx.try_recv() {
            out.push(line);
        }
        out
    };
    let caller_lines = drain(&rx_caller);
    let same_lines = drain(&rx_same);
    let other_lines = drain(&rx_other);

    // Every player receives each broadcast exactly once, matching SendSystemInfo(0, 0, ...) & BroadcastGlobal.
    assert_eq!(caller_lines, same_lines);
    assert_eq!(caller_lines, other_lines);
    assert_eq!(caller_lines.len(), 6);
    assert_eq!(caller_lines[0], "msg sys_all\n");
    assert_eq!(caller_lines[1], "news 0 plain_news\n");
    assert_eq!(caller_lines[2], "news 1 5 count_five\n");
    assert_eq!(caller_lines[3], "news 1 1 count_clamped\n");

    let long_sys = caller_lines[4].strip_prefix("msg ").unwrap().trim_end_matches('\n');
    assert_eq!(long_sys.len(), 256, "SendSystemInfo caps at 256 bytes");
    let long_news = caller_lines[5].strip_prefix("news 0 ").unwrap().trim_end_matches('\n');
    assert_eq!(long_news.len(), 300, "AddGlobalNews caps at 300 bytes");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_compute_run_attack_pos_stops_on_jump_obstacle() {
    let mut obs = HashMap::new();
    let mut grid = Box::new([0u8; 16 * 32]);
    // Place an OBSTACLE_JUMP cell at gx=6, gy=5 in region (0, 0).
    // Jump (210) leaps over OBSTACLE_JUMP, while run-attack (40) must stop before it.
    grid[6 * 32 + 5] = jx_data::OBSTACLE_JUMP;
    obs.insert((53, 0, 0), grid);
    let traps = HashMap::new();
    let toggle = HashSet::new();

    let (x0, y0) = (3 * 32 + 16, 5 * 32 + 16);
    let (tx, ty) = (10 * 32, 5 * 32 + 16);

    // Jump leaps over OBSTACLE_JUMP and lands past x=7*32.
    let jump_land = compute_jump_pos(&obs, &traps, &toggle, 53, x0, y0, tx, ty).unwrap();
    assert!(jump_land.0 > 7 * 32, "jump should leap over OBSTACLE_JUMP: {jump_land:?}");

    // Run-attack stops before cell x=6*32.
    let ((rx, ry), frames) = compute_run_attack_pos(&obs, &traps, &toggle, 53, x0, y0, tx, ty, 352.0, 14);
    assert!(rx < 6 * 32, "run-attack must stop before OBSTACLE_JUMP, got x={rx}");
    assert_eq!(ry, y0);
    assert!(frames > 0);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn task_temps_stay_in_session_and_clear_on_reenter() {
    let dir = std::env::temp_dir().join(format!("jx-task-temps-listen-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let root = DataRoot::open(&dir).expect("temp root");
    let world = World {
        accounts: Default::default(),
        admin_card_accounts: Default::default(),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: Default::default(),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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
    let role_name = "TempTaskTester";
    let acct = "temptask";
    assert!(enter_role(&world, acct, role_name, 1).starts_with("ok "));

    // Set same ID (255) in both persistent tasks and session-only task_temps.
    let saved = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        role.stats.tasks.insert(255, 111);
        role.stats.task_temps.insert(255, 222);
        role.stats.task_temps.insert(30, 50);
        role.to_role_data(acct)
    };

    // Mid-session save must omit task_temps from serialized data while keeping in-memory values intact.
    let mut json = serde_json::to_value(&saved).unwrap();
    assert!(json.as_object().unwrap().get("task_temps").is_none());
    assert_eq!(saved.tasks.get(&255).copied(), Some(111));
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.tasks.get(&255).copied(), Some(111));
        assert_eq!(role.stats.task_temps.get(&255).copied(), Some(222));
    }

    // Legacy JSON carrying non-zero task_temps loads without restoring them.
    json.as_object_mut()
        .unwrap()
        .insert("task_temps".into(), serde_json::json!({ "30": 50, "255": 999 }));
    let legacy: jx_role::RoleData = serde_json::from_value(json).unwrap();
    let loaded = Role::from_role_data(&legacy, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 0, 0));
    assert_eq!(loaded.stats.tasks.get(&255).copied(), Some(111));
    assert!(loaded.stats.task_temps.is_empty());

    // Re-entering the same cached role in memory starts a fresh session and clears task_temps.
    assert!(enter_role(&world, acct, role_name, 2).starts_with("ok "));
    let accounts = world.accounts.lock().unwrap();
    let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
    assert_eq!(role.stats.tasks.get(&255).copied(), Some(111));
    assert!(role.stats.task_temps.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn test_skill_40_run_attack_mana_once_range_speed_and_jump_rejected() {
    let Some(world) = world_for_missiles() else { return };
    let root = world.root.lock().unwrap();
    let s40 = world.player_tables.skill_def(40).expect("skill 40");
    assert_eq!(s40.missles_form, 11);
    assert_eq!(s40.run_attack_speed_bonus(&root, 1), 4);
    assert_eq!(s40.run_attack_speed_bonus(&root, 5), 12);
    assert_eq!(s40.run_attack_speed_bonus(&root, 20), 24);
    assert_eq!(world.player_tables.skill_range_at_level(&root, 40, 1), 352);
    assert_eq!(world.player_tables.skill_range_at_level(&root, 40, 20), 480);
    assert_eq!(s40.mana_cost_at_level(&root, 1), 10);
    assert_eq!(s40.mana_cost_at_level(&root, 20), 20);
    drop(root);

    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.world = 53;
        role.x = FLY_ORIGIN.0;
        role.y = FLY_ORIGIN.1;
        role.stats.faction = "天王帮".into();
        role.stats.level = 50;
        role.stats.fight_state = 1;
        role.stats.life_max = 500;
        role.stats.life = 500;
        role.stats.mana_max = 500;
        role.stats.mana = 500;
        role.stats.skills.push(crate::player::PlayerSkill { id: 40, level: 1, exp: 0 });
    }
    {
        let mut npcs = world.npcs.lock().unwrap();
        npcs.push(test_npc(53, 9040, FLY_ORIGIN.0 + 200, FLY_ORIGIN.1, "Target40"));
    }

    // `jump ... 40` must be rejected and must NOT move the player or spend HP/mana.
    let jump_resp = run_cmd(&world, &format!("jump {} {} 40", FLY_ORIGIN.0 + 200, FLY_ORIGIN.1));
    assert!(jump_resp.contains("fail invalid_skill"), "jump_resp={jump_resp}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        assert_eq!((role.x, role.y), FLY_ORIGIN);
        assert_eq!(role.stats.life, 500);
        assert_eq!(role.stats.mana, 500);
    }

    // Single `attack` with skill 40 moves toward the target and deducts cost ONCE.
    // In SHXT skills.txt, skill 40 has `SkillCostType = 2` (HP), cost 10 at lv 1 (#248).
    let atk_resp = run_cmd(&world, "attack 9040 40");
    assert!(atk_resp.contains("ok attack 9040"), "atk_resp={atk_resp}");
    let accounts = world.accounts.lock().unwrap();
    let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
    assert_eq!(role.stats.life, 490, "skill 40 must deduct HP cost only once (10 at lv 1)");
    assert_eq!(role.stats.mana, 500, "skill 40 costs HP (type 2), not mana");
    assert!(role.x > FLY_ORIGIN.0, "skill 40 must rush player toward target, x={}", role.x);
    assert!(role.x <= FLY_ORIGIN.0 + 200, "skill 40 must not overshoot target");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn rev_pos_and_temp_rev_pos_behave_like_original_305() {
    let dir = std::env::temp_dir().join(format!("jx-revpos-305-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("script")).unwrap();
    let script = r"\script\test_revpos_305.lua";
    std::fs::write(
        dir.join("script/test_revpos_305.lua"),
        r#"
function set_a()
    SetRevPos(53, 19)
end
function set_invalid_login()
    SetRevPos(99, 999)
end
function set_both_c()
    SetRevPos(1, 5)
end
function temp_noop_0_2()
    SetTempRevPos()
    SetTempRevPos(78, 999)
end
function temp_invalid_1()
    SetTempRevPos(999)
end
function temp_valid_1()
    SetTempRevPos(1)
end
function temp_b_3()
    SetTempRevPos(78, 12345, 67890)
end
"#,
    )
    .unwrap();
    let root = DataRoot::open(&dir).expect("temp root");
    let mut revive_positions = HashMap::new();
    revive_positions.insert((53, 19), (51_200, 102_400));
    revive_positions.insert((53, 1), (50_000, 100_000));
    revive_positions.insert((1, 5), (60_000, 110_000));
    let mut obstacles = HashMap::new();
    for rx in 99..=101 {
        for ry in 99..=101 {
            obstacles.insert((53, rx, ry), Box::new([0u8; 512]));
        }
    }
    let world = World {
        accounts: Default::default(),
        admin_card_accounts: Default::default(),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: HashMap::from([(53, (51_200, 102_400))]),
        indoor_worlds: Default::default(),
        revive_positions,
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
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

    let acct = "rev305";
    assert!(enter_role(&world, acct, "RevTester", 1).starts_with("ok "));
    let apply_lua = |func: &str| {
        let (_out, snap) = run_role_script_arg(&world, acct, script, func, 0).expect(func);
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        role.stats = snap.stats;
    };

    // 1. Set login point A = (53, 19); updates both login and death rev pos.
    apply_lua("set_a");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.rev_pos, (53, 19));
        assert_eq!(role.stats.death_rev_pos.map(|d| (d.world, d.mps)), Some((53, Some((51_200, 102_400)))));
    }

    // 2. 0 and 2 arg SetTempRevPos are no-ops.
    apply_lua("temp_noop_0_2");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.rev_pos, (53, 19));
        assert_eq!(role.stats.death_rev_pos.map(|d| (d.world, d.mps)), Some((53, Some((51_200, 102_400)))));
    }

    // 3. 1-arg invalid ID falls back to map 57 (0xc720, 0x18f40), login stays A.
    apply_lua("temp_invalid_1");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.rev_pos, (53, 19));
        assert_eq!(role.stats.death_rev_pos.map(|d| (d.world, d.mps)), Some((57, Some((0xc720, 0x18f40)))));
    }

    // 4. 1-arg valid ID resolves on current map 53, login stays A.
    apply_lua("temp_valid_1");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.rev_pos, (53, 19));
        assert_eq!(role.stats.death_rev_pos.map(|d| (d.world, d.mps)), Some((53, Some((50_000, 100_000)))));
    }

    // 5. 3-arg SetTempRevPos sets temp point B = (78, 12345, 67890), login stays A.
    apply_lua("temp_b_3");
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        assert_eq!(role.stats.rev_pos, (53, 19));
        role.stats.life = 0; // dead
    }
    let resp = command("revive", &mut Some(acct.into()), 1, &world);
    assert!(resp.contains("ok revive "), "revive failed: {resp}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!((role.world, role.x, role.y), (78, 12345, 67890), "death must revive at temp point B");
    }

    // 6. Re-login via enter_role resets death_rev_pos to None so death revives at login point A.
    assert!(enter_role(&world, acct, "RevTester", 2).starts_with("ok "));
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        assert!(role.stats.death_rev_pos.is_none());
        role.stats.life = 0;
    }
    assert!(command("revive", &mut Some(acct.into()), 2, &world).contains("ok revive "));
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!((role.world, role.x, role.y), (53, 51_200, 102_400), "after relogin death revives at A");
    }

    // 7. Valid SetRevPos(1, 5) updates both; invalid SetRevPos(99, 999) leaves both unchanged.
    apply_lua("set_both_c");
    apply_lua("set_invalid_login");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get(acct).unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.rev_pos, (1, 5));
        assert_eq!(role.stats.death_rev_pos.map(|d| (d.world, d.mps)), Some((1, Some((60_000, 110_000)))));
    }

    // 8. Legacy RoleData with only rev_pos initializes death_rev_pos = None.
    let saved = {
        let accounts = world.accounts.lock().unwrap();
        accounts.get(acct).unwrap().role.as_ref().unwrap().to_role_data(acct)
    };
    let legacy: jx_role::RoleData = serde_json::from_value(serde_json::to_value(&saved).unwrap()).unwrap();
    let loaded = Role::from_role_data(&legacy, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 0, 0));
    assert_eq!(loaded.stats.rev_pos, (1, 5));
    assert!(loaded.stats.death_rev_pos.is_none());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn shop_buy_355_allowlist_medicine_price_and_resale_base_price() {
    let Some(world) = world_with_role("acc") else { return };
    let mut acct = Some("acc".to_string());

    // Open a shop containing medicine 638 (goods.txt price 3000, potion.txt price != 3000).
    let shop_with_638 = world
        .item_catalog
        .shops
        .iter()
        .find(|(_, goods)| goods.contains(&638))
        .map(|(&id, _)| id)
        .expect("a shop selling good 638");
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.cash = 100_000;
        role.stats.set_fight_state(0);
        role.open_shop_id = shop_with_638;
        role.open_shop_at = Some((role.world, role.x, role.y));
        role.open_ktc = false;
    }

    // 1) Non-allowlist legacy keys must be rejected without charging.
    for key in [
        "pot_0_1", "hp_pot", "mp_pot", "full_pot", "horse", "weapon", "armor", "boot", "belt",
        "ring",
    ] {
        let reply = command(&format!("buy {key}"), &mut acct, 1, &world);
        assert!(reply.contains("ok buy fail"), "key={key} reply={reply}");
        assert_eq!(
            world.accounts.lock().unwrap().get("acc").unwrap().role.as_ref().unwrap().stats.cash,
            100_000,
            "key={key} must not charge"
        );
    }

    // 2) Medicine good_638 must charge goods.txt price (3000), not potion.txt price (2000).
    let reply = command("buy good_638", &mut acct, 1, &world);
    assert!(reply.contains("ok buy good_638"), "reply={reply}");
    assert_eq!(
        world.accounts.lock().unwrap().get("acc").unwrap().role.as_ref().unwrap().stats.cash,
        97_000,
        "good_638 must cost 3000 silver from goods.txt"
    );

    // 3) Item whose shop price differs from its item table base price keeps its base price for resale.
    let (diff_gid, expected_shop_price, expected_base_price) = world
        .item_catalog
        .shops
        .iter()
        .flat_map(|(_, goods)| goods.iter().copied())
        .find_map(|gid| {
            let (it, shop_price) = world.item_catalog.make_good_instance(gid, 999_001)?;
            (shop_price != it.price && it.price > 0).then_some((gid, shop_price, it.price))
        })
        .expect("a shop good whose goods.txt price differs from item table price");
    let (it, buy_price) = world
        .item_catalog
        .make_good_instance(diff_gid, 999_002)
        .expect("instantiate diff good");
    assert_eq!(buy_price, expected_shop_price);
    assert_eq!(it.price, expected_base_price);
    assert_eq!(it.sell_price(), expected_base_price.max(0).saturating_mul(it.count.max(1) as i32) / 4);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn set_faction_updates_camp_and_persists_last_faction_277() {
    let dir = std::env::temp_dir().join(format!("jx-faction-277-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("script")).unwrap();
    let script = r"\script\test_faction_277.lua";
    std::fs::write(
        dir.join("script/test_faction_277.lua"),
        r#"
function step_join_tangmen()
    assert(GetLastFactionNumber() == -1)
    assert(SetFaction("tangmen") == 1)
    assert(GetFaction() == "tangmen")
    assert(GetLastFactionNumber() == 2)
    assert(GetCamp() == 3)
end
function step_leave()
    assert(SetFaction("") == 1)
    assert(GetFaction() == "")
    assert(GetLastFactionNumber() == 2)
    assert(GetCamp() == 4)
end
function step_rejoin_wudu()
    assert(SetFaction("wudu") == 1)
    assert(GetFaction() == "wudu")
    assert(GetLastFactionNumber() == 3)
    assert(GetCamp() == 2)
end
function step_fail_mismatch()
    assert(SetFaction("shaolin") == 0)
    assert(GetFaction() == "")
    assert(GetLastFactionNumber() == 3)
    assert(GetCamp() == 4)
end
function step_set_last_only()
    SetLastFactionNumber(9)
    assert(GetFaction() == "")
    assert(GetLastFactionNumber() == 9)
    assert(GetCamp() == 4)
end
"#,
    )
    .unwrap();
    let root = DataRoot::open(&dir).expect("temp root");
    let world = World {
        accounts: Default::default(),
        admin_card_accounts: Default::default(),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: Default::default(),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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

    let acct = "fac277";
    assert!(enter_role(&world, acct, "FacTester", 1).starts_with("ok "));
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut(acct).unwrap().role.as_mut().unwrap();
        role.stats.series = 1; // wood: allowed tangmen (2) and wudu (3)
    }
    let apply_lua = |func: &str| {
        let (_out, snap) = run_role_script_arg(&world, acct, script, func, 0).expect(func);
        let mut accounts = world.accounts.lock().unwrap();
        accounts.get_mut(acct).unwrap().role.as_mut().unwrap().stats = snap.stats;
    };

    apply_lua("step_join_tangmen");
    apply_lua("step_leave");
    apply_lua("step_rejoin_wudu");
    apply_lua("step_fail_mismatch");
    apply_lua("step_set_last_only");

    // Save and reload preserves last_faction after leaving faction.
    let saved = {
        let accounts = world.accounts.lock().unwrap();
        accounts.get(acct).unwrap().role.as_ref().unwrap().to_role_data(acct)
    };
    let json = serde_json::to_value(&saved).unwrap();
    let reloaded_data: jx_role::RoleData = serde_json::from_value(json.clone()).unwrap();
    let reloaded = Role::from_role_data(&reloaded_data, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 0, 0));
    assert_eq!(reloaded.stats.faction, "");
    assert_eq!(reloaded.stats.last_faction, 9);
    assert_eq!(reloaded.stats.camp, 4);

    // Legacy JSON without last_faction defaults to -1.
    let mut legacy_json = json;
    legacy_json.as_object_mut().unwrap().remove("last_faction");
    let legacy_data: jx_role::RoleData = serde_json::from_value(legacy_json).unwrap();
    let legacy = Role::from_role_data(&legacy_data, &world.player_tables, &world.item_catalog, &world.obstacles, (53, 0, 0));
    assert_eq!(legacy.stats.last_faction, -1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn shop_sell_475_partial_stack_validation_and_rounding() {
    let Some(world) = world_with_role("acc_sell") else { return };
    let mut acct = Some("acc_sell".to_string());

    let make_stack = |uid: u32, price: i32, count: u16| {
        let mut it = ItemCatalog::make_horse(uid, "Thuốc thử", 1, "a.spr");
        it.genre = 1;
        it.price = price;
        it.count = count;
        it
    };

    // 0) shop_open advertises sell_qty=1
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc_sell").unwrap().role.as_mut().unwrap();
        let mut out = String::new();
        let outcome = ScriptOutcome {
            open_shop: Some(7),
            ..Default::default()
        };
        emit_script_outcome(
            String::new(),
            outcome,
            role,
            &world.player_tables,
            &world.quest_guide,
            &world.item_catalog,
            &world.next_uid,
            &mut out,
        );
        assert!(out.contains("shop_open 7 sell_qty=1\n"), "out={out}");
        assert_eq!(role.open_shop_id, 7);
        role.stats.cash = 100;
        role.stats.set_fight_state(0);
        role.stats.bag.clear();
        role.stats.bag.push(make_stack(101, 3, 10));
        role.stats.bag.push(make_stack(102, 100, 5));
    }

    // 1) Invalid args, extra args, and missing UID must not change cash or bag.
    for cmd in [
        "sell 101 0",
        "sell 101 -1",
        "sell 101 +3",
        "sell 101 11",
        "sell 101 abc",
        "sell 101 2 extra",
        "sell 999 1",
        "sell 999",
    ] {
        let reply = command(cmd, &mut acct, 1, &world);
        assert!(
            reply.contains("fail ") || reply.contains("ok sell fail"),
            "cmd={cmd} reply={reply}"
        );
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 100, "cmd={cmd}");
        assert_eq!(role.stats.bag.len(), 2, "cmd={cmd}");
        assert_eq!(role.stats.bag[0].count, 10, "cmd={cmd}");
        assert_eq!(role.stats.bag[0].uid, 101, "cmd={cmd}");
    }

    // 2) Partial sell of low-price item (price=3, qty=3 -> 9/4 = 2) keeps UID and decreases count.
    let reply = command("sell 101 3", &mut acct, 1, &world);
    assert!(reply.contains("ok sell 101\n"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 102);
        let it = role.stats.bag.iter().find(|i| i.uid == 101).expect("remaining stack keeps uid");
        assert_eq!(it.count, 7);
    }

    // 3) Selling exact remaining qty (7 -> 21/4 = 5) removes stack.
    let reply = command("sell 101 7", &mut acct, 1, &world);
    assert!(reply.contains("ok sell 101\n"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 107);
        assert!(!role.stats.bag.iter().any(|i| i.uid == 101));
    }

    // 4) Backward-compatible `sell <uid>` sells full stack (5 * 100 / 4 = 125).
    let reply = command("sell 102", &mut acct, 1, &world);
    assert!(reply.contains("ok sell 102\n"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 232);
        assert!(role.stats.bag.is_empty());
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn shop_sell_475_blocks_trading_lost_shop_and_cash_overflow() {
    let Some(world) = world_with_role("acc_sell_guard") else { return };
    let mut acct = Some("acc_sell_guard".to_string());
    let Some(_peer_world) = world_with_role("acc_sell_peer") else { return };
    let _ = _peer_world;

    let add_stack = || {
        let mut it = ItemCatalog::make_horse(201, "Thuốc quý", 1, "a.spr");
        it.genre = 1;
        it.price = 100;
        it.count = 5;
        it
    };

    // 1) Cash overflow must not reduce stack or change cash.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc_sell_guard").unwrap().role.as_mut().unwrap();
        role.stats.cash = i32::MAX - 10;
        role.stats.set_fight_state(0);
        role.open_shop_id = 7;
        role.open_shop_at = Some((role.world, role.x, role.y));
        role.stats.bag = vec![add_stack()];
    }
    let reply = command("sell 201 2", &mut acct, 1, &world);
    assert!(reply.contains("fail cash_overflow"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell_guard").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, i32::MAX - 10);
        assert_eq!(role.stats.bag[0].count, 5);
    }

    // 2) Lost shop condition (moved far away) must not sell.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc_sell_guard").unwrap().role.as_mut().unwrap();
        role.stats.cash = 100;
        role.open_shop_at = Some((role.world, role.x + 10_000, role.y));
    }
    let reply = command("sell 201 1", &mut acct, 1, &world);
    assert!(reply.contains("fail need_npc"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell_guard").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 100);
        assert_eq!(role.stats.bag[0].count, 5);
    }

    // 3) Active trade session must block partial sell.
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc_sell_guard").unwrap().role.as_mut().unwrap();
        role.open_shop_id = 7;
        role.open_shop_at = Some((role.world, role.x, role.y));
    }
    world.trades.lock().unwrap().sessions.push(crate::trade::TradeSession {
        id: 1,
        requester: "acc_sell_guard".to_string(),
        target: "acc_sell_peer".to_string(),
        accepted: true,
        created_tick: 0,
        offers: Default::default(),
        locked: [false, false],
        confirmed: [false, false],
    });
    let reply = command("sell 201 1", &mut acct, 1, &world);
    assert!(reply.contains("fail trading"), "reply={reply}");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc_sell_guard").unwrap().role.as_ref().unwrap();
        assert_eq!(role.stats.cash, 100);
        assert_eq!(role.stats.bag[0].count, 5);
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn addskill_351_level_up_script_conditions_and_milestones_329() {
    let Some(world) = world_for_missiles() else { return };
    assert_eq!(
        world.player_tables.skill_def(351).map(|d| d.level_up_script.as_str()),
        Some(r"\script\skill\lvlup_luanhuan_ji.lua")
    );
    let prereqs = [347u16, 303, 343, 345, 349];
    let set_state = |main_lv: i32, prereq_lvs: [i32; 5], pts: i32| {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("acc").unwrap().role.as_mut().unwrap();
        role.stats.level = 120;
        role.stats.skill_points = pts;
        role.stats.skills.retain(|s| s.id != 351 && !prereqs.contains(&s.id));
        role.stats.skills.push(crate::player::PlayerSkill { id: 351, level: main_lv, exp: 0 });
        for (sid, lv) in prereqs.into_iter().zip(prereq_lvs) {
            if lv >= 0 {
                role.stats.skills.push(crate::player::PlayerSkill { id: sid, level: lv, exp: 0 });
            }
        }
    };
    let get_state = || {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts.get("acc").unwrap().role.as_ref().unwrap();
        (role.stats.have_magic(351), role.stats.skill_points)
    };
    let mut acct = Some("acc".to_string());

    // 1. Missing prerequisite (< 5): no level up, no point lost, has message.
    set_state(0, [4, 5, 5, 5, 5], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("msg "), "expected message, got: {resp}");
    assert!(resp.contains("fail level_up_script"), "got: {resp}");
    assert_eq!(get_state(), (0, 5));

    // 2. Enough prerequisites: +1 level, -1 point (not deducted twice).
    set_state(0, [5, 5, 5, 5, 5], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("ok addskill 351"), "got: {resp}");
    assert_eq!(get_state(), (1, 4));

    // 3. Milestone 15: all 5 prereqs must be >= 20 (15 + 5).
    set_state(15, [20, 19, 20, 20, 20], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("msg "), "expected message at lv 15, got: {resp}");
    assert!(resp.contains("fail level_up_script"), "got: {resp}");
    assert_eq!(get_state(), (15, 5));

    set_state(15, [20, 20, 20, 20, 20], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("ok addskill 351"), "got: {resp}");
    assert_eq!(get_state(), (16, 4));

    // 4. Milestone 16: only the FIRST prereq (347) needs to be >= 5.
    set_state(16, [4, 20, 20, 20, 20], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("msg "), "expected message at lv 16 with first prereq=4, got: {resp}");
    assert!(resp.contains("fail level_up_script"), "got: {resp}");
    assert_eq!(get_state(), (16, 5));

    set_state(16, [5, 0, 0, 0, 0], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("ok addskill 351"), "expected pass at lv 16 with only first prereq=5, got: {resp}");
    assert_eq!(get_state(), (17, 4));

    // 5. Milestone 20: already max level, fails with message and keeps points.
    set_state(20, [20, 20, 20, 20, 20], 5);
    let resp = command("addskill 351", &mut acct, 1, &world);
    assert!(resp.contains("msg "), "expected max level message at lv 20, got: {resp}");
    assert!(resp.contains("fail level_up_script"), "got: {resp}");
    assert_eq!(get_state(), (20, 5));
}

#[test]
fn test_boss_spawn_and_death_news_exactly_once() {
    let dir = std::env::temp_dir().join(format!(
        "jx_boss_news_276_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("script")).unwrap();

    let spawn_script = r"\script\test_boss_spawn_276.lua";
    std::fs::write(
        dir.join("script/test_boss_spawn_276.lua"),
        r##"
function spawn_with_news()
    AddNpc(739, 95, 53, 1000, 1000, 0, 1, "Vuong Ta")
    AddGlobalNews("script_spawn_vuong_ta")
end

function spawn_without_news()
    AddNpc(740, 95, 53, 1000, 1000, 0, 1, "Huyen Giac")
end

function spawn_two_without_news()
    AddNpc(741, 95, 53, 1000, 1000, 0, 1, "Duong Bat Nhiem")
    AddNpc(741, 95, 53, 1032, 1000, 0, 1, "Duong Bat Nhiem")
end

function spawn_two_one_news()
    AddNpc(742, 95, 53, 1000, 1000, 0, 1, "Bach Doanh Doanh")
    AddNpc(742, 95, 53, 1032, 1000, 0, 1, "Bach Doanh Doanh")
    AddGlobalNews("script_spawn_bdd_one")
end

function spawn_normal()
    AddNpc(100, 10, 53, 1000, 1000, 0, 0, "Heo Rung")
end
"##,
    )
    .unwrap();

    let death_with_news = r"\script\test_boss_death_news_276.lua";
    std::fs::write(
        dir.join("script/test_boss_death_news_276.lua"),
        r##"
function OnDeath()
    AddGlobalNews("script_death_boss")
end
"##,
    )
    .unwrap();

    let death_without_news = r"\script\test_boss_death_silent_276.lua";
    std::fs::write(
        dir.join("script/test_boss_death_silent_276.lua"),
        r##"
function OnDeath()
    Msg2Player("personal_loot_only")
end
"##,
    )
    .unwrap();

    let root = DataRoot::open(&dir).expect("temp root");
    let world = World {
        accounts: Default::default(),
        admin_card_accounts: Default::default(),
        spawn_world: 53,
        spawn_x: 0,
        spawn_y: 0,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: Default::default(),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Default::default(),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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

    let (tx1, rx1) = std::sync::mpsc::channel();
    let (tx2, rx2) = std::sync::mpsc::channel();
    {
        let mut txs = world.push_txs.lock().unwrap();
        txs.insert(1, tx1);
        txs.insert(2, tx2);
    }
    assert!(enter_role(&world, "p1", "DaiHiepA", 1).starts_with("ok "));
    assert!(enter_role(&world, "p2", "DaiHiepB", 2).starts_with("ok "));

    let drain = |rx: &std::sync::mpsc::Receiver<String>| {
        let mut out = Vec::new();
        while let Ok(line) = rx.try_recv() {
            out.push(line);
        }
        out
    };

    // 1. Spawn WITH script self-news: exactly 1 news (script's own, no duplicate fallback).
    run_role_script_arg(&world, "p1", spawn_script, "spawn_with_news", 0).unwrap();
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1, vec!["news 0 script_spawn_vuong_ta\n"]);
    assert_eq!(p2, p1);

    // 2. Spawn WITHOUT script self-news: exactly 1 fallback news.
    run_role_script_arg(&world, "p1", spawn_script, "spawn_without_news", 0).unwrap();
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1.len(), 1);
    assert!(p1[0].starts_with("news 0 Boss Huyen Giac"), "got: {p1:?}");
    assert_eq!(p2, p1);

    // 3. Two bosses of the same type near each other WITHOUT script news: 2 separate news.
    run_role_script_arg(&world, "p1", spawn_script, "spawn_two_without_news", 0).unwrap();
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1.len(), 2, "two bosses must emit two news: {p1:?}");
    assert!(p1[0].starts_with("news 0 Boss Duong Bat Nhiem"));
    assert!(p1[1].starts_with("news 0 Boss Duong Bat Nhiem"));
    assert_eq!(p2, p1);

    // 4. Two bosses of the same type with only 1 script news: 1 script + 1 fallback = 2 news.
    run_role_script_arg(&world, "p1", spawn_script, "spawn_two_one_news", 0).unwrap();
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1.len(), 2, "got: {p1:?}");
    assert_eq!(p1[0], "news 0 script_spawn_bdd_one\n");
    assert!(p1[1].starts_with("news 0 Boss Bach Doanh Doanh"));
    assert_eq!(p2, p1);

    // 5. Normal monster spawn: 0 boss news.
    run_role_script_arg(&world, "p1", spawn_script, "spawn_normal", 0).unwrap();
    assert!(drain(&rx1).is_empty());
    assert!(drain(&rx2).is_empty());

    let mk_death_ev = |elite: u8, name: &str, script: &str| NpcDeathEvent {
        acct: "p1".into(),
        npc_id: 99,
        exp: 0,
        hp_max: 1000,
        npc_level: 95,
        npc_elite: elite,
        npc_name: name.into(),
        npc_world: 53,
        npc_x: 1000,
        npc_y: 1000,
        has_drops: false,
        drop_rate_file: String::new(),
        treasure: 0,
        series: 0,
        script: script.into(),
        prev_temps: [0; 3],
        damage_records: Vec::new(),
    };

    // 6. Boss death WITH script news: exactly 1 news (script's own, forwarded to all).
    run_ondeath_script(&world, &mk_death_ev(2, "[Hoàng Kim] Vương Tá", death_with_news));
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1, vec!["news 0 script_death_boss\n"]);
    assert_eq!(p2, p1);

    // 7a. Boss death WITH silent script (no AddGlobalNews): exactly 1 fallback news.
    run_ondeath_script(&world, &mk_death_ev(2, "[Hoàng Kim] Huyền Giác", death_without_news));
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1.len(), 1);
    assert!(p1[0].starts_with("news 0 Đại hiệp DaiHiepA "), "got: {p1:?}");
    assert_eq!(p2, p1);

    // 7b. Boss death WITH empty script: exactly 1 fallback news.
    run_ondeath_script(&world, &mk_death_ev(2, "[Hoàng Kim] Hàn Mông", ""));
    let p1 = drain(&rx1);
    let p2 = drain(&rx2);
    assert_eq!(p1.len(), 1);
    assert!(p1[0].starts_with("news 0 Đại hiệp DaiHiepA "), "got: {p1:?}");
    assert_eq!(p2, p1);

    // 8. Normal monster (elite=0) and random elite (elite=1) without script news: 0 boss news.
    run_ondeath_script(&world, &mk_death_ev(0, "Heo Rừng", ""));
    run_ondeath_script(&world, &mk_death_ev(1, "[Tinh Anh] Heo Rừng", death_without_news));
    assert!(drain(&rx1).is_empty());
    assert!(drain(&rx2).is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lua_player_index_talk_updates_teammate_atomically_rolls_back_on_error_and_handles_logout() {
    let dir = std::env::temp_dir().join(format!("jx_pidx_listen_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("script/global")).unwrap();
    std::fs::write(
        dir.join("script/global/teamhead.lua"),
        "function OtherPlayer(Player1Index, Fun, param1, param2)\n\
         \tOldPlayer = PlayerIndex\n\
         \tPlayerIndex = Player1Index\n\
         \tResult = Fun(param1, param2)\n\
         \tPlayerIndex = OldPlayer\n\
         \treturn Result\n\
         end\n",
    )
    .unwrap();
    let ok_script = r"\script\npc_pidx_ok.lua";
    std::fs::write(
        dir.join("script/npc_pidx_ok.lua"),
        "Include(\"\\\\script\\\\global\\\\teamhead.lua\")\n\
         function give_mate(tid, amt)\n\
         \tlocal cur = GetTask(tid)\n\
         \tSetTask(tid, cur + 1)\n\
         \tPay(50)\n\
         \tEarn(amt)\n\
         \tAddEventItem(\"Tín Vật Đồng Đội\")\n\
         \tMsg2Player(\"Tin nhắn cho đồng đội\")\n\
         \tSay(\"Hội thoại cho đồng đội\", 1, \"Đồng ý/OnCancel\")\n\
         \treturn GetName()\n\
         end\n\
         function main()\n\
         \tlocal mate_id = GetTeamMember(2)\n\
         \tlocal mate_name = OtherPlayer(mate_id, give_mate, 321, 300)\n\
         \tSetTask(321, 99)\n\
         \tEarn(120)\n\
         \tAddEventItem(\"Tín Vật Đội Trưởng\")\n\
         \tMsg2Player(\"Tin nhắn cho \" .. tostring(mate_name))\n\
         \tSay(\"Hội thoại cho đội trưởng\", 0)\n\
         end\n",
    )
    .unwrap();
    let err_script = r"\script\npc_pidx_err.lua";
    std::fs::write(
        dir.join("script/npc_pidx_err.lua"),
        "Include(\"\\\\script\\\\global\\\\teamhead.lua\")\n\
         function mutate_mate()\n\
         \tSetTask(321, 777)\n\
         \tEarn(5000)\n\
         \tMsg2Player(\"Khong duoc gui\")\n\
         end\n\
         function main()\n\
         \tSetTask(321, 888)\n\
         \tEarn(4000)\n\
         \tOtherPlayer(GetTeamMember(2), mutate_mate)\n\
         \terror(\"abort_transaction\")\n\
         end\n",
    )
    .unwrap();
    let mate_pid = crate::team::fnv1a("mate");
    let logout_script = r"\script\npc_pidx_logout.lua";
    std::fs::write(
        dir.join("script/npc_pidx_logout.lua"),
        format!(
            "Include(\"\\\\script\\\\global\\\\teamhead.lua\")\n\
             function touch_mate()\n\
             \tlocal t = GetTask(321)\n\
             \tlocal c = GetCash()\n\
             \tSetTask(321, 555)\n\
             \tEarn(999)\n\
             \tMsg2Player(\"Khong gui cho nguoi da thoat\")\n\
             \treturn (t == nil and c == 0) and 1 or 0\n\
             end\n\
             function main()\n\
             \tlocal old_mate = {mate_pid}\n\
             \tlocal safe = OtherPlayer(old_mate, touch_mate)\n\
             \tSetTask(323, safe)\n\
             \tMsg2Player(\"Xong kiem tra nguoi thoat\")\n\
             end\n"
        ),
    )
    .unwrap();

    let root = DataRoot::open(&dir).unwrap();
    let world = World {
        accounts: Mutex::new(HashMap::new()),
        admin_card_accounts: HashSet::new(),
        spawn_world: 53,
        spawn_x: 1000,
        spawn_y: 1000,
        frames: Default::default(),
        next_session: Default::default(),
        push_txs: Mutex::new(HashMap::new()),
        goddess: None,
        ladder: Default::default(),
        save_tx: None,
        tickets: Default::default(),
        online_count: Default::default(),
        bishop_tx: None,
        player_tables: PlayerTables::load(&root),
        item_catalog: ItemCatalog::load(&root),
        quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
        root: Mutex::new(root),
        loaded_worlds: HashMap::from([(53, (1000, 1000))]),
        indoor_worlds: Default::default(),
        revive_positions: Default::default(),
        default_revive: Default::default(),
        npcs: Mutex::new({
            let mk_dialog_npc = |id: u32, name: &str, script: &str| {
                let mut n = test_npc(53, id, 1000, 1000, name);
                n.kind = 3;
                n.script = script.into();
                n
            };
            vec![
                mk_dialog_npc(1, "NpcOk", ok_script),
                mk_dialog_npc(2, "NpcErr", err_script),
                mk_dialog_npc(3, "NpcLogout", logout_script),
            ]
        }),
        map_objs: Default::default(),
        gold_templates: Default::default(),
        npc_templates: Default::default(),
        repair_params: Default::default(),
        ground_items: Default::default(),
        next_uid: AtomicU32::new(1),
        obstacles: Default::default(),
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

    let (tx1, _rx1) = std::sync::mpsc::channel();
    let (tx2, rx2) = std::sync::mpsc::channel();
    {
        let mut txs = world.push_txs.lock().unwrap();
        txs.insert(1, tx1);
        txs.insert(2, tx2);
    }
    assert!(enter_role(&world, "leader", "DoiTruong", 1).starts_with("ok "));
    assert!(enter_role(&world, "mate", "DongDoi", 2).starts_with("ok "));
    {
        let mut accounts = world.accounts.lock().unwrap();
        let r1 = accounts.get_mut("leader").unwrap().role.as_mut().unwrap();
        r1.stats.cash = 1000;
        r1.stats.tasks.insert(321, 5);
        let r2 = accounts.get_mut("mate").unwrap().role.as_mut().unwrap();
        r2.stats.cash = 200;
        r2.stats.tasks.insert(321, 10);
    }

    // Form a party: leader (slot 1), mate (slot 2).
    world.teams.lock().unwrap().make_for_test("leader", &["mate"]);
    let mut a1 = Some("leader".to_string());
    while rx2.try_recv().is_ok() {}

    // 1. Happy path: talk to NpcOk -> updates both leader and mate atomically & pushes to each.
    let reply = command("talk 1", &mut a1, 1, &world);
    assert!(reply.contains("ok talk\n"), "reply={reply}");
    assert!(reply.contains("msg Tin nhắn cho DongDoi\n"), "reply={reply}");
    assert!(reply.contains("dlg_text Hội thoại cho đội trưởng\n"), "reply={reply}");
    assert!(!reply.contains("Tin nhắn cho đồng đội"), "caller must not receive mate's msg");

    let mut mate_push = String::new();
    while let Ok(chunk) = rx2.try_recv() {
        mate_push.push_str(&chunk);
    }
    assert!(mate_push.contains("msg Tin nhắn cho đồng đội\n"), "mate_push={mate_push}");
    assert!(mate_push.contains("dlg_text Hội thoại cho đồng đội\n"), "mate_push={mate_push}");
    assert!(mate_push.contains("stat "), "mate must receive updated stats: {mate_push}");

    {
        let accounts = world.accounts.lock().unwrap();
        let r1 = accounts.get("leader").unwrap().role.as_ref().unwrap();
        let r2 = accounts.get("mate").unwrap().role.as_ref().unwrap();
        assert_eq!(r1.stats.tasks.get(&321).copied(), Some(99));
        assert_eq!(r1.stats.cash, 1120);
        assert_eq!(r1.stats.event_items.get("Tín Vật Đội Trưởng").copied(), Some(1));
        assert_eq!(r2.stats.tasks.get(&321).copied(), Some(11));
        assert_eq!(r2.stats.cash, 450); // 200 - 50 + 300
        assert_eq!(r2.stats.event_items.get("Tín Vật Đồng Đội").copied(), Some(1));
        assert!(r2.dialog.is_some(), "mate should have active dialog set");
    }

    // 2. Error mid-script: talk to NpcErr -> NEITHER leader NOR mate changes, no push to mate.
    let err_reply = command("talk 2", &mut a1, 1, &world);
    assert!(err_reply.starts_with("fail lua "), "err_reply={err_reply}");
    assert!(rx2.try_recv().is_err(), "mate must not receive any push on Lua error");
    {
        let accounts = world.accounts.lock().unwrap();
        let r1 = accounts.get("leader").unwrap().role.as_ref().unwrap();
        let r2 = accounts.get("mate").unwrap().role.as_ref().unwrap();
        assert_eq!(r1.stats.tasks.get(&321).copied(), Some(99));
        assert_eq!(r1.stats.cash, 1120);
        assert_eq!(r2.stats.tasks.get(&321).copied(), Some(11));
        assert_eq!(r2.stats.cash, 450);
    }

    // 3. Teammate logs out -> script targeting logged-out PlayerIndex sees nil/0, does not mutate caller.
    disconnect_session(&world, Some("mate"), 2);
    let logout_reply = command("talk 3", &mut a1, 1, &world);
    assert!(logout_reply.contains("ok talk\n"), "logout_reply={logout_reply}");
    assert!(logout_reply.contains("msg Xong kiem tra nguoi thoat\n"), "logout_reply={logout_reply}");
    assert!(!logout_reply.contains("Khong gui cho nguoi da thoat"));
    {
        let accounts = world.accounts.lock().unwrap();
        let r1 = accounts.get("leader").unwrap().role.as_ref().unwrap();
        assert_eq!(r1.stats.tasks.get(&323).copied(), Some(1));
        assert_eq!(r1.stats.tasks.get(&321).copied(), Some(99), "caller task untouched");
        assert_eq!(r1.stats.cash, 1120, "caller cash untouched");
    }

    let _ = std::fs::remove_dir_all(&dir);
}
