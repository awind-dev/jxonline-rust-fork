use std::fs;
use std::io::Write;

use jx_data::{decode_gbk, DataRoot};

use crate::world::{WorldSlot, WorldState};

/// Bytes of `KSPNpc` before the variable-length script name.
const NPC_FIXED: usize = 60;
/// Bytes of `KSPObj` before the variable-length script name.
const OBJ_FIXED: usize = 24;
const TRAP_SECTION: usize = 1;
const NPC_SECTION: usize = 2;
const OBJ_SECTION: usize = 3;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct NpcSpawn {
    pub template: i32,
    pub x: i32,
    pub y: i32,
    /// `KSPNpc::bSpecialNpc` (byte 12): marks spawn points eligible for `KNpcGold` (Quái Xanh / Tinh Anh).
    pub special: bool,
    pub name: String,
    pub level: i16,
    pub cur_frame: i16,
    pub kind: i16,
    pub script: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub struct MapObjSpawn {
    pub data_id: i32,
    pub x: i32,
    pub y: i32,
    pub dir: i16,
    pub script: String,
}

#[derive(Debug)]
pub struct LoadedMap {
    pub id: i32,
    pub folder: String,
    pub indoor: bool,
    pub cells: usize,
    pub npcs: Vec<NpcSpawn>,
    pub objs: Vec<MapObjSpawn>,
    pub spawn_x: i32,
    pub spawn_y: i32,
    /// obstacle kinds per region, keyed by (region x, region y)
    pub obstacles: std::collections::HashMap<(i32, i32), jx_data::Obstacles>,
    /// region coordinates that actually loaded a real `Region_S.dat` or `Region_C.dat` file
    #[allow(dead_code)]
    pub real_regions: std::collections::HashSet<(i32, i32)>,
    /// server traps keyed by global cell `(gx, gy) = (x.div_euclid(32), y.div_euclid(32))` -> `uTrapId`
    pub traps: std::collections::HashMap<(i32, i32), u32>,
}

fn collect_region_c_in_dir(map_dir: &std::path::Path, out: &mut Vec<(std::path::PathBuf, i32, i32)>) {
    let Ok(rows) = fs::read_dir(map_dir) else { return };
    for row in rows.flatten() {
        let path = row.path();
        if !path.is_dir() {
            continue;
        }
        let Ok(files) = fs::read_dir(&path) else {
            continue;
        };
        for file in files.flatten() {
            let p = file.path();
            let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name.to_ascii_lowercase().ends_with("_region_c.dat") {
                if let (Some(rx), Some(ry)) = parse_region_coords(&p, name) {
                    out.push((p, rx, ry));
                }
            }
        }
    }
}

/// Read every `Region_S.dat` that exists under the map folder.
/// Cells inside the `.wor` rect with no file are left empty.
pub fn load_map(root: &DataRoot, slot: &WorldSlot) -> Option<LoadedMap> {
    let WorldState::Loaded {
        indoor,
        left,
        top,
        right,
        bottom,
        ..
    } = slot.state
    else {
        return None;
    };
    let mut npcs = Vec::new();
    let mut objs = Vec::new();
    let mut cells = 0usize;
    let mut obstacles = std::collections::HashMap::new();
    let mut real_regions = std::collections::HashSet::new();
    let mut traps = std::collections::HashMap::new();
    let mut region_c_files: Vec<(std::path::PathBuf, i32, i32)> = Vec::new();
    if let Some(wor) = root.path(&format!(r"\maps\{}.wor", slot.folder)) {
        if let (Some(parent), Some(stem)) = (wor.parent(), wor.file_stem()) {
            let map_dir = parent.join(stem);
            if map_dir.is_dir() {
                if let Ok(rows) = fs::read_dir(&map_dir) {
                    for row in rows.flatten() {
                        let path = row.path();
                        if !path.is_dir() {
                            continue;
                        }
                        let Ok(files) = fs::read_dir(&path) else {
                            continue;
                        };
                        for file in files.flatten() {
                            let path = file.path();
                            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                                continue;
                            };
                            let lower = name.to_ascii_lowercase();
                            if lower.ends_with("_region_s.dat") {
                                cells += 1;
                                if let Ok(bytes) = fs::read(&path) {
                                    npcs.extend(npcs_in_region(&bytes));
                                    objs.extend(objs_in_region(&bytes));
                                    if let (Some(rx), Some(ry)) = parse_region_coords(&path, name) {
                                        real_regions.insert((rx, ry));
                                        if let Some(grid) = jx_data::obstacles_of(&bytes) {
                                            obstacles.insert((rx, ry), grid);
                                        }
                                        collect_traps_in_region(&bytes, rx, ry, &mut traps);
                                    }
                                }
                            } else if lower.ends_with("_region_c.dat") {
                                if let (Some(rx), Some(ry)) = parse_region_coords(&path, name) {
                                    region_c_files.push((path, rx, ry));
                                }
                            }
                        }
                    }
                }
            }
            if cells == 0 && region_c_files.is_empty() {
                if let (Some(data_dir), Ok(rel)) =
                    (root.root().parent(), map_dir.strip_prefix(root.root()))
                {
                    let client_dir = data_dir.join("client").join(rel);
                    if client_dir.is_dir() {
                        collect_region_c_in_dir(&client_dir, &mut region_c_files);
                    }
                }
            }
        }
    }
    if cells == 0 && !region_c_files.is_empty() {
        for (path, rx, ry) in region_c_files {
            cells += 1;
            real_regions.insert((rx, ry));
            if let Ok(bytes) = fs::read(&path) {
                if let Some(grid) = jx_data::obstacles_of(&bytes) {
                    obstacles.insert((rx, ry), grid);
                }
                collect_traps_in_region(&bytes, rx, ry, &mut traps);
            }
        }
    }
    // Fallback: read `*_Region_C.dat` obstacle grids directly from mounted `JX_PAK_ROOT` archives
    // (supports classic 5x–9x leveling maps without unpacking hundreds of MB into git).
    if cells == 0
        && crate::pak_overlay::PakOverlay::global().is_mounted()
        && left <= right
        && top <= bottom
        && (right - left + 1) <= 512
        && (bottom - top + 1) <= 512
    {
        let overlay = crate::pak_overlay::PakOverlay::global();
        let rel = slot.folder.replace('/', "\\");
        for ry in top..=bottom {
            for rx in left..=right {
                let vc = format!(r"\maps\{rel}\v_{ry:03}\{rx:03}_Region_C.dat");
                if let Some(bytes) = overlay.read(&vc) {
                    cells += 1;
                    real_regions.insert((rx, ry));
                    if let Some(grid) = jx_data::obstacles_of(&bytes) {
                        obstacles.insert((rx, ry), grid);
                    }
                    collect_traps_in_region(&bytes, rx, ry, &mut traps);
                }
            }
        }
    }
    if cells > 0
        && left <= right
        && top <= bottom
        && (right - left + 1) <= 512
        && (bottom - top + 1) <= 512
    {
        for ry in top..=bottom {
            for rx in left..=right {
                obstacles.entry((rx, ry)).or_insert_with(|| Box::new([0u8; 512]));
            }
        }
    }
    let spawn_x = (left + right) / 2 * 512 + 256;
    let spawn_y = (top + bottom) / 2 * 1024 + 512;
    Some(LoadedMap {
        id: slot.id,
        folder: slot.folder.clone(),
        indoor,
        cells,
        npcs,
        objs,
        spawn_x,
        spawn_y,
        obstacles,
        real_regions,
        traps,
    })
}

