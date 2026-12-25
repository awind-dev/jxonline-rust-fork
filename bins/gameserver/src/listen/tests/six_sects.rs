use super::*;

#[test]
fn six_sects_admin_hides_blocks_120_and_preserves_saved_skills() {
    let path = std::env::temp_dir().join(format!("jx-321-admin-{}", std::process::id()));
    std::fs::create_dir_all(path.join("settings")).unwrap();
    let sects = [
        (["少林派", "shaolin", "thieulam"], 709),
        (["天王帮", "tianwang", "thienvuong"], 708),
        (["唐门", "tangmen", "duongmon"], 710),
        (["五毒教", "wudu", "ngudoc"], 711),
        (["丐帮", "gaibang", "caibang"], 714),
        (["昆仑派", "kunlun", "conlon"], 717),
    ];
    let mut table = String::from("SkillId\tMaxLevel\n");
    for (aliases, later) in sects {
        for &id in crate::player::sect_skill_list(aliases[1]).iter().chain([later].iter()) {
            table.push_str(&format!("{id}\t20\n"));
        }
    }
    for id in [336, 337, 713] { table.push_str(&format!("{id}\t20\n")); }
    std::fs::write(path.join("settings/skills.txt"), table).unwrap();
    let mut world = world_with_role_from_root("issue321", DataRoot::open(&path).unwrap());
    world.admin_card_accounts.insert("issue321".into());
    let card = {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("issue321").unwrap().role.as_mut().unwrap();
        assert!(crate::admin_card::issue(role, &world, "issue321"));
        role.stats.bag.iter().find(|i| crate::admin_card::is_card(i)).unwrap().uid
    };
    let run = |line: &str| command(line, &mut Some("issue321".into()), 1, &world);
    let open = format!("useitem {card}");
    let set = |faction: &str, saved: Option<u16>| {
        let mut accounts = world.accounts.lock().unwrap();
        let role = accounts.get_mut("issue321").unwrap().role.as_mut().unwrap();
        role.stats.faction = faction.into();
        role.stats.skills.clear();
        if let Some(id) = saved { role.stats.learn_magic(id, 3); }
    };
    for (aliases, later) in sects {
        for faction in aliases {
            assert!(!crate::player::sect_skill_list(faction).contains(&later));
            set(faction, None);
            assert!(!run(&open).contains("120"));
            let menu = run("choose 0");
            assert!(menu.contains("Kỹ năng 90 — cấp 1"));
            assert!(menu.contains("Kỹ năng 90 — cấp tối đa"));
            assert!(!menu.contains("120"));
            run("choose 0");
            run(&open); run("choose 0"); run("choose 1");
            let menu = run(&open);
            let index = menu.lines().find(|l| l.ends_with(" Mở khóa toàn bộ kỹ năng"))
                .unwrap().split_whitespace().nth(1).unwrap();
            assert!(run(&format!("choose {index}")).contains("Đã mở khóa"));
            {
                let accounts = world.accounts.lock().unwrap();
                let stats = &accounts["issue321"].role.as_ref().unwrap().stats;
                assert_eq!(stats.have_magic(later), -1);
                for &id in crate::player::sect_skill_list(faction).iter().filter(|&&id| id != 210) {
                    assert!(stats.have_magic(id) >= 1, "{faction}: thiếu {id}");
                }
            }
            // Phát lại menu 120 cũ sau khi đổi phái phải bị chặn ở server.
            for choice in [2, 3] {
                set("cuiyan", None);
                run(&open); run("choose 0");
                set(faction, None);
                assert!(run(&format!("choose {choice}")).contains("chỉ mở kỹ năng đến cấp 90"));
            }
            // Nhân vật có skill 120 từ trước giữ nguyên cả khi ghi/đọc save.
            set(faction, Some(later));
            run(&open); run("choose 0"); run("choose 1");
            let accounts = world.accounts.lock().unwrap();
            let role = accounts["issue321"].role.as_ref().unwrap();
            let restored = Role::from_role_data(&role.to_role_data("issue321"), &world.player_tables,
                &world.item_catalog, &HashMap::new(), (53, 1, 1));
            assert_eq!(role.stats.have_magic(later), 3);
            assert_eq!(restored.stats.have_magic(later), 3);
        }
    }
    drop(world);
    std::fs::remove_dir_all(path).unwrap();
}
