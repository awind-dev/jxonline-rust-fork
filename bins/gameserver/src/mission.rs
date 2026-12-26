//! Mission & TimerTask engine mirroring:
//! - `original-jxonline-minhphung/shared/Core/Src/KTaskFuns.cpp` (`KTimerTaskFun`)
//! - `original-jxonline-minhphung/shared/Core/Src/KMission.{h,cpp}` (`KMission`)
//! - `original-jxonline-minhphung/shared/Core/Src/KMissionArray.h` (`KMissionArray`)

use std::collections::HashMap;

use jx_data::DataRoot;

pub const MAX_MISSION_VALUE_COUNT: usize = 100;
pub const MAX_TIMER_PERMISSION: usize = 3;

/// Identifier for a participant inside a `Mission`.
/// Extensible to `Bot(u32)` when the bot subsystem is re-introduced.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ParticipantId {
    Player(String),
}

impl ParticipantId {
    pub fn as_player(&self) -> Option<&str> {
        match self {
            Self::Player(acct) => Some(acct.as_str()),
        }
    }
}

/// Mirrors `TMissionPlayerInfo` in `KMission.h`.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct MissionMember {
    pub participant: ParticipantId,
    pub group: u8,
    pub join_time: u64,
    pub param1: i32,
    pub param2: i32,
}

/// One active timer slot inside a `Mission` (up to `MAX_TIMER_PERMISSION = 3`).
#[derive(Clone, Debug)]
pub struct MissionTimer {
    pub timer_id: u32,
    pub interval_frames: u64,
    pub rest_frames: u64,
}

/// Emitted when a mission timer hits 0 frames and needs its `OnTimer()` Lua callback invoked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissionTimerFire {
    pub world_id: i32,
    pub mission_id: u32,
    pub timer_id: u32,
}

/// Mirrors `KMission` in `KMission.{h,cpp}`.
#[derive(Clone, Debug)]
pub struct Mission {
    pub mission_id: u32,
    pub values: [i32; MAX_MISSION_VALUE_COUNT],
    pub strings: HashMap<i32, String>,
    /// Slot-stable member list mirroring `KLinkArrayTemplate<TMissionPlayerInfo, 1200u>`:
    /// removing a member frees its slot (`None`) without shifting other members' `MSDIdx`.
    pub members: Vec<Option<MissionMember>>,
    pub timers: [Option<MissionTimer>; MAX_TIMER_PERMISSION],
}

impl Mission {
    pub fn new(mission_id: u32) -> Self {
        Self {
            mission_id,
            values: [0; MAX_MISSION_VALUE_COUNT],
            strings: HashMap::new(),
            members: Vec::new(),
            timers: [None, None, None],
        }
    }

    pub fn get_value(&self, idx: usize) -> i32 {
        self.values.get(idx).copied().unwrap_or(0)
    }

    pub fn set_value(&mut self, idx: usize, val: i32) {
        if let Some(slot) = self.values.get_mut(idx) {
            *slot = val;
        }
    }

