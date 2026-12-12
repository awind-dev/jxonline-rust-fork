//! Map streaming: Region_C.dat -> pre-rendered 512x512 ground images.
//!
//! Scene space: a region is 512 x 1024 scene points; screen y = scene y / 2,
//! so a region is 512 x 512 on screen. Ground nodes are 32x32 cells (16x16).

use std::collections::HashMap;
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::tasks::{block_on, futures_lite::future, AsyncComputeTaskPool, Task};
use std::sync::Arc;

use crate::files::{rgba_image, Files};

pub const REGION_W: i32 = 512;
pub const REGION_H: i32 = 512; // on screen
const CELL: i32 = 32;

#[derive(Resource, Default)]
pub struct MapView {
    pub dir: Option<PathBuf>,
    /// regions being decoded on worker threads
    pending: HashMap<(i32, i32), Task<Option<Prepared>>>,
    /// one GPU image per (sprite, frame), shared by every object using it
    images: HashMap<(String, usize), Handle<Image>>,
    pub loaded: HashMap<(i32, i32), Entity>,
    pub missing: std::collections::HashSet<(i32, i32)>,
    pub obstacles: HashMap<(i32, i32), jx_data::Obstacles>,
}

impl MapView {
    /// Can the player stand at this scene point? Unknown regions are solid.
    pub fn walkable(&self, x: f32, y: f32) -> bool {
        let ((rx, ry), cell) = jx_data::locate(x as i32, y as i32);
        self.obstacles.get(&(rx, ry)).is_some_and(|g| !jx_data::is_blocked(g, cell))
    }
}

/// `MapList.ini`: `53=两湖区\巴陵县` -> `maps/两湖区/巴陵县`
pub fn map_dir(files: &Files, world: i32) -> Option<PathBuf> {
    let text = files.text("settings/MapList.ini")?;
    let want = format!("{world}=");
    let line = text.lines().find(|l| l.trim().starts_with(&want))?;
    let rel = line.trim()[want.len()..].trim().replace('\\', "/");
    let dir = files.root.join("maps").join(rel);
    dir.is_dir().then_some(dir)
}

fn region_file(dir: &PathBuf, rx: i32, ry: i32) -> PathBuf {
    dir.join(format!("v_{ry:03}")).join(format!("{rx:03}_Region_C.dat"))
}

fn u32_at(d: &[u8], p: usize) -> Option<usize> {
    Some(u32::from_le_bytes(d.get(p..p + 4)?.try_into().ok()?) as usize)
}
fn u16_at(d: &[u8], p: usize) -> Option<usize> {
    Some(u16::from_le_bytes(d.get(p..p + 2)?.try_into().ok()?) as usize)
}

fn name_of(b: &[u8]) -> String {
    jx_data::decode_gbk(b.split(|&c| c == 0).next().unwrap_or(&[]))
}

/// Alpha-blend frame `src` (sw x sh RGBA) into the 512x512 canvas at (x, y).
fn blit(canvas: &mut [u8], src: &[u8], sw: i32, sh: i32, x: i32, y: i32) {
    for sy in 0..sh {
        let dy = y + sy;
        if !(0..REGION_H).contains(&dy) {
            continue;
        }
        for sx in 0..sw {
            let dx = x + sx;
            if !(0..REGION_W).contains(&dx) {
                continue;
            }
            let s = ((sy * sw + sx) * 4) as usize;
            let a = src[s + 3] as u32;
            if a == 0 {
                continue;
            }
            let d = ((dy * REGION_W + dx) * 4) as usize;
            for c in 0..3 {
                canvas[d + c] = ((src[s + c] as u32 * a + canvas[d + c] as u32 * (255 - a)) / 255) as u8;
            }
            canvas[d + 3] = 255;
        }
    }
}

/// Section `index` of a combined region file.
fn section(d: &[u8], index: usize) -> Option<&[u8]> {
    let n = u32_at(d, 0)?;
    if index >= n {
        return None;
    }
    let off = u32_at(d, 4 + index * 8)?;
    let len = u32_at(d, 8 + index * 8)?;
    let base = 4 + n * 8;
    d.get(base + off..base + off + len)
}