/// Extract `(rx, ry)` from `v_<y>/<x>_Region_{S,C}.dat`.
fn parse_region_coords(path: &std::path::Path, name: &str) -> (Option<i32>, Option<i32>) {
    let ry = path
        .parent()
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_prefix("v_"))
        .and_then(|n| n.parse::<i32>().ok());
    let rx = name.split('_').next().and_then(|n| n.parse::<i32>().ok());
    (rx, ry)
}

pub fn npcs_in_region(bytes: &[u8]) -> Vec<NpcSpawn> {
    let Some(blob) = section(bytes, NPC_SECTION) else {
        return Vec::new();
    };
    if blob.len() < 12 {
        return Vec::new();
    }
    let count = u32::from_le_bytes(blob[0..4].try_into().unwrap()) as usize;
    let mut pos = 12;
    let mut npcs = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        if pos + NPC_FIXED > blob.len() {
            break;
        }
        let template = i32::from_le_bytes(blob[pos..pos + 4].try_into().unwrap());
        let x = i32::from_le_bytes(blob[pos + 4..pos + 8].try_into().unwrap());
        let y = i32::from_le_bytes(blob[pos + 8..pos + 12].try_into().unwrap());
        let special = blob[pos + 12] != 0;
        let name = text_field(&blob[pos + 16..pos + 48]);
        let level = i16::from_le_bytes(blob[pos + 48..pos + 50].try_into().unwrap());
        let cur_frame = i16::from_le_bytes(blob[pos + 50..pos + 52].try_into().unwrap());
        let kind = i16::from_le_bytes(blob[pos + 54..pos + 56].try_into().unwrap());
        let script_len = u16::from_le_bytes(blob[pos + 58..pos + 60].try_into().unwrap()) as usize;
        pos += NPC_FIXED;
        if script_len > 128 || pos + script_len > blob.len() {
            break;
        }
        let script = text_field(&blob[pos..pos + script_len]);
        pos += script_len;
        npcs.push(NpcSpawn {
            template,
            x,
            y,
            special,
            name,
            level,
            cur_frame,
            kind,
            script,
        });
    }
    npcs
}

