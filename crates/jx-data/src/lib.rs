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
pub use obstacle::{is_blocked, locate, obstacles_of, Obstacles};
pub use tab::TabFile;
pub use text::{decode_gbk, encode_gbk};
pub use vfs::{normalize, DataError, DataRoot};
