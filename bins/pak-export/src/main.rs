//! Unpack the virtual files the JX client and server actually open.
//!
//! Layout: `data/client/...` and `data/server/...`, mirroring the virtual
//! path. `\settings\tong\TongSet.ini` becomes `settings/tong/TongSet.ini`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use encoding_rs::GBK;
use jx_pak::{file_name_to_id, read_package_list, PakFile};

const GAME_ROOT: &str = "/home/serenity/Downloads/Source full JX/JX/swrod3/bin/Client";
const OUT_ROOT: &str = "/home/serenity/jxonline-rust/data";

const SERVER: u8 = 1;
const CLIENT: u8 = 2;
const BOTH: u8 = SERVER | CLIENT;

/// Output tree that holds `client/` and `server/`; `JX_OUT_ROOT` overrides it.
fn out_root() -> PathBuf {
    env::var_os("JX_OUT_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(OUT_ROOT))
}

struct Job {
    path: String,
    sides: u8,
    /// Missing startup/table files are reported. Missing region cells are counted.
    required: bool,
}

struct Catalog {
    paks: Vec<PakFile>,
}

impl Catalog {
    fn open() -> Result<Self, String> {
        let root_str = env::var("JX_GAME_ROOT").unwrap_or_else(|_| GAME_ROOT.to_string());
        Self::open_at(Path::new(&root_str))
    }

    fn open_at(root: &Path) -> Result<Self, String> {
        let list = default_list(root)?;
        let packages = read_package_list(root, &list)?;
        eprintln!("package list: {}", packages.source.display());
        let mut paks = Vec::new();
        for path in &packages.files {
            eprint!("  open {} ... ", path.display());
            let pak = PakFile::open(path)?;
            eprintln!("ok");
            paks.push(pak);
        }
        Ok(Self { paks })
    }

    fn read(&mut self, virtual_path: &str) -> Result<Option<Vec<u8>>, String> {
        let gbk = encode_virtual_path(virtual_path)?;
        self.read_id(file_name_to_id(&gbk))
    }

    fn read_id(&mut self, id: u32) -> Result<Option<Vec<u8>>, String> {
        for pak in &mut self.paks {
            if let Some(bytes) = pak.read_id(id)? {
                return Ok(Some(bytes));
            }
        }
        Ok(None)
    }
}

fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "client" => fill_client(),
        "spr" => export_spr(),
        "ground" => export_ground(),
        "npc" => export_npc(),
        "player" => export_player(),
        "audio" => export_audio(),
        "minimap" => export_minimap(),
        "login" => export_login(),
        "map" => export_map(),
        "ui" => export_ui(),
        "cursors" => export_cursors(),
        _ => run(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), String> {
    let mut catalog = Catalog::open()?;
    let out_root = out_root();
    fs::create_dir_all(out_root.join("client")).map_err(|e| e.to_string())?;
    fs::create_dir_all(out_root.join("server")).map_err(|e| e.to_string())?;

    let mut queue: VecDeque<Job> = VecDeque::new();
    for (path, sides) in static_files() {
        queue.push_back(Job {
            path: path.to_string(),
            sides,
            required: true,
        });
    }

    let mut seen: HashSet<(String, u8)> = HashSet::new();
    let mut missing_server = Vec::new();
    let mut missing_client = Vec::new();
    let mut wrote_server = 0u32;
    let mut wrote_client = 0u32;
    let mut region_server_ok = 0u32;
    let mut region_server_miss = 0u32;
    let mut region_client_ok = 0u32;
    let mut region_client_miss = 0u32;
    let mut maps_expanded = false;
    let mut worldset: Option<Vec<u8>> = None;
    let mut maplist: Option<Vec<u8>> = None;
    let mut ui_setting: Option<Vec<u8>> = None;
    let mut themes_expanded = false;

    while let Some(job) = queue.pop_front() {
        let server = job.sides & SERVER != 0;
        let client = job.sides & CLIENT != 0;
        let need_server = server && seen.insert((job.path.clone(), SERVER));
        let need_client = client && seen.insert((job.path.clone(), CLIENT));
        if !need_server && !need_client {
            continue;
        }

        let bytes = match catalog.read(&job.path)? {
            Some(bytes) => bytes,
            None => {
                if job.required {
                    if need_server {
                        missing_server.push(job.path.clone());
                    }
                    if need_client {
                        missing_client.push(job.path.clone());
                    }
                } else if job.path.contains("Region_S.dat") {
                    region_server_miss += 1;
                } else if job.path.contains("Region_C.dat") {
                    region_client_miss += 1;
                }
                continue;
            }
        };

        if need_server {
            write_side(&out_root, "server", &job.path, &bytes)?;
            wrote_server += 1;
            if !job.required {
                region_server_ok += 1;
            }
        }
        if need_client {
            write_side(&out_root, "client", &job.path, &bytes)?;
            wrote_client += 1;
            if !job.required {
                region_client_ok += 1;
            }
        }

        let lower = job.path.to_ascii_lowercase();
        if lower.ends_with("worldset.ini") {
            worldset = Some(bytes.clone());
        } else if lower.ends_with("maplist.ini") {
            maplist = Some(bytes.clone());
        } else if lower.ends_with("\\ui\\setting.ini") {
            ui_setting = Some(bytes.clone());
        }

        if !maps_expanded {
            if let (Some(world), Some(list)) = (&worldset, &maplist) {
                maps_expanded = true;
                enqueue_maps(&mut queue, world, list);
            }
        }
        if !themes_expanded {
            if let Some(setting) = &ui_setting {
                themes_expanded = true;
                enqueue_themes(&mut queue, setting);
            }
        }

        if job.path.to_ascii_lowercase().ends_with(".wor") {
            expand_wor(&mut queue, &job.path, &bytes, true, true);
        }

        if is_text_path(&job.path) {
            let text = decode(&bytes);
            if lower.ends_with("npcs.txt") {
                enqueue_npc_scripts(&mut queue, &text);
            }
            for found in find_virtual_paths(&text) {
                let Some(sides) = sides_for_discovered(&found) else {
                    continue;
                };
                queue.push_back(Job {
                    path: found,
                    sides,
                    required: true,
                });
            }
        } else if job.path.ends_with(".dat") {
            for found in lua_paths_in_bytes(&bytes) {
                let sides = sides_for_discovered(&found).unwrap_or(SERVER);
                queue.push_back(Job {
                    path: found,
                    sides,
                    required: true,
                });
            }
        }

        let done = wrote_server + wrote_client;
        if done % 500 == 0 {
            eprintln!("wrote {wrote_server} server, {wrote_client} client, queue {}", queue.len());
        }
    }

    missing_server.sort();
    missing_client.sort();
    write_report(&out_root.join("missing-server.txt"), &missing_server)?;
    write_report(&out_root.join("missing-client.txt"), &missing_client)?;

    eprintln!();
    eprintln!("server files written: {wrote_server}");
    eprintln!("client files written: {wrote_client}");
    eprintln!("server regions found/missing: {region_server_ok}/{region_server_miss}");
    eprintln!("client regions found/missing: {region_client_ok}/{region_client_miss}");
    eprintln!("required server files missing from pak: {}", missing_server.len());
    eprintln!("required client files missing from pak: {}", missing_client.len());
    for path in &missing_server {
        eprintln!("  server missing {path}");
    }
    for path in &missing_client {
        eprintln!("  client missing {path}");
    }
    Ok(())
}

/// Fill `data/client` without touching `data/server`.
///
/// A path both sides open is copied from the server tree. A path only the
/// client opens is unpacked from the 2003 client paks.
fn fill_client() -> Result<(), String> {
    let out_root = out_root();
    let server_root = out_root.join("server");
    let client_root = out_root.join("client");
    fs::create_dir_all(&client_root).map_err(|e| e.to_string())?;
    let server_files = index_server(&server_root)?;
    eprintln!("server files indexed: {}", server_files.len());

    let mut on_client: HashSet<String> = HashSet::new();
    let mut shared_script = 0u32;
    let mut shared_settings = 0u32;
    let mut shared_maps = 0u32;
    for (key, path) in &server_files {
        if key.starts_with(r"\script\") && (key.ends_with(".lua") || key.ends_with(".txt")) {
            copy_server_file(&client_root, &server_root, path)?;
            on_client.insert(key.clone());
            shared_script += 1;
        }
    }
    eprintln!("shared scripts copied: {shared_script}");

    let mut catalog = Catalog::open()?;
    let mut queue: VecDeque<Job> = VecDeque::new();
    for (path, sides) in static_files() {
        if unloaded_item(path) {
            continue;
        }
        queue.push_back(Job {
            path: path.to_string(),
            sides,
            required: true,
        });
    }

    let mut seen: HashSet<(String, u8)> = HashSet::new();
    let mut missing = Vec::new();
    let mut unpacked_ui = 0u32;
    let mut unpacked_settings = 0u32;
    let mut unpacked_other = 0u32;
    let mut region_ok = 0u32;
    let mut region_miss = 0u32;
    let mut last_region_log = 0u32;
    let mut maps_expanded = false;
    let mut themes_expanded = false;
    let mut worldset: Option<Vec<u8>> = None;
    let mut maplist: Option<Vec<u8>> = None;
    let mut ui_setting: Option<Vec<u8>> = None;

    while let Some(job) = queue.pop_front() {
        let server = job.sides & SERVER != 0;
        let client = job.sides & CLIENT != 0;
        let need_server = server && seen.insert((job.path.clone(), SERVER));
        let need_client = client && seen.insert((job.path.clone(), CLIENT));
        if !need_server && !need_client {
            continue;
        }

        let key = virtual_key_from_vpath(&job.path);
        let disk = server_files.get(&key);
        let bytes = if let Some(path) = disk {
            fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?
        } else if client {
            match catalog.read(&job.path)? {
                Some(bytes) => bytes,
                None => {
                    if job.required {
                        missing.push(job.path);
                    } else if job.path.to_ascii_lowercase().contains("region_c.dat") {
                        region_miss += 1;
                    }
                    continue;
                }
            }
        } else {
            continue;
        };

        if need_client {
            if let Some(path) = disk {
                if on_client.insert(key) {
                    copy_server_file(&client_root, &server_root, path)?;
                    let lower = job.path.to_ascii_lowercase();
                    if lower.contains(r"\script\") {
                        shared_script += 1;
                    } else if lower.contains(r"\maps\") {
                        shared_maps += 1;
                    } else {
                        shared_settings += 1;
                    }
                }
            } else {
                write_side(&out_root, "client", &job.path, &bytes)?;
                if job.required {
                    let lower = job.path.to_ascii_lowercase();
                    if lower.starts_with(r"\ui\") {
                        unpacked_ui += 1;
                    } else if lower.starts_with(r"\settings\") {
                        unpacked_settings += 1;
                    } else {
                        unpacked_other += 1;
                    }
                } else {
                    region_ok += 1;
                }
            }
        }

        let lower = job.path.to_ascii_lowercase();
        if lower.ends_with("worldset.ini") {
            worldset = Some(bytes.clone());
        } else if lower.ends_with("maplist.ini") {
            maplist = Some(bytes.clone());
        } else if lower.ends_with(r"\ui\setting.ini") {
            ui_setting = Some(bytes.clone());
        }
        if !maps_expanded {
            if let (Some(world), Some(list)) = (&worldset, &maplist) {
                maps_expanded = true;
                enqueue_maps(&mut queue, world, list);
            }
        }
        if !themes_expanded {
            if let Some(setting) = &ui_setting {
                themes_expanded = true;
                enqueue_themes(&mut queue, setting);
            }
        }
        if lower.ends_with(".wor") {
            expand_wor(&mut queue, &job.path, &bytes, false, true);
        }
        if is_text_path(&job.path) {
            let text = decode(&bytes);
            if lower.ends_with("npcs.txt") {
                enqueue_npc_scripts(&mut queue, &text);
            }
            for found in find_virtual_paths(&text) {
                let Some(sides) = sides_for_discovered(&found) else {
                    continue;
                };
                queue.push_back(Job {
                    path: found,
                    sides,
                    required: true,
                });
            }
        } else if job.path.ends_with(".dat") {
            for found in lua_paths_in_bytes(&bytes) {
                let sides = sides_for_discovered(&found).unwrap_or(SERVER);
                queue.push_back(Job {
                    path: found,
                    sides,
                    required: true,
                });
            }
        }

        if region_ok > 0 && region_ok % 500 == 0 && region_ok != last_region_log {
            last_region_log = region_ok;
            eprintln!("client regions {region_ok}, queue {}", queue.len());
        }
    }

    missing.sort();
    missing.dedup();
    write_report(&out_root.join("missing-client.txt"), &missing)?;
    eprintln!();
    eprintln!("shared script files copied: {shared_script}");
    eprintln!("shared settings copied: {shared_settings}");
    eprintln!("shared maps copied: {shared_maps}");
    eprintln!("client settings unpacked: {unpacked_settings}");
    eprintln!("client ui unpacked: {unpacked_ui}");
    eprintln!("client other unpacked: {unpacked_other}");
    eprintln!("client regions found/missing: {region_ok}/{region_miss}");
    eprintln!("required client files still missing: {}", missing.len());
    for path in &missing {
        eprintln!("  missing {path}");
    }
    Ok(())
}

fn unloaded_item(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(r"\minebase.txt")
        || lower.ends_with(r"\medmaterialbase.txt")
        || lower.ends_with(r"\unique.txt")
        || lower.ends_with(r"\golditem.txt")
}

fn index_server(root: &Path) -> Result<HashMap<String, PathBuf>, String> {
    let mut files = HashMap::new();
    if root.is_dir() {
        index_dir(root, root, &mut files)?;
    }
    Ok(files)
}

fn index_dir(root: &Path, dir: &Path, files: &mut HashMap<String, PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            index_dir(root, &path, files)?;
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let rel = path.strip_prefix(root).map_err(|e| e.to_string())?;
        let key = format!(
            "\\{}",
            rel.components()
                .map(|component| component.as_os_str().to_string_lossy().to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("\\")
        );
        files.insert(key, path);
    }
    Ok(())
}

fn virtual_key_from_vpath(path: &str) -> String {
    let mut key = path.replace('/', "\\").to_ascii_lowercase();
    if !key.starts_with('\\') {
        key.insert(0, '\\');
    }
    key
}

fn copy_server_file(client_root: &Path, server_root: &Path, source: &Path) -> Result<(), String> {
    let rel = source.strip_prefix(server_root).map_err(|e| e.to_string())?;
    let dest = client_root.join(rel);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::copy(source, &dest).map_err(|e| format!("copy {}: {e}", dest.display()))?;
    Ok(())
}

fn static_files() -> Vec<(&'static str, u8)> {
    let mut files = vec![
        (r"\settings\Skills.txt", BOTH),
        (r"\settings\Missles.txt", BOTH),
        (r"\settings\NpcS.txt", BOTH),
        (r"\settings\武器物理攻击对照表.txt", BOTH),
        (r"\settings\npc\player\level_exp.txt", BOTH),
        (r"\settings\npc\player\level_add.txt", BOTH),
        (r"\settings\npc\player\level_lead_exp.txt", BOTH),
        (r"\settings\npc\player\NewPlayerBaseAttribute.ini", BOTH),
        (r"\settings\npc\player\BaseValue.ini", BOTH),
        (r"\settings\npc\PKRate.ini", SERVER),
        (r"\settings\npc\player\PKPunish.txt", SERVER),
        (r"\settings\npc\NpcGoldTemplate.txt", BOTH),
        (r"\settings\tong\TongSet.ini", BOTH),
        (r"\settings\buysell.txt", BOTH),
        (r"\settings\goods.txt", BOTH),
        (r"\settings\item\AbradeRate.ini", BOTH),
        (r"\settings\item\MeleeRes.txt", BOTH),
        (r"\settings\item\RangeRes.txt", BOTH),
        (r"\settings\item\ArmorRes.txt", BOTH),
        (r"\settings\item\HelmRes.txt", BOTH),
        (r"\settings\item\HorseRes.txt", BOTH),
        (r"\settings\item\GoldEquipRes.txt", BOTH),
        (r"\settings\item\004\GoldEquipRes.txt", BOTH),
        (r"\settings\item\004\magicscript.txt", BOTH),
        (r"\settings\item\004\goldequip.txt", BOTH),
        (r"\settings\item\004\magicattrib_ge.txt", BOTH),
        (r"\settings\obj\ObjData.txt", BOTH),
        (r"\settings\obj\MoneyObj.txt", BOTH),
        (r"\settings\obj\ObjNameColor.ini", CLIENT),
        (r"\settings\faction\门派设定.ini", BOTH),
        (r"\settings\npcres\人物类型.txt", BOTH),
        (r"\settings\npcres\普通npc资源.txt", CLIENT),
        (r"\settings\npcres\普通npc资源信息.txt", CLIENT),
        (r"\settings\npcres\状态图形对照表.txt", CLIENT),
        (r"\settings\npcres\主角动作阴影对应表.txt", CLIENT),
        (r"\settings\npcres\主角动作声音表.txt", CLIENT),
        (r"\settings\npcres\npc动作声音表.txt", CLIENT),
        (r"\settings\npcres\界面状态与图形对照表.txt", CLIENT),
        (r"\settings\npcres\瞬间特效.txt", CLIENT),
        (r"\settings\TimerTask.txt", SERVER),
        (r"\settings\task\missions.txt", SERVER),
        (r"\settings\WayPoint.txt", SERVER),
        (r"\settings\Station.txt", SERVER),
        (r"\settings\StationPrice.txt", SERVER),
        (r"\settings\WayPointPrice.txt", SERVER),
        (r"\settings\Wharf.txt", SERVER),
        (r"\settings\WharfPrice.txt", SERVER),
        (r"\settings\MapList.ini", BOTH),
        (r"\settings\RevivePos.ini", SERVER),
        (r"\settings\Weather\Weather.ini", BOTH),
        (r"\settings\StringResource.txt", CLIENT),
        (r"\settings\RankSetting.txt", CLIENT),
        (r"\settings\ClientWeaponSkill.txt", CLIENT),
        (r"\settings\AdjustColor.txt", CLIENT),
        (r"\settings\MagicDesc.Ini", CLIENT),
        (r"\settings\SoundList.txt", CLIENT),
        (r"\settings\music\MusicSet.txt", CLIENT),
        (r"\settings\music\MusicFightSet.ini", CLIENT),
        (r"\settings\chatsent.flt", CLIENT),
        (r"\settings\ServerList.ini", CLIENT),
        (r"\settings\NativePlaceList.ini", CLIENT),
        (r"\maps\WorldSet.ini", SERVER),
        (r"\script\ServerScript.lua", SERVER),
        (r"\script\gmscript.lua", SERVER),
        (r"\script\npclevelscript\npclevelscript.lua", BOTH),
        (r"\Ui\Setting.ini", CLIENT),
        (r"\Ui\DefConfig.Ini", CLIENT),
        (r"\Ui\autoexec.lua", CLIENT),
        (r"\Ui\五行.ini", CLIENT),
        (r"\Ui\杂烩.ini", CLIENT),
        (r"\Ui\表情大全.ini", CLIENT),
        (r"\Ui\DefaultMessage.ini", CLIENT),
        (r"\Ui\NewEnterInfo.ini", CLIENT),
        (r"\Ui\ChatPics.ini", CLIENT),
        (r"\Ui\船鳍配置.lua", CLIENT),
        (r"\Ui\Default\小地图颜色.ini", CLIENT),
    ];
    for name in [
        "minebase.txt",
        "questkey.txt",
        "potion.txt",
        "medmaterialbase.txt",
        "MeleeWeapon.txt",
        "RangeWeapon.txt",
        "Armor.txt",
        "Helm.txt",
        "Boot.txt",
        "Belt.txt",
        "Amulet.txt",
        "Ring.txt",
        "Cuff.txt",
        "Pendant.txt",
        "Horse.txt",
        "TownPortal.txt",
        "unique.txt",
        "magicattrib.txt",
        "GoldItem.txt",
    ] {
        files.push((box_leak(&format!(r"\settings\item\{name}")), BOTH));
    }
    files
}

fn box_leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

fn enqueue_maps(queue: &mut VecDeque<Job>, worldset: &[u8], maplist: &[u8]) {
    let world = decode(worldset);
    let maps = decode(maplist);
    let mut ids = Vec::new();
    for (key, value) in ini_pairs(&world, "World") {
        if key.to_ascii_lowercase().starts_with("world") {
            if let Ok(id) = value.parse::<i32>() {
                ids.push(id);
            }
        }
    }
    eprintln!("WorldSet maps: {}", ids.len());
    for id in ids {
        let Some(folder) = ini_get(&maps, "List", &id.to_string()) else {
            eprintln!("MapList.ini has no entry for world {id}");
            continue;
        };
        let folder = folder.replace('/', "\\");
        let wor = format!(r"\maps\{folder}.wor");
        queue.push_back(Job {
            path: wor.clone(),
            sides: BOTH,
            required: true,
        });
    }
}

fn enqueue_themes(queue: &mut VecDeque<Job>, setting: &[u8]) {
    let text = decode(setting);
    let count: i32 = ini_get(&text, "Theme", "Count").and_then(|s| s.parse().ok()).unwrap_or(0);
    let schemes = [
        "公共.ini",
        "选服务器.ini",
        "打造物品.ini",
        "新建角色.ini",
        "选项.ini",
        "玩家信息主界面.ini",
        "玩家信息主界面最小化.ini",
        "选新手村.ini",
        "技能选择树.ini",
        "系统消息.ini",
        "帮会职位任命.ini",
        "输入字串界面2.ini",
        "帮会管理界面.ini",
        "聊天主窗口.ini",
        "简单帮助界面.ini",
        "详细帮助界面.ini",
        "登陆过程背景窗口.ini",
        "消息集合面板_左.ini",
        "消息集合面板_右.ini",
        "排名的临时文件.ini",
        "排名.ini",
        "登陆过程提示.ini",
        "选游戏存档人物.ini",
        "选择附近玩家.ini",
        "技能主窗口.ini",
        "生活技能分页.ini",
        "战斗技能分页.ini",
        "战斗技能细分页.ini",
        "任务记事.ini",
        "任务记事-系统任务分页.ini",
        "任务记事-个人记事分页.ini",
        "小地图_世界地图版.ini",
        "表情符号选择窗口.ini",
        "开始.ini",
        "小地图_小.ini",
        "小地图_浏览版.ini",
        "新闻消息来了.ini",
        "密码询问窗口.ini",
        "弹出说明文字.ini",
        "提示2.ini",
        "npc买卖界面.ini",
        "玩家间交易.ini",
        "登陆.ini",
        "滚动选择界面.ini",
        "新手进入的初始界面.ini",
        "ESC打开的界面.ini",
        "看对方玩家装备.ini",
        "随身物品.ini",
        "工具控制条.ini",
        "顶部控制条.ini",
        "选颜色.ini",
        "玩家装备与人物状态.ini",
        "输入字串界面.ini",
        "提示.ini",
        "你一句我一句聊天.ini",
        "储物箱.ini",
        "买卖确认.ini",
        "装备.ini",
        "取钱界面.ini",
        "聊天状态设置窗口.ini",
        "加入组队.ini",
        "快速输入消息界面.ini",
        "新建角色选属性.ini",
        "新建队伍.ini",
        "下载补钉.ini",
        "多项选择界面.ini",
    ];
    for i in 0..count {
        let Some(theme_path) = ini_get(&text, "Theme", &format!("{i}_Path")) else {
            continue;
        };
        for scheme in schemes {
            queue.push_back(Job {
                path: format!(r"\Ui\{theme_path}\{scheme}"),
                sides: CLIENT,
                required: true,
            });
        }
    }
}

fn write_side(root: &Path, side: &str, virtual_path: &str, bytes: &[u8]) -> Result<(), String> {
    let rel = virtual_path
        .trim_start_matches(['\\', '/'])
        .replace('\\', "/")
        .to_ascii_lowercase();
    let path = root.join(side).join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

fn write_report(path: &Path, lines: &[String]) -> Result<(), String> {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    fs::write(path, text).map_err(|e| e.to_string())
}

/// After a `.wor` is written, the caller has already queued it as required.
/// Region cells are expanded by scanning the written wor bytes via find? No.
/// Hook: when the path ends with .wor, parse rect and enqueue regions.
fn expand_wor(
    queue: &mut VecDeque<Job>,
    virtual_wor: &str,
    bytes: &[u8],
    server: bool,
    client: bool,
) {
    let text = decode(bytes);
    let Some(rect) = ini_get(&text, "MAIN", "rect") else {
        return;
    };
    let nums: Vec<i32> = rect
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|s| s.parse().ok())
        .collect();
    if nums.len() < 4 {
        return;
    }
    let (left, top, right, bottom) = (nums[0], nums[1], nums[2], nums[3]);
    let width = right - left + 1;
    let height = bottom - top + 1;
    if width <= 0 || height <= 0 || width > 512 || height > 512 {
        eprintln!("skip region grid {virtual_wor} {width}x{height}");
        return;
    }
    let folder = virtual_wor
        .trim_end_matches(".wor")
        .trim_end_matches(".WOR");
    for y in top..=bottom {
        for x in left..=right {
            if server {
                queue.push_back(Job {
                    path: format!(r"{folder}\v_{y:03}\{x:03}_Region_S.dat"),
                    sides: SERVER,
                    required: false,
                });
            }
            if client {
                queue.push_back(Job {
                    path: format!(r"{folder}\v_{y:03}\{x:03}_Region_C.dat"),
                    sides: CLIENT,
                    required: false,
                });
            }
        }
    }
}

fn is_text_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".txt")
        || lower.ends_with(".ini")
        || lower.ends_with(".lua")
        || lower.ends_with(".flt")
        || lower.ends_with(".wor")
}

