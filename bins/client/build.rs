//! Game data in `data/` is not in git. This script lets the crate compile
//! without it, and tells the tests when `data/client` is absent.

use std::path::{Path, PathBuf};
use std::{env, fs};

const CURSORS: [&str; 8] = ["normal", "attack", "talk", "pickup", "use", "buy", "sell", "repair"];

fn main() {
    let data = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../data");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    println!("cargo:rustc-check-cfg=cfg(no_client_data)");
    println!("cargo:rerun-if-changed=build.rs");

    let has_client = data.join("client").is_dir();
    if !has_client {
        println!("cargo:rustc-cfg=no_client_data");
    }
    // Watch single files: Cargo scans a watched folder completely, and data/ is about 2 GB.
    for name in CURSORS {
        let file = format!("{name}.cur");
        let source = data.join("client/cursors").join(&file);
        println!("cargo:rerun-if-changed={}", source.display());
        // Without data/, an empty file replaces the cursor and the game uses the system cursor.
        // With data/, a missing cursor stays a build error.
        let bytes = if has_client {
            fs::read(&source).unwrap_or_else(|e| panic!("read {}: {e}", source.display()))
        } else {
            Vec::new()
        };
        fs::write(out.join(&file), bytes).unwrap();
    }
}
