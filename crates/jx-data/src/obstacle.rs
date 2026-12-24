//! Walkability from the first section of a combined Region_S/Region_C file.
//! A region is 512 x 1024 scene points, 16 x 32 cells of 32 x 32 points.
//! Each cell is a little-endian i32:
//! - Low nibble (`raw & 0x0f`): `Obstacle_Kind` (0 = free, 1 = normal, 2 = fly, 3 = jump, 4 = jump_fly)
//! - High nibble (`(raw >> 4) & 0x0f`): `Obstacle_Type` shape (0 = empty, 1 = full, 2 = LT, 3 = RT, 4 = LB, 5 = RB)
//! Stored as `[x][y]`, so index = x * 32 + y.

pub const REGION_W: i32 = 512;
pub const REGION_H: i32 = 1024;
pub const CELL: i32 = 32;
pub const OBSTACLE_NULL: u8 = 0;
pub const OBSTACLE_NORMAL: u8 = 1;
pub const OBSTACLE_FLY: u8 = 2;
pub const OBSTACLE_JUMP: u8 = 3;
pub const OBSTACLE_JUMP_FLY: u8 = 4;

pub const OBSTACLE_TYPE_EMPTY: u8 = 0;
pub const OBSTACLE_TYPE_FULL: u8 = 1;
pub const OBSTACLE_TYPE_LT: u8 = 2;
pub const OBSTACLE_TYPE_RT: u8 = 3;
pub const OBSTACLE_TYPE_LB: u8 = 4;
pub const OBSTACLE_TYPE_RB: u8 = 5;

const GRID_W: usize = 16;
const GRID_H: usize = 32;

/// Packed obstacle byte per cell (`(type << 4) | kind`), 512 bytes.
pub type Obstacles = Box<[u8; GRID_W * GRID_H]>;

pub fn obstacles_of(region: &[u8]) -> Option<Obstacles> {
    let n = u32::from_le_bytes(region.get(0..4)?.try_into().ok()?) as usize;
    if n == 0 || n > 32 {
        return None;
    }
    let table_end = 4 + n * 8;
    if region.len() < table_end {
        return None;
    }
    let off = u32::from_le_bytes(region.get(4..8)?.try_into().ok()?) as usize;
    let len = u32::from_le_bytes(region.get(8..12)?.try_into().ok()?) as usize;
    if len == 0 {
        return Some(Box::new([0u8; GRID_W * GRID_H]));
    }
    if len != GRID_W * GRID_H * 4 {
        return None;
    }
    let base = table_end + off;
    let raw = region.get(base..base + len)?;
    let mut out = Box::new([0u8; GRID_W * GRID_H]);
    for (i, c) in raw.chunks_exact(4).enumerate() {
        out[i] = c[0];
    }
    Some(out)
}

/// Region index and cell index of a scene point.
pub fn locate(x: i32, y: i32) -> ((i32, i32), usize) {
    let (reg, cell, _, _) = locate_with_offset(x, y);
    (reg, cell)
}

/// Region index, cell index, and intra-cell offset `(dx, dy)` in `0..32` of a scene point.
pub fn locate_with_offset(x: i32, y: i32) -> ((i32, i32), usize, i32, i32) {
    let (rx, ry) = (x.div_euclid(REGION_W), y.div_euclid(REGION_H));
    let lx = x.rem_euclid(REGION_W);
    let ly = y.rem_euclid(REGION_H);
    let cx = (lx / CELL) as usize;
    let cy = (ly / CELL) as usize;
    let dx = lx % CELL;
    let dy = ly % CELL;
    ((rx, ry), cx * GRID_H + cy, dx, dy)
}

#[inline]
pub fn raw_obstacle_kind(raw: u8) -> u8 {
    raw & 0x0f
}

#[inline]
pub fn raw_obstacle_type(raw: u8) -> u8 {
    (raw >> 4) & 0x0f
}

#[inline]
pub fn is_half_diagonal_type(ltype: u8) -> bool {
    matches!(
        ltype,
        OBSTACLE_TYPE_LT | OBSTACLE_TYPE_RT | OBSTACLE_TYPE_LB | OBSTACLE_TYPE_RB
    )
}

/// Evaluates effective obstacle kind at intra-cell offset `(dx, dy)` (`0..32`),
/// matching `KRegion::GetBarrier` / `KScenePlaceRegionC::GetObstacleInfo`.
#[inline]
pub fn raw_obstacle_kind_at_offset(raw: u8, dx: i32, dy: i32) -> u8 {
    let mut kind = raw & 0x0f;
    if kind == OBSTACLE_NULL {
        return OBSTACLE_NULL;
    }
    match (raw >> 4) & 0x0f {
        OBSTACLE_TYPE_LT => {
            if dx + dy > CELL {
                kind = OBSTACLE_NULL;
            }
        }
        OBSTACLE_TYPE_RT => {
            if dx < dy {
                kind = OBSTACLE_NULL;
            }
        }
        OBSTACLE_TYPE_LB => {
            if dx > dy {
                kind = OBSTACLE_NULL;
            }
        }
        OBSTACLE_TYPE_RB => {
            if dx + dy < CELL {
                kind = OBSTACLE_NULL;
            }
        }
        _ => {}
    }
    kind
}

pub fn obstacle_raw(grid: &Obstacles, cell: usize) -> u8 {
    grid.get(cell).copied().unwrap_or(OBSTACLE_NORMAL)
}

pub fn obstacle_kind(grid: &Obstacles, cell: usize) -> u8 {
    raw_obstacle_kind(obstacle_raw(grid, cell))
}

pub fn obstacle_type(grid: &Obstacles, cell: usize) -> u8 {
    raw_obstacle_type(obstacle_raw(grid, cell))
}

pub fn obstacle_kind_at(grid: &Obstacles, cell: usize, dx: i32, dy: i32) -> u8 {
    raw_obstacle_kind_at_offset(obstacle_raw(grid, cell), dx, dy)
}

pub fn is_blocked(grid: &Obstacles, cell: usize) -> bool {
    obstacle_kind(grid, cell) != OBSTACLE_NULL
}

pub fn is_blocked_at(grid: &Obstacles, cell: usize, dx: i32, dy: i32) -> bool {
    obstacle_kind_at(grid, cell, dx, dy) != OBSTACLE_NULL
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn empty_obstacle_section_is_all_walkable() {
        let mut raw = Vec::with_capacity(4 + 6 * 8);
        raw.extend_from_slice(&6u32.to_le_bytes());
        raw.extend_from_slice(&[0u8; 6 * 8]);
        let grid = obstacles_of(&raw).expect("len=0 section 0 should be all walkable");
        for i in 0..(GRID_W * GRID_H) {
            assert!(!is_blocked(&grid, i), "cell {i} unexpectedly blocked");
        }
    }

    #[test]
    #[cfg_attr(any(no_client_data, no_server_data), ignore = "cần data/client và data/server")]
    fn baling_region_101_95_at_521_977_is_walkable() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let srv = manifest.join("../../data/server/maps/两湖区/巴陵县/v_095/101_region_s.dat");
        let cli = manifest.join("../../data/client/maps/两湖区/巴陵县/v_095/101_region_c.dat");
        if !srv.is_file() || !cli.is_file() {
            return;
        }
        let (reg, cell) = locate(52100, 97700);
        assert_eq!(reg, (101, 95));
        for path in [&srv, &cli] {
            let bytes = std::fs::read(path).expect("read region file");
            let grid = obstacles_of(&bytes).expect("obstacles_of");
            assert!(!is_blocked(&grid, cell), "{} blocked at (52100, 97700)", path.display());
        }
    }
}