/// Parse `OBJ_SECTION` (`KSPObj` records in `Region_S.dat`) into dedicated `MapObjSpawn`
/// records without casting objects into `NpcSpawn`.
pub fn objs_in_region(bytes: &[u8]) -> Vec<MapObjSpawn> {
    let Some(blob) = section(bytes, OBJ_SECTION) else {
        return Vec::new();
    };
    if blob.len() < 12 {
        return Vec::new();
    }
    let count = u32::from_le_bytes(blob[0..4].try_into().unwrap()) as usize;
    let mut pos = 12;
    let mut out = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        if pos + OBJ_FIXED > blob.len() {
            break;
        }
        let data_id = i32::from_le_bytes(blob[pos..pos + 4].try_into().unwrap());
        let x = i32::from_le_bytes(blob[pos + 8..pos + 12].try_into().unwrap());
        let y = i32::from_le_bytes(blob[pos + 12..pos + 16].try_into().unwrap());
        let dir = i16::from_le_bytes(blob[pos + 16..pos + 18].try_into().unwrap());
        let script_len = u16::from_le_bytes(blob[pos + 22..pos + 24].try_into().unwrap()) as usize;
        pos += OBJ_FIXED;
        if script_len > 256 || pos + script_len > blob.len() {
            break;
        }
        let script = text_field(&blob[pos..pos + script_len]);
        pos += script_len;
        out.push(MapObjSpawn {
            data_id,
            x,
            y,
            dir,
            script,
        });
    }
    out
}

