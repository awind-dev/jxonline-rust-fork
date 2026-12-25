//! Existing Lua and region files determine the room connections; no game rules here.
use std::collections::HashMap;

use jx_data::DataRoot;

use crate::{
    lua_vm::{run_script, ScriptPlayerView},
    player::{CharacterStats, PlayerTables},
    quest_guide::parse_newworld_target,
    region::load_map,
    world::{load_worlds, WorldState},
};

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn restored_questkey_names_are_read_by_item_catalog() {
    let root = DataRoot::open("../../data/server").expect("cần data/server đã chuẩn bị");
    let catalog = crate::item::ItemCatalog::load(&root);
    for (detail, name) in [(429, "\"Vũ”"), (432, "\"Tư”")] {
        let item = catalog.find_simple_item(crate::item::ITEM_GENRE_QUEST, detail, 1)
            .expect("thiếu vật phẩm nhiệm vụ");
        assert_eq!(item.name, name, "vật phẩm 4/{detail}/1");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn restored_active_sect_rooms_load_and_connect_both_ways() {
    let root = DataRoot::open("../../data/server").expect("cần data/server đã chuẩn bị");
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../scripts/sect_room_manifest.json")).unwrap();
    let worlds = load_worlds(&root);
    let mut maps = HashMap::new();
    for id in [103, 107, 108, 154, 156, 157] {
        let slots: Vec<_> = worlds.iter().filter(|slot| slot.id == id).collect();
        assert_eq!(slots.len(), 1, "WorldSet thiếu/trùng map {id}");
        let slot = slots[0];
        assert!(matches!(slot.state, WorldState::Loaded { .. }), "map {id}: {:?}", slot.state);
        if let Some(folder) = manifest["maps"][id.to_string()].as_str() {
            assert_eq!(slot.folder.replace('\\', "/"), folder);
        }
        let map = load_map(&root, slot).unwrap();
        assert!(!map.real_regions.is_empty(), "map {id} không có vùng thực");
        maps.insert(id, map);
    }
    let loaded_worlds = maps.iter().map(|(&id, map)| (id, (map.spawn_x, map.spawn_y))).collect();
    let tables = PlayerTables::load(&root);
    let mut player = ScriptPlayerView {
        name: String::new(),
        team: Default::default(), world: 103, x: maps[&103].spawn_x, y: maps[&103].spawn_y,
        stats: CharacterStats::new_wood(&tables),
    };
    for (parent, room, area, faction, name) in [
        (103, 107, "中原北区", "少林派", "弟子房1"),
        (103, 108, "中原北区", "少林派", "弟子房2"),
        (154, 156, "西南南区", "翠烟门", "弟子房1"),
        (154, 157, "西南南区", "翠烟门", "弟子房2"),
    ] {
        for (from, to, folder, stem) in [
            (parent, room, faction, format!("{faction}to{name}")),
            (room, parent, name, format!("{name}to{faction}")),
        ] {
            let script = format!("script/{area}/{faction}/{folder}/trap/{stem}.lua");
            let text = root.read_text(&script).expect(&script);
            assert_eq!(parse_newworld_target(&text), Some(to), "{script}");
            let vpath = format!("\\{}", script.replace('/', "\\"));
            let trap = jx_pak::file_name_to_id(&jx_data::encode_gbk(&vpath));
            let (&(gx, gy), _) = maps[&from].traps.iter().find(|(_, tid)| **tid == trap)
                .unwrap_or_else(|| panic!("map {from} thiếu trap {script}"));
            player.world = from;
            player.x = gx * 32;
            player.y = gy * 32;
            let outcome = run_script(&root, &tables, &loaded_worlds, &script, "main", &mut player)
                .expect(&script);
            assert!(matches!(outcome.warped, Some((id, _, _)) if id == to), "Lua {script}: {:?}", outcome.warped);
            assert_eq!(player.world, to);
            assert!(maps[&to].real_regions.contains(&(player.x.div_euclid(512), player.y.div_euclid(1024))),
                "Lua {script} đưa tới vùng chưa nạp: map {to}, {}, {}", player.x, player.y);
        }
    }
}
