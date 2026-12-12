//! Walkability from the first section of a combined Region_S/Region_C file.
//! A region is 512 x 1024 scene points, 16 x 32 cells of 32 x 32 points.
//! Each cell is a little-endian i32; the low nibble is the obstacle kind
//! (0 = free). Stored as `[x][y]`, so index = x * 32 + y.

pub const REGION_W: i32 = 512;
pub const REGION_H: i32 = 1024;
pub const CELL: i32 = 32;
const GRID_W: usize = 16;
const GRID_H: usize = 32;

/// Obstacle kinds per cell, 512 bytes.
pub type Obstacles = Box<[u8; GRID_W * GRID_H]>;

pub fn obstacles_of(region: &[u8]) -> Option<Obstacles> {
    let n = u32::from_le_bytes(region.get(0..4)?.try_into().ok()?) as usize;
    if n == 0 || n > 32 {
        return None;
    }
    let off = u32::from_le_bytes(region.get(4..8)?.try_into().ok()?) as usize;
    let len = u32::from_le_bytes(region.get(8..12)?.try_into().ok()?) as usize;
    if len != GRID_W * GRID_H * 4 {
        return None;
    }
    let base = 4 + n * 8 + off;
    let raw = region.get(base..base + len)?;
    let mut out = Box::new([0u8; GRID_W * GRID_H]);
    for (i, c) in raw.chunks_exact(4).enumerate() {
        out[i] = c[0] & 0x0f;
    }
    Some(out)
}

/// Region index and cell index of a scene point.
pub fn locate(x: i32, y: i32) -> ((i32, i32), usize) {
    let (rx, ry) = (x.div_euclid(REGION_W), y.div_euclid(REGION_H));
    let cx = (x.rem_euclid(REGION_W) / CELL) as usize;
    let cy = (y.rem_euclid(REGION_H) / CELL) as usize;
    ((rx, ry), cx * GRID_H + cy)
}

pub fn is_blocked(grid: &Obstacles, cell: usize) -> bool {
    grid.get(cell).is_some_and(|k| *k != 0)
}