pub fn render_region(files: &Files, d: &[u8], rx: i32, ry: i32) -> Option<Vec<u8>> {
    let g = section(d, 4)?; // Ground.dat
    let mut canvas = vec![0u8; (REGION_W * REGION_H * 4) as usize];
    for px in canvas.chunks_exact_mut(4) {
        px[3] = 255;
    }
    let nodes = u32_at(g, 0)?;
    let objs = u32_at(g, 4)?;
    let obj_off = u32_at(g, 8)?;
    let mut p = 12;
    for _ in 0..nodes {
        let (h, v, frame, len) = (u16_at(g, p)?, u16_at(g, p + 2)?, u16_at(g, p + 4)?, u16_at(g, p + 6)?);
        let name = name_of(g.get(p + 8..p + 8 + len)?);
        p += 8 + len;
        if let Some(s) = files.spr(&name) {
            let f = s.frames.get(frame).or(s.frames.first());
            if let Some(f) = f {
                blit(&mut canvas, f, s.width as i32, s.height as i32, h as i32 * CELL, v as i32 * CELL);
            }
        }
    }
    // KSPRCoverGroundObj, pack(2): 4+4+128 name, w,h,frame u16, 1+1 bytes, i16 layer = 146
    for i in 0..objs {
        let q = obj_off + i * 146;
        let o = g.get(q..q + 146)?;
        let x = i32::from_le_bytes(o[0..4].try_into().unwrap());
        let y = i32::from_le_bytes(o[4..8].try_into().unwrap());
        let name = name_of(&o[8..136]);
        let frame = u16::from_le_bytes([o[140], o[141]]) as usize;
        if let Some(s) = files.spr(&name) {
            if let Some(f) = s.frames.get(frame).or(s.frames.first()) {
                blit(&mut canvas, f, s.width as i32, s.height as i32, x - rx * REGION_W, (y - ry * 1024) / 2);
            }
        }
    }
    Some(canvas)
}

/// Foot position -> depth. Larger screen y (further south) draws on top.
pub fn depth(screen_y: f32) -> f32 {
    screen_y / 100_000.0
}

pub struct Bio {
    pub name: String,
    pub frame: usize,
    pub w: i32,
    pub h: i32,
    /// top-left in global screen space
    pub x: i32,
    pub y: i32,
    pub foot: f32,
}

/// BuildinObj.Dat: trees, houses, walls. 16-byte head + 228-byte records.
pub fn buildin_objects(d: &[u8]) -> Vec<Bio> {
    let Some(b) = section(d, 5) else { return Vec::new() };
    let count = u32_at(b, 0).unwrap_or(0);
    let mut out = Vec::new();
    let i32_at = |r: &[u8], p: usize| i32::from_le_bytes(r[p..p + 4].try_into().unwrap());
    for i in 0..count {
        let Some(r) = b.get(16 + i * 228..16 + (i + 1) * 228) else { break };
        // four corners (x, y, z) at +4; screen = (x, y/2 - z)
        let pts: Vec<(i32, i32)> = (0..4)
            .map(|k| (i32_at(r, 4 + k * 12), i32_at(r, 8 + k * 12) / 2 - i32_at(r, 12 + k * 12)))
            .collect();
        let x = pts.iter().map(|p| p.0).min().unwrap();
        let y = pts.iter().map(|p| p.1).min().unwrap();
        // oPos1 at +196 (x,y,z): marks where the object stands
        let (oy, oz) = (i32_at(r, 200), i32_at(r, 204));
        out.push(Bio {
            name: name_of(&r[56..184]),
            frame: u16::from_le_bytes([r[188], r[189]]) as usize,
            w: i16::from_le_bytes([r[52], r[53]]) as i32,
            h: i16::from_le_bytes([r[54], r[55]]) as i32,
            x,
            y,
            foot: (oy / 2 - oz) as f32,
        });
    }
    out
}

/// Everything about a region that can be computed off the main thread.
struct Prepared {
    pixels: Vec<u8>,
    bios: Vec<(Bio, Arc<jx_spr::Spr>)>,
    obstacles: Option<jx_data::Obstacles>,
}

