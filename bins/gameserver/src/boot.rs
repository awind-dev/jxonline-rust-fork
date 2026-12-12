use jx_data::{DataRoot, IniFile, TabFile};

use crate::world::{load_worlds, WorldSlot, WorldState};

/// Files `g_InitCore` opens on the server, in that order.
/// Gold item tables are omitted: `KLibOfBPT::Init` never loads them.
const BOOT_FILES: &[&str] = &[
    r"\settings\Skills.txt",
    r"\settings\Missles.txt",
    r"\settings\NpcS.txt",
    r"\settings\npcres\人物类型.txt",
    r"\settings\武器物理攻击对照表.txt",
    r"\settings\item\MeleeWeapon.txt",
    r"\settings\item\RangeWeapon.txt",
    r"\settings\item\Armor.txt",
    r"\settings\item\Helm.txt",
    r"\settings\item\Boot.txt",
    r"\settings\item\Belt.txt",
    r"\settings\item\Amulet.txt",
    r"\settings\item\Ring.txt",
    r"\settings\item\Cuff.txt",
    r"\settings\item\Pendant.txt",
    r"\settings\item\Horse.txt",
    r"\settings\item\potion.txt",
    r"\settings\item\questkey.txt",
    r"\settings\item\TownPortal.txt",
    r"\settings\item\magicattrib.txt",
    r"\settings\item\MeleeRes.txt",
    r"\settings\item\RangeRes.txt",
    r"\settings\item\ArmorRes.txt",
    r"\settings\item\HelmRes.txt",
    r"\settings\item\HorseRes.txt",
    r"\settings\item\AbradeRate.ini",
    r"\settings\npc\player\level_exp.txt",
    r"\settings\npc\player\level_add.txt",
    r"\settings\npc\player\level_lead_exp.txt",
    r"\settings\npc\player\NewPlayerBaseAttribute.ini",
    r"\settings\npc\player\BaseValue.ini",
    r"\settings\npc\PKRate.ini",
    r"\settings\npc\player\PKPunish.txt",
    r"\settings\npc\NpcGoldTemplate.txt",
    r"\settings\tong\TongSet.ini",
    r"\settings\buysell.txt",
    r"\settings\goods.txt",
    r"\settings\faction\门派设定.ini",
    r"\settings\obj\ObjData.txt",
    r"\settings\obj\MoneyObj.txt",
    r"\settings\MapList.ini",
    r"\settings\RevivePos.ini",
    r"\settings\Weather\Weather.ini",
    r"\settings\TimerTask.txt",
    r"\settings\task\missions.txt",
    r"\settings\WayPoint.txt",
    r"\settings\Station.txt",
    r"\settings\StationPrice.txt",
    r"\settings\WayPointPrice.txt",
    r"\settings\Wharf.txt",
    r"\settings\WharfPrice.txt",
    r"\maps\WorldSet.ini",
    r"\script\ServerScript.lua",
    r"\script\gmscript.lua",
    r"\script\npclevelscript\npclevelscript.lua",
];

#[derive(Debug)]
pub struct LoadedFile {
    pub path: &'static str,
    pub detail: String,
}

#[derive(Debug)]
pub struct BootReport {
    pub loaded: Vec<LoadedFile>,
    pub missing: Vec<&'static str>,
    pub worlds: Vec<WorldSlot>,
    pub lua_files: usize,
    pub timer_scripts_missing: Vec<String>,
}

pub fn boot(root: &DataRoot) -> BootReport {
    let mut loaded = Vec::new();
    let mut missing = Vec::new();

    for path in BOOT_FILES {
        match describe(root, path) {
            Some(detail) => loaded.push(LoadedFile { path, detail }),
            None => missing.push(*path),
        }
    }

    let timer_scripts_missing = missing_timer_scripts(root);
    let lua_files = root
        .list_under("script")
        .into_iter()
        .filter(|path| path.ends_with(".lua"))
        .count();

    BootReport {
        loaded,
        missing,
        worlds: load_worlds(root),
        lua_files,
        timer_scripts_missing,
    }
}

fn describe(root: &DataRoot, path: &str) -> Option<String> {
    let text = root.read_text(path).ok()?;
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".txt") {
        let rows = TabFile::parse(&text).data_rows();
        Some(format!("{rows} rows"))
    } else if lower.ends_with(".ini") {
        let sections = IniFile::parse(&text).section_count();
        Some(format!("{sections} sections"))
    } else {
        Some(format!("{} bytes", text.len()))
    }
}

fn missing_timer_scripts(root: &DataRoot) -> Vec<String> {
    let Ok(text) = root.read_text(r"\settings\TimerTask.txt") else {
        return Vec::new();
    };
    let table = TabFile::parse(&text);
    let mut missing = Vec::new();
    for row in 2..table.height() + 1 {
        let Some(script) = table.get(row, "SCRIPT") else {
            continue;
        };
        if script.is_empty() {
            continue;
        }
        if !root.exists(script) {
            let id = table.get_int(row, "TASK", row as i32);
            missing.push(format!("{id} {script}"));
        }
    }
    missing
}

pub fn print_report(root: &DataRoot, report: &BootReport) {
    println!("data {}", root.root().display());
    println!("tables {} loaded, {} missing", report.loaded.len(), report.missing.len());
    for file in &report.loaded {
        println!("  ok  {}  {}", file.path, file.detail);
    }
    for path in &report.missing {
        println!("  missing {path}");
    }

    let loaded_worlds = report
        .worlds
        .iter()
        .filter(|slot| matches!(slot.state, WorldState::Loaded { .. }))
        .count();
    println!("worlds {} listed, {loaded_worlds} loaded", report.worlds.len());
    for slot in &report.worlds {
        match slot.state {
            WorldState::Loaded { regions, indoor, .. } => {
                println!(
                    "  ok  world {:3}  slot {:02}  {regions} regions  indoor={indoor}  {}",
                    slot.id, slot.index, slot.folder
                );
            }
            WorldState::MissingWor => {
                println!("  missing wor  world {:3}  {}", slot.id, slot.folder);
            }
            WorldState::BadWor => {
                println!("  bad wor  world {:3}  {}", slot.id, slot.folder);
            }
            WorldState::NoFolder => {
                println!("  no folder  world {:3}", slot.id);
            }
        }
    }

    println!("lua files {}", report.lua_files);
    if report.timer_scripts_missing.is_empty() {
        println!("timer scripts all present");
    } else {
        println!("timer scripts missing {}", report.timer_scripts_missing.len());
        for line in &report.timer_scripts_missing {
            println!("  {line}");
        }
    }
    println!("boot finished");
}