    pub fn get_string(&self, idx: i32) -> &str {
        self.strings.get(&idx).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn set_string(&mut self, idx: i32, val: String) {
        self.strings.insert(idx, val);
    }

    /// Adds a participant (or updates its group if already present).
    /// Returns the 1-based member slot index (`MSDIdx`).
    pub fn add_member(&mut self, participant: ParticipantId, group: u8, now: u64) -> usize {
        if let Some(pos) = self
            .members
            .iter()
            .position(|slot| slot.as_ref().is_some_and(|m| m.participant == participant))
        {
            if let Some(m) = self.members[pos].as_mut() {
                m.group = group;
            }
            return pos + 1;
        }
        let member = MissionMember {
            participant,
            group,
            join_time: now,
            param1: 0,
            param2: 0,
        };
        if let Some(hole) = self.members.iter().position(|slot| slot.is_none()) {
            self.members[hole] = Some(member);
            return hole + 1;
        }
        self.members.push(Some(member));
        self.members.len()
    }

    pub fn remove_member(&mut self, participant: &ParticipantId) -> bool {
        if let Some(pos) = self
            .members
            .iter()
            .position(|slot| slot.as_ref().is_some_and(|m| &m.participant == participant))
        {
            self.members[pos] = None;
            true
        } else {
            false
        }
    }

    /// Returns 1-based `MSDIdx` or 0 if not in the mission.
    pub fn find_member(&self, participant: &ParticipantId) -> usize {
        self.members
            .iter()
            .position(|slot| slot.as_ref().is_some_and(|m| &m.participant == participant))
            .map(|i| i + 1)
            .unwrap_or(0)
    }

    /// Mirrors `GetMSPlayerCount(nMissionId, nGroupId)`. `group == 0` counts everyone.
    pub fn count_members(&self, group: u8) -> usize {
        self.members
            .iter()
            .flatten()
            .filter(|m| group == 0 || m.group == group)
            .count()
    }

    /// Mirrors `GetNextPlayer(nMissionId, nIdx, nGroupId)`.
    /// Takes 0-based/previous 1-based index `after_idx`, returns `(next_1based_idx, participant)`.
    pub fn next_member(&self, after_idx: usize, group: u8) -> Option<(usize, &MissionMember)> {
        for (i, slot) in self.members.iter().enumerate().skip(after_idx) {
            if let Some(m) = slot.as_ref() {
                if group == 0 || m.group == group {
                    return Some((i + 1, m));
                }
            }
        }
        None
    }

    pub fn members_in_group(&self, group: u8) -> Vec<ParticipantId> {
        self.members
            .iter()
            .flatten()
            .filter(|m| group == 0 || m.group == group)
            .map(|m| m.participant.clone())
            .collect()
    }

    pub fn set_param(&mut self, msd_idx: usize, param_idx: i32, val: i32) {
        if let Some(Some(m)) = msd_idx.checked_sub(1).and_then(|i| self.members.get_mut(i)) {
            match param_idx {
                1 => m.param1 = val,
                2 => m.param2 = val,
                _ => {}
            }
        }
    }

    /// Mirrors `StartMissionTimer(nMissionId, nTimerId, nTimeInterval)` (`0x08149e30`).
    /// `timer_id` is masked with `0xffff` matching `jx_linux_y`.
    pub fn start_timer(&mut self, timer_id: u32, interval_frames: u64) -> bool {
        let tid = timer_id & 0xffff;
        if interval_frames == 0 {
            return self.stop_timer(tid);
        }
        if let Some(slot) = self
            .timers
            .iter_mut()
            .find(|t| t.as_ref().is_some_and(|x| x.timer_id == tid))
        {
            *slot = Some(MissionTimer {
                timer_id: tid,
                interval_frames,
                rest_frames: interval_frames,
            });
            return true;
        }
        if let Some(slot) = self.timers.iter_mut().find(|t| t.is_none()) {
            *slot = Some(MissionTimer {
                timer_id: tid,
                interval_frames,
                rest_frames: interval_frames,
            });
            return true;
        }
        false
    }

    /// Mirrors `StopMissionTimer` (`0x0814a170`). `timer_id` masked with `0xffff`.
    pub fn stop_timer(&mut self, timer_id: u32) -> bool {
        let tid = timer_id & 0xffff;
        if let Some(slot) = self
            .timers
            .iter_mut()
            .find(|t| t.as_ref().is_some_and(|x| x.timer_id == tid))
        {
            *slot = None;
            true
        } else {
            false
        }
    }

    /// Mirrors `LuaGetMissionRestTime` (`0x081467e0`). `timer_id` masked with `0xff`.
    pub fn rest_time(&self, timer_id: u32) -> u64 {
        let tid = timer_id & 0xff;
        self.timers
            .iter()
            .flatten()
            .find(|t| t.timer_id == tid)
            .map(|t| t.rest_frames)
            .unwrap_or(0)
    }
}

/// Manages all active missions keyed by `(world_id, mission_id)` plus loaded mapping tables.
#[derive(Debug, Default)]
pub struct MissionManager {
    pub active: HashMap<(i32, u32), Mission>,
    /// Map-level `SubWorld.m_MissionArray.m_MissionValue[100]` (`LuaGetMissionValue`, `0x0811d730`).
    pub world_values: HashMap<i32, [i32; MAX_MISSION_VALUE_COUNT]>,
    /// Map-level `SubWorld.m_MissionArray.m_szMissionString[100][200]` (`LuaGetMissionString`, `0x0811d5a0`).
    /// Indices are 1-based (`1..=100`).
    pub world_strings: HashMap<i32, HashMap<i32, String>>,
    pub timer_scripts: HashMap<u32, String>,
    pub mission_scripts: HashMap<u32, String>,
}

impl MissionManager {
    pub fn load(root: &mut DataRoot) -> Self {
        Self {
            active: HashMap::new(),
            world_values: HashMap::new(),
            world_strings: HashMap::new(),
            timer_scripts: load_id_script_table(root, r"\settings\TimerTask.txt"),
            mission_scripts: load_id_script_table(root, r"\settings\task\missions.txt"),
        }
    }

