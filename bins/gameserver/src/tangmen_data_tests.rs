//! Validate the existing loader against the scoped Tangmen data manifest.
use std::collections::HashMap;
use jx_data::DataRoot;
use crate::{quest_guide::parse_newworld_target, region::load_map, world::{load_worlds, WorldState}};

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn tangmen_manifest_maps_producers_and_two_way_traps() {
    let root = DataRoot::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server")).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(include_str!("../../../scripts/tangmen_data_manifest.json")).unwrap();
    let worlds = load_worlds(&root);
    let mut maps = HashMap::new();
    for (id, folder) in manifest["maps"].as_object().unwrap() {
        let id: i32 = id.parse().unwrap();
        let slots: Vec<_> = worlds.iter().filter(|w| w.id == id).collect();
        assert_eq!(slots.len(), 1, "WorldSet map {id}");
        assert_eq!(slots[0].folder.replace('\\', "/"), folder.as_str().unwrap());
        assert!(matches!(slots[0].state, WorldState::Loaded { .. }), "map {id}: {:?}", slots[0].state);
        let map = load_map(&root, slots[0]).unwrap();
        assert!(!map.real_regions.is_empty(), "map {id}: thiếu vùng thực");
        maps.insert(id, map);
    }
    let mut targets = HashMap::new();
    for path in manifest["scripts"].as_array().unwrap() {
        let path = path.as_str().unwrap();
        assert!(root.exists(path), "thiếu {path}");
        if path.contains("/trap/") {
            let text = root.read_text(path).unwrap();
            if let Some(target) = parse_newworld_target(&text) {
                let vpath = format!("\\{}", path.replace('/', "\\"));
                targets.insert(jx_pak::file_name_to_id(&jx_data::encode_gbk(&vpath)), target);
            }
        }
    }
    for (a, b) in [(21, 22), (21, 24), (25, 26), (26, 27), (27, 28), (25, 29), (25, 30), (25, 31), (25, 32), (25, 33), (25, 34), (25, 35), (25, 36)] {
        for (from, to) in [(a, b), (b, a)] {
            assert!(maps[&from].traps.values().any(|tid| targets.get(tid) == Some(&to)), "thiếu trap đặt trên map {from} tới {to}");
        }
    }
    for (id, suffix) in [(22, "tmenemy06_1.lua"), (22, "tmenemy06_2.lua"), (22, "tmobj02.lua"), (24, "tmenemy08_1.lua"), (24, "tmenemy08_2.lua"), (24, "tmenemy08_3.lua"), (49, "trnpc08.lua")] {
        let map = &maps[&id];
        assert!(map.npcs.iter().map(|n| &n.script).chain(map.objs.iter().map(|o| &o.script)).any(|s| s.ends_with(suffix)), "map {id} thiếu {suffix}");
    }
}