fn prepare(files: &Files, path: &PathBuf, rx: i32, ry: i32) -> Option<Prepared> {
    let bytes = std::fs::read(path).ok()?; // holes in the bounding rect are normal
    let pixels = render_region(files, &bytes, rx, ry)?;
    let bios = buildin_objects(&bytes)
        .into_iter()
        .filter_map(|b| files.spr(&b.name).map(|s| (b, s)))
        .collect();
    Some(Prepared { pixels, bios, obstacles: jx_data::obstacles_of(&bytes) })
}

const LOAD_RADIUS: i32 = 2;
const KEEP_RADIUS: i32 = 3;
const MAX_PENDING: usize = 6;

pub fn stream(
    mut commands: Commands,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut view: ResMut<MapView>,
    cam: Query<&Transform, With<Camera2d>>,
) {
    let Some(dir) = view.dir.clone() else { return };
    let Ok(t) = cam.single() else { return };
    let cx = (t.translation.x / REGION_W as f32).floor() as i32;
    let cy = (-t.translation.y / REGION_H as f32).floor() as i32;
    let far = |k: &(i32, i32)| (k.0 - cx).abs() > KEEP_RADIUS || (k.1 - cy).abs() > KEEP_RADIUS;

    // drop far regions (and cancel their unfinished work)
    let gone: Vec<_> = view.loaded.keys().filter(|k| far(k)).cloned().collect();
    for k in gone {
        if let Some(e) = view.loaded.remove(&k) {
            commands.entity(e).despawn();
        }
        view.obstacles.remove(&k);
    }
    view.pending.retain(|k, _| !far(k));

    // collect finished regions
    let done: Vec<_> = view.pending.keys().cloned().collect();
    for k in done {
        let Some(result) = view.pending.get_mut(&k).and_then(|t| block_on(future::poll_once(t))) else { continue };
        view.pending.remove(&k);
        let Some(p) = result else {
            view.missing.insert(k);
            continue;
        };
        if let Some(g) = p.obstacles {
            view.obstacles.insert(k, g);
        }
        let img = images.add(rgba_image(REGION_W as u32, REGION_H as u32, p.pixels));
        let e = commands
            .spawn((
                Sprite::from_image(img),
                Anchor::TOP_LEFT,
                Transform::from_xyz((k.0 * REGION_W) as f32, -((k.1 * REGION_H) as f32), -5.0),
            ))
            .id();
        for (bio, spr) in p.bios {
            let key = (bio.name.to_lowercase(), bio.frame);
            let handle = match view.images.get(&key) {
                Some(h) => h.clone(),
                None => {
                    let Some(img) = crate::files::frame_image(&spr, bio.frame) else { continue };
                    let h = images.add(img);
                    view.images.insert(key, h.clone());
                    h
                }
            };
            let child = commands
                .spawn((
                    Sprite::from_image(handle),
                    Anchor::TOP_LEFT,
                    Transform::from_xyz(
                        (bio.x - k.0 * REGION_W) as f32,
                        -((bio.y - k.1 * REGION_H) as f32),
                        5.0 + depth(bio.foot),
                    ),
                ))
                .id();
            commands.entity(e).add_child(child);
        }
        view.loaded.insert(k, e);
    }

    // start new regions, nearest first
    let mut want: Vec<(i32, i32)> = Vec::new();
    for dy in -LOAD_RADIUS..=LOAD_RADIUS {
        for dx in -LOAD_RADIUS..=LOAD_RADIUS {
            let k = (cx + dx, cy + dy);
            if k.0 >= 0 && k.1 >= 0 && !view.loaded.contains_key(&k) && !view.pending.contains_key(&k) && !view.missing.contains(&k) {
                want.push(k);
            }
        }
    }
    want.sort_by_key(|k| (k.0 - cx).pow(2) + (k.1 - cy).pow(2));
    for k in want {
        if view.pending.len() >= MAX_PENDING {
            break;
        }
        let files = files.clone();
        let path = region_file(&dir, k.0, k.1);
        let task = AsyncComputeTaskPool::get().spawn(async move { prepare(&files, &path, k.0, k.1) });
        view.pending.insert(k, task);
    }
}
