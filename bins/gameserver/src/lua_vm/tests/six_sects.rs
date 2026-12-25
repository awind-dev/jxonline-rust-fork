use super::*;

const SECTS: [(&str, &str, &[i32], &[i32], i32); 6] = [
    ("shaolin", "add_sl", &[318, 319, 321], &[709, 1055, 1056, 1057], 0),
    ("tianwang", "add_tw", &[322, 323, 325], &[708, 1058, 1059, 1060], 0),
    ("tangmen", "add_tm", &[302, 339, 342, 351], &[710, 1069, 1070, 1071, 1110], 351),
    ("wudu", "add_wu", &[353, 355, 390], &[711, 1066, 1067], 390),
    ("gaibang", "add_gb", &[357, 359], &[714, 1073, 1074], 0),
    ("kunlun", "add_kl", &[372, 375, 394], &[717, 1080, 1081], 394),
];

fn assert_grants(root: &DataRoot, tables: &PlayerTables, script: &str, index: usize) {
    let (faction, grant, keep, remove, restored) = SECTS[index];
    let source = root.read_text(script).expect("phải có skills_table.lua để kiểm tra");
    let support = source.lines().any(|l| l.trim_start().starts_with("function HoTroSkill("));
    for function in [grant, "HoTroSkill"] {
        if function == "HoTroSkill" && !support { continue; }
        for previously_learned in [false, true] {
            let mut player = ScriptPlayerView {
                name: String::new(),
                team: Default::default(), world: 53, x: 0, y: 0,
                stats: CharacterStats::new_wood(tables),
            };
            player.stats.faction = faction.into();
            player.stats.task_temps.insert(20, restored);
            if previously_learned {
                for &id in remove { player.stats.learn_magic(id as u16, 3); }
            }
            let initial: Vec<u16> = player.stats.skills.iter().map(|s| s.id).collect();
            run_script_with_arg(root, tables, &HashMap::new(), script, function, 90, &mut player)
                .unwrap_or_else(|error| panic!("{faction}/{function}: {error}"));
            for &id in keep {
                assert!(player.stats.have_magic(id as u16) >= 0, "{faction}/{function}: thiếu {id}");
            }
            for &id in remove {
                assert_eq!(player.stats.have_magic(id as u16), if previously_learned { 3 } else { -1 },
                           "{faction}/{function}: {id}");
            }
            // Không còn đường cấp nào ngoài danh sách SHXT, kể cả skill 150.
            for skill in &player.stats.skills {
                assert!(initial.contains(&skill.id)
                        || crate::player::sect_skill_list(faction).contains(&skill.id)
                        || (previously_learned && remove.contains(&(skill.id as i32))),
                        "{faction}/{function}: skill ngoài SHXT {}", skill.id);
            }
            if faction == "kunlun" && support {
                assert!(player.stats.have_magic(630) >= 0, "giữ skill 630 được duyệt");
            }
        }
    }
}

macro_rules! runtime_test {
    ($name:ident, $index:expr) => {
        #[test]
        #[cfg_attr(no_server_data, ignore = "cần data/server")]
        fn $name() {
            let root = server_data().expect("cần data/server");
            let tables = PlayerTables::load(&root);
            assert_grants(&root, &tables, r"\script\global\skills_table.lua", $index);
        }
    };
}
runtime_test!(six_sects_shaolin_lua_stops_at_90, 0);
runtime_test!(six_sects_tianwang_lua_stops_at_90, 1);
runtime_test!(six_sects_tangmen_lua_stops_at_90, 2);
runtime_test!(six_sects_wudu_lua_stops_at_90, 3);
runtime_test!(six_sects_gaibang_lua_stops_at_90, 4);
runtime_test!(six_sects_kunlun_lua_keeps_630_and_stops_at_90, 5);

#[test]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn six_sects_original_client_lua_stops_at_90() {
    let client = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client")).unwrap();
    let source = client.read_text(r"\script\global\skills_table.lua").unwrap();
    let tables = PlayerTables::load(&client);
    let directory = std::env::temp_dir().join(format!("jx-321-client-{}", std::process::id()));
    std::fs::create_dir_all(directory.join("script")).unwrap();
    // Đường dẫn riêng tránh cache VM lẫn với bản server.
    std::fs::write(directory.join("script/issue321_client.lua"), source).unwrap();
    let root = DataRoot::open(&directory).unwrap();
    for index in 0..SECTS.len() {
        assert_grants(&root, &tables, r"\script\issue321_client.lua", index);
    }
    std::fs::remove_dir_all(directory).unwrap();
}
