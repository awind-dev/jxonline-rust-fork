//! Optional `.pak` overlay for `gameserver` (mounted from `JX_PAK_ROOT`).
//!
//! Allows the server to load `.wor` headers and `*_Region_C.dat` obstacle grids for
//! classic VLTK 1 leveling maps (e.g. Trường Bạch Sơn, Sa Mạc, Mạc Cao Quật,
//! Tần Thủy Hoàng Lăng, Kiếm Các, Thanh Thành Sơn, Dược Vương Cốc) directly out
//! of a full client's `package.ini` + `.pak` archives without duplicating hundreds
//! of megabytes of unpacked `.dat` files into the repository.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use jx_pak::{file_name_to_id, open_pak, read_package_list, PakFile};

pub struct PakOverlay {
    paks: Vec<Mutex<PakFile>>,
    id_map: HashMap<u32, usize>,
    root: Option<PathBuf>,
}

static OVERLAY: OnceLock<PakOverlay> = OnceLock::new();

fn find_package_ini(dir: &Path) -> Option<PathBuf> {
    for name in ["package.ini", "Package.ini", "PACKAGE.INI"] {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn pak_id(vpath: &str) -> u32 {
    let mut s = vpath.replace('/', "\\");
    while s.contains("\\\\") {
        s = s.replace("\\\\", "\\");
    }
    let trimmed = s.trim_start_matches('\\');
    let mut win = String::with_capacity(trimmed.len() + 1);
    win.push('\\');
    win.push_str(trimmed);
    let gbk = jx_data::encode_gbk(&win);
    file_name_to_id(&gbk)
}

impl PakOverlay {
    pub fn global() -> &'static Self {
        OVERLAY.get_or_init(Self::init)
    }

    fn init() -> Self {
        let env_root = std::env::var("JX_PAK_ROOT")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
        let Some(root) = env_root.filter(|p| p.is_dir()) else {
            return Self {
                paks: Vec::new(),
                id_map: HashMap::new(),
                root: None,
            };
        };
        let Some(ini) = find_package_ini(&root) else {
            return Self {
                paks: Vec::new(),
                id_map: HashMap::new(),
                root: None,
            };
        };
        let Ok(list) = read_package_list(&root, &ini) else {
            return Self {
                paks: Vec::new(),
                id_map: HashMap::new(),
                root: None,
            };
        };
        let mut paks = Vec::new();
        let mut id_map = HashMap::new();
        for pak_path in &list.files {
            if let Ok(pak) = open_pak(pak_path) {
                let idx = paks.len();
                for id in pak.entry_ids() {
                    id_map.entry(id).or_insert(idx);
                }
                paks.push(Mutex::new(pak));
            }
        }
        Self {
            paks,
            id_map,
            root: Some(root),
        }
    }

    pub fn is_mounted(&self) -> bool {
        !self.paks.is_empty()
    }

    #[allow(dead_code)]
    pub fn summary(&self) -> Option<(usize, usize, &Path)> {
        self.root
            .as_deref()
            .filter(|_| !self.paks.is_empty())
            .map(|r| (self.paks.len(), self.id_map.len(), r))
    }

    pub fn read(&self, virtual_path: &str) -> Option<Vec<u8>> {
        if self.paks.is_empty() {
            return None;
        }
        let id = pak_id(virtual_path);
        let &idx = self.id_map.get(&id)?;
        let mut pak = self.paks[idx].lock().ok()?;
        pak.read_id(id).ok().flatten()
    }

    pub fn read_text(&self, virtual_path: &str) -> Option<String> {
        let bytes = self.read(virtual_path)?;
        Some(jx_data::decode_text_utf8_first(&bytes))
    }
}
