use super::*;

#[test]
fn emei_admin_card_stops_at_shxt_and_keeps_other_schools_vuwa() {
    let path = std::env::temp_dir().join(format!("jx-vuwa-admin-{}", std::process::id()));
    std::fs::create_dir_all(path.join("settings")).unwrap();
    let other_schools = [
        ("shaolin", Some(709)), ("tianwang", Some(708)), ("tangmen", Some(710)), ("wudu", Some(711)),
        ("cuiyan", Some(713)), ("gaibang", Some(714)), ("tianren", None), ("wudang", Some(716)), ("kunlun", Some(717)),
    ];
    let mut table = String::from("SkillId\tMaxLevel\n");
    for faction in other_schools.iter().map(|&(faction, _)| faction).chain(["emei"]) {
        for id in crate::player::sect_skill_list(faction) {
            table.push_str(&format!("{id}\t20\n"));
        }
    }
    // `admin_card.rs` still exposes 120 for cuiyan/wudang while `sect_skill_list` dropped them.
    for id in [713u16, 716] {
        table.push_str(&format!("{id}\t20\n"));
    }
    for id in [712, 1061, 1062, 1114, 715] {
        table.push_str(&format!("{id}\t20\n"));
    }
    std::fs::write(path.join("settings/skills.txt"), table).unwrap();
    let mut world = world_with_role_from_root("vuwa", DataRoot::open(&path).unwrap());
    world.admin_card_accounts.insert("vuwa".into());
    let card_uid = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("vuwa").unwrap().role.as_mut().unwrap();
        assert!(crate::admin_card::issue(role, &world, "vuwa"));
        role.stats.bag.iter().find(|item| crate::admin_card::is_card(item)).unwrap().uid
    };
    let set_faction = |faction: &str| {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("vuwa").unwrap().role.as_mut().unwrap();
        role.stats.faction = faction.into();
        role.stats.skills.clear();
    };
    let run = |line: &str| command(line, &mut Some("vuwa".into()), 1, &world);
    let use_card = format!("useitem {card_uid}");
    let unlock = || {
        let menu = run(&use_card);
        let option = menu.lines().find(|line| line.ends_with(" Mở khóa toàn bộ kỹ năng"))
            .expect("mục mở khóa kỹ năng");
        let index = option.split_whitespace().nth(1).unwrap();
        run(&format!("choose {index}"))
    };
    for faction in ["峨嵋派", "emei", "ngami"] {
        set_faction(faction);
        assert!(!run(&use_card).contains("120"));
        let menu = run("choose 0");
        assert!(menu.contains("Kỹ năng 90 — cấp 1"));
        assert!(menu.contains("Kỹ năng 90 — cấp tối đa"));
        assert!(!menu.contains("120"));
        assert!(run("choose 0").contains("skill 328 1"));
        run(&use_card);
        run("choose 0");
        assert!(run("choose 1").contains("skill 332 20"));
        run(&use_card);
        assert!(unlock().contains("Đã mở khóa"));
        let accounts = world.accounts.lock().unwrap();
        let stats = &accounts["vuwa"].role.as_ref().unwrap().stats;
        for id in [712, 1061, 1062, 1114] {
            assert_eq!(stats.have_magic(id), -1, "{faction}: {id}");
        }
        for &id in crate::player::sect_skill_list(faction).iter().filter(|&&id| id != 210) {
            assert!(stats.have_magic(id) >= 1, "{faction}: {id}");
        }
        assert_eq!(stats.skills.len(), crate::player::sect_skill_list(faction).len() - 1);
    }
    for (faction, skill_120) in other_schools {
        set_faction(faction);
        let main_menu = run(&use_card);
        let skill_menu = run("choose 0");
        if let Some(skill_120) = skill_120 {
            assert!(main_menu.contains("Kỹ năng 90 và 120"));
            assert!(skill_menu.contains("Kỹ năng 120 — cấp tối đa"));
            assert!(run("choose 3").contains(&format!("skill {skill_120} 20")), "{faction}");
        } else {
            // u33b on main already blocks 120 for Tian Ren; preserve that behavior.
            assert!(!main_menu.contains("120"));
            assert!(!skill_menu.contains("120"));
        }
        run(&use_card);
        unlock();
        let accounts = world.accounts.lock().unwrap();
        let stats = &accounts["vuwa"].role.as_ref().unwrap().stats;
        for &id in crate::player::sect_skill_list(faction).iter().filter(|&&id| id != 210) {
            assert!(stats.have_magic(id) >= 1, "{faction}: {id}");
        }
        let extra = usize::from(
            skill_120.is_some_and(|id| !crate::player::sect_skill_list(faction).contains(&id)),
        );
        assert_eq!(stats.skills.len(), crate::player::sect_skill_list(faction).len() - 1 + extra);
        if faction == "tianren" { assert_eq!(stats.have_magic(715), -1); }
    }
    // A dialog built before the faction changes cannot bypass the missing 120 entry.
    for choice in [2, 3] {
        set_faction("tangmen");
        run(&use_card);
        run("choose 0");
        set_faction("emei");
        assert!(run(&format!("choose {choice}")).contains("chỉ mở kỹ năng đến cấp 90"));
    }
    // Previously saved later-era skills keep their exact levels and still round-trip.
    set_faction("emei");
    {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("vuwa").unwrap().role.as_mut().unwrap();
        for id in [712, 1061, 1062, 1114] { role.stats.learn_magic(id, 3); }
    }
    run(&use_card);
    unlock();
    run(&use_card);
    run("choose 0");
    run("choose 1");
    {
        let accounts = world.accounts.lock().unwrap();
        let role = accounts["vuwa"].role.as_ref().unwrap();
        let saved = role.to_role_data("vuwa");
        let restored = Role::from_role_data(
            &saved, &world.player_tables, &world.item_catalog, &HashMap::new(), (53, 1, 1),
        );
        for id in [712, 1061, 1062, 1114] {
            assert_eq!(role.stats.have_magic(id), 3);
            assert_eq!(restored.stats.have_magic(id), 3);
        }
    }
    drop(world);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn vip_skillbook_preserves_saved_emei_skills_vuwa() {
    let path = std::env::temp_dir().join(format!("jx-vuwa-vip-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    let tables = PlayerTables::load(&DataRoot::open(&path).unwrap());
    let mut stats = CharacterStats::new_wood(&tables);
    let saved = [
        PlayerSkill { id: 712, level: 3, exp: 17 },
        PlayerSkill { id: 1061, level: 5, exp: 29 },
        PlayerSkill { id: 1062, level: 0, exp: 0 },
        PlayerSkill { id: 1114, level: 7, exp: 43 },
    ];
    let snapshot = |stats: &CharacterStats| {
        stats.skills.iter().map(|skill| (skill.id, skill.level, skill.exp)).collect::<Vec<_>>()
    };
    for faction in ["峨嵋派", "emei", "ngami"] {
        stats.skills = saved.to_vec();
        stats.skills.push(PlayerSkill { id: 53, level: 1, exp: 19 });
        assert!(!has_vip_skillbook(&stats, faction));
        rebuild_vip_skillbook(&mut stats, faction);
        for skill in &saved {
            let kept = stats.skills.iter().find(|entry| entry.id == skill.id).expect("saved skill lost");
            assert_eq!((kept.level, kept.exp), (skill.level, skill.exp));
        }
        assert_eq!(stats.skills.iter().find(|skill| skill.id == 53).unwrap().exp, 19);
        assert!(has_vip_skillbook(&stats, faction), "saved skills must not trigger another reset");
        let once = snapshot(&stats);
        rebuild_vip_skillbook(&mut stats, faction);
        assert_eq!(snapshot(&stats), once);
        stats.learn_magic(9999, 7);
        assert!(!has_vip_skillbook(&stats, faction), "unrecognized skills still need repair");
        rebuild_vip_skillbook(&mut stats, faction);
        assert_eq!(stats.have_magic(9999), -1);
        assert_eq!(snapshot(&stats), once);
    }
    stats.skills.clear();
    rebuild_vip_skillbook(&mut stats, "emei");
    for skill in &saved { assert_eq!(stats.have_magic(skill.id), -1); }
    for faction in ["shaolin", "tianwang", "tangmen", "wudu", "cuiyan", "gaibang", "tianren", "wudang", "kunlun"] {
        stats.skills = saved.to_vec();
        rebuild_vip_skillbook(&mut stats, faction);
        for skill in &saved { assert_eq!(stats.have_magic(skill.id), -1, "{faction}"); }
        assert!(has_vip_skillbook(&stats, faction), "{faction}");
    }
    std::fs::remove_dir_all(path).unwrap();
}
