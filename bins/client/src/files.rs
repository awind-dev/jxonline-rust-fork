//! Case-insensitive view of data/client plus a decoded-sprite cache.
//! The original game used Windows paths; the loose tree is on Linux.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use jx_pak::PakFile;
use jx_spr::Spr;

/// Cheap to clone: region decoding runs on worker threads.
#[derive(Resource, Clone)]
pub struct Files(std::sync::Arc<FilesInner>);

impl std::ops::Deref for Files {
    type Target = FilesInner;
    fn deref(&self) -> &FilesInner {
        &self.0
    }
}

pub struct FilesInner {
    pub root: PathBuf,
    index: HashMap<String, PathBuf>,
    pak_loose: HashMap<String, PathBuf>,
    paks: Vec<Mutex<PakFile>>,
    pak_id_map: HashMap<u32, usize>,
    sprites: RwLock<HashMap<String, Option<Arc<Spr>>>>,
}

pub fn key(vpath: &str) -> String {
    let mut s = vpath.replace('\\', "/").to_lowercase();
    while s.contains("//") {
        s = s.replace("//", "/");
    }
    s.trim_start_matches('/').to_string()
}

/// Convert a virtual path (UTF-8, `/` or `\`) into its XPack GBK hash ID (`KPakList::FileNameToId`).
pub fn pak_id(vpath: &str) -> u32 {
    let mut s = vpath.replace('/', "\\");
    while s.contains("\\\\") {
        s = s.replace("\\\\", "\\");
    }
    let trimmed = s.trim_start_matches('\\');
    let mut win = String::with_capacity(trimmed.len() + 1);
    win.push('\\');
    win.push_str(trimmed);
    let gbk = jx_data::encode_gbk(&win);
    jx_pak::file_name_to_id(&gbk)
}

fn find_package_ini(dir: &Path) -> Option<PathBuf> {
    for name in [
        "packagexp.ini",
        "PackageXP.ini",
        "PACKAGEXP.INI",
        "package.ini",
        "Package.ini",
        "PACKAGE.INI",
    ] {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn scan_loose_asset_dirs(pak_root: &Path) -> HashMap<String, PathBuf> {
    const ALLOWED_DIRS: &[&str] = &["spr", "ui", "settings", "script", "font", "music", "sound"];
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir(pak_root) else {
        return out;
    };
    let mut stack = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if ALLOWED_DIRS.iter().any(|&a| a.eq_ignore_ascii_case(name)) {
                    stack.push(p);
                }
            }
        }
    }
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(pak_root) {
                out.insert(key(&rel.to_string_lossy()), p);
            }
        }
    }
    out
}

impl Files {
    pub fn scan(root: &Path) -> Self {
        let env_pak = std::env::var("JX_PAK_ROOT")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
        let pak_root = env_pak
            .as_deref()
            .or_else(|| find_package_ini(root).map(|_| root));
        Self::scan_with_pak(root, pak_root)
    }

    pub fn scan_with_pak(root: &Path, pak_root: Option<&Path>) -> Self {
        let mut index = HashMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    // maps hold ~13k region files and are addressed directly
                    if p.file_name().is_some_and(|n| n == "maps") && dir == root {
                        continue;
                    }
                    stack.push(p);
                } else if let Ok(rel) = p.strip_prefix(root) {
                    index.insert(key(&rel.to_string_lossy()), p.clone());
                }
            }
        }

        let mut pak_loose = HashMap::new();
        let mut paks: Vec<Mutex<PakFile>> = Vec::new();
        let mut pak_id_map: HashMap<u32, usize> = HashMap::new();

        if let Some(pr) = pak_root {
            if pr != root {
                pak_loose = scan_loose_asset_dirs(pr);
            }
            if let Some(ini) = find_package_ini(pr) {
                match jx_pak::read_package_list(pr, &ini) {
                    Ok(list) => {
                        for pak_path in &list.files {
                            match jx_pak::open_pak(pak_path) {
                                Ok(pak) => {
                                    let idx = paks.len();
                                    for id in pak.entry_ids() {
                                        pak_id_map.entry(id).or_insert(idx);
                                    }
                                    paks.push(Mutex::new(pak));
                                }
                                Err(e) => warn!("skip pak {}: {e}", pak_path.display()),
                            }
                        }
                        info!(
                            "mounted {} pak archives ({} unique entries) + {} loose overlay files from {}",
                            paks.len(),
                            pak_id_map.len(),
                            pak_loose.len(),
                            pr.display()
                        );
                    }
                    Err(e) => warn!("failed to read {}: {e}", ini.display()),
                }
            } else if !pak_loose.is_empty() {
                info!(
                    "mounted {} loose overlay files from {} (no package.ini)",
                    pak_loose.len(),
                    pr.display()
                );
            }
        }

        info!("indexed {} client files", index.len());
        Self(std::sync::Arc::new(FilesInner {
            root: root.to_path_buf(),
            index,
            pak_loose,
            paks,
            pak_id_map,
            sprites: RwLock::new(HashMap::new()),
        }))
    }
}

impl FilesInner {
    pub fn find(&self, vpath: &str) -> Option<&PathBuf> {
        let k = key(vpath);
        self.index.get(&k).or_else(|| self.pak_loose.get(&k))
    }