/// Which side opens a path found inside another file.
///
/// `g_IniScriptEngine` runs on both binaries and loads every `.lua`/`.txt`
/// under `\script`. Drop tables and boss lists are server-only. UI paths are client.
fn sides_for_discovered(path: &str) -> Option<u8> {
    let lower = path.to_ascii_lowercase();
    if lower.contains("\\script\\") {
        Some(BOTH)
    } else if lower.contains("\\droprate\\") || lower.contains("\\settings\\maps\\") {
        Some(SERVER)
    } else if lower.starts_with("\\ui\\") {
        Some(CLIENT)
    } else {
        None
    }
}

fn enqueue_npc_scripts(queue: &mut VecDeque<Job>, text: &str) {
    let mut lines = text.lines();
    let Some(header) = lines.next() else {
        return;
    };
    let cols: Vec<String> = header.split('\t').map(|s| s.trim().to_ascii_lowercase()).collect();
    let level = cols.iter().position(|c| c == "levelscript");
    let action = cols.iter().position(|c| c == "actionscript");
    let drop = cols.iter().position(|c| c == "dropratefile");
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        if let Some(i) = level {
            if let Some(path) = cells.get(i).and_then(|s| normalize_discovered(s.trim())) {
                queue.push_back(Job {
                    path,
                    sides: BOTH,
                    required: true,
                });
            }
        }
        if let Some(i) = action {
            if let Some(path) = cells.get(i).and_then(|s| normalize_discovered(s.trim())) {
                queue.push_back(Job {
                    path,
                    sides: BOTH,
                    required: true,
                });
            }
        }
        if let Some(i) = drop {
            if let Some(path) = cells.get(i).and_then(|s| normalize_discovered(s.trim())) {
                queue.push_back(Job {
                    path,
                    sides: SERVER,
                    required: true,
                });
            }
        }
    }
}

