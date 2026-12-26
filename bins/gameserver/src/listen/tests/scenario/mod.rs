use super::*;
use crate::item::{ItemCatalog, ItemInstance};
use crate::player::{CharacterStats, PlayerSkill};
use std::path::Path;

/// Configuration for spawning a single minimal player inside a scenario world.
#[derive(Clone, Debug)]
struct PlayerCfg {
    acct: &'static str,
    name: &'static str,
    faction: &'static str,
    series: u8,
    camp: i32,
    pk_mode: u8,
    pk_value: i32,
    team_id: u32,
    level: i32,
    x: i32,
    y: i32,
    life: i32,
    mana: i32,
    fight_state: i32,
    weapon_particular: Option<u16>,
    skills: Vec<(u16, i32)>,
}

impl PlayerCfg {
    fn new(acct: &'static str, name: &'static str) -> Self {
        Self {
            acct,
            name,
            faction: "",
            series: 0,
            camp: 1,
            pk_mode: 0,
            pk_value: 0,
            team_id: 0,
            level: 80,
            x: 1000,
            y: 1000,
            life: 10_000,
            mana: 5_000,
            fight_state: 1,
            weapon_particular: None,
            skills: Vec::new(),
        }
    }
}

/// Configuration for spawning a minimal stationary target dummy NPC.
#[derive(Clone, Debug)]
struct DummyCfg {
    id: u32,
    name: &'static str,
    x: i32,
    y: i32,
    hp: i32,
    def: i32,
    phys_res: i32,
    fire_res: i32,
}

impl DummyCfg {
    fn new(id: u32, x: i32, y: i32, hp: i32) -> Self {
        Self {
            id,
            name: "Dummy",
            x,
            y,
            hp,
            def: 10,
            phys_res: 0,
            fire_res: 0,
        }
    }
}

#[derive(Clone, Debug)]
struct StepRecord {
    name: String,
    expected: String,
    actual: String,
    passed: bool,
    output: String,
}

struct ScenarioReport {
    title: String,
    steps: Vec<StepRecord>,
}

impl ScenarioReport {
    fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            steps: Vec::new(),
        }
    }

    fn record(
        &mut self,
        name: impl Into<String>,
        expected: impl Into<String>,
        actual: impl Into<String>,
        passed: bool,
        output: impl Into<String>,
    ) {
        self.steps.push(StepRecord {
            name: name.into(),
            expected: expected.into(),
            actual: actual.into(),
            passed,
            output: output.into(),
        });
    }

    fn to_markdown(&self) -> String {
        let mut s = format!("### Scenario: {}\n\n", self.title);
        s.push_str("| Bước | Kỳ vọng | Thực tế | Kết quả |\n");
        s.push_str("|---|---|---|---|\n");
        for st in &self.steps {
            let status = if st.passed { "PASS" } else { "FAIL" };
            let exp = st.expected.replace('\n', " / ");
            let act = st.actual.replace('\n', " / ");
            s.push_str(&format!("| {} | {} | {} | {} |\n", st.name, exp, act, status));
        }
        let failed: Vec<&StepRecord> = self.steps.iter().filter(|st| !st.passed).collect();
        if !failed.is_empty() {
            s.push_str("\n#### Chi tiết bước FAIL\n");
            for st in failed {
                let snippet = st.output.replace('\n', " | ");
                s.push_str(&format!("- **{}**: `{}`\n", st.name, snippet));
            }
        }
        s
    }

    fn assert_all_passed(&self) {
        let md = self.to_markdown();
        println!("{md}");
        assert!(
            self.steps.iter().all(|s| s.passed),
            "Scenario failed:\n{md}"
        );
    }
}

/// Minimal headless world for deterministic PvE and PvP/PK scenario testing.
struct ScenarioWorld {
    world: World,
    world_id: i32,
    next_session: u64,
}