    pub fn exists(&self, vpath: &str) -> bool {
        let k = key(vpath);
        if self.index.contains_key(&k) || self.pak_loose.contains_key(&k) {
            return true;
        }
        if !self.pak_id_map.is_empty() {
            let id = pak_id(vpath);
            if self.pak_id_map.contains_key(&id) {
                return true;
            }
        }
        false
    }

    pub fn pak_count(&self) -> usize {
        self.paks.len()
    }

    pub fn pak_summary(&self) -> (usize, usize, usize) {
        (self.paks.len(), self.pak_id_map.len(), self.pak_loose.len())
    }

    pub fn read(&self, vpath: &str) -> Option<Vec<u8>> {
        let k = key(vpath);
        if let Some(p) = self.index.get(&k) {
            if let Ok(b) = std::fs::read(p) {
                return Some(b);
            }
        }
        if let Some(p) = self.pak_loose.get(&k) {
            if let Ok(b) = std::fs::read(p) {
                return Some(b);
            }
        }
        if !self.pak_id_map.is_empty() {
            let id = pak_id(vpath);
            if let Some(&idx) = self.pak_id_map.get(&id) {
                if let Ok(mut pak) = self.paks[idx].lock() {
                    if let Ok(Some(bytes)) = pak.read_id(id) {
                        return Some(bytes);
                    }
                }
            }
        }
        None
    }

    pub fn text(&self, vpath: &str) -> Option<String> {
        self.read(vpath).map(|b| jx_data::decode_text_utf8_first(&b))
    }

    /// Decode (and cache) a sprite without holding the cache lock during I/O or RLE decode.
    pub fn spr(&self, vpath: &str) -> Option<Arc<Spr>> {
        if vpath.trim().is_empty() {
            return None;
        }
        let k = key(vpath);
        if let Some(hit) = self.sprites.read().unwrap().get(&k) {
            return hit.clone();
        }
        let loaded = match self.read(vpath) {
            None => {
                warn!("missing sprite {vpath}");
                None
            }
            Some(b) => match jx_spr::decode(&b) {
                Ok(s) => Some(Arc::new(s)),
                Err(e) => {
                    warn!("bad sprite {vpath}: {e}");
                    None
                }
            },
        };
        let mut cache = self.sprites.write().unwrap();
        cache.entry(k).or_insert_with(|| loaded.clone()).clone()
    }
}

pub fn rgba_image(w: u32, h: u32, data: Vec<u8>) -> Image {
    Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Tight frame image (`frame.width x frame.height`).
pub fn frame_image(s: &Spr, frame: usize) -> Option<Image> {
    let f = s.frame(frame)?;
    if f.width == 0 || f.height == 0 {
        return None;
    }
    Some(rgba_image(f.width as u32, f.height as u32, f.rgba.clone()))
}

/// Full sprite canvas (`spr.width x spr.height`) with the frame placed at `(offset_x, offset_y)`.
pub fn full_frame_image(s: &Spr, frame: usize) -> Option<Image> {
    let f = s.frame(frame)?;
    let (w, h) = (s.width as usize, s.height as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let mut canvas = vec![0u8; w * h * 4];
    let (fw, fh) = (f.width as usize, f.height as usize);
    let (ox, oy) = (f.offset_x as i32, f.offset_y as i32);
    for sy in 0..fh {
        let py = sy as i32 + oy;
        if !(0..h as i32).contains(&py) {
            continue;
        }
        for sx in 0..fw {
            let px = sx as i32 + ox;
            if !(0..w as i32).contains(&px) {
                continue;
            }
            let src = (sy * fw + sx) * 4;
            let dst = (py as usize * w + px as usize) * 4;
            canvas[dst..dst + 4].copy_from_slice(&f.rgba[src..src + 4]);
        }
    }
    Some(rgba_image(w as u32, h as u32, canvas))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pak_id_matches_gbk_xpack_hash_with_any_slashes() {
        // Known KPakList::FileNameToId vector for `\settings\武器物理攻击对照表.txt`
        assert_eq!(pak_id(r"\settings\武器物理攻击对照表.txt"), 0x4330_f15f);
        assert_eq!(pak_id("settings/武器物理攻击对照表.txt"), 0x4330_f15f);
        assert_eq!(pak_id(r"\\SETTINGS//武器物理攻击对照表.TXT"), 0x4330_f15f);
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn fresh_meat_obj_364_decodes_valid_spr() {
        let client_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !client_root.is_dir() {
            return;
        }
        let files = Files::scan_with_pak(&client_root, None);
        let obj_txt = files
            .text("settings/obj/ObjData.txt")
            .expect("ObjData.txt must exist");
        let meat_path = obj_txt
            .lines()
            .skip(1)
            .find_map(|line| {
                let cols: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
                (cols.get(1).map(|s| s.trim()) == Some("364"))
                    .then(|| cols.get(4).map(|s| s.trim().to_string()))
                    .flatten()
            })
            .expect("DataID 364 must exist in ObjData.txt");
        assert_eq!(meat_path, r"\spr\obj\item\zhurou.spr");
        let spr = files
            .spr(&meat_path)
            .expect("zhurou.spr must decode cleanly via jx_spr");
        assert!(!spr.frames.is_empty(), "zhurou.spr must have at least 1 frame");
        let f0 = spr.frame(0).expect("frame 0");
        assert!(f0.width > 0 && f0.height > 0, "frame 0 must have non-zero size");
    }
}