fn find_virtual_paths(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '\\' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < chars.len() && is_path_char(chars[i]) {
            i += 1;
        }
        let raw: String = chars[start..i].iter().collect();
        if let Some(path) = normalize_discovered(&raw) {
            found.push(path);
        }
    }
    found
}

fn is_path_char(c: char) -> bool {
    c == '\\' || c == '/' || c == '.' || c == '_' || c == '-' || c.is_ascii_alphanumeric() || !c.is_ascii()
}

fn normalize_discovered(raw: &str) -> Option<String> {
    let mut path = raw.replace('/', "\\");
    while path.contains("\\\\") {
        path = path.replace("\\\\", "\\");
    }
    let lower = path.to_ascii_lowercase();
    let ext_ok = lower.ends_with(".lua")
        || lower.ends_with(".ini")
        || lower.ends_with(".txt")
        || lower.ends_with(".flt")
        || lower.ends_with(".wor");
    if !ext_ok || path.len() < 8 || path.len() > 180 {
        return None;
    }
    if !path.starts_with('\\') {
        return None;
    }
    Some(path)
}

fn lua_paths_in_bytes(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let needle = b".lua";
    let mut i = 0;
    while i + needle.len() <= bytes.len() {
        if bytes[i..].starts_with(needle) {
            let mut start = i;
            while start > 0 {
                let b = bytes[start - 1];
                if b == b'\\' || b == b'/' || b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.' || b >= 0x80 {
                    start -= 1;
                } else {
                    break;
                }
            }
            let slice = &bytes[start..i + needle.len()];
            if let Some(text) = decode_path_bytes(slice) {
                if let Some(path) = normalize_discovered(&text) {
                    found.push(path);
                }
            }
            i += needle.len();
        } else {
            i += 1;
        }
    }
    found
}

