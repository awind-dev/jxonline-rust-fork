//! Case-insensitive view of data/client plus a decoded-sprite cache.
//! The original game used Windows paths; the loose tree is on Linux.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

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
    sprites: RwLock<HashMap<String, Option<Arc<Spr>>>>,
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
        Self(std::sync::Arc::new(FilesInner {
            root: root.to_path_buf(),
            index,
            sprites: RwLock::new(HashMap::new()),
        }))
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

    /// Decode (and cache) a sprite without holding the cache lock during I/O or RLE decode.
    pub fn spr(&self, vpath: &str) -> Option<Arc<Spr>> {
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
