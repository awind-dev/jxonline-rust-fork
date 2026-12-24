//! Game data in `data/` is not in git. Tell the tests which data folders are absent.

use std::path::Path;

fn main() {
    let data = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../data");
    println!("cargo:rerun-if-changed=build.rs");
    // Watch one file per folder: Cargo scans a watched folder completely, and data/ is about 2 GB.
    for (folder, marker, flag) in [
        ("client", "client/cursors/normal.cur", "no_client_data"),
        ("server", "server/settings/MapList.ini", "no_server_data"),
    ] {
        println!("cargo:rustc-check-cfg=cfg({flag})");
        println!("cargo:rerun-if-changed={}", data.join(marker).display());
        if !data.join(folder).is_dir() {
            println!("cargo:rustc-cfg={flag}");
        }
    }
}