fn decode(bytes: &[u8]) -> String {
    jx_data::decode_text_utf8_first(bytes)
}

fn decode_path_bytes(bytes: &[u8]) -> Option<String> {
    let body = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(body) {
        return Some(text.to_owned());
    }
    let (text, _, err) = GBK.decode(bytes);
    if err {
        None
    } else {
        Some(text.into_owned())
    }
}

fn ini_pairs(text: &str, section: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut in_section = false;
    for raw in text.lines() {
        let line = raw.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = &line[1..line.len() - 1];
            in_section = name.eq_ignore_ascii_case(section);
            continue;
        }
        if !in_section {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            pairs.push((key.trim().to_string(), value.trim().to_string()));
        }
    }
    pairs
}

fn ini_get(text: &str, section: &str, key: &str) -> Option<String> {
    ini_pairs(text, section)
        .into_iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

fn encode_virtual_path(path: &str) -> Result<Vec<u8>, String> {
    let mut normalized = path.replace('/', "\\");
    if !normalized.starts_with('\\') {
        normalized.insert(0, '\\');
    }
    let (encoded, _, had_errors) = GBK.encode(&normalized);
    if had_errors {
        return Err(format!("path is not GBK-encodable: {path}"));
    }
    Ok(encoded.into_owned())
}

fn default_list(root: &Path) -> Result<PathBuf, String> {
    let config = root.join("config.ini");
    if config.is_file() {
        let text = fs::read_to_string(&config).map_err(|e| e.to_string())?;
        if text.to_ascii_lowercase().contains("[package]") {
            return Ok(config);
        }
    }
    for name in ["packagexp.ini", "package.ini"] {
        let path = root.join(name);
        if path.is_file() {
            return Ok(path);
        }
    }
    Err("no package list".into())
}

/// Extract every `.spr` / `.wav`-free sprite path named by a client text file.
/// The paks are hash-indexed, so names must come from ini/txt/lua references.
fn export_spr() -> Result<(), String> {
    let client_root = out_root().join("client");
    let mut catalog = Catalog::open()?;
    let mut seen: HashSet<String> = HashSet::new();
    let (mut ok, mut miss) = (0u32, Vec::new());
    let mut stack = vec![client_root.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "maps" || n == "Spr") {
                    continue;
                }
                stack.push(path);
                continue;
            }
            let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
            if !matches!(ext.as_str(), "ini" | "txt" | "lua") {
                continue;
            }
            let Ok(bytes) = fs::read(&path) else { continue };
            for found in spr_paths(&decode(&bytes)) {
                if !seen.insert(found.to_ascii_lowercase()) {
                    continue;
                }
                match catalog.read(&found) {
                    Ok(Some(b)) => {
                        // canonical top dir so Linux sees one `Spr/` tree
                        let canon = match found.get(..5) {
                            Some(h) if h.eq_ignore_ascii_case("\\spr\\") => format!("\\Spr\\{}", &found[5..]),
                            _ => found.clone(),
                        };
                        write_side(&out_root(), "client", &canon, &b)?;
                        ok += 1;
                    }
                    Ok(None) => miss.push(found),
                    Err(e) => {
                        eprintln!("skip {found}: {e}");
                        miss.push(found);
                    }
                }
            }
        }
    }
    eprintln!("spr exported {ok}, missing {}", miss.len());
    write_report(&out_root().join("missing-spr.txt"), &miss)
}

fn spr_paths(text: &str) -> Vec<String> {
    ext_paths(text, ".spr", false)
}