pub fn collect_traps_in_region(
    bytes: &[u8],
    rx: i32,
    ry: i32,
    out: &mut std::collections::HashMap<(i32, i32), u32>,
) {
    let Some(blob) = section(bytes, TRAP_SECTION) else {
        return;
    };
    if blob.len() < 12 {
        return;
    }
    let count = u32::from_le_bytes(blob[0..4].try_into().unwrap()) as usize;
    if 12 + count * 8 != blob.len() {
        return;
    }
    for i in 0..count {
        let off = 12 + i * 8;
        let cx = blob[off] as usize;
        let cy = blob[off + 1] as usize;
        let num_cell = blob[off + 2] as usize;
        let tid = u32::from_le_bytes(blob[off + 4..off + 8].try_into().unwrap());
        if tid == 0 || cy >= 32 || num_cell == 0 || cx + num_cell > 16 {
            continue;
        }
        for j in 0..num_cell {
            out.insert((rx * 16 + (cx + j) as i32, ry * 32 + cy as i32), tid);
        }
    }
}

fn section(bytes: &[u8], index: usize) -> Option<&[u8]> {
    if bytes.len() < 4 {
        return None;
    }
    let count = u32::from_le_bytes(bytes[0..4].try_into().ok()?) as usize;
    if count > 32 || index >= count {
        return None;
    }
    let table = 4 + count * 8;
    if bytes.len() < table {
        return None;
    }
    let at = 4 + index * 8;
    let offset = u32::from_le_bytes(bytes[at..at + 4].try_into().ok()?) as usize;
    let length = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().ok()?) as usize;
    let start = table + offset;
    bytes.get(start..start + length)
}

fn text_field(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    decode_gbk(&bytes[..end])
        .trim_matches(char::from(0))
        .trim()
        .to_string()
}

