use super::*;

fn assert_emei_shxt_grants_vuwa(root: &DataRoot, tables: &PlayerTables, script: &str) {
    let source = root.read_text(script).unwrap();
    let has_support = source.lines().any(|line| line.trim_start().starts_with("function HoTroSkill("));
    for (function, argument) in [("add_em", 90), ("HoTroSkill", 0)] {
        if function == "HoTroSkill" && !has_support {
            continue; // This helper is absent from the original SHXT client script.
        }
        for previously_learned in [false, true] {
            let mut player = ScriptPlayerView {
                name: String::new(),
                team: Default::default(), world: 53, x: 0, y: 0,
                stats: CharacterStats::new_wood(tables),
            };
            player.stats.faction = "emei".into();
            // The original SHXT add_em only restores 332 after a reset that recorded it.
            player.stats.task_temps.insert(20, 332);
            if previously_learned {
                for id in [712, 1061, 1062, 1114] { player.stats.learn_magic(id, 3); }
            }
            run_script_with_arg(
                root, tables, &HashMap::new(), script, function, argument, &mut player,
            ).unwrap_or_else(|error| panic!("{function}: {error}"));
            for id in [712, 1061, 1062, 1114] {
                assert_eq!(
                    player.stats.have_magic(id), if previously_learned { 3 } else { -1 },
                    "{function}: {id}, previously_learned={previously_learned}",
                );
            }
            for id in [328, 380, 332] {
                assert!(player.stats.have_magic(id) >= 0, "{function}: missing SHXT skill {id}");
            }
        }
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn emei_runtime_lua_grants_stop_at_shxt_vuwa() {
    let Some(root) = server_data() else { return };
    if !root.exists(r"\script\global\skills_table.lua") { return; }
    let tables = PlayerTables::load(&root);
    assert_emei_shxt_grants_vuwa(&root, &tables, r"\script\global\skills_table.lua");
}

#[test]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn emei_original_client_lua_grants_stop_at_shxt_vuwa() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
    let Ok(client) = DataRoot::open(path) else { return };
    let Ok(source) = client.read_text(r"\script\global\skills_table.lua") else { return };
    let tables = PlayerTables::load(&client);
    let directory = std::env::temp_dir().join(format!("jx-vuwa-client-{}", std::process::id()));
    std::fs::create_dir_all(directory.join("script")).unwrap();
    // A distinct virtual path prevents reusing the server script's cached VM.
    std::fs::write(directory.join("script/vuwa_client_skills.lua"), source).unwrap();
    let root = DataRoot::open(&directory).unwrap();
    assert_emei_shxt_grants_vuwa(&root, &tables, r"\script\vuwa_client_skills.lua");
    std::fs::remove_dir_all(directory).unwrap();
}