fn ext_paths(text: &str, ext: &str, allow_short: bool) -> Vec<String> {
    let mut out = Vec::new();
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(ext) {
        let end = from + i + ext.len();
        // Ensure match ends cleanly (next char isn't alphanumeric/path char like `.wavx`)
        let next_ok = text[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
        if next_ok {
            let head = &text[..from + i];
            let start = head
                .rfind(|c: char| !(is_path_char(c) || (!allow_short && c == ' ')))
                .map(|p| p + head[p..].chars().next().unwrap().len_utf8())
                .unwrap_or(0);
            let mut raw = text[start..end].trim().replace('/', "\\");
            while raw.contains("\\\\") {
                raw = raw.replace("\\\\", "\\");
            }
            let min_len = if allow_short { ext.len() + 1 } else { 9 };
            if raw.len() >= min_len && raw.len() < 200 {
                if allow_short {
                    out.push(raw);
                } else {
                    if !raw.starts_with('\\') {
                        raw.insert(0, '\\');
                    }
                    out.push(raw);
                }
            }
        }
        from = end;
    }
    out
}

/// Pull every sprite named by Ground.dat in the client region files.
fn export_ground() -> Result<(), String> {
    let root = out_root();
    let mut catalog = Catalog::open()?;
    let mut names: HashSet<String> = HashSet::new();
    let mut stack = vec![root.join("client/maps")];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.to_string_lossy().ends_with("_Region_C.dat") {
                if let Ok(b) = fs::read(&path) {
                    ground_names(&b, &mut names);
                }
            }
        }
    }
    eprintln!("ground sprite names: {}", names.len());
    let (mut ok, mut miss) = (0u32, Vec::new());
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort();
    for n in names {
        match catalog.read(&n) {
            Ok(Some(b)) => {
                write_side(&root, "client", &n, &b)?;
                ok += 1;
            }
            Ok(None) => miss.push(n),
            Err(e) => {
                eprintln!("skip {n}: {e}");
                miss.push(n);
            }
        }
    }
    eprintln!("ground exported {ok}, missing {}", miss.len());
    write_report(&root.join("missing-ground.txt"), &miss)
}

fn ground_names(d: &[u8], out: &mut HashSet<String>) {
    let u32_at = |p: usize| d.get(p..p + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let Some(n) = u32_at(0) else { return };
    if n < 5 || n > 16 {
        return;
    }
    let base = 4 + 8 * n;
    // BuildinObj.Dat: 16-byte head, then 228-byte records with the name at +56
    if let (Some(o), Some(l)) = (u32_at(4 + 8 * 5), u32_at(8 + 8 * 5)) {
        if let Some(b) = d.get(base + o..base + o + l) {
            let count = b.get(0..4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize).unwrap_or(0);
            for i in 0..count {
                let q = 16 + i * 228;
                let Some(name) = b.get(q + 56..q + 184) else { break };
                let name = name.split(|&c| c == 0).next().unwrap_or(&[]);
                if !name.is_empty() {
                    out.insert(decode(name));
                }
            }
        }
    }
    let (Some(off), Some(len)) = (u32_at(4 + 8 * 4), u32_at(8 + 8 * 4)) else { return };
    let Some(g) = d.get(base + off..base + off + len) else { return };
    let rd16 = |p: usize| g.get(p..p + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let Some(nodes) = g.get(0..4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize) else { return };
    let mut p = 12;
    for _ in 0..nodes {
        let Some(l) = rd16(p + 6) else { return };
        let Some(name) = g.get(p + 8..p + 8 + l) else { return };
        let name = name.split(|&b| b == 0).next().unwrap_or(&[]);
        out.insert(decode(name));
        p += 8 + l;
    }
    // cover-ground objects: 4+4+128+2+2+2+1+1+2 = 146 bytes with pack(2)
    let objs = g.get(4..8).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize).unwrap_or(0);
    let off = g.get(8..12).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize).unwrap_or(p);
    for i in 0..objs {
        let q = off + i * 146;
        let Some(name) = g.get(q + 8..q + 136) else { break };
        let name = name.split(|&b| b == 0).next().unwrap_or(&[]);
        if !name.is_empty() {
            out.insert(decode(name));
        }
    }
}

/// Stand/walk sprites of every ordinary NPC type (`人物类型.txt` + `普通npc资源.txt`).
fn export_npc() -> Result<(), String> {
    let root = out_root();
    let cs = root.join("client/settings");
    let types = decode(&fs::read(cs.join("npcres/人物类型.txt")).map_err(|e| e.to_string())?);
    let res = decode(&fs::read(cs.join("npcres/普通npc资源.txt")).map_err(|e| e.to_string())?);
    let rows: std::collections::HashMap<String, Vec<String>> = res
        .lines()
        .skip(1)
        .map(|l| l.trim_end_matches('\r').split('\t').map(|c| c.to_string()).collect::<Vec<_>>())
        .filter(|c| !c[0].is_empty())
        .map(|c| (c[0].clone(), c))
        .collect();
    let mut catalog = Catalog::open()?;
    let (mut ok, mut miss) = (0u32, Vec::new());
    for line in types.lines().skip(1) {
        let c: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
        if c.len() < 3 || c[1] != "普通npc" {
            continue;
        }
        let Some(row) = rows.get(c[0]) else { continue };
        // columns: 1 战斗站立, 2 普通站立1, 3 普通站立2, 5 普通行走, 8 受伤, 9 死亡, 10 攻击1
        for i in [1usize, 2, 3, 5, 8, 9, 10] {
            let Some(file) = row.get(i).filter(|f| !f.is_empty()) else { continue };
            let path = format!("\\{}\\{}", c[2].trim_matches('\\'), file);
            match catalog.read(&path) {
                Ok(Some(b)) => {
                    let canon = match path.get(..5) {
                        Some(h) if h.eq_ignore_ascii_case("\\spr\\") => format!("\\Spr\\{}", &path[5..]),
                        _ => path.clone(),
                    };
                    write_side(&root, "client", &canon, &b)?;
                    ok += 1;
                }
                _ => miss.push(path),
            }
        }
    }
    eprintln!("npc sprites exported {ok}, missing {}", miss.len());
    write_report(&root.join("missing-npc.txt"), &miss)
}

fn write_client_canon(root: &Path, virtual_path: &str, bytes: &[u8]) -> Result<(), String> {
    let canon = match virtual_path.get(..5) {
        Some(h) if h.eq_ignore_ascii_case("\\spr\\") => format!("\\Spr\\{}", &virtual_path[5..]),
        _ => match virtual_path.get(..7) {
            Some(h) if h.eq_ignore_ascii_case("\\sound\\") => format!("\\Sound\\{}", &virtual_path[7..]),
            _ => match virtual_path.get(..7) {
                Some(h) if h.eq_ignore_ascii_case("\\music\\") => format!("\\Music\\{}", &virtual_path[7..]),
                _ => virtual_path.to_string(),
            },
        },
    };
    write_side(root, "client", &canon, bytes)
}

fn default_equip_idx(path: &Path) -> usize {
    let Ok(bytes) = fs::read(path) else { return 18 };
    let text = decode(&bytes);
    let Some(row2) = text.lines().nth(1) else { return 18 };
    let val = row2
        .trim_end_matches('\r')
        .split('\t')
        .nth(1)
        .and_then(|s| s.trim().parse::<isize>().ok())
        .unwrap_or(20);
    (val - 2).max(0) as usize
}