    /// Mirrors `LuaInitMission` (`0x08146490`): returns `true` if newly opened,
    /// `false` if already open (does NOT overwrite an active mission).
    pub fn open(&mut self, world_id: i32, mission_id: u32) -> bool {
        let key = (world_id, mission_id);
        if self.active.contains_key(&key) {
            return false;
        }
        self.active.insert(key, Mission::new(mission_id));
        true
    }

    /// Mirrors `LuaSetMissionValue` (`0x0811d7c0`): allows `0 <= idx < 100`.
    pub fn set_world_value(&mut self, world_id: i32, idx: usize, val: i32) {
        if idx >= MAX_MISSION_VALUE_COUNT {
            return;
        }
        let arr = self
            .world_values
            .entry(world_id)
            .or_insert([0; MAX_MISSION_VALUE_COUNT]);
        arr[idx] = val;
    }

    /// Mirrors `LuaGetMissionValue` (`0x0811d730`): returns `0` for `idx == 0` or `idx >= 100`.
    pub fn get_world_value(&self, world_id: i32, idx: usize) -> i32 {
        if idx == 0 || idx >= MAX_MISSION_VALUE_COUNT {
            return 0;
        }
        self.world_values
            .get(&world_id)
            .map(|a| a[idx])
            .unwrap_or(0)
    }

    /// Mirrors `LuaSetMissionString` (`0x0811d650`): 1-based `1..=100`, max 200 bytes.
    pub fn set_world_string(&mut self, world_id: i32, idx: i32, val: String) {
        if !(1..=MAX_MISSION_VALUE_COUNT as i32).contains(&idx) {
            return;
        }
        let mut s = val;
        if s.len() > 200 {
            let mut end = 200;
            while !s.is_char_boundary(end) {
                end -= 1;
            }
            s.truncate(end);
        }
        self.world_strings
            .entry(world_id)
            .or_default()
            .insert(idx, s);
    }

