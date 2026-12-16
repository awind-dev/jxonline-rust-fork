
use std::fs;
use std::path::PathBuf;
use jx_pak::open_pak;

fn main() {
    let pak_dir = PathBuf::from("/home/serenity/Downloads/SHXT 2006/data");
    let mut paks: Vec<PathBuf> = fs::read_dir(&pak_dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("pak")).unwrap_or(false))
        .collect();
    paks.sort();
    for pp in paks {
        let pn = pp.file_name().unwrap().to_string_lossy().to_string();
        if let Ok(mut pak) = open_pak(&pp) {
            let total = pak.entry_ids().count();
            let ids: Vec<u32> = pak.entry_ids().collect();
            let mut jpg_like = 0usize;
            for id in ids {
                if let Ok(Some(bytes)) = pak.read_id(id) {
                    if bytes.len() >= 10 && &bytes[6..10] == b"JFIF" {
                        jpg_like += 1;
                    }
                }
            }
            println!("PAK {pn}: total_entries={total}, JFIF_entries={jpg_like}");
        }
    }
}