/// Export special-NPC (player) resource tables and starter-village sprites + shadows.
fn export_player() -> Result<(), String> {
    let root = out_root();
    let cs = root.join("client/settings");
    let types = decode(&fs::read(cs.join("npcres/人物类型.txt")).map_err(|e| e.to_string())?);
    let shadows = decode(&fs::read(cs.join("npcres/主角动作阴影对应表.txt")).map_err(|e| e.to_string())?);
    let helm_equip = default_equip_idx(&cs.join("item/HelmRes.txt"));
    let armor_equip = default_equip_idx(&cs.join("item/ArmorRes.txt"));

    let mut catalog = Catalog::open()?;
    let (mut ok, mut miss) = (0u32, Vec::new());

    // Action index table
    let action_tbl = "\\settings\\npcres\\动作编号表.txt";
    match catalog.read(action_tbl) {
        Ok(Some(b)) => {
            write_client_canon(&root, action_tbl, &b)?;
            ok += 1;
        }
        _ => miss.push(action_tbl.to_string()),
    }

    let mut wanted_actions: Vec<String> = [
        "空手站立1",
        "空手站立2",
        "空手走路",
        "空手跑步",
        "空手攻击",
        "空手受伤",
        "空手死亡",
        "空手魔法",
        "暗器投掷",
        "打坐",
        "跳跃",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let mut special_paths: HashMap<String, String> = HashMap::new();
    let mut exported_sprs: HashSet<String> = HashSet::new();

    for line in types.lines().skip(1) {
        let c: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
        if c.len() < 3 || c[1] != "特殊npc" {
            continue;
        }
        let name = c[0].trim();
        let res_path = c[2].trim().trim_matches('\\');
        special_paths.insert(name.to_string(), res_path.to_string());

        let mut part_tables: Vec<(usize, Vec<u8>)> = Vec::new();
        let mut rel_actions: HashSet<String> = wanted_actions.iter().cloned().collect();
        for (col_idx, cell) in c.iter().enumerate().skip(3).take(15) {
            let file = cell.trim();
            if file.is_empty() {
                continue;
            }
            let vpath = format!("\\settings\\npcres\\{file}");
            match catalog.read(&vpath) {
                Ok(Some(b)) => {
                    write_client_canon(&root, &vpath, &b)?;
                    ok += 1;
                    // Column 4 is 武器行为关联表1 (unmounted weapon -> action table)
                    if col_idx == 4 && name == "男主角" {
                        let rel_txt = decode(&b);
                        for rline in rel_txt.lines().skip(1) {
                            for act in rline.trim_end_matches('\r').split('\t').skip(1) {
                                let act = act.trim();
                                if !act.is_empty() {
                                    rel_actions.insert(act.to_string());
                                    if !wanted_actions.iter().any(|w| w == act) {
                                        wanted_actions.push(act.to_string());
                                    }
                                }
                            }
                        }
                    }
                    part_tables.push((col_idx, b));
                }
                _ => miss.push(vpath),
            }
            // Also export `<stem>信息.txt` counterpart if present
            if let Some(stem) = file.strip_suffix(".txt") {
                let info_vpath = format!("\\settings\\npcres\\{stem}信息.txt");
                if let Ok(Some(b)) = catalog.read(&info_vpath) {
                    write_client_canon(&root, &info_vpath, &b)?;
                    ok += 1;
                }
            }
        }

        // Columns 7..=14 are 头部, 发型, 肩膀, 躯体, 左手, 右手, 左手武器, 右手武器.
        // For 男主角 export all equipment appearances across all unmounted weapon actions;
        // for other special NPCs keep the starter appearance.
        for (col_idx, bytes) in part_tables {
            let max_col = if name == "男主角" { 14 } else { 12 };
            if !(7..=max_col).contains(&col_idx) {
                continue;
            }
            let text = decode(&bytes);
            let mut lines = text.lines();
            let Some(hdr_line) = lines.next() else { continue };
            let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(|s| s.trim()).collect();
            let act_cols: Vec<usize> = hdr
                .iter()
                .enumerate()
                .filter(|(_, h)| rel_actions.contains(**h))
                .map(|(i, _)| i)
                .collect();

            let all_rows: Vec<&str> = lines.collect();
            let row_indices: Vec<usize> = if name == "男主角" {
                (0..all_rows.len()).collect()
            } else {
                let equip_idx = if col_idx <= 8 { helm_equip } else { armor_equip };
                vec![equip_idx]
            };

            for ridx in row_indices {
                let Some(row_line) = all_rows.get(ridx) else { continue };
                let row: Vec<&str> = row_line.trim_end_matches('\r').split('\t').map(|s| s.trim()).collect();
                for &act_col in &act_cols {
                    let Some(spr_name) = row.get(act_col).filter(|s| !s.is_empty()) else { continue };
                    let spr_path = format!("\\{res_path}\\{spr_name}");
                    if !exported_sprs.insert(spr_path.to_ascii_lowercase()) {
                        continue;
                    }
                    match catalog.read(&spr_path) {
                        Ok(Some(b)) => {
                            write_client_canon(&root, &spr_path, &b)?;
                            ok += 1;
                        }
                        _ => miss.push(spr_path),
                    }
                }
            }
        }
    }

    // Export player shadow sprites for all collected actions
    let mut sh_lines = shadows.lines();
    if let Some(hdr_line) = sh_lines.next() {
        let hdr: Vec<&str> = hdr_line.trim_end_matches('\r').split('\t').map(|s| s.trim()).collect();
        for line in sh_lines {
            let row: Vec<&str> = line.trim_end_matches('\r').split('\t').map(|s| s.trim()).collect();
            let Some(who) = row.first().filter(|s| !s.is_empty()) else { continue };
            let Some(res_path) = special_paths.get(*who) else { continue };
            for act in &wanted_actions {
                let Some(col) = hdr.iter().position(|h| *h == act.as_str()) else { continue };
                let Some(spr_name) = row.get(col).filter(|s| !s.is_empty()) else { continue };
                let spr_path = format!("\\{res_path}\\{spr_name}");
                if !exported_sprs.insert(spr_path.to_ascii_lowercase()) {
                    continue;
                }
                match catalog.read(&spr_path) {
                    Ok(Some(b)) => {
                        write_client_canon(&root, &spr_path, &b)?;
                        ok += 1;
                    }
                    _ => miss.push(spr_path),
                }
            }
        }
    }

    eprintln!("player assets exported {ok}, missing {}", miss.len());
    write_report(&root.join("missing-player.txt"), &miss)
}

fn normalize_wav_vpath(raw: &str) -> String {
    let mut s = raw.replace('/', "\\");
    while s.contains("\\\\") {
        s = s.replace("\\\\", "\\");
    }
    let trimmed = s.trim_start_matches('\\');
    if trimmed.len() >= 6 && trimmed[..6].eq_ignore_ascii_case("sound\\") {
        format!("\\{trimmed}")
    } else {
        format!("\\sound\\{trimmed}")
    }
}

/// Export background MP3s (`GAME_ROOT/Music`) and every `.wav`/`.mp3` referenced by
/// `data/client/settings` and `data/client/Ui` (from `Sound.pak` / paks).
fn export_audio() -> Result<(), String> {
    let root = out_root();
    let client_root = root.join("client");
    let music_src = Path::new(GAME_ROOT).join("Music");
    let music_dst = client_root.join("music");
    fs::create_dir_all(&music_dst).map_err(|e| e.to_string())?;

    let mut seen: HashSet<String> = HashSet::new();
    let mut mp3_copied = 0u32;
    if let Ok(rd) = fs::read_dir(&music_src) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file()
                && p.extension()
                    .and_then(|x| x.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3"))
            {
                let name = e.file_name();
                let dst = music_dst.join(&name);
                fs::copy(&p, &dst).map_err(|err| format!("copy {}: {err}", dst.display()))?;
                let vpath = format!("\\Music\\{}", name.to_string_lossy());
                seen.insert(vpath.to_ascii_lowercase());
                mp3_copied += 1;
            }
        }
    }

    let mut wav_refs: Vec<String> = Vec::new();
    let mut mp3_refs: Vec<String> = Vec::new();
    let mut stack = vec![client_root.join("settings"), client_root.join("Ui")];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
            if !matches!(ext.as_str(), "txt" | "ini" | "lua") {
                continue;
            }
            let Ok(bytes) = fs::read(&p) else { continue };
            let text = decode(&bytes);
            for raw in ext_paths(&text, ".wav", true) {
                let vpath = normalize_wav_vpath(&raw);
                if seen.insert(vpath.to_ascii_lowercase()) {
                    wav_refs.push(vpath);
                }
            }
            for raw in ext_paths(&text, ".mp3", true) {
                let mut vpath = raw.replace('/', "\\");
                while vpath.contains("\\\\") {
                    vpath = vpath.replace("\\\\", "\\");
                }
                if !vpath.starts_with('\\') {
                    vpath.insert(0, '\\');
                }
                if seen.insert(vpath.to_ascii_lowercase()) {
                    mp3_refs.push(vpath);
                }
            }
        }
    }

    wav_refs.sort();
    mp3_refs.sort();

    let mut catalog = Catalog::open()?;
    let (mut wav_ok, mut mp3_ok) = (0u32, 0u32);
    let mut miss = Vec::new();

    for vpath in wav_refs {
        match catalog.read(&vpath) {
            Ok(Some(b)) => {
                write_client_canon(&root, &vpath, &b)?;
                wav_ok += 1;
            }
            Ok(None) => miss.push(vpath),
            Err(e) => {
                eprintln!("skip {vpath}: {e}");
                miss.push(vpath);
            }
        }
    }
    for vpath in mp3_refs {
        match catalog.read(&vpath) {
            Ok(Some(b)) => {
                write_client_canon(&root, &vpath, &b)?;
                mp3_ok += 1;
            }
            Ok(None) => miss.push(vpath),
            Err(e) => {
                eprintln!("skip {vpath}: {e}");
                miss.push(vpath);
            }
        }
    }

    miss.sort();
    eprintln!(
        "audio exported: {mp3_copied} Music/*.mp3 copied, {mp3_ok} mp3 from pak, {wav_ok} wav from pak, {} missing",
        miss.len()
    );
    write_report(&root.join("missing-audio.txt"), &miss)
}

