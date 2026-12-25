//! Atomic JSON role & account persistence backing the `goddess` daemon.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use jx_role::net::constant_time_eq;
use jx_role::{
    role_crc32, AccountRecord, LadderEntry, Request, Response, RoleData, RoleSummary, MAX_ROLES_PER_ACCOUNT,
};
use serde::Serialize;

use crate::ladder;

const LOCK_TTL: Duration = Duration::from_secs(300);
const MAX_BACKUPS: usize = 5;
/// Places in the level ranking (`LEVELSTATNUM`).
const LEVEL_STAT_NUM: usize = 1000;

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);
const HASH_PREFIX: &str = "$argon2";

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

/// Verify against an Argon2id hash, or a legacy plaintext value (migrated on next login).
pub fn verify_password(stored: &str, password: &str) -> bool {
    if stored.starts_with(HASH_PREFIX) {
        let Ok(parsed) = PasswordHash::new(stored) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    } else {
        !stored.is_empty() && constant_time_eq(stored.as_bytes(), password.as_bytes())
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub fn safe_filename(key: &str) -> String {
    let prefix: String = key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(24)
        .collect();
    let stem = if prefix.is_empty() { "entry" } else { prefix.as_str() };
    let hash = fnv1a_64(key.as_bytes());
    format!("{stem}_{hash:016x}.json")
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(value)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.tmp.{}.{seq}", std::process::id()));
    {
        let mut file = File::create(&tmp)?;
        file.write_all(&json)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

struct LockEntry {
    owner: String,
    expires_at: Instant,
}

pub struct RoleStore {
    root: PathBuf,
    accounts: HashMap<String, AccountRecord>,
    roles: HashMap<String, RoleData>,
    locks: HashMap<String, LockEntry>,
    dirty_since_backup: bool,
    ladder: Vec<Vec<LadderEntry>>,
}

impl RoleStore {
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        let acct_dir = root.join("accounts");
        let role_dir = root.join("roles");
        let backup_dir = root.join("backups");
        fs::create_dir_all(&acct_dir)?;
        fs::create_dir_all(&role_dir)?;
        fs::create_dir_all(&backup_dir)?;

        let mut accounts = HashMap::new();
        for entry in fs::read_dir(&acct_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let bytes = fs::read(&path)?;
            match serde_json::from_slice::<AccountRecord>(&bytes) {
                Ok(mut rec) => {
                    rec.account = rec.account.to_ascii_lowercase();
                    accounts.insert(rec.account.clone(), rec);
                }
                Err(err) => {
                    eprintln!("goddess: ignoring malformed account file {}: {err}", path.display());
                }
            }
        }

        let mut roles = HashMap::new();
        for entry in fs::read_dir(&role_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let bytes = fs::read(&path)?;
            match serde_json::from_slice::<RoleData>(&bytes) {
                Ok(mut role) => {
                    role.account = role.account.to_ascii_lowercase();
                    let acct = accounts
                        .entry(role.account.clone())
                        .or_insert_with(|| AccountRecord {
                            account: role.account.clone(),
                            password: String::new(),
                            roles: Vec::new(),
                        });
                    if !acct.roles.contains(&role.name) {
                        acct.roles.push(role.name.clone());
                    }
                    roles.insert(role.name.clone(), role);
                }
                Err(err) => {
                    eprintln!("goddess: ignoring malformed role file {}: {err}", path.display());
                }
            }
        }

        // Remove stale role references if a role file is missing on disk.
        for acct in accounts.values_mut() {
            acct.roles.retain(|r| roles.contains_key(r));
        }

        Ok(Self {
            root,
            accounts,
            roles,
            locks: HashMap::new(),
            dirty_since_backup: false,
            ladder: Vec::new(),
        })
    }

    fn vip_profile(acct_key: &str) -> Option<(&'static str, u8, i32)> {
        match acct_key {
            "thieulam" => Some(("少林派", 0, 0)),
            "thienvuong" => Some(("天王帮", 0, 0)),
            "duongmon" | "gm" | "vip" => Some(("唐门", 1, 0)),
            "ngudoc" => Some(("五毒教", 1, 0)),
            "ngami" | "nu" | "gm_nu" | "vip_nu" => Some(("峨嵋派", 2, 1)),
            "thuyyen" => Some(("翠烟门", 2, 1)),
            "caibang" => Some(("丐帮", 3, 0)),
            "thiennhan" => Some(("天忍教", 3, 0)),
            "vodang" => Some(("武当派", 4, 0)),
            "conlon" => Some(("昆仑派", 4, 0)),
            _ => None,
        }
    }

    /// Pre-seed one Lv.150 VIP test account (password `1234`) for each of the 10 sects.
    pub fn seed_ten_sect_accounts(&mut self) {
        const SECT_ACCOUNTS: [&str; 10] = [
            "thieulam",
            "thienvuong",
            "duongmon",
            "ngudoc",
            "ngami",
            "thuyyen",
            "caibang",
            "thiennhan",
            "vodang",
            "conlon",
        ];
        for acct_key in SECT_ACCOUNTS {
            if !self.accounts.contains_key(acct_key) {
                let rec = AccountRecord {
                    account: acct_key.to_string(),
                    password: hash_password("1234").unwrap_or_default(),
                    roles: Vec::new(),
                };
                if write_json_atomic(&self.account_path(acct_key), &rec).is_ok() {
                    self.accounts.insert(acct_key.to_string(), rec);
                }
            }
            self.ensure_vip_default_role(acct_key);
        }
    }

    fn ensure_vip_default_role(&mut self, acct_key: &str) {
        let Some((faction, series, sex)) = Self::vip_profile(acct_key) else {
            return;
        };
        let Some(acct) = self.accounts.get(acct_key).cloned() else {
            return;
        };
        if !acct.roles.is_empty() {
            // Repair previously created sect roles if faction/series didn't match their sect.
            if let Some(first_name) = acct.roles.first() {
                let role_path = self.role_path(first_name);
                if let Some(role) = self.roles.get_mut(first_name) {
                    if role.faction != faction || role.series != series || role.sex != sex {
                        role.faction = faction.to_string();
                        role.series = series;
                        role.sex = sex;
                        role.saved_at_unix = unix_now();
                        let _ = write_json_atomic(&role_path, role);
                        self.dirty_since_backup = true;
                    }
                }
            }
            return;
        }
        let mut chars = acct_key.chars();
        let role_name = match chars.next() {
            Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
            None => return,
        };
        if self.roles.contains_key(&role_name) {
            return;
        }
        let mut role = jx_role::starter_role_data(acct_key, &role_name, series, sex, 53);
        role.level = 150;
        role.faction = faction.to_string();
        role.cash = 100_000_000;
        role.saved_at_unix = unix_now();
        if write_json_atomic(&self.role_path(&role_name), &role).is_err() {
            return;
        }
        let mut updated_acct = acct;
        updated_acct.roles.push(role_name.clone());
        if write_json_atomic(&self.account_path(acct_key), &updated_acct).is_err() {
            let _ = fs::remove_file(self.role_path(&role_name));
            return;
        }
        self.accounts.insert(acct_key.to_string(), updated_acct);
        self.roles.insert(role_name, role);
        self.dirty_since_backup = true;
    }

    /// Gives the best characters their place in the world ranking: highest level first, then most
    /// EXP (`CDBBackup::ListSort`). Like `SaveStatInfo`, this runs once at startup, and a
    /// character outside the ranking keeps the place it had.
    pub fn update_world_ranking(&mut self) {
        let mut order: Vec<&mut RoleData> = self.roles.values_mut().collect();
        order.sort_by(|a, b| ladder::by_level(a, b));
        for (i, role) in order.into_iter().take(LEVEL_STAT_NUM).enumerate() {
            role.world_stat = i as i32 + 1;
        }
    }

    /// Rebuilds the ranking boards from all saved characters, online or not.
    pub fn update_ladder(&mut self) {
        self.ladder = ladder::boards(self.roles.values());
    }

    pub fn counts(&self) -> (usize, usize) {
        (self.accounts.len(), self.roles.len())
    }

    fn account_path(&self, acct_key: &str) -> PathBuf {
        self.root.join("accounts").join(safe_filename(acct_key))
    }

    fn role_path(&self, role_name: &str) -> PathBuf {
        self.root.join("roles").join(safe_filename(role_name))
    }

    fn prune_expired_locks(&mut self) {
        let now = Instant::now();
        self.locks.retain(|_, lock| lock.expires_at > now);
    }

    fn summaries_for(&self, acct_key: &str) -> Vec<RoleSummary> {
        let Some(acct) = self.accounts.get(acct_key) else {
            return Vec::new();
        };
        acct.roles
            .iter()
            .filter_map(|name| self.roles.get(name).map(RoleData::summary))
            .collect()
    }

    fn err(code: &str, message: impl Into<String>) -> Response {
        Response::Error {
            code: code.to_string(),
            message: message.into(),
        }
    }

    pub fn handle(&mut self, req: Request) -> Response {
        self.prune_expired_locks();
        match req {
            Request::Ping => Response::Pong {
                role_count: self.roles.len(),
                account_count: self.accounts.len(),
                locked_count: self.locks.len(),
            },
            Request::Hello { .. } => Response::Ok,
            Request::AuthAccount { account, password } => {
                let acct_key = account.trim().to_ascii_lowercase();
                if acct_key.is_empty() {
                    return Self::err("invalid_account", "account cannot be empty");
                }
                if acct_key.len() > 64 || acct_key.chars().any(|c| c.is_control() || c.is_whitespace()) {
                    return Self::err("invalid_account", "invalid account name");
                }
                if password.is_empty() || password.len() > 128 {
                    return Self::err("invalid_password", "invalid password length");
                }
                let created = if let Some(existing) = self.accounts.get(&acct_key) {
                    if !verify_password(&existing.password, &password) {
                        return Self::err("password", "wrong password");
                    }
                    if !existing.password.starts_with(HASH_PREFIX) {
                        if let Ok(hashed) = hash_password(&password) {
                            let mut updated = existing.clone();
                            updated.password = hashed;
                            if write_json_atomic(&self.account_path(&acct_key), &updated).is_ok() {
                                self.accounts.insert(acct_key.clone(), updated);
                            }
                        }
                    }
                    false
                } else {
                    let hashed = match hash_password(&password) {
                        Ok(h) => h,
                        Err(e) => return Self::err("hash_error", e),
                    };
                    let rec = AccountRecord {
                        account: acct_key.clone(),
                        password: hashed,
                        roles: Vec::new(),
                    };
                    if let Err(e) = write_json_atomic(&self.account_path(&acct_key), &rec) {
                        return Self::err("io_error", e.to_string());
                    }
                    self.accounts.insert(acct_key.clone(), rec);
                    self.dirty_since_backup = true;
                    true
                };
                Response::Auth { created, roles: self.summaries_for(&acct_key) }
            }
            Request::GetRoleList { account } => {
                let acct_key = account.trim().to_ascii_lowercase();
                Response::RoleList {
                    roles: self.summaries_for(&acct_key),
                }
            }
            Request::CreateRole { mut role, crc32 } => {
                if role_crc32(&role) != crc32 {
                    return Self::err("crc_mismatch", "CreateRole CRC32 mismatch");
                }
                let role_name = role.name.trim().to_string();
                if role_name.is_empty() || role_name.chars().count() > 32 {
                    return Self::err("invalid_role", "invalid role name length");
                }
                role.name = role_name.clone();
                role.account = role.account.trim().to_ascii_lowercase();
                let acct_key = role.account.clone();

                let Some(acct) = self.accounts.get(&acct_key) else {
                    return Self::err("no_account", "account does not exist");
                };
                if self.roles.contains_key(&role_name) {
                    return Self::err("role_exists", "role name already exists");
                }
                if acct.roles.len() >= MAX_ROLES_PER_ACCOUNT {
                    return Self::err("role_limit", "account already has maximum roles");
                }

                role.saved_at_unix = unix_now();
                if let Err(e) = write_json_atomic(&self.role_path(&role_name), &role) {
                    return Self::err("io_error", e.to_string());
                }

                let mut updated_acct = acct.clone();
                updated_acct.roles.push(role_name.clone());
                if let Err(e) = write_json_atomic(&self.account_path(&acct_key), &updated_acct) {
                    let _ = fs::remove_file(self.role_path(&role_name));
                    return Self::err("io_error", e.to_string());
                }

                self.accounts.insert(acct_key, updated_acct);
                self.roles.insert(role_name, *role);
                self.dirty_since_backup = true;
                Response::Ok
            }
            Request::LoadRole { name, lock_owner } => {
                let Some(role) = self.roles.get(&name).cloned() else {
                    return Self::err("not_found", "role not found");
                };
                if let Some(lock) = self.locks.get(&name) {
                    if lock.owner != lock_owner {
                        return Self::err("role_locked", format!("locked by {}", lock.owner));
                    }
                }
                self.locks.insert(
                    name,
                    LockEntry {
                        owner: lock_owner,
                        expires_at: Instant::now() + LOCK_TTL,
                    },
                );
                Response::Role {
                    role: Box::new(role),
                }
            }
            Request::SaveRole {
                mut role,
                crc32,
                lock_owner,
                unlock,
            } => {
                if role_crc32(&role) != crc32 {
                    return Self::err("crc_mismatch", "SaveRole CRC32 mismatch");
                }
                if !self.roles.contains_key(&role.name) {
                    return Self::err("not_found", "role not found");
                }
                if let Some(lock) = self.locks.get(&role.name) {
                    if lock.owner != lock_owner {
                        return Self::err("role_locked", format!("locked by {}", lock.owner));
                    }
                }
                role.account = role.account.trim().to_ascii_lowercase();
                role.saved_at_unix = unix_now();
                if let Err(e) = write_json_atomic(&self.role_path(&role.name), &role) {
                    return Self::err("io_error", e.to_string());
                }
                if unlock {
                    self.locks.remove(&role.name);
                } else {
                    self.locks.insert(
                        role.name.clone(),
                        LockEntry {
                            owner: lock_owner,
                            expires_at: Instant::now() + LOCK_TTL,
                        },
                    );
                }
                self.roles.insert(role.name.clone(), *role);
                self.dirty_since_backup = true;
                Response::Ok
            }
            Request::DeleteRole { account, name } => {
                if self.locks.contains_key(&name) {
                    return Self::err("role_locked", "cannot delete locked role");
                }
                let acct_key = account.trim().to_ascii_lowercase();
                let Some(role) = self.roles.get(&name) else {
                    return Self::err("not_found", "role not found");
                };
                if role.account != acct_key {
                    return Self::err("forbidden", "role belongs to another account");
                }
                if let Some(acct) = self.accounts.get(&acct_key).cloned() {
                    let mut updated = acct;
                    updated.roles.retain(|r| r != &name);
                    if let Err(e) = write_json_atomic(&self.account_path(&acct_key), &updated) {
                        return Self::err("io_error", e.to_string());
                    }
                    self.accounts.insert(acct_key, updated);
                }
                let _ = fs::remove_file(self.role_path(&name));
                self.roles.remove(&name);
                self.dirty_since_backup = true;
                Response::Ok
            }
            Request::UnlockRole { name, lock_owner } => {
                if self
                    .locks
                    .get(&name)
                    .is_some_and(|lock| lock.owner == lock_owner)
                {
                    self.locks.remove(&name);
                }
                Response::Ok
            }
            Request::GetLadder => Response::Ladder { boards: self.ladder.clone() },
            Request::UnlockAll { lock_owner } => {
                self.locks.retain(|_, lock| lock.owner != lock_owner);
                Response::Ok
            }
        }
    }

    pub fn backup_snapshot(&mut self) -> io::Result<Option<PathBuf>> {
        if !self.dirty_since_backup {
            return Ok(None);
        }
        let backups_root = self.root.join("backups");
        let ts = unix_now();
        let snap_dir = backups_root.join(format!("snap-{ts}"));
        let acct_dst = snap_dir.join("accounts");
        let role_dst = snap_dir.join("roles");
        fs::create_dir_all(&acct_dst)?;
        fs::create_dir_all(&role_dst)?;

        for (acct_key, acct) in &self.accounts {
            write_json_atomic(&acct_dst.join(safe_filename(acct_key)), acct)?;
        }
        for (role_name, role) in &self.roles {
            write_json_atomic(&role_dst.join(safe_filename(role_name)), role)?;
        }
        self.dirty_since_backup = false;

        let mut snaps: Vec<String> = fs::read_dir(&backups_root)?
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.starts_with("snap-").then_some(name)
            })
            .collect();
        snaps.sort();
        while snaps.len() > MAX_BACKUPS {
            let oldest = snaps.remove(0);
            let _ = fs::remove_dir_all(backups_root.join(oldest));
        }
        Ok(Some(snap_dir))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use jx_role::{ItemData, MagicLineData, SkillData, EQUIP_SLOTS, SCHEMA_VERSION};

    use super::*;

    fn temp_db(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "jx_goddess_test_{tag}_{}_{}",
            std::process::id(),
            TMP_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn make_role(account: &str, name: &str) -> RoleData {
        RoleData {
            version: SCHEMA_VERSION,
            name: name.into(),
            account: account.into(),
            world: 53,
            x: 51456,
            y: 100480,
            rev_pos: (53, 0),
            series: 1,
            sex: 0,
            level: 1,
            exp: 0,
            next_exp: 100,
            life: 41,
            life_max: 41,
            mana: 38,
            mana_max: 38,
            stamina: 100,
            stamina_max: 100,
            strength: 20,
            dexterity: 35,
            vitality: 20,
            energy: 25,
            attr_points: 0,
            skill_points: 0,
            faction: String::new(),
            camp: 0,
            cur_camp: 0,
            rank: 0,
            cash: 0,
            fight_state: 0,
            pk_mode: 0,
            pk_value: 0,
            horse: false,
            skills: vec![SkillData { id: 53, level: 1, exp: 0 }],
            tasks: BTreeMap::new(),
            task_temps: BTreeMap::new(),
            event_items: BTreeMap::new(),
            notes: vec![],
            equipped: [const { None }; EQUIP_SLOTS],
            bag: vec![],
            store_box: vec![],
            store_cash: 0,
            portals: 5,
            quick_potions: [None; jx_role::QUICK_SLOTS],
            lead_level: 1,
            lead_exp: 0,
            skill_states: vec![],
            stations: vec![],
            waypoints: vec![],
            timer_task_id: 0,
            timer_rest_frames: 0,
            world_stat: 0,
            saved_at_unix: 0,
        }
    }

    #[test]
    fn persists_accounts_roles_items_and_enforces_limit_across_reopen() {
        let dir = temp_db("persist");
        {
            let mut store = RoleStore::open(&dir).unwrap();
            assert!(matches!(
                store.handle(Request::AuthAccount {
                    account: "Huy".into(),
                    password: "secret".into(),
                }),
                Response::Auth { created: true, .. }
            ));
            assert!(matches!(
                store.handle(Request::AuthAccount {
                    account: "huy".into(),
                    password: "wrong".into(),
                }),
                Response::Error { ref code, .. } if code == "password"
            ));

            for rname in ["Huy1", "Huy2", "Huy3"] {
                let role = make_role("huy", rname);
                let crc = role_crc32(&role);
                assert!(matches!(
                    store.handle(Request::CreateRole {
                        role: Box::new(role),
                        crc32: crc,
                    }),
                    Response::Ok
                ));
            }

            // 4th role rejected (max 3 per account)
            let extra = make_role("huy", "Huy4");
            let crc = role_crc32(&extra);
            assert!(matches!(
                store.handle(Request::CreateRole {
                    role: Box::new(extra),
                    crc32: crc,
                }),
                Response::Error { ref code, .. } if code == "role_limit"
            ));

            // Duplicate role name on another account rejected
            let _ = store.handle(Request::AuthAccount {
                account: "other".into(),
                password: "p".into(),
            });
            let dup = make_role("other", "Huy1");
            let crc = role_crc32(&dup);
            assert!(matches!(
                store.handle(Request::CreateRole {
                    role: Box::new(dup),
                    crc32: crc,
                }),
                Response::Error { ref code, .. } if code == "role_exists"
            ));

            // Load, mutate with items/tasks/cash, and save+unlock
            let Response::Role { mut role } = store.handle(Request::LoadRole {
                name: "Huy1".into(),
                lock_owner: "gs-1".into(),
            }) else {
                panic!("load failed");
            };
            role.level = 12;
            role.cash = 888;
            role.tasks.insert(33, 10);
            role.equipped[3] = Some(ItemData {
                uid: 99,
                name: "锁子甲".into(),
                genre: 0,
                count: 1,
                detail: 2,
                particular: 0,
                series: 0,
                level: 1,
                req_level: 1,
                req_sex: None,
                req_str: 0,
                req_dex: 0,
                req_vit: 0,
                req_eng: 0,
                req_series: None,
                req_faction: None,
                quality: 1,
                price: 400,
                base_price: 400,
                magic_level_sum: 0,
                icon: r"\spr\item\equip\armor\obj-ma-cloth13-1.spr".into(),
                obj_idx: 23,
                min_dmg: 0,
                max_dmg: 0,
                defense: 90,
                attack_rating_pct: 0,
                durability: 20,
                max_durability: 20,
                width: 2,
                height: 3,
                grid_x: u8::MAX,
                grid_y: u8::MAX,
                grid_tab: 0,
                gold_id: 0,
                ma_levels: [0; 6],
                gold_set_id: 0,
                gold_set_total: 0,
                magic: vec![MagicLineData { attr_id: 85, val: 20, param3: 0 }],
            });
            let crc = role_crc32(&role);
            assert!(matches!(
                store.handle(Request::SaveRole {
                    role,
                    crc32: crc,
                    lock_owner: "gs-1".into(),
                    unlock: true,
                }),
                Response::Ok
            ));
        }

        // Reopen completely fresh RoleStore from disk
        let mut reopened = RoleStore::open(&dir).unwrap();
        assert_eq!(reopened.counts(), (2, 3));
        let Response::Role { role } = reopened.handle(Request::LoadRole {
            name: "Huy1".into(),
            lock_owner: "gs-2".into(),
        }) else {
            panic!("reload failed");
        };
        assert_eq!(role.level, 12);
        assert_eq!(role.cash, 888);
        assert_eq!(role.tasks.get(&33), Some(&10));
        assert_eq!(role.equipped[3].as_ref().unwrap().uid, 99);
        assert_eq!(role.equipped[3].as_ref().unwrap().magic[0].attr_id, 85);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_world_ranking_orders_roles_by_level_then_exp() {
        let dir = temp_db("ranking");
        let mut store = RoleStore::open(&dir).unwrap();
        store.handle(Request::AuthAccount { account: "a".into(), password: "p".into() });
        for (name, level, exp) in [("Low", 5, 900), ("Top", 80, 10), ("Mid", 80, 5)] {
            let role = RoleData { level, exp, ..make_role("a", name) };
            let crc32 = role_crc32(&role);
            assert!(matches!(store.handle(Request::CreateRole { role: Box::new(role), crc32 }), Response::Ok));
        }
        drop(store);

        let mut store = RoleStore::open(&dir).unwrap();
        store.update_world_ranking();
        for (name, place) in [("Top", 1), ("Mid", 2), ("Low", 3)] {
            let req = Request::LoadRole { name: name.into(), lock_owner: "gs".into() };
            let Response::Role { role } = store.handle(req) else { panic!("load {name}") };
            assert_eq!(role.world_stat, place, "{name}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_ladder_is_the_one_of_the_last_update() {
        let dir = temp_db("ladder");
        let mut store = RoleStore::open(&dir).unwrap();
        store.handle(Request::AuthAccount { account: "a".into(), password: "p".into() });
        let role = make_role("a", "Solo");
        let crc32 = role_crc32(&role);
        assert!(matches!(store.handle(Request::CreateRole { role: Box::new(role), crc32 }), Response::Ok));
        let first = |store: &mut RoleStore| -> Vec<String> {
            let Response::Ladder { boards } = store.handle(Request::GetLadder) else { panic!("ladder") };
            boards.first().into_iter().flatten().map(|e| e.name.clone()).collect()
        };
        assert!(first(&mut store).is_empty());
        store.update_ladder();
        assert_eq!(first(&mut store), ["Solo"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn enforces_locks_and_crc32() {
        let dir = temp_db("locks");
        let mut store = RoleStore::open(&dir).unwrap();
        store.handle(Request::AuthAccount {
            account: "a".into(),
            password: "p".into(),
        });
        let role = make_role("a", "Hero");
        let crc = role_crc32(&role);
        store.handle(Request::CreateRole {
            role: Box::new(role.clone()),
            crc32: crc,
        });

        // Owner 1 locks Hero
        assert!(matches!(
            store.handle(Request::LoadRole {
                name: "Hero".into(),
                lock_owner: "gs-1".into(),
            }),
            Response::Role { .. }
        ));
        // Owner 2 blocked while locked
        assert!(matches!(
            store.handle(Request::LoadRole {
                name: "Hero".into(),
                lock_owner: "gs-2".into(),
            }),
            Response::Error { ref code, .. } if code == "role_locked"
        ));
        // Bad CRC rejected
        assert!(matches!(
            store.handle(Request::SaveRole {
                role: Box::new(role.clone()),
                crc32: crc ^ 0x1234,
                lock_owner: "gs-1".into(),
                unlock: false,
            }),
            Response::Error { ref code, .. } if code == "crc_mismatch"
        ));
        // Owner 1 saves and unlocks -> Owner 2 can now load
        assert!(matches!(
            store.handle(Request::SaveRole {
                role: Box::new(role),
                crc32: crc,
                lock_owner: "gs-1".into(),
                unlock: true,
            }),
            Response::Ok
        ));
        assert!(matches!(
            store.handle(Request::LoadRole {
                name: "Hero".into(),
                lock_owner: "gs-2".into(),
            }),
            Response::Role { .. }
        ));

        let _ = fs::remove_dir_all(&dir);
    }
}
