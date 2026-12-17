mod admin;
mod bishop_link;
mod bot;
mod boot;
mod combat;
mod item;
mod listen;
mod lua_vm;
mod map_spawns;
mod pak_overlay;
mod player;
mod quest_guide;
mod trade;
mod region;
mod world;

use std::env;
use std::io::Write;
use std::process::ExitCode;

use jx_data::DataRoot;

use crate::boot::{boot, print_report};
use crate::region::load_all;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let data = args.next().unwrap_or_else(|| "data/server".to_string());
    let port = args
        .next()
        .and_then(|text| text.parse().ok())
        .unwrap_or(6666);
    let goddess_raw = args
        .next()
        .or_else(|| env::var("JX_GODDESS_ADDR").ok())
        .unwrap_or_else(|| "127.0.0.1:5001".to_string());
    let goddess_addr = (!matches!(
        goddess_raw.trim().to_ascii_lowercase().as_str(),
        "" | "none" | "off"
    ))
    .then_some(goddess_raw);
    let bishop_raw = args
        .next()
        .or_else(|| env::var("JX_BISHOP_ADDR").ok())
        .unwrap_or_else(|| "127.0.0.1:5632".to_string());
    let bishop_addr = (!matches!(
        bishop_raw.trim().to_ascii_lowercase().as_str(),
        "" | "none" | "off"
    ))
    .then_some(bishop_raw);
    let public_host = env::var("JX_PUBLIC_HOST")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let root = match DataRoot::open(&data) {
        Ok(root) => root,
        Err(err) => {
            eprintln!("gameserver: {err}");
            return ExitCode::from(1);
        }
    };
    if let Some((n_paks, n_entries, pak_root)) = pak_overlay::PakOverlay::global().summary() {
        println!(
            "pak overlay: {n_paks} archives ({n_entries} entries) from {}",
            pak_root.display()
        );
    }
    let report = boot(&root);
    print_report(&root, &report);
    let player_tables = player::PlayerTables::load(&root);
    println!("regions");
    let _ = std::io::stdout().flush();
    let maps = load_all(&root, &report.worlds);
    let cells: usize = maps.iter().map(|map| map.cells).sum();
    let npcs: usize = maps.iter().map(|map| map.npcs.len()).sum();
    println!("loaded {} maps, {cells} cells, {npcs} npcs", maps.len());
    let _ = std::io::stdout().flush();
    if let Err(err) = listen::serve(port, root, &maps, player_tables, goddess_addr, bishop_addr, public_host) {
        eprintln!("gameserver: {err}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldState;

    fn server_data() -> Option<DataRoot> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    #[test]
    fn boots_the_gameserver_tree() {
        let Some(root) = server_data() else {
            return;
        };
        if let Some((n_paks, n_entries, pak_root)) = pak_overlay::PakOverlay::global().summary() {
        println!(
            "pak overlay: {n_paks} archives ({n_entries} entries) from {}",
            pak_root.display()
        );
    }
    let report = boot(&root);
        assert!(report.missing.is_empty(), "{:?}", report.missing);
        assert!(report.lua_files >= 500);
        assert!(report.worlds.len() >= 121);
        let loaded = report
            .worlds
            .iter()
            .filter(|slot| matches!(slot.state, WorldState::Loaded { .. }))
            .count();
        assert!(loaded >= 117, "expected >=117 loaded worlds, got {loaded}");
        let missing: Vec<i32> = report
            .worlds
            .iter()
            .filter(|slot| slot.state == WorldState::MissingWor)
            .map(|slot| slot.id)
            .collect();
        for required_missing in [63, 64, 88, 89] {
            assert!(missing.contains(&required_missing));
        }
        assert_eq!(report.timer_scripts_missing.len(), 2);
    }
}
