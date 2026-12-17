//! Line-delimited JSON protocol between `GameServer` and `Bishop` (`gs_port`, default `5632`).

use serde::{Deserialize, Serialize};

pub const DEFAULT_BISHOP_CLIENT_PORT: u16 = 5622;
pub const DEFAULT_BISHOP_GS_PORT: u16 = 5632;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", content = "data", rename_all = "snake_case")]
pub enum GsToBishop {
    Register {
        server_id: String,
        public_host: String,
        public_port: u16,
        maps: Vec<i32>,
        capacity: u32,
        #[serde(default)]
        auth: String,
    },
    Heartbeat {
        online: u32,
    },
    PermitReply {
        token: String,
        permitted: bool,
        reason: Option<String>,
    },
    PlayerState {
        account: String,
        role: String,
        online: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", content = "data", rename_all = "snake_case")]
pub enum BishopToGs {
    Registered {
        assigned_id: u32,
    },
    PermitPlayerLogin {
        token: String,
        account: String,
        role: String,
        world: i32,
    },
    KickAccount {
        account: String,
    },
}
