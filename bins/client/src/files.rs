//! Case-insensitive view of data/client plus a decoded-sprite cache.
//! The original game used Windows paths; the loose tree is on Linux.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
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
    sprites: Mutex<HashMap<String, Option<Arc<Spr>>>>,
}

pub fn key(vpath: &str) -> String {
    let mut s = vpath.replace('\\', "/").to_lowercase();
    while s.contains("//") {
        s = s.replace("//", "/");
    }
    s.trim_start_matches('/').to_string()
}

impl Files {
    pub fn scan(root: &Path) -> Self {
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
        info!("indexed {} client files", index.len());
        Self(std::sync::Arc::new(FilesInner { root: root.to_path_buf(), index, sprites: Mutex::new(HashMap::new()) }))
    }
}

impl FilesInner {

    pub fn find(&self, vpath: &str) -> Option<&PathBuf> {
        self.index.get(&key(vpath))
    }

    pub fn read(&self, vpath: &str) -> Option<Vec<u8>> {
        let p = self.find(vpath)?;
        std::fs::read(p).ok()
    }

    pub fn text(&self, vpath: &str) -> Option<String> {
        self.read(vpath).map(|b| jx_data::decode_gbk(&b))
    }

    /// Decode (and cache) a sprite. Missing files are logged once.
    pub fn spr(&self, vpath: &str) -> Option<Arc<Spr>> {
        let k = key(vpath);
        let mut cache = self.sprites.lock().unwrap();
        if let Some(hit) = cache.get(&k) {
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
        cache.insert(k, loaded.clone());
        loaded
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

pub fn frame_image(s: &Spr, frame: usize) -> Option<Image> {
    let f = s.frames.get(frame).or_else(|| s.frames.first())?;
    Some(rgba_image(s.width as u32, s.height as u32, f.clone()))
}