/// Export `*24.jpg` minimap images for every map listed in `settings/MapList.ini`.
fn export_minimap() -> Result<(), String> {
    let root = out_root();
    let maplist_path = root.join("client/settings/maplist.ini");
    let maplist = decode(&fs::read(&maplist_path).map_err(|e| format!("read {}: {e}", maplist_path.display()))?);
    let mut catalog = Catalog::open()?;
    let (mut ok, mut miss) = (0u32, Vec::new());
    let mut seen: HashSet<String> = HashSet::new();

    for (key, folder) in ini_pairs(&maplist, "List") {
        if key.parse::<i32>().is_err() || folder.is_empty() {
            continue;
        }
        let folder = folder.replace('/', "\\");
        let vpath = format!(r"\maps\{folder}24.jpg");
        if !seen.insert(vpath.to_ascii_lowercase()) {
            continue;
        }
        match catalog.read(&vpath)? {
            Some(bytes) => {
                write_side(&root, "client", &vpath, &bytes)?;
                ok += 1;
            }
            None => miss.push(vpath),
        }
    }
    eprintln!("minimaps exported {ok}, missing {}", miss.len());
    write_report(&root.join("missing-minimap.txt"), &miss)
}

/// Export login/char-select/starter-village backgrounds, portraits, and voices.
fn export_login() -> Result<(), String> {
    let root = out_root();
    let mut catalog = Catalog::open()?;
    let mut paths: Vec<String> = vec![
        r"\Spr\Ui3\登入界面\登入-底图.jpg".into(),
        r"\Spr\Ui3\登入界面\登入-底图2.jpg".into(),
        r"\Spr\Ui3\登入界面\新手村地图\巴陵县.jpg".into(),
        r"\Spr\Ui3\登入界面\新手村地图\江津村.jpg".into(),
        r"\Spr\Ui3\登入界面\新手村地图\永乐镇.jpg".into(),
        r"\Spr\Ui3\登入界面\新手村地图\朱仙镇.jpg".into(),
        r"\Spr\Ui3\登入界面\新手村地图\稻香村.jpg".into(),
        r"\sound\select\sound_jm.wav".into(),
        r"\sound\select\sound_mm.wav".into(),
        r"\sound\select\sound_mf.wav".into(),
        r"\sound\select\sound_sf.wav".into(),
        r"\sound\select\sound_hm.wav".into(),
        r"\sound\select\sound_hf.wav".into(),
        r"\sound\select\sound_tm.wav".into(),
        r"\sound\select\sound_tf.wav".into(),
    ];
    for (el, sex) in [
        ("金", "男"),
        ("木", "男"),
        ("木", "女"),
        ("水", "女"),
        ("火", "男"),
        ("火", "女"),
        ("土", "男"),
        ("土", "女"),
    ] {
        for idx in 0..=2 {
            paths.push(format!(
                r"\Spr\Ui3\登入界面\选存档人物\角色_{el}_{sex}_{idx}.spr"
            ));
        }
    }

    let (mut ok, mut miss) = (0u32, 0u32);
    for vpath in &paths {
        match catalog.read(vpath)? {
            Some(bytes) => {
                write_side(&root, "client", vpath, &bytes)?;
                ok += 1;
            }
            None => {
                miss += 1;
                eprintln!("login asset missing: {vpath}");
            }
        }
    }
    eprintln!("login assets exported {ok}, missing {miss}");
    Ok(())
}

/// Loose files of an installed client, which the original engine opens before
/// the paks. Keys are lower-case, `/`-separated, relative to the client root.
struct LooseFiles(HashMap<String, PathBuf>);

impl LooseFiles {
    fn scan(root: &Path, top_dirs: &[&str]) -> Self {
        let mut files = HashMap::new();
        let top = fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            p.is_dir() && top_dirs.iter().any(|d| d.eq_ignore_ascii_case(name))
        });
        let mut stack: Vec<PathBuf> = top.collect();
        while let Some(dir) = stack.pop() {
            for path in fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(rel) = path.strip_prefix(root) {
                    files.insert(loose_key(&rel.to_string_lossy()), path);
                }
            }
        }
        Self(files)
    }

    /// Tries the real name, then the name an unzip tool leaves behind when it
    /// reads the GBK bytes as Latin-1.
    fn find(&self, virtual_path: &str) -> Option<&PathBuf> {
        self.0
            .get(&loose_key(virtual_path))
            .or_else(|| self.0.get(&loose_key(&mojibake_path(virtual_path))))
    }
}

fn loose_key(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches('/').to_lowercase()
}

fn mojibake_path(path: &str) -> String {
    GBK.encode(path).0.iter().map(|&b| b as char).collect()
}

const UI_INIS: &[&str] = &[
    "UiInit",
    "UiLoginBg",
    "UiLogin",
    "UiSelServer",
    "UiSelPlayer",
    "UiConnectInfo",
    "UiPlayerBar",
    "UiHeaderControlBar",
    "UiToolsControlBar",
    "UiSkillTree",
    "弹出说明文字",
    "UiPubLicSetting",
    "UiOptions",
    "UiStoreBox",
    "UiGetMoney",
    "UiSkillsSheet",
    "UiSkillsLive",
    "UiSkillsFightSub",
];

const UI_FONTS: &[&str] = &[
    r"\Font\gbk_fs12.fnt",
    r"\Font\gbk_fs14.fnt",
    r"\Font\gbk_fs16.fnt",
    r"\Font\vt_readable17.fnt",
    r"\Font\vt_readable18.fnt",
];

/// Sprite paths a UI ini names: every active `Image=`, plus the portrait set
/// behind `PlayerImgPrefix`. A value ending in `\` is an empty slot.
fn ui_ini_images(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.trim().split_once('=') else { continue };
        let value = value.trim();
        if value.is_empty() || value.ends_with('\\') {
            continue;
        }
        if key.trim().eq_ignore_ascii_case("Image") {
            out.push(value.to_string());
        } else if key.trim().eq_ignore_ascii_case("PlayerImgPrefix") {
            for body in ["金_男", "木_男", "木_女", "水_女", "火_男", "火_女", "土_男", "土_女"] {
                out.extend((0..=2).map(|i| format!("{value}_{body}_{i}.spr")));
            }
        }
    }
    out
}

/// Export the pre-game and HUD ini files, the art they name, and the fonts.
/// Existing files are never overwritten; differing ones are listed instead.
fn export_ui() -> Result<(), String> {
    let root = out_root();
    let game_root = PathBuf::from(env::var("JX_GAME_ROOT").unwrap_or_else(|_| GAME_ROOT.to_string()));
    let loose = LooseFiles::scan(&game_root, &["ui", "spr", "font"]);
    let existing = LooseFiles::scan(&root.join("client"), &["ui", "spr", "font"]);
    let mut catalog = Catalog::open()?;

    let mut queue: VecDeque<String> = UI_INIS.iter().map(|n| format!(r"\Ui\ui3\{n}.ini")).collect();
    queue.extend(UI_FONTS.iter().map(|f| f.to_string()));
    let mut seen = HashSet::new();
    let (mut wrote, mut same) = (0u32, 0u32);
    let (mut missing, mut differs) = (Vec::new(), Vec::new());
    while let Some(vpath) = queue.pop_front() {
        if !seen.insert(loose_key(&vpath)) {
            continue;
        }
        let bytes = match loose.find(&vpath) {
            Some(path) => Some(fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?),
            None => catalog.read(&vpath)?,
        };
        let Some(bytes) = bytes else {
            missing.push(vpath);
            continue;
        };
        let is_ini = vpath.ends_with(".ini");
        if is_ini {
            queue.extend(ui_ini_images(&decode(&bytes)));
        }
        match existing.find(&vpath) {
            None => {
                // The asset tree spells these folders one way; ini files do not.
                let canon = match vpath.get(..9) {
                    Some(h) if h.eq_ignore_ascii_case(r"\Spr\Ui3\") => format!(r"\Spr\Ui3\{}", &vpath[9..]),
                    _ => vpath.clone(),
                };
                write_client_canon(&root, &canon, &bytes)?;
                wrote += 1;
            }
            Some(path) => {
                let old = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
                // Text already converted to UTF-8 cannot be compared byte for byte.
                let converted = is_ini && old.starts_with(b"\xef\xbb\xbf");
                if old == bytes || converted {
                    same += 1;
                } else {
                    differs.push(format!("{vpath} ({} -> {} bytes)", old.len(), bytes.len()));
                }
            }
        }
    }
    eprintln!("ui assets written {wrote}, already present {same}");
    for path in &differs {
        eprintln!("  kept existing, content differs: {path}");
    }
    for path in &missing {
        eprintln!("  missing: {path}");
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("{} ui assets missing", missing.len()))
    }
}

