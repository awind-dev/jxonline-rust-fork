// The admin socket is a Unix domain socket; std has no stable equivalent on Windows.
#[cfg(unix)]
mod admin;
mod admin_card;
mod aura;
mod bishop_link;
mod boot;
mod combat;
#[cfg(test)]
mod cuiyan_quest_tests;
mod enchase;
#[cfg(test)]
mod gaibang_data_tests;
#[cfg(test)]
mod jail_tests;
mod item;
mod listen;
mod lua_vm;
mod map_spawns;
mod mission;
mod pak_overlay;
mod pk;
mod player;
mod quest_guide;
#[cfg(test)]
mod quest_walk;
mod replenish;
mod team;
mod trade;
mod region;
#[cfg(test)]
mod sect_room_tests;
mod world;
#[cfg(test)]
mod wudang_quest_tests;
#[cfg(test)]
mod tangmen_data_tests;

use std::env;
use std::io::Write;
use std::process::ExitCode;

use jx_data::DataRoot;

use crate::boot::{boot, print_report};
use crate::region::load_all;

fn main() -> ExitCode {
    let mut positional: Vec<String> = Vec::new();
    let mut cli_admins: Vec<String> = Vec::new();
    let mut raw_args = env::args().skip(1);
    while let Some(arg) = raw_args.next() {
        if let Some(val) = arg
            .strip_prefix("--admin-accounts=")
            .or_else(|| arg.strip_prefix("--admin="))
        {
            cli_admins.extend(val.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
        } else if arg == "--admin-accounts" || arg == "--admin" {
            if let Some(val) = raw_args.next() {
                cli_admins.extend(val.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
            }
        } else {
            positional.push(arg);
        }
    }
    if !cli_admins.is_empty() {
        let mut merged = env::var("JX_ADMIN_CARD_ACCOUNTS").unwrap_or_default();
        if !merged.is_empty() {
            merged.push(',');
        }
        merged.push_str(&cli_admins.join(","));
        env::set_var("JX_ADMIN_CARD_ACCOUNTS", merged);
    }
    let mut args = positional.into_iter();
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
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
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
        assert!(report.timer_scripts_missing.len() <= 52);
    }
}
