//! Data/loader checks only; these do not claim the whole quest is playable.
use std::collections::HashMap;

use jx_data::DataRoot;

use crate::{
    quest_guide::parse_newworld_target,
    region::load_map,
    world::{load_worlds, WorldState},
};

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn gaibang_maps_load_server_producers_and_garden_round_trip() {
    let root = DataRoot::open(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server"),
    )
    .unwrap();
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../scripts/gaibang_data_manifest.json")).unwrap();
    let worlds = load_worlds(&root);
    let mut maps = HashMap::new();
    for (id, folder) in manifest["maps"].as_object().unwrap() {
        let id: i32 = id.parse().unwrap();
        let slots: Vec<_> = worlds.iter().filter(|w| w.id == id).collect();
        assert_eq!(slots.len(), 1, "WorldSet map {id} thiếu/trùng");
        assert_eq!(slots[0].folder.replace('\\', "/"), folder.as_str().unwrap());
        assert!(matches!(slots[0].state, WorldState::Loaded { .. }));
        let map = load_map(&root, slots[0]).unwrap();
        assert!(!map.real_regions.is_empty(), "map {id} thiếu vùng thực");
        assert!(!map.traps.is_empty(), "map {id} thiếu trap server");
        maps.insert(id, map);
    }
    for (id, suffix) in [
        (178, "路人_曹公公.lua"),
        (178, "战斗_皇宫卫士.lua"),
        (180, "战斗_gbl40_金国剌客.lua"),
    ] {
        let npcs: Vec<_> = maps[&id]
            .npcs
            .iter()
            .filter(|n| n.script.ends_with(suffix))
            .collect();
        assert!(!npcs.is_empty(), "map {id} thiếu {suffix}");
        for npc in npcs {
            assert!(root.exists(&npc.script), "thiếu script {}", npc.script);
            assert!(maps[&id]
                .real_regions
                .contains(&(npc.x.div_euclid(512), npc.y.div_euclid(1024))),
                "map {id}: NPC {suffix} không nằm trong vùng đã nạp");
        }
    }
    for (from, to, path) in [
        (177, 178, "script/江南区/临安/御花园/trap/御花园to御花园山洞.lua"),
        (178, 177, "script/江南区/临安/御花园山洞/trap/御花园山洞to御花园.lua"),
    ] {
        let script = root.read_text(path).unwrap();
        assert_eq!(parse_newworld_target(&script), Some(to));
        let vpath = format!("\\{}", path.replace('/', "\\"));
        let trap = jx_pak::file_name_to_id(&jx_data::encode_gbk(&vpath));
        assert!(maps[&from].traps.values().any(|id| *id == trap),
            "map {from} thiếu trap đặt thực tới {to}");
    }
}
