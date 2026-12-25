//! Shared helper of the sect quest tests: one player who runs the real scripts.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use jx_data::DataRoot;

use crate::lua_vm::{run_script, run_script_with_arg, LuaDialog, ScriptPlayerView};
use crate::player::{CharacterStats, PlayerTables};
use crate::quest_guide::parse_newworld_target;
use crate::region::{load_map, LoadedMap};
use crate::world::{load_worlds, WorldState};

/// `None` when `needed` is absent: the maps and scripts of `data/` are not in git.
pub fn data(needed: &[&str]) -> Option<DataRoot> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let root = DataRoot::open(path).ok()?;
    needed.iter().all(|s| root.exists(s)).then_some(root)
}

pub struct Walk {
    pub root: DataRoot,
    pub tables: PlayerTables,
    pub worlds: HashMap<i32, (i32, i32)>,
    pub pv: ScriptPlayerView,
}

impl Walk {
    pub fn new(root: DataRoot, world: i32, series: i32, sex: i32, level: i32) -> Self {
        let tables = PlayerTables::load(&root);
        let worlds = load_worlds(&root)
            .iter()
            .filter(|s| matches!(s.state, WorldState::Loaded { .. }))
            .map(|s| (s.id, (51_200, 102_400)))
            .collect();
        let mut stats = CharacterStats::new_wood(&tables);
        stats.series = series as _;
        stats.sex = sex as _;
        stats.level = level;
        let pv = ScriptPlayerView { name: "Thiếu hiệp".into(), team: Default::default(), world, x: 51_200, y: 102_400, stats };
        Self { root, tables, worlds, pv }
    }

    pub fn call(&mut self, script: &str, func: &str) -> Option<LuaDialog> {
        run_script(&self.root, &self.tables, &self.worlds, script, func, &mut self.pv)
            .unwrap_or_else(|e| panic!("{script} {func}: {e}"))
            .dialog
    }

    pub fn call_with(&mut self, script: &str, func: &str, arg: i32) {
        run_script_with_arg(&self.root, &self.tables, &self.worlds, script, func, arg as _, &mut self.pv)
            .unwrap_or_else(|e| panic!("{script} {func}: {e}"));
    }

    /// Talks to the end. Each `Say` takes the next callback of `picks`.
    pub fn talk(&mut self, script: &str, picks: &[&str]) {
        let mut picks = picks.iter();
        let mut func = "main".to_string();
        loop {
            func = match self.call(script, &func) {
                Some(LuaDialog::Talk { callback, .. }) if !callback.is_empty() => callback,
                Some(LuaDialog::Select { options, .. }) => {
                    let Some(pick) = picks.next() else { return };
                    assert!(options.iter().any(|(_, cb)| cb == pick), "{script}: no {pick} in {options:?}");
                    pick.to_string()
                }
                _ => break,
            };
        }
        assert_eq!(picks.next(), None, "{script}: dialog ended early");
    }

    /// Defeats the monster until `done` holds. The scripts drop with a chance.
    pub fn hunt(&mut self, script: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..500 {
            self.call(script, "OnDeath");
            if done(self) {
                return;
            }
        }
        panic!("{script}: no result after 500 kills");
    }

    pub fn task(&self, id: i32) -> i32 {
        self.pv.stats.tasks.get(&(id as _)).copied().unwrap_or(0)
    }

    pub fn item(&self, id: &str) -> i32 {
        self.pv.stats.event_items.get(id).copied().unwrap_or(0)
    }

    /// The skills of `ids` that the player has, in that order.
    pub fn owned(&self, ids: &[u16]) -> Vec<u16> {
        ids.iter().copied().filter(|&id| self.pv.stats.have_magic(id) >= 0).collect()
    }
}

/// The loaded maps of one quest line and the ways between them.
pub struct QuestMaps {
    root: DataRoot,
    maps: HashMap<i32, LoadedMap>,
    trap_target: HashMap<u32, i32>,
}

impl QuestMaps {
    pub fn load(root: DataRoot, ids: &[i32]) -> Self {
        let maps = load_worlds(&root)
            .iter()
            .filter(|s| ids.contains(&s.id))
            .filter_map(|s| load_map(&root, s))
            .map(|m| (m.id, m))
            .collect();
        let mut trap_target = HashMap::new();
        for rel in root.list_under("/script") {
            if rel.to_ascii_lowercase().ends_with(".lua") && rel.contains("trap") {
                let vpath = format!("\\{}", rel.trim_start_matches('/').replace('/', "\\"));
                if let Some(to) = root.read_text(&vpath).ok().as_deref().and_then(parse_newworld_target) {
                    trap_target.insert(jx_pak::file_name_to_id(&jx_data::encode_gbk(&vpath)), to);
                }
            }
        }
        Self { root, maps, trap_target }
    }

    pub fn assert_placed(&self, script: &str, world: i32) {
        assert!(self.root.exists(script), "missing {script}");
        let m = self.maps.get(&world).unwrap_or_else(|| panic!("map {world} is not loaded"));
        let placed = m.npcs.iter().map(|n| &n.script).chain(m.objs.iter().map(|o| &o.script));
        assert!(
            placed
                .into_iter()
                .any(|s| s.trim_start_matches('\\').eq_ignore_ascii_case(script.trim_start_matches('\\'))),
            "map {world} does not place {script}"
        );
    }

    pub fn exits(&self, world: i32) -> HashSet<i32> {
        self.maps[&world].traps.values().filter_map(|tid| self.trap_target.get(tid).copied()).collect()
    }

    pub fn assert_two_way(&self, a: i32, b: i32) {
        assert!(self.exits(a).contains(&b), "no way {a} -> {b}: {:?}", self.exits(a));
        assert!(self.exits(b).contains(&a), "no way {b} -> {a}: {:?}", self.exits(b));
    }
}