    /// Mirrors `LuaGetMissionString` (`0x0811d5a0`): 1-based `1..=100`.
    pub fn get_world_string(&self, world_id: i32, idx: i32) -> &str {
        if !(1..=MAX_MISSION_VALUE_COUNT as i32).contains(&idx) {
            return "";
        }
        self.world_strings
            .get(&world_id)
            .and_then(|m| m.get(&idx))
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    pub fn close(&mut self, world_id: i32, mission_id: u32) -> Option<Mission> {
        self.active.remove(&(world_id, mission_id))
    }

    pub fn get(&self, world_id: i32, mission_id: u32) -> Option<&Mission> {
        self.active.get(&(world_id, mission_id))
    }

    pub fn get_mut(&mut self, world_id: i32, mission_id: u32) -> Option<&mut Mission> {
        self.active.get_mut(&(world_id, mission_id))
    }

    pub fn remove_player_everywhere(&mut self, acct: &str) {
        let pid = ParticipantId::Player(acct.to_string());
        for m in self.active.values_mut() {
            m.remove_member(&pid);
        }
    }

    /// Advances all mission timers by 1 frame (18 FPS) and returns those that fired.
    /// Fired timers automatically re-arm to `interval_frames` (matching `KTimerTaskFun::Activate`).
    pub fn tick(&mut self) -> Vec<MissionTimerFire> {
        let mut fired = Vec::new();
        for (&(world_id, mission_id), m) in &mut self.active {
            for slot in &mut m.timers {
                let Some(timer) = slot.as_mut() else {
                    continue;
                };
                if timer.rest_frames > 0 {
                    timer.rest_frames -= 1;
                }
                if timer.rest_frames == 0 {
                    fired.push(MissionTimerFire {
                        world_id,
                        mission_id,
                        timer_id: timer.timer_id,
                    });
                    timer.rest_frames = timer.interval_frames;
                }
            }
        }
        fired
    }
}

/// Parses a two-column tab-separated file (`ID\tSCRIPT`), handling UTF-8 BOM or GBK bytes.
pub fn load_id_script_table(root: &mut DataRoot, vpath: &str) -> HashMap<u32, String> {
    let mut out = HashMap::new();
    let Ok(bytes) = root.read(vpath) else {
        return out;
    };
    let text = String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    for line in text.lines().skip(1) {
        let mut cols = line.split('\t');
        let Some(id_s) = cols.next().map(str::trim) else {
            continue;
        };
        let Some(script_s) = cols.next().map(str::trim) else {
            continue;
        };
        let Ok(id) = id_s.parse::<u32>() else {
            continue;
        };
        if !script_s.is_empty() {
            out.insert(id, script_s.replace('/', "\\"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mission_lifecycle_values_groups_and_timers() {
        let mut mgr = MissionManager::default();
        assert!(mgr.open(53, 10));
        // Opening an already-open mission returns false and preserves state (`LuaInitMission`).
        let m = mgr.get_mut(53, 10).unwrap();
        m.set_value(1, 42);
        assert!(!mgr.open(53, 10));
        assert_eq!(mgr.get(53, 10).unwrap().get_value(1), 42);

        mgr.set_world_value(53, 1, 99);
        assert_eq!(mgr.get_world_value(53, 1), 99);
        assert_eq!(mgr.get_world_value(53, 0), 0); // slot 0 ignored per `LuaGetMissionValue`
        assert_eq!(mgr.get_world_value(53, 100), 0);

        let m = mgr.get_mut(53, 10).unwrap();
        m.set_string(0, "test".into());
        assert_eq!(m.get_string(0), "test");

        let idx1 = m.add_member(ParticipantId::Player("a".into()), 1, 100);
        let idx2 = m.add_member(ParticipantId::Player("b".into()), 2, 101);
        let idx3 = m.add_member(ParticipantId::Player("c".into()), 1, 102);
        assert_eq!((idx1, idx2, idx3), (1, 2, 3));
        assert_eq!(m.count_members(0), 3);
        assert_eq!(m.count_members(1), 2);
        assert_eq!(m.count_members(2), 1);

        let (n1, p1) = m.next_member(0, 1).unwrap();
        assert_eq!(n1, 1);
        assert_eq!(p1.participant.as_player(), Some("a"));
        let (n2, p2) = m.next_member(n1, 1).unwrap();
        assert_eq!(n2, 3);
        assert_eq!(p2.participant.as_player(), Some("c"));
        assert!(m.next_member(n2, 1).is_none());

        assert!(m.start_timer(20, 3));
        assert!(m.start_timer(21, 5));
        assert!(m.start_timer(22, 7));
        assert!(!m.start_timer(23, 9)); // MAX_TIMER_PERMISSION = 3
        assert_eq!(m.rest_time(20), 3);

        assert!(mgr.tick().is_empty());
        assert!(mgr.tick().is_empty());
        let fired = mgr.tick();
        assert_eq!(
            fired,
            vec![MissionTimerFire {
                world_id: 53,
                mission_id: 10,
                timer_id: 20,
            }]
        );
        // Re-armed automatically.
        assert_eq!(mgr.get(53, 10).unwrap().rest_time(20), 3);

        mgr.remove_player_everywhere("b");
        assert_eq!(mgr.get(53, 10).unwrap().count_members(0), 2);
        // Slot-stable MSDIdx (`KLinkArrayTemplate`): removing "b" (slot 2) keeps "c" at slot 3.
        assert_eq!(
            mgr.get(53, 10)
                .unwrap()
                .find_member(&ParticipantId::Player("c".into())),
            3
        );
        // Next added member reuses freed slot 2.
        let idx4 = mgr
            .get_mut(53, 10)
            .unwrap()
            .add_member(ParticipantId::Player("d".into()), 2, 103);
        assert_eq!(idx4, 2);

        mgr.set_world_string(53, 1, "hello".into());
        assert_eq!(mgr.get_world_string(53, 1), "hello");
        mgr.set_world_string(53, 0, "ignored".into());
        assert_eq!(mgr.get_world_string(53, 0), "");
        mgr.set_world_string(53, 101, "ignored".into());
        assert_eq!(mgr.get_world_string(53, 101), "");
        assert!(mgr.close(53, 10).is_some());
        assert!(mgr.get(53, 10).is_none());
    }

    #[test]
    #[cfg_attr(no_server_data, ignore = "cần data/server")]
    fn loads_real_timer_task_and_missions_tables() {
        let root_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("server");
        if !root_dir.exists() {
            return;
        }
        let mut root = DataRoot::open(&root_dir).expect("open data/server");
        let mgr = MissionManager::load(&mut root);
        assert!(mgr.timer_scripts.contains_key(&1));
        assert!(mgr.timer_scripts.contains_key(&20));
        assert!(mgr.mission_scripts.contains_key(&1));
        assert!(mgr.mission_scripts.contains_key(&10));
    }
}
