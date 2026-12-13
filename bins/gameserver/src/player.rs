use std::collections::HashMap;

use jx_data::{DataRoot, IniFile, TabFile};

#[derive(Clone, Debug)]
pub struct SeriesGrowth {
    pub life_per_level: i32,
    pub stamina_per_level: i32,
    pub mana_per_level: i32,
    pub life_per_vitality: i32,
    pub stamina_per_vitality: i32,
    pub mana_per_energy: i32,
    pub fire_res: i32,
    pub cold_res: i32,
    pub poison_res: i32,
    pub light_res: i32,
    pub physics_res: i32,
}

impl Default for SeriesGrowth {
    fn default() -> Self {
        // Wood (木系) defaults from level_add.txt
        Self {
            life_per_level: 3,
            stamina_per_level: 1,
            mana_per_level: 2,
            life_per_vitality: 5,
            stamina_per_vitality: 1,
            mana_per_energy: 3,
            fire_res: 0,
            cold_res: 0,
            poison_res: 0,
            light_res: 25,
            physics_res: -15,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SkillDef {
    pub req_level: i32,
    pub max_level: i32,
    pub attack_radius: i32,
}

#[derive(Clone)]
pub struct PlayerTables {
    pub walk_speed: i32,
    pub run_speed: i32,
    pub level_exp: Vec<i32>,
    pub series: [SeriesGrowth; 5],
    pub skills: HashMap<u16, SkillDef>,
    pub skill_by_name: HashMap<String, u16>,
}

impl PlayerTables {
    pub fn load(root: &DataRoot) -> Self {
        let (walk_speed, run_speed) = match root.read_text(r"\settings\npc\player\BaseValue.ini") {
            Ok(txt) => {
                let ini = IniFile::parse(&txt);
                (
                    ini.get_int("Common", "WalkSpeed", 5).max(1),
                    ini.get_int("Common", "RunSpeed", 10).max(1),
                )
            }
            Err(_) => (5, 10),
        };

        let mut level_exp = Vec::new();
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_exp.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let need = tab.get_int(row, "升级需要经验", 0);
                if need > 0 {
                    level_exp.push(need);
                }
            }
        }
        if level_exp.is_empty() {
            level_exp.push(100);
        }

        let mut series: [SeriesGrowth; 5] = std::array::from_fn(|_| SeriesGrowth::default());
        if let Ok(txt) = root.read_text(r"\settings\npc\player\level_add.txt") {
            let tab = TabFile::parse(&txt);
            for (idx, row) in (2..=tab.height()).take(5).enumerate() {
                series[idx] = SeriesGrowth {
                    life_per_level: tab.get_int(row, "LifePerLevel", 3),
                    stamina_per_level: tab.get_int(row, "StaminaPerLevel", 1),
                    mana_per_level: tab.get_int(row, "ManaPerLevel", 2),
                    life_per_vitality: tab.get_int(row, "LifePerVitality", 5),
                    stamina_per_vitality: tab.get_int(row, "StaminaPerVitality", 1),
                    mana_per_energy: tab.get_int(row, "ManaPerEnergy", 3),
                    fire_res: tab.get_int(row, "fireres", 0),
                    cold_res: tab.get_int(row, "coldres", 0),
                    poison_res: tab.get_int(row, "poisonres", 0),
                    light_res: tab.get_int(row, "lightingres", 0),
                    physics_res: tab.get_int(row, "physicres", 0),
                };
            }
        }

        let mut skills = HashMap::new();
        let mut skill_by_name = HashMap::new();
        if let Ok(txt) = root.read_text(r"\settings\Skills.txt") {
            let tab = TabFile::parse(&txt);
            for row in 2..=tab.height() {
                let id = tab.get_int(row, "SkillId", 0);
                if id <= 0 || id > u16::MAX as i32 {
                    continue;
                }
                let sid = id as u16;
                let req_level = tab.get_int(row, "ReqLevel", 0).max(0);
                let raw_max = tab.get_int(row, "MaxLevel", 0);
                let max_level = if raw_max <= 0 { 1 } else { raw_max };
                let attack_radius = tab.get_int(row, "AttackRadius", 75).max(50);
                let name = tab.get(row, "SkillName").unwrap_or("").trim().to_string();
                if !name.is_empty() {
                    skill_by_name.insert(name, sid);
                }
                skills.insert(sid, SkillDef { req_level, max_level, attack_radius });
            }
        }

        Self {
            walk_speed,
            run_speed,
            level_exp,
            series,
            skills,
            skill_by_name,
        }
    }

    pub fn next_exp(&self, level: i32) -> i32 {
        let idx = level.saturating_sub(1) as usize;
        self.level_exp
            .get(idx)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or_else(|| self.level_exp.last().copied().unwrap_or(100))
    }

    pub fn skill_limits(&self, id: u16) -> (i32, i32) {
        self.skills
            .get(&id)
            .map(|d| (d.req_level, d.max_level))
            .unwrap_or((0, 1))
    }

    pub fn skill_id_by_name(&self, name: &str) -> Option<u16> {
        self.skill_by_name.get(name.trim()).copied()
    }

    pub fn skill_range(&self, id: u16) -> i32 {
        self.skills.get(&id).map(|d| d.attack_radius).unwrap_or(75)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveState {
    Stand,
    Walk,
    Run,
    Sit,
}

impl MoveState {
    pub fn parse(s: &str) -> Self {
        if s.eq_ignore_ascii_case("run") {
            Self::Run
        } else if s.eq_ignore_ascii_case("walk") {
            Self::Walk
        } else if s.eq_ignore_ascii_case("sit") {
            Self::Sit
        } else {
            Self::Stand
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatKind {
    Strength,
    Dexterity,
    Vitality,
    Energy,
}

impl StatKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "str" | "strength" => Some(Self::Strength),
            "dex" | "dexterity" => Some(Self::Dexterity),
            "vit" | "vitality" => Some(Self::Vitality),
            "eng" | "energy" | "engergy" => Some(Self::Energy),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerSkill {
    pub id: u16,
    pub level: i32,
}

#[derive(Clone, Debug)]
pub struct CharacterStats {
    pub series: u8,
    pub level: i32,
    pub exp: i32,
    pub next_exp: i32,
    pub life: i32,
    pub life_max: i32,
    pub mana: i32,
    pub mana_max: i32,
    pub stamina: i32,
    pub stamina_max: i32,
    pub strength: i32,
    pub dexterity: i32,
    pub vitality: i32,
    pub energy: i32,
    pub attr_points: i32,
    pub skill_points: i32,
    pub walk_speed: i32,
    pub run_speed: i32,
    pub move_state: MoveState,
    pub skills: Vec<PlayerSkill>,
    pub faction: String,
    pub camp: i32,
    pub cur_camp: i32,
    pub rank: i32,
    pub sex: i32,
    pub cash: i32,
    pub rev_pos: (i32, i32),
    pub fight_state: i32,
    pub tasks: HashMap<i32, i32>,
    pub task_temps: HashMap<i32, i32>,
    pub event_items: HashMap<String, i32>,
}

impl CharacterStats {
    /// Wood-element (`木系`, `series = 1`) Lv 1 starter matching `NewPlayerIni02.ini`.
    pub fn new_wood(tables: &PlayerTables) -> Self {
        Self {
            series: 1,
            level: 1,
            exp: 0,
            next_exp: tables.next_exp(1),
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
            walk_speed: tables.walk_speed,
            run_speed: tables.run_speed,
            move_state: MoveState::Stand,
            skills: vec![
                PlayerSkill { id: 53, level: 1 }, // 短兵物理攻击
                PlayerSkill { id: 1, level: 1 },  // 长兵物理攻击
                PlayerSkill { id: 2, level: 1 },  // 远程物理攻击
            ],
            faction: String::new(),
            camp: 0,
            cur_camp: 0,
            rank: 0,
            sex: 0,
            cash: 0,
            rev_pos: (53, 0),
            fight_state: 0,
            tasks: HashMap::new(),
            task_temps: HashMap::new(),
            event_items: HashMap::new(),
        }
    }

    pub fn is_basic_attack(skill_id: u16) -> bool {
        matches!(skill_id, 1 | 2 | 53)
    }

    pub fn learn_magic(&mut self, skill_id: u16, level: i32) {
        let lv = level.max(0);
        if let Some(entry) = self.skills.iter_mut().find(|s| s.id == skill_id) {
            entry.level = entry.level.max(lv);
        } else {
            self.skills.push(PlayerSkill { id: skill_id, level: lv });
        }
    }

    pub fn del_magic(&mut self, skill_id: u16) {
        self.skills.retain(|s| s.id != skill_id);
    }

    pub fn have_magic(&self, skill_id: u16) -> i32 {
        self.skills
            .iter()
            .find(|s| s.id == skill_id)
            .map(|s| s.level)
            .unwrap_or(-1)
    }

    pub fn damage(&self) -> i32 {
        self.strength / 5 + 1
    }

    pub fn attack_rating(&self) -> i32 {
        (self.dexterity * 4 - 28).max(0)
    }

    pub fn defense(&self) -> i32 {
        self.dexterity / 4
    }

    /// Runs every `GAME_UPDATE_TIME = 10` ticks (10/18s = 0.556s):
    /// Running outside safe zones (`fight_state != 0`) drains 3 stamina (forcing Walk at 0);
    /// inside safe zones / towns (`fight_state == 0`), running does NOT drain stamina and recovers +1.
    /// Walking recovers +1, standing/sitting recover +2.
    /// When sitting (`do_sit` in `KNpc::ProcessState`), recovers 0.3% max HP & MP (min 1) per tick.
    pub fn tick_update(&mut self) {
        match self.move_state {
            MoveState::Run => {
                if self.fight_state == 0 {
                    self.stamina = (self.stamina + 1).min(self.stamina_max);
                } else {
                    self.stamina = (self.stamina - 3).max(0);
                    if self.stamina == 0 {
                        self.move_state = MoveState::Walk;
                    }
                }
            }
            MoveState::Walk => {
                self.stamina = (self.stamina + 1).min(self.stamina_max);
            }
            MoveState::Stand => {
                self.stamina = (self.stamina + 2).min(self.stamina_max);
            }
            MoveState::Sit => {
                self.stamina = (self.stamina + 2).min(self.stamina_max);
                if self.life > 0 && self.life < self.life_max {
                    let add = (self.life_max * 3 / 1000).max(1);
                    self.life = (self.life + add).min(self.life_max);
                }
                if self.mana < self.mana_max {
                    let add = (self.mana_max * 3 / 1000).max(1);
                    self.mana = (self.mana + add).min(self.mana_max);
                }
            }
        }
    }

    /// Runs every 20 ticks (~1.11s): recovers mana naturally, and recovers HP only when out of combat.
    pub fn tick_regen(&mut self, in_combat: bool) -> bool {
        let mut changed = false;
        if !in_combat && self.life > 0 && self.life < self.life_max {
            self.life += 1;
            changed = true;
        }
        if self.mana < self.mana_max {
            self.mana += 1;
            changed = true;
        }
        changed
    }

    pub fn add_combat_exp(&mut self, raw_exp: i32, target_level: i32, tables: &PlayerTables) -> (i32, i32) {
        if raw_exp <= 0 {
            return (0, 0);
        }
        let sub = self.level - target_level;
        let gained = if sub <= 5 {
            raw_exp
        } else if sub <= 15 {
            raw_exp * (295 - 19 * sub) / 200
        } else {
            raw_exp / 20
        }
        .max(1);
        let levels = self.add_exp(gained, tables);
        (gained, levels)
    }

    pub fn add_exp(&mut self, amount: i32, tables: &PlayerTables) -> i32 {
        if amount <= 0 {
            return 0;
        }
        self.exp = self.exp.saturating_add(amount);
        let growth = &tables.series[(self.series as usize).min(4)];
        let mut gained = 0;
        while self.level < 200 && self.exp >= self.next_exp {
            self.exp -= self.next_exp;
            self.level += 1;
            self.attr_points += 5;
            self.skill_points += 1;
            self.life_max += growth.life_per_level;
            self.stamina_max += growth.stamina_per_level;
            self.mana_max += growth.mana_per_level;
            self.life = self.life_max;
            self.mana = self.mana_max;
            self.stamina = self.stamina_max;
            self.next_exp = tables.next_exp(self.level);
            gained += 1;
        }
        gained
    }

    pub fn add_stat(&mut self, kind: StatKind, amount: i32, tables: &PlayerTables) -> Result<(), &'static str> {
        if amount <= 0 || amount > self.attr_points {
            return Err("no_points");
        }
        let growth = &tables.series[(self.series as usize).min(4)];
        match kind {
            StatKind::Strength => self.strength += amount,
            StatKind::Dexterity => self.dexterity += amount,
            StatKind::Vitality => {
                self.vitality += amount;
                self.life_max += growth.life_per_vitality * amount;
                self.stamina_max += growth.stamina_per_vitality * amount;
            }
            StatKind::Energy => {
                self.energy += amount;
                self.mana_max += growth.mana_per_energy * amount;
            }
        }
        self.attr_points -= amount;
        Ok(())
    }

    pub fn add_skill(&mut self, skill_id: u16, tables: &PlayerTables) -> Result<i32, &'static str> {
        if Self::is_basic_attack(skill_id) {
            return Err("cannot_upgrade_basic");
        }
        let Some(entry) = self.skills.iter_mut().find(|s| s.id == skill_id) else {
            return Err("not_learned");
        };
        if self.skill_points < 1 {
            return Err("no_skill_point");
        }
        let (req_level, max_level) = tables.skill_limits(skill_id);
        let next_lv = entry.level + 1;
        if next_lv > max_level {
            return Err("max_level");
        }
        if self.level < req_level || next_lv > self.level - req_level + 1 {
            return Err("req_level");
        }
        self.skill_points -= 1;
        entry.level = next_lv;
        Ok(entry.level)
    }

    pub fn stat_line(&self, tables: &PlayerTables) -> String {
        let g = &tables.series[(self.series as usize).min(4)];
        let run = if self.move_state == MoveState::Run && (self.fight_state == 0 || self.stamina > 0) { 1 } else { 0 };
        let sit = if self.move_state == MoveState::Sit { 1 } else { 0 };
        let faction = if self.faction.is_empty() {
            "none".to_string()
        } else {
            self.faction.replace(' ', "_")
        };
        format!(
            "stat series={} level={} exp={} next={} hp={} hpmax={} mp={} mpmax={} sp={} spmax={} str={} dex={} vit={} eng={} attr={} spoint={} ws={} rs={} dmg={} ar={} def={} rphy={} rcold={} rlight={} rfire={} rpois={} run={} sit={} fight={} faction={} cash={}\n",
            self.series,
            self.level,
            self.exp,
            self.next_exp,
            self.life,
            self.life_max,
            self.mana,
            self.mana_max,
            self.stamina,
            self.stamina_max,
            self.strength,
            self.dexterity,
            self.vitality,
            self.energy,
            self.attr_points,
            self.skill_points,
            self.walk_speed,
            self.run_speed,
            self.damage(),
            self.attack_rating(),
            self.defense(),
            g.physics_res,
            g.cold_res,
            g.light_res,
            g.fire_res,
            g.poison_res,
            run,
            sit,
            self.fight_state,
            faction,
            self.cash
        )
    }

    pub fn skill_lines(&self, tables: &PlayerTables) -> String {
        let mut out = String::new();
        for sk in &self.skills {
            let (req, max) = tables.skill_limits(sk.id);
            out.push_str(&format!("skill {} {} {} {}\n", sk.id, sk.level, max, req));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn load_tables() -> Option<PlayerTables> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok().map(|r| PlayerTables::load(&r))
    }

    #[test]
    fn wood_starter_stats_match_original_tables() {
        let Some(tables) = load_tables() else { return };
        assert_eq!(tables.walk_speed, 5);
        assert_eq!(tables.run_speed, 10);
        assert_eq!(tables.next_exp(1), 100);
        assert_eq!(tables.series[1].life_per_level, 3);
        assert_eq!(tables.series[1].life_per_vitality, 5);
        assert_eq!(tables.series[1].mana_per_energy, 3);
        assert_eq!(tables.series[1].light_res, 25);
        assert_eq!(tables.series[1].physics_res, -15);

        let stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.series, 1);
        assert_eq!(stats.level, 1);
        assert_eq!(stats.strength, 20);
        assert_eq!(stats.dexterity, 35);
        assert_eq!(stats.vitality, 20);
        assert_eq!(stats.energy, 25);
        assert_eq!(stats.life_max, 41);
        assert_eq!(stats.mana_max, 38);
        assert_eq!(stats.stamina_max, 100);
        assert_eq!(stats.damage(), 5);
        assert_eq!(stats.attack_rating(), 112);
        assert_eq!(stats.defense(), 8);
    }

    #[test]
    fn level_up_and_stat_allocation_follow_wood_formulas() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);
        assert_eq!(stats.skills.iter().map(|s| s.id).collect::<Vec<_>>(), vec![53, 1, 2]);
        stats.life = 10;
        stats.mana = 5;
        stats.stamina = 20;

        let gained = stats.add_exp(150, &tables);
        assert_eq!(gained, 1);
        assert_eq!(stats.level, 2);
        assert_eq!(stats.exp, 50);
        assert_eq!(stats.next_exp, 500);
        assert_eq!(stats.attr_points, 5);
        assert_eq!(stats.skill_points, 1);
        assert_eq!(stats.life_max, 44);
        assert_eq!(stats.mana_max, 40);
        assert_eq!(stats.stamina_max, 101);
        assert_eq!(stats.life, 44);
        assert_eq!(stats.mana, 40);
        assert_eq!(stats.stamina, 101);

        stats.add_stat(StatKind::Vitality, 2, &tables).unwrap();
        assert_eq!(stats.vitality, 22);
        assert_eq!(stats.life_max, 54);
        assert_eq!(stats.stamina_max, 103);
        stats.add_stat(StatKind::Energy, 2, &tables).unwrap();
        assert_eq!(stats.energy, 27);
        assert_eq!(stats.mana_max, 46);
        assert_eq!(stats.attr_points, 1);

        // Cannot upgrade basic attacks or unlearned faction skills
        assert_eq!(stats.add_skill(53, &tables), Err("cannot_upgrade_basic"));
        assert_eq!(stats.add_skill(45, &tables), Err("not_learned"));

        // At Lv 10 after Lua AddMagic(45), player can upgrade 45 from 0 -> 1,
        // and a second point at Lv 10 fails with req_level (needs Lv 11 for skill Lv 2).
        stats.level = 10;
        stats.skill_points = 2;
        stats.learn_magic(45, 0);
        assert_eq!(stats.add_skill(45, &tables), Ok(1));
        assert_eq!(stats.skill_points, 1);
        assert_eq!(stats.add_skill(45, &tables), Err("req_level"));
    }

    #[test]
    fn stamina_drains_on_run_and_forces_walk_at_zero() {
        let Some(tables) = load_tables() else { return };
        let mut stats = CharacterStats::new_wood(&tables);

        // In town / safe zone (fight_state == 0): running never drains stamina, recovers +1.
        stats.fight_state = 0;
        stats.stamina = 98;
        stats.move_state = MoveState::Run;
        stats.tick_update();
        assert_eq!(stats.stamina, 99);
        assert_eq!(stats.move_state, MoveState::Run);
        stats.stamina = 0;
        stats.tick_update();
        assert_eq!(stats.stamina, 1);
        assert_eq!(stats.move_state, MoveState::Run);

        // Outside town / combat zone (fight_state == 1): running drains -3 and forces Walk at 0.
        stats.fight_state = 1;
        stats.stamina = 5;
        stats.move_state = MoveState::Run;
        stats.tick_update();
        assert_eq!(stats.stamina, 2);
        assert_eq!(stats.move_state, MoveState::Run);

        stats.tick_update();
        assert_eq!(stats.stamina, 0);
        assert_eq!(stats.move_state, MoveState::Walk);

        stats.tick_update();
        assert_eq!(stats.stamina, 1);

        stats.move_state = MoveState::Stand;
        stats.tick_update();
        assert_eq!(stats.stamina, 3);

        // Meditation (do_sit): recovers HP & MP by max(max*3/1000, 1) and stamina +2
        stats.life = 10;
        stats.mana = 5;
        stats.move_state = MoveState::Sit;
        stats.tick_update();
        assert_eq!(stats.life, 11);
        assert_eq!(stats.mana, 6);
        assert_eq!(stats.stamina, 5);

        stats.life_max = 1000;
        stats.mana_max = 1000;
        stats.life = 500;
        stats.mana = 500;
        stats.tick_update();
        assert_eq!(stats.life, 503);
        assert_eq!(stats.mana, 503);
    }
}