/// Export one or more maps by world ID from `MapList.ini`:
/// writes `.wor` + `*_Region_C.dat` to both `data/client` and `data/server`,
/// ensures `*24.jpg` exists in `data/client`, and unpacks missing terrain/building sprites.
/// The client embeds these files at build time. The paks hold them by id only:
/// their original path is not known.
const CURSORS: [(&str, u32); 8] = [
    ("normal", 0xf46aef98),
    ("attack", 0x790faab2),
    ("talk", 0x46f1b6c9),
    ("pickup", 0x26379ca5),
    ("use", 0x2560a9d7),
    ("buy", 0x13bc8591),
    ("sell", 0xee485ed1),
    ("repair", 0xd9671d30),
];

fn export_cursors() -> Result<(), String> {
    let mut catalog = Catalog::open()?;
    let dir = out_root().join("client/cursors");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for (name, id) in CURSORS {
        let bytes = catalog
            .read_id(id)?
            .ok_or_else(|| format!("cursor {name} ({id:08x}) is not in the paks"))?;
        let path = dir.join(format!("{name}.cur"));
        fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    eprintln!("{} cursors -> {}", CURSORS.len(), dir.display());
    Ok(())
}

fn export_map() -> Result<(), String> {
    let world_ids: Vec<String> = env::args().skip(2).collect();
    if world_ids.is_empty() {
        return Err("usage: [JX_SERVER_ROOT=<server folder>] pak-export map <world_id> [...]".into());
    }
    let mut catalog = Catalog::open()?;
    // A client has no `*_Region_S.dat` (NPCs, objects, traps). `JX_SERVER_ROOT`
    // names a server folder with its own `package.ini` that supplies them.
    let mut server_catalog = match env::var_os("JX_SERVER_ROOT") {
        Some(root) => Some(Catalog::open_at(Path::new(&root))?),
        None => None,
    };
    let out_root = out_root();
    let maplist_path = out_root.join("server/settings/maplist.ini");
    let maplist_bytes =
        fs::read(&maplist_path).map_err(|e| format!("read {}: {e}", maplist_path.display()))?;
    let maplist_text = decode(&maplist_bytes);

    for id_str in world_ids {
        let rel_folder = ini_get(&maplist_text, "List", &id_str)
            .ok_or_else(|| format!("world {id_str} missing from MapList.ini"))?
            .replace('/', "\\");
        let v_wor = format!(r"\maps\{rel_folder}.wor");
        let v_jpg = format!(r"\maps\{rel_folder}24.jpg");
        let v_folder = format!(r"\maps\{rel_folder}");

        let wor_bytes = catalog
            .read(&v_wor)?
            .ok_or_else(|| format!("{v_wor} missing from pak"))?;
        write_side(&out_root, "client", &v_wor, &wor_bytes)?;
        write_side(&out_root, "server", &v_wor, &wor_bytes)?;

        let jpg_rel = v_jpg.trim_start_matches(['\\', '/']).replace('\\', "/");
        if !out_root.join("client").join(&jpg_rel).is_file() {
            if let Some(jpg_bytes) = catalog.read(&v_jpg)? {
                write_side(&out_root, "client", &v_jpg, &jpg_bytes)?;
            }
        }

        let wor_text = decode(&wor_bytes);
        let rect = ini_get(&wor_text, "MAIN", "rect")
            .ok_or_else(|| format!("{v_wor} missing [MAIN] rect"))?;
        let nums: Vec<i32> = rect
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|s| s.parse().ok())
            .collect();
        if nums.len() < 4 {
            return Err(format!("{v_wor} invalid rect: {rect}"));
        }
        let (left, top, right, bottom) = (nums[0], nums[1], nums[2], nums[3]);
        let (width, height) = (right - left + 1, bottom - top + 1);
        if width <= 0 || height <= 0 || width > 512 || height > 512 {
            return Err(format!("{v_wor} invalid rect bounds: {width}x{height}"));
        }

        let alt_v_folder = rel_folder
            .strip_suffix('村')
            .map(|stem| format!(r"\maps\{stem}"));

        let mut sprite_names: HashSet<String> = HashSet::new();
        let mut cells_ok = 0u32;
        let mut server_cells = 0u32;
        for y in top..=bottom {
            for x in left..=right {
                if let Some(server) = server_catalog.as_mut() {
                    let vs = format!(r"{v_folder}\v_{y:03}\{x:03}_Region_S.dat");
                    if let Some(bytes) = server.read(&vs)? {
                        write_side(&out_root, "server", &vs, &bytes)?;
                        server_cells += 1;
                    }
                }
                let vc = format!(r"{v_folder}\v_{y:03}\{x:03}_Region_C.dat");
                let bytes = match catalog.read(&vc)? {
                    Some(b) => Some(b),
                    None => match alt_v_folder.as_deref() {
                        Some(alt) => {
                            let alt_vc = format!(r"{alt}\v_{y:03}\{x:03}_Region_C.dat");
                            catalog.read(&alt_vc)?
                        }
                        None => None,
                    },
                };
                if let Some(bytes) = bytes {
                    write_side(&out_root, "client", &vc, &bytes)?;
                    write_side(&out_root, "server", &vc, &bytes)?;
                    ground_names(&bytes, &mut sprite_names);
                    cells_ok += 1;
                }
            }
        }

        let mut names: Vec<String> = sprite_names.into_iter().collect();
        names.sort();
        let (mut spr_existing, mut spr_written, mut spr_missing) = (0u32, 0u32, Vec::new());
        for n in names {
            let rel = n.trim_start_matches(['\\', '/']).replace('\\', "/");
            if out_root.join("client").join(&rel).is_file() {
                spr_existing += 1;
                continue;
            }
            match catalog.read(&n) {
                Ok(Some(b)) => {
                    write_side(&out_root, "client", &n, &b)?;
                    spr_written += 1;
                }
                Ok(None) => spr_missing.push(n),
                Err(e) => {
                    eprintln!("skip {n}: {e}");
                    spr_missing.push(n);
                }
            }
        }

        eprintln!(
            "map {id_str} ({rel_folder}): {cells_ok} cells -> client & server, {server_cells} server regions, sprites existing={spr_existing} unpacked={spr_written} missing={}",
            spr_missing.len()
        );
        for m in &spr_missing {
            eprintln!("  missing sprite: {m}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_images_skip_comments_and_empty_slots() {
        let ini = "[A]\r\nImage=\\Spr\\a.spr\r\n;Image=\\Spr\\b.spr\r\nImage=\\Spr\\Ui3\\\r\nImage=\r\n";
        assert_eq!(ui_ini_images(ini), vec![r"\Spr\a.spr".to_string()]);
        assert_eq!(ui_ini_images(r"PlayerImgPrefix=\Spr\角色").len(), 24);
    }

    #[test]
    fn loose_lookup_accepts_latin1_mangled_names() {
        let mangled = loose_key("Spr/Ui3/Ö÷½çÃæ/a.spr");
        let files = LooseFiles(HashMap::from([(mangled, PathBuf::from("hit"))]));
        assert!(files.find(r"\Spr\Ui3\主界面\A.spr").is_some());
        assert!(files.find(r"\Spr\Ui3\登入界面\a.spr").is_none());
    }
}
