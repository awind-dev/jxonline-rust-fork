//! Disk reader for the JX GameServer tree.
//!
//! Virtual paths use the game's form, `\settings\Skills.txt`. The server
//! build keeps those files loose under `data/server` and does not open paks.

mod ini;
mod obstacle;
mod tab;
mod text;
mod vfs;

pub use ini::IniFile;
pub use obstacle::{
    is_blocked, is_blocked_at, is_half_diagonal_type, locate, locate_with_offset, obstacle_kind,
    obstacle_kind_at, obstacle_raw, obstacle_type, obstacles_of, raw_obstacle_kind,
    raw_obstacle_kind_at_offset, raw_obstacle_type, Obstacles, OBSTACLE_FLY, OBSTACLE_JUMP,
    OBSTACLE_JUMP_FLY, OBSTACLE_NORMAL, OBSTACLE_NULL, OBSTACLE_TYPE_EMPTY, OBSTACLE_TYPE_FULL,
    OBSTACLE_TYPE_LB, OBSTACLE_TYPE_LT, OBSTACLE_TYPE_RB, OBSTACLE_TYPE_RT,
};
pub use tab::TabFile;
pub use text::{decode_gbk, decode_text_utf8_first, encode_gbk};
pub use vfs::{normalize, DataError, DataRoot};