pub fn load_all(root: &DataRoot, slots: &[WorldSlot]) -> Vec<LoadedMap> {
    let mut maps = Vec::new();
    for slot in slots {
        if !matches!(slot.state, WorldState::Loaded { .. }) {
            continue;
        }
        let Some(mut map) = load_map(root, slot) else {
            eprintln!("  world {}  no region folder  {}", slot.id, slot.folder);
            continue;
        };
        crate::map_spawns::populate_missing_spawns(std::slice::from_mut(&mut map));
        println!(
            "  world {:3}  {} cells  {} npcs  {}",
            map.id,
            map.cells,
            map.npcs.len(),
            map.folder
        );
        let _ = std::io::stdout().flush();
        maps.push(map);
    }
    maps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_one_npc_from_a_combined_region() {
        let mut npc = Vec::new();
        npc.extend_from_slice(&1u32.to_le_bytes());
        npc.extend_from_slice(&0u32.to_le_bytes());
        npc.extend_from_slice(&0u32.to_le_bytes());
        let mut body = [0u8; NPC_FIXED];
        body[0..4].copy_from_slice(&42i32.to_le_bytes());
        body[4..8].copy_from_slice(&100i32.to_le_bytes());
        body[8..12].copy_from_slice(&200i32.to_le_bytes());
        body[16..22].copy_from_slice(&[0xc3, 0xb7, 0xbb, 0xa8, 0xc2, 0xb9]); // 梅花鹿
        body[48..50].copy_from_slice(&3i16.to_le_bytes());
        body[50..52].copy_from_slice(&19i16.to_le_bytes());
        body[54..56].copy_from_slice(&0i16.to_le_bytes());
        body[58..60].copy_from_slice(&1u16.to_le_bytes());
        npc.extend_from_slice(&body);
        npc.push(0);

        let mut file = Vec::new();
        file.extend_from_slice(&3u32.to_le_bytes());
        for index in 0..3 {
            let (offset, length) = if index == 2 {
                (0u32, npc.len() as u32)
            } else {
                (0, 0)
            };
            file.extend_from_slice(&offset.to_le_bytes());
            file.extend_from_slice(&length.to_le_bytes());
        }
        file.extend_from_slice(&npc);

        let found = npcs_in_region(&file);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].template, 42);
        assert_eq!(found[0].name, "梅花鹿");
        assert_eq!(found[0].cur_frame, 19);
        assert_eq!(found[0].x, 100);
        assert!(found[0].script.is_empty());
    }

    #[test]
    fn reads_objects_from_obj_section_without_npc_casting() {
        let script = b"\\script\\test\\obj\\box.lua\0";
        let mut obj_blob = Vec::new();
        obj_blob.extend_from_slice(&1u32.to_le_bytes());
        obj_blob.extend_from_slice(&0u32.to_le_bytes());
        obj_blob.extend_from_slice(&0u32.to_le_bytes());
        let mut body = [0u8; OBJ_FIXED];
        body[0..4].copy_from_slice(&1i32.to_le_bytes());
        body[8..12].copy_from_slice(&53247i32.to_le_bytes());
        body[12..16].copy_from_slice(&100481i32.to_le_bytes());
        body[16..18].copy_from_slice(&8i16.to_le_bytes());
        body[22..24].copy_from_slice(&(script.len() as u16).to_le_bytes());
        obj_blob.extend_from_slice(&body);
        obj_blob.extend_from_slice(script);

        let mut file = Vec::new();
        file.extend_from_slice(&4u32.to_le_bytes());
        for index in 0..4 {
            let (offset, length) = if index == OBJ_SECTION {
                (0u32, obj_blob.len() as u32)
            } else {
                (0, 0)
            };
            file.extend_from_slice(&offset.to_le_bytes());
            file.extend_from_slice(&length.to_le_bytes());
        }
        file.extend_from_slice(&obj_blob);

        let found = objs_in_region(&file);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].data_id, 1);
        assert_eq!(found[0].x, 53247);
        assert_eq!(found[0].y, 100481);
        assert_eq!(found[0].dir, 8);
        assert_eq!(found[0].script, "\\script\\test\\obj\\box.lua");
        assert!(npcs_in_region(&file).is_empty());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn baling_loads_its_npcs() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let Some(slot) = slots.iter().find(|slot| slot.id == 53) else {
            return;
        };
        let map = load_map(&root, slot).expect("巴陵县");
        assert!(map.cells > 500, "cells {}", map.cells);
        assert!(map.npcs.len() >= 800, "npcs {}", map.npcs.len());
        let tids: std::collections::HashSet<u32> = map.traps.values().copied().collect();
        for gate_tid in [0x3ff69141, 0x4fd44e3d, 0x755ba406, 0x9399b5e0] {
            assert!(tids.contains(&gate_tid), "missing Baling gate trap 0x{gate_tid:08x}");
        }
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn starter_villages_99_100_101_load_region_s_npcs_and_traps() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else {
            return;
        };
        let slots = crate::world::load_worlds(&root);
        let cases = [
            (99i32, 904usize, 892usize, 200usize, [(52160, 102368), (52928, 104608)]),
            (100i32, 779usize, 1333usize, 300usize, [(51616, 101920), (54496, 102848)]),
            (101i32, 708usize, 893usize, 400usize, [(54048, 100896), (50976, 104256)]),
        ];
        for (wid, exp_cells, exp_npcs, min_traps, rev_pts) in cases {
            let slot = slots
                .iter()
                .find(|s| s.id == wid)
                .unwrap_or_else(|| panic!("world {wid} missing from WorldSet.ini"));
            let map = load_map(&root, slot).unwrap_or_else(|| panic!("world {wid} failed to load"));
            assert_eq!(map.cells, exp_cells, "world {wid} cells");
            assert_eq!(map.npcs.len(), exp_npcs, "world {wid} npcs");
            assert!(map.traps.len() > min_traps, "world {wid} traps {}", map.traps.len());
            for (x, y) in rev_pts {
                let (reg, cell) = jx_data::locate(x, y);
                let grid = map
                    .obstacles
                    .get(&reg)
                    .unwrap_or_else(|| panic!("world {wid} missing region {reg:?} for ({x}, {y})"));
                assert!(!jx_data::is_blocked(grid, cell), "world {wid} ({x}, {y}) blocked");
            }
        }
    }
}
