//! Line-delimited JSON RPC protocol between GameServer/Bishop and Goddess.

use serde::{Deserialize, Serialize};

use crate::schema::{RoleData, RoleSummary};

/// Number of ranking boards. Their IDs are `1..=LADDER_COUNT` (`KLadder.h`).
pub const LADDER_COUNT: usize = 25;

/// One line of a ranking board (`TRoleList`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LadderEntry {
    pub name: String,
    pub value: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", content = "data", rename_all = "snake_case")]
pub enum Request {
    Hello {
        token: String,
    },
    Ping,
    AuthAccount {
        account: String,
        password: String,
    },
    GetRoleList {
        account: String,
    },
    CreateRole {
        role: Box<RoleData>,
        crc32: u32,
    },
    LoadRole {
        name: String,
        lock_owner: String,
    },
    SaveRole {
        role: Box<RoleData>,
        crc32: u32,
        lock_owner: String,
        unlock: bool,
    },
    DeleteRole {
        account: String,
        name: String,
    },
    UnlockRole {
        name: String,
        lock_owner: String,
    },
    UnlockAll {
        lock_owner: String,
    },
    GetLadder,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", content = "data", rename_all = "snake_case")]
pub enum Response {
    Ok,
    Pong {
        role_count: usize,
        account_count: usize,
        locked_count: usize,
    },
    Auth {
        created: bool,
        roles: Vec<RoleSummary>,
    },
    RoleList {
        roles: Vec<RoleSummary>,
    },
    Role {
        role: Box<RoleData>,
    },
    /// The board with ID `n` is `boards[n - 1]`.
    Ladder {
        boards: Vec<Vec<LadderEntry>>,
    },
    Error {
        code: String,
        message: String,
    },
}