impl ScenarioWorld {
    fn from_server_data(world_id: i32) -> Option<Self> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        if !path.is_dir() {
            return None;
        }
        let root = DataRoot::open(path).ok()?;
        let tables = PlayerTables::load(&root);
        let catalog = ItemCatalog::load(&root);
        let mut obstacles = HashMap::new();
        let ((rx, ry), _, _, _) = jx_data::locate_with_offset(1000, 1000);
        for dx in -1..=1 {
            for dy in -1..=1 {
                obstacles.insert((world_id, rx + dx, ry + dy), Box::new([0u8; 512]));
            }
        }
        let world = World {
            accounts: Default::default(),
            admin_card_accounts: Default::default(),
            spawn_world: world_id,
            spawn_x: 1000,
            spawn_y: 1000,
            frames: AtomicU64::new(100),
            next_session: Default::default(),
            push_txs: Mutex::new(HashMap::new()),
            goddess: None,
            ladder: Default::default(),
            save_tx: None,
            tickets: Default::default(),
            online_count: Default::default(),
            bishop_tx: None,
            player_tables: tables,
            item_catalog: catalog,
            quest_guide: QuestGuideIndex::build(&root, &[], &[], &HashMap::new()),
            root: Mutex::new(root),
            loaded_worlds: Default::default(),
            indoor_worlds: Default::default(),
            revive_positions: Default::default(),
            default_revive: Default::default(),
            npcs: Default::default(),
            map_objs: Default::default(),
            gold_templates: Default::default(),
            npc_templates: Default::default(),
            repair_params: Default::default(),
            ground_items: Default::default(),
            next_uid: AtomicU32::new(1),
            obstacles,
            trades: Default::default(),
            teams: Default::default(),
            missions: Default::default(),
            projectiles: Default::default(),
            missiles: Default::default(),
            pending_melee: Default::default(),
            pending_casts: Default::default(),
            laid_traps: Default::default(),
            traps: Default::default(),
            trap_scripts: Default::default(),
            safe_zones: Default::default(),
            toggle_gate_tids: Default::default(),
        };
        Some(Self {
            world,
            world_id,
            next_session: 1,
        })
    }

    fn spawn_player(&mut self, cfg: PlayerCfg) -> u32 {
        let mut stats = CharacterStats::new_wood(&self.world.player_tables);
        stats.faction = cfg.faction.into();
        stats.series = cfg.series;
        stats.camp = cfg.camp;
        stats.cur_camp = cfg.camp;
        stats.pk_mode = cfg.pk_mode;
        stats.pk_value = cfg.pk_value;
        stats.level = cfg.level;
        stats.fight_state = cfg.fight_state;
        stats.life_max = cfg.life;
        stats.life = cfg.life;
        stats.mana_max = cfg.mana;
        stats.mana = cfg.mana;
        stats.skills = cfg
            .skills
            .into_iter()
            .map(|(id, level)| PlayerSkill { id, level, exp: 0 })
            .collect();
        if let Some(particular) = cfg.weapon_particular {
            let mut weapon: ItemInstance =
                ItemCatalog::make_sect_gold_weapons("天忍教", &mut || self.world.next_uid.fetch_add(1, Ordering::Relaxed))
                    .remove(0);
            weapon.particular = particular;
            stats.equipped[2] = Some(weapon);
            stats.recalc_equip_bonuses(&self.world.player_tables);
            stats.life = cfg.life;
            stats.life_max = cfg.life;
            stats.mana = cfg.mana;
            stats.mana_max = cfg.mana;
        }
        let role = Role {
            name: cfg.name.into(),
            world: self.world_id,
            x: cfg.x,
            y: cfg.y,
            stats,
            stat_dirty: false,
            inv_dirty: false,
            last_combat_tick: 0,
            last_trap_id: 0,
            dialog: None,
            pending_events: Vec::new(),
            pending_msgs: Vec::new(),
            pending_warp: None,
            open_box_at: None,
            open_shop_at: None,
            open_shop_id: 0,
            open_ktc: false,
            active_aura: None,
            status: crate::combat::CombatStatus::default(),
            last_move_at: None,
            last_attack_at: None,
            last_chat_tick: None,
            pk_switch_at: None,
            revenge: None,
            dir: 0,
            last_pushed_sflags: 0,
            team_id: cfg.team_id,
        };
        let sid = self.next_session;
        self.next_session += 1;
        self.world.accounts.lock().unwrap().insert(
            cfg.acct.into(),
            Account {
                password: String::new(),
                role: Some(role),
                active_session: Some(sid),
            },
        );
        crate::team::fnv1a(cfg.acct)
    }

    fn spawn_dummy(&self, cfg: DummyCfg) -> u32 {
        let mut npc = test_npc(self.world_id, cfg.id, cfg.x, cfg.y, cfg.name);
        npc.hp = cfg.hp;
        npc.hp_max = cfg.hp;
        npc.base_hp_max = cfg.hp;
        npc.def = cfg.def;
        npc.base_def = cfg.def;
        npc.phys_res = cfg.phys_res;
        npc.base_phys_res = cfg.phys_res;
        npc.fire_res = cfg.fire_res;
        npc.base_fire_res = cfg.fire_res;
        self.world.npcs.lock().unwrap().push(npc);
        cfg.id
    }

    fn with_role_mut<F: FnOnce(&mut Role)>(&self, acct: &str, f: F) {
        let mut accounts = self.world.accounts.lock().unwrap();
        let role = accounts
            .get_mut(acct)
            .and_then(|a| a.role.as_mut())
            .expect("role exists");
        f(role);
    }

    fn role_snapshot(&self, acct: &str) -> (i32, i32, u8, i32, usize) {
        let accounts = self.world.accounts.lock().unwrap();
        let r = accounts[acct].role.as_ref().unwrap();
        (
            r.stats.life,
            r.stats.mana,
            r.stats.pk_mode,
            r.stats.pk_value,
            r.stats.skill_states.len(),
        )
    }

    fn dummy_hp(&self, id: u32) -> i32 {
        self.world
            .npcs
            .lock()
            .unwrap()
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.hp)
            .unwrap_or(0)
    }

    fn exec(&self, acct: &str, cmd: &str) -> String {
        let sid = self
            .world
            .accounts
            .lock()
            .unwrap()
            .get(acct)
            .and_then(|a| a.active_session)
            .unwrap_or(1);
        let mut acc = Some(acct.to_string());
        command(cmd, &mut acc, sid, &self.world)
    }

    fn tick(&self, frames: u64) {
        for _ in 0..frames {
            let now = self.world.frames.fetch_add(1, Ordering::Relaxed) + 1;
            tick_pending_casts(&self.world, now);
            tick_pending_melee(&self.world, now);
            tick_projectiles(&self.world, now);
            tick_missiles(&self.world, now);
            let mut accounts = self.world.accounts.lock().unwrap();
            crate::pk::tick(&mut accounts, now);
        }
    }

    fn clear_combat_queues(&self) {
        self.world.missiles.lock().unwrap().clear();
        self.world.projectiles.lock().unwrap().clear();
        self.world.pending_casts.lock().unwrap().clear();
        self.world.pending_melee.lock().unwrap().clear();
    }
}


mod cuiyan;
mod pvp;
mod tianren;
mod wudang;
