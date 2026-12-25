//! The text of the skill popup (`KSkill::GetDesc` and `KMagicDesc::GetDesc` of the VLOFFLINE
//! client) and the Lua `LvlSetScript` values of a skill level. `item_hover` shows the popup.

use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;
use std::sync::OnceLock;

use bevy::prelude::*;
use libloading::{Library, Symbol};

use crate::bitmap_font::wrap_words;
use crate::files::Files;
use crate::hud_ui::{PlayerStats, SkillCatalog, SkillMeta};
use crate::inv_ui::series_name;
use crate::rich_text::{parse, wrap, RichLine};
use crate::ui::parse_ini;

const LUA_TNUMBER: c_int = 3;
const LUA_TSTRING: c_int = 4;
const LUA_TFUNCTION: c_int = 6;

const LUA_SKILL_PRELUDE: &str = r#"
strfind = string.find
strsub = string.sub
strlen = string.len
strlower = string.lower
strupper = string.upper
gsub = string.gsub
format = string.format
floor = math.floor
ceil = math.ceil
abs = math.abs
log10 = function(x) return math.log(x, 10) end
mod = math.fmod
random = math.random
Random = function(n)
    if not n or n <= 0 then return 0 end
    return math.random(0, math.floor(n) - 1)
end
getn = function(t) return t and #t or 0 end
tinsert = table.insert
tremove = table.remove
"#;

type FnNewState = unsafe extern "C" fn() -> *mut c_void;
type FnClose = unsafe extern "C" fn(*mut c_void);
type FnOpenLibs = unsafe extern "C" fn(*mut c_void);
type FnLoadBufferX =
    unsafe extern "C" fn(*mut c_void, *const c_char, usize, *const c_char, *const c_char) -> c_int;
type FnPCallK =
    unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int, isize, *const c_void) -> c_int;
type FnGetGlobal = unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int;
type FnPushLString = unsafe extern "C" fn(*mut c_void, *const c_char, usize) -> *const c_char;
type FnPushInteger = unsafe extern "C" fn(*mut c_void, i64);
type FnType = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnToLString = unsafe extern "C" fn(*mut c_void, c_int, *mut usize) -> *const c_char;
type FnToNumberX = unsafe extern "C" fn(*mut c_void, c_int, *mut c_int) -> f64;
type FnSetTop = unsafe extern "C" fn(*mut c_void, c_int);

struct SkillLuaLib {
    _lib: &'static Library,
    newstate: FnNewState,
    close: FnClose,
    openlibs: FnOpenLibs,
    loadbufferx: FnLoadBufferX,
    pcallk: FnPCallK,
    getglobal: FnGetGlobal,
    pushlstring: FnPushLString,
    pushinteger: FnPushInteger,
    lua_type: FnType,
    tolstring: FnToLString,
    tonumberx: FnToNumberX,
    settop: FnSetTop,
}

unsafe impl Send for SkillLuaLib {}
unsafe impl Sync for SkillLuaLib {}

static SKILL_LUA_LIB: OnceLock<Result<SkillLuaLib, String>> = OnceLock::new();

fn skill_lua_lib() -> Result<&'static SkillLuaLib, String> {
    SKILL_LUA_LIB
        .get_or_init(|| unsafe {
            let mut candidates: Vec<String> = Vec::new();
            if let Ok(custom) = std::env::var("JX_LUA_LIB") {
                if !custom.is_empty() {
                    candidates.push(custom);
                }
            }
            #[cfg(target_os = "macos")]
            candidates.extend(
                [
                    "liblua.5.4.dylib",
                    "liblua5.4.dylib",
                    "/opt/homebrew/opt/lua@5.4/lib/liblua.5.4.dylib",
                    "/opt/homebrew/lib/liblua.5.4.dylib",
                    "/usr/local/opt/lua@5.4/lib/liblua.5.4.dylib",
                    "/usr/local/lib/liblua.5.4.dylib",
                ]
                .into_iter()
                .map(String::from),
            );
            #[cfg(windows)]
            candidates.extend(["lua54.dll", "lua5.4.dll"].into_iter().map(String::from));
            #[cfg(not(any(target_os = "macos", windows)))]
            candidates.extend(
                ["liblua5.4.so.0", "liblua5.4.so", "liblua.so.5.4"]
                    .into_iter()
                    .map(String::from),
            );
            let mut opened = None;
            let mut last_err = String::new();
            for name in &candidates {
                match Library::new(name) {
                    Ok(lib) => {
                        opened = Some(lib);
                        break;
                    }
                    Err(e) => last_err = format!("{name}: {e}"),
                }
            }
            let lib = opened
                .ok_or_else(|| format!("cannot load Lua 5.4 shared library ({last_err})"))?;
            let lib_ref: &'static Library = Box::leak(Box::new(lib));
            macro_rules! sym {
                ($name:literal) => {{
                    let s: Symbol<_> = lib_ref.get($name).map_err(|e| {
                        format!(
                            "missing symbol {}: {e}",
                            std::str::from_utf8($name).unwrap_or("?")
                        )
                    })?;
                    *s
                }};
            }
            Ok(SkillLuaLib {
                _lib: lib_ref,
                newstate: sym!(b"luaL_newstate\0"),
                close: sym!(b"lua_close\0"),
                openlibs: sym!(b"luaL_openlibs\0"),
                loadbufferx: sym!(b"luaL_loadbufferx\0"),
                pcallk: sym!(b"lua_pcallk\0"),
                getglobal: sym!(b"lua_getglobal\0"),
                pushlstring: sym!(b"lua_pushlstring\0"),
                pushinteger: sym!(b"lua_pushinteger\0"),
                lua_type: sym!(b"lua_type\0"),
                tolstring: sym!(b"lua_tolstring\0"),
                tonumberx: sym!(b"lua_tonumberx\0"),
                settop: sym!(b"lua_settop\0"),
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

struct SkillLuaState {
    lib: &'static SkillLuaLib,
    ptr: *mut c_void,
}

impl SkillLuaState {
    fn new() -> Result<Self, String> {
        let lib = skill_lua_lib()?;
        let ptr = unsafe { (lib.newstate)() };
        if ptr.is_null() {
            return Err("luaL_newstate returned null".into());
        }
        unsafe { (lib.openlibs)(ptr) };
        let st = Self { lib, ptr };
        st.exec_chunk("jx_skill_prelude", LUA_SKILL_PRELUDE)?;
        Ok(st)
    }

    fn exec_chunk(&self, name: &str, code: &str) -> Result<(), String> {
        let cname = CString::new(name.replace('\0', "_"))
            .unwrap_or_else(|_| CString::new("skill").unwrap());
        let bytes = code.as_bytes();
        unsafe {
            let rc = (self.lib.loadbufferx)(
                self.ptr,
                bytes.as_ptr() as *const c_char,
                bytes.len(),
                cname.as_ptr(),
                ptr::null(),
            );
            if rc != 0 {
                return Err(self.pop_err());
            }
            let rc = (self.lib.pcallk)(self.ptr, 0, 0, 0, 0, ptr::null());
            if rc != 0 {
                return Err(self.pop_err());
            }
        }
        Ok(())
    }

    unsafe fn pop_err(&self) -> String {
        let mut len: usize = 0;
        let p = (self.lib.tolstring)(self.ptr, -1, &mut len);
        let msg = if p.is_null() {
            "lua error".to_string()
        } else {
            String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
        };
        (self.lib.settop)(self.ptr, -2);
        msg
    }

    fn call_level_data(&self, setting: &str, data: &str, level: i32) -> Option<(i32, i32, i32)> {
        let cfn = CString::new("GetSkillLevelData").unwrap();
        unsafe {
            let ty = (self.lib.getglobal)(self.ptr, cfn.as_ptr());
            if ty != LUA_TFUNCTION {
                (self.lib.settop)(self.ptr, -2);
                return None;
            }
            let sb = setting.as_bytes();
            let db = data.as_bytes();
            (self.lib.pushlstring)(self.ptr, sb.as_ptr() as *const c_char, sb.len());
            (self.lib.pushlstring)(self.ptr, db.as_ptr() as *const c_char, db.len());
            (self.lib.pushinteger)(self.ptr, level as i64);
            if (self.lib.pcallk)(self.ptr, 3, 1, 0, 0, ptr::null()) != 0 {
                let _ = self.pop_err();
                return None;
            }
            let rty = (self.lib.lua_type)(self.ptr, -1);
            let out = if rty == LUA_TNUMBER {
                let v = (self.lib.tonumberx)(self.ptr, -1, ptr::null_mut()) as i32;
                Some((v, 0, 0))
            } else if rty == LUA_TSTRING {
                let mut len = 0usize;
                let p = (self.lib.tolstring)(self.ptr, -1, &mut len);
                if p.is_null() || len == 0 {
                    None
                } else {
                    let s =
                        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len));
                    parse_param_triple(s.trim())
                }
            } else {
                None
            };
            (self.lib.settop)(self.ptr, -2);
            out
        }
    }
}

impl Drop for SkillLuaState {
    fn drop(&mut self) {
        unsafe { (self.lib.close)(self.ptr) };
    }
}

fn parse_lua_int(s: &str) -> i32 {
    let t = s.trim();
    if t.is_empty() {
        return 0;
    }
    if let Ok(v) = t.parse::<i32>() {
        return v;
    }
    t.parse::<f64>().map(|v| v as i32).unwrap_or(0)
}

fn parse_param_triple(s: &str) -> Option<(i32, i32, i32)> {
    if s.is_empty() {
        return None;
    }
    let mut parts = s.split(',');
    let v1 = parts.next().map(parse_lua_int).unwrap_or(0);
    let v2 = parts.next().map(parse_lua_int).unwrap_or(0);
    let v3 = parts.next().map(parse_lua_int).unwrap_or(0);
    Some((v1, v2, v3))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillAttrib {
    pub name: String,
    pub v1: i32,
    pub v2: i32,
    pub v3: i32,
}

/// The arrays of `KSkill` that the popup reads, filled as in `ParseAttribute` of the VLOFFLINE
/// client (`CoreClient.dll` `0x1000dcc2`-`0x1000e232`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvaluatedSkillLevel {
    pub cost: i32,
    pub cost_type: i32,
    pub attack_radius: i32,
    /// `addskilldamage1..6`: `(target_skill_id, bonus_pct)`.
    pub synergies: Vec<(u16, i32)>,
    /// By place in the popup, see [`damage_slot_index`].
    pub damage_attribs: [Option<SkillAttrib>; DAMAGE_SLOTS],
    /// Attributes with a duration, in the order of `Skills.txt`.
    pub state_attribs: Vec<SkillAttrib>,
    /// Skills that `skill_startevent`, `skill_flyevent`, `skill_collideevent` and
    /// `skill_vanishedevent` set off.
    pub events: Vec<u16>,
    /// Most sub-skills to show; 0 shows none.
    pub show_event: i32,
    pub event_level: i32,
}

const DAMAGE_SLOTS: usize = 15;

fn damage_slot_index(attrib_name: &str) -> Option<usize> {
    Some(match attrib_name {
        "attackrating_v" | "attackrating_p" => 0,
        "ignoredefense_p" => 1,
        "magicdamage_v" => 2,
        "seriesdamage_p" => 3,
        "deadlystrike_p" => 4,
        "fatallystrike_p" => 5,
        "steallife_p" => 6,
        "stealmana_p" => 7,
        "stealstamina_p" => 8,
        "physicsdamage_v" | "physicsenhance_p" => 9,
        "colddamage_v" => 10,
        "firedamage_v" => 11,
        "lightingdamage_v" => 12,
        "poisondamage_v" => 13,
        "stun_p" => 14,
        _ => return None,
    })
}

fn apply_evaluated_attrib(ev: &mut EvaluatedSkillLevel, name: &str, v1: i32, v2: i32, v3: i32) {
    match name {
        "skill_cost_v" => ev.cost = v1,
        "magic_skill_cost_v" => {
            if ev.cost == 0 {
                ev.cost = v1;
            }
        }
        "skill_costtype_v" => ev.cost_type = v1,
        "skill_attackradius" => {
            if v1 > 0 {
                ev.attack_radius = v1;
            }
        }
        "skill_eventskilllevel" => ev.event_level = v1,
        "skill_showevent" => ev.show_event = v1,
        "skill_startevent" | "skill_flyevent" | "skill_collideevent" | "skill_vanishedevent" => {
            if v1 != 0 && v3 > 0 {
                ev.events.push(v3 as u16);
            }
        }
        _ if name.starts_with("addskilldamage") => {
            if v1 > 0 {
                ev.synergies.push((v1 as u16, v3));
            }
        }
        _ if name.starts_with("skill_") || name.starts_with("missle_") || name.starts_with("addskillexp") => {}
        _ => {
            let attr = SkillAttrib { name: name.to_string(), v1, v2, v3 };
            if let Some(slot) = damage_slot_index(name) {
                ev.damage_attribs[slot] = Some(attr);
            } else if v2 != 0 {
                ev.state_attribs.push(attr);
            }
        }
    }
}

#[derive(Resource, Default)]
pub struct SkillLevelCache {
    entries: HashMap<(u16, i32), EvaluatedSkillLevel>,
}

impl SkillLevelCache {
    pub fn eval(&mut self, files: &Files, meta: &SkillMeta, level: i32) -> EvaluatedSkillLevel {
        if let Some(cached) = self.entries.get(&(meta.id, level)) {
            return cached.clone();
        }
        let ev = compute_skill_level(files, meta, level);
        self.entries.insert((meta.id, level), ev.clone());
        ev
    }
}

fn load_level_script(files: &Files, script: &str) -> Option<SkillLuaState> {
    let rel = script.trim().trim_start_matches(['\\', '/']).replace('\\', "/");
    let code = files.text(&rel)?;
    let st = SkillLuaState::new().ok()?;
    st.exec_chunk(&rel, &code).ok()?;
    Some(st)
}

/// Evaluate once at catalog load, never on the rendering path.
pub(crate) fn load_visual_levels(
    files: &Files,
    script: &str,
    settings: &[(String, String)],
) -> Vec<crate::hud_ui::VisualLevel> {
    let Some(st) = load_level_script(files, script) else {
        warn!("Cannot evaluate visual levels for {script}, using Skills.txt defaults");
        return Vec::new();
    };
    evaluate_visual_levels(settings, |name, data, level| st.call_level_data(name, data, level))
}

fn evaluate_visual_levels(
    settings: &[(String, String)],
    eval: impl Fn(&str, &str, i32) -> Option<(i32, i32, i32)>,
) -> Vec<crate::hud_ui::VisualLevel> {
    // KSkill::OnStartEvent accepts skill levels 1..63.
    let mut levels = vec![crate::hud_ui::VisualLevel::default(); 63];
    for (name, data) in settings {
        if !matches!(name.as_str(), "skill_startevent" | "skill_eventskilllevel" | "skill_misslenum_v") {
            continue;
        }
        for (i, visual) in levels.iter_mut().enumerate() {
            let Some((v1, _, v3)) = eval(name, data, i as i32 + 1) else {
                continue;
            };
            match name.as_str() {
                "skill_startevent" => visual.start_id = Some(if v1 > 0 {
                    u16::try_from(v3).unwrap_or(0)
                } else {
                    0
                }),
                "skill_eventskilllevel" => visual.event_level = Some(v1),
                "skill_misslenum_v" => visual.missile_count = Some(v1),
                _ => unreachable!(),
            }
        }
    }
    levels
}

fn compute_skill_level(files: &Files, meta: &SkillMeta, level: i32) -> EvaluatedSkillLevel {
    let mut ev = EvaluatedSkillLevel {
        cost: meta.base_cost,
        cost_type: meta.cost_type,
        attack_radius: meta.attack_radius,
        show_event: meta.show_event,
        event_level: meta.event_skill_level,
        ..default()
    };
    if level <= 0 || meta.lvl_set_script.is_empty() || meta.lvl_settings.is_empty() {
        return ev;
    }
    let Some(st) = load_level_script(files, &meta.lvl_set_script) else {
        return ev;
    };
    for (setting, data) in &meta.lvl_settings {
        if let Some((v1, v2, v3)) = st.call_level_data(setting, data, level) {
            apply_evaluated_attrib(&mut ev, &setting.to_ascii_lowercase(), v1, v2, v3);
        }
    }
    ev
}

pub fn effective_attack_radius(
    cache: &mut SkillLevelCache,
    files: &Files,
    meta: &SkillMeta,
    level: i32,
) -> i32 {
    if level <= 0 || meta.lvl_set_script.is_empty() || meta.lvl_settings.is_empty() {
        return meta.attack_radius;
    }
    if !meta
        .lvl_settings
        .iter()
        .any(|(name, _)| name.trim().eq_ignore_ascii_case("skill_attackradius"))
    {
        return meta.attack_radius;
    }
    let ev = cache.eval(files, meta, level);
    if ev.attack_radius > 0 {
        ev.attack_radius
    } else {
        meta.attack_radius
    }
}

/// The texts of the popup: `[SkillAttrib]` and `[WeaponLimit]` of `GameSetting.ini`, and
/// `MagicDesc.Ini`.
#[derive(Resource, Default)]
pub struct SkillTexts {
    schools: HashMap<String, String>,
    weapons: HashMap<String, String>,
    magic: HashMap<String, String>,
}

impl SkillTexts {
    pub fn load(files: &Files) -> Self {
        let section = |path: &str, name: &str| {
            let found = files
                .text(path)
                .and_then(|t| parse_ini(&t).into_iter().find(|s| s.name.eq_ignore_ascii_case(name)));
            if found.is_none() {
                warn!("missing [{name}] of {path}; the skill popup shows less");
            }
            found.map(|s| s.keys).unwrap_or_default()
        };
        Self {
            schools: section("settings/GameSetting.ini", "SkillAttrib"),
            weapons: section("settings/GameSetting.ini", "WeaponLimit"),
            magic: section("settings/MagicDesc.Ini", "Descript"),
        }
    }

    fn weapon(&self, eqt_limit: i32) -> &str {
        let key = if eqt_limit == -1 { "f1".to_string() } else { eqt_limit.to_string() };
        self.weapons.get(&key).map_or("", String::as_str)
    }

    fn attrib(&self, attr: &SkillAttrib) -> Option<String> {
        let text = self
            .magic
            .get(&attr.name)
            .or_else(|| match attr.name.as_str() {
                "dynamicmagicshield_v" => self.magic.get("magicshield"),
                "magicshield" => self.magic.get("dynamicmagicshield_v"),
                _ => None,
            })
            .filter(|t| !t.is_empty())?;
        Some(magic_text(text, attr))
    }
}

/// `KMagicDesc::GetDesc` (`0x10094b00`) for the tags that skills use: `#d` and the number of a
/// value, then `+` for a sign, `~` for a loss, or any other character for the plain number.
fn magic_text(text: &str, attr: &SkillAttrib) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '#' || i + 4 > chars.len() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let v = match chars[i + 2] {
            '2' => attr.v2,
            '3' => attr.v3,
            _ => attr.v1,
        };
        if chars[i + 1] == 'd' {
            match chars[i + 3] {
                '+' if v > 0 => out.push_str(&format!("+{v}")),
                '+' => out.push_str(&format!("-{}", -v)),
                '~' if v > 0 => out.push_str(&format!("-{v}")),
                _ => out.push_str(&v.to_string()),
            }
        }
        i += 4;
    }
    out
}

/// `MAX_SKILLLEVEL - 1`: the popup shows the next level up to this one, also over the highest
/// level that points can buy, because equipment adds levels.
const LAST_LEVEL: i32 = 63;
/// The description breaks after this many characters.
const DESC_CHARS: usize = 32;
/// `Attrib` of the basic attacks.
const BASIC_ATTACK: i32 = 1;
/// No skill of the tables goes deeper; stops a table that names itself.
const SUB_SKILL_DEPTH: usize = 4;

/// Everything that `KSkill::GetDesc` reads besides the skill.
pub struct SkillTipSource<'a> {
    pub files: &'a Files,
    pub catalog: &'a SkillCatalog,
    pub texts: &'a SkillTexts,
    pub cache: &'a mut SkillLevelCache,
}

impl SkillTipSource<'_> {
    /// `KSkill::GetDesc` of the VLOFFLINE client (`CoreClient.dll` `0x1000b1d0`). `level` is the
    /// learned level, `added` comes from equipment, `support` is the sum of the other skills.
    pub fn lines(&mut self, meta: &SkillMeta, level: i32, added: i32, support: i32, player_level: i32) -> Vec<RichLine> {
        let mut out = format!("<color=yellow>{}", meta.name.trim());
        if (0..=4).contains(&meta.series) {
            out.push_str(&format!(" (hệ {})", series_name(meta.series as u8)));
        }
        out.push('\n');
        if player_level < meta.req_level {
            out.push_str(&format!("<color=white>Đẳng cấp yêu cầu: {}", meta.req_level));
        }
        out.push_str("\n<color=white>");
        let desc = wrap_words(meta.desc.trim(), DESC_CHARS).join("\n");
        out.push_str(&desc);
        out.push_str(if desc.is_empty() { "\n" } else { "\n\n" });

        let basic = meta.attrib == BASIC_ATTACK;
        if !basic {
            if let Some(school) = self.texts.schools.get(&meta.attrib.to_string()).filter(|s| !s.is_empty()) {
                out.push_str(&format!("{school}\n\n"));
            }
            let total = shown_level(level, added);
            if added > 0 && total > 0 {
                out.push_str(&format!("<color=blue>Đẳng cấp hiện thời: {total} ({level}+{})<color>\n", total - level));
            } else {
                out.push_str(&format!("Đẳng cấp hiện thời: {total}\n"));
            }
        }
        if support != 0 {
            out.push_str(&format!("Hỗ trợ từ các kỹ năng khác: {support}%\n"));
        }

        let current = shown_level(level, added);
        if current > 0 {
            if !basic {
                out.push('\n');
            }
            self.stats(&mut out, meta, current, 0);
        }

        let any_weapon = meta.eqt_limit == -2;
        if !any_weapon {
            out.push_str(&format!("\n{}\n", self.texts.weapon(meta.eqt_limit)));
        }
        let horse = match meta.horse_limit {
            1 => "Trong lúc cưỡi ngựa không thể thi triển\n",
            2 => "Trong lúc cưỡi ngựa có thể thi triển\n",
            _ => "",
        };
        if any_weapon && !horse.is_empty() {
            out.push('\n');
        }
        out.push_str(horse);

        if current < LAST_LEVEL {
            out.push_str("\n<color=red>Đẳng cấp kế tiếp\n\n");
            self.stats(&mut out, meta, current + 1, 0);
        }
        // `<color>` goes back to the colour of the popup, which is white.
        wrap(&parse(out.trim_end(), Color::WHITE), usize::MAX)
    }

    /// `0x1000c0b0`: the values of one level, then its sub-skills and the skills it supports.
    fn stats(&mut self, out: &mut String, meta: &SkillMeta, level: i32, depth: usize) {
        let ev = self.cache.eval(self.files, meta, level);
        let (catalog, texts) = (self.catalog, self.texts);
        if depth == 0 {
            if let Some(a) = &ev.damage_attribs[1] {
                out.push_str(&format!("Bỏ qua né tránh: {}%\n", a.v1));
            }
            if let Some(a) = &ev.damage_attribs[3] {
                out.push_str(&format!("Ngũ hành tương khắc: {}%\n", a.v1));
            }
            if ev.cost != 0 {
                let kind = match ev.cost_type {
                    1 => "thể lực",
                    2 => "sinh lực",
                    _ => "nội lực",
                };
                out.push_str(&format!("Tiêu hao {kind}: {}\n", ev.cost));
            }
            if ev.attack_radius != 0 {
                out.push_str(&format!("Phạm vi hiệu quả: {}\n", ev.attack_radius));
            }
        }
        let damage = ev.damage_attribs.iter().enumerate().filter(|(slot, _)| !matches!(slot, 1 | 3)).filter_map(|(_, a)| a.as_ref());
        for text in damage.chain(&ev.state_attribs).filter_map(|a| texts.attrib(a)) {
            out.push_str(&format!("{text}\n"));
        }

        if ev.show_event != 0 && depth < SUB_SKILL_DEPTH {
            let mut subs: Vec<u16> = ev.events.iter().copied().take(ev.show_event.max(0) as usize).collect();
            if subs.is_empty() && meta.start_skill_id > 0 {
                subs.push(meta.start_skill_id);
            }
            let label = if depth > 0 { "Tầng phụ" } else { "Tầng" };
            for (n, sub) in subs.iter().filter_map(|id| catalog.0.get(id)).enumerate() {
                if ev.event_level <= 0 {
                    break;
                }
                let name = sub.name.trim();
                out.push_str(&format!("\n<color=blue>{label} {}:<color><color=yellow> {name}<color>\n", n + 2));
                self.stats(out, sub, ev.event_level, depth + 1);
            }
        }

        let supported = ev.synergies.iter().filter_map(|(id, pct)| Some((catalog.0.get(id)?, pct)));
        for (n, (skill, pct)) in supported.filter(|(s, _)| s.show_addition).enumerate() {
            let blank = if n == 0 { "\n" } else { "" };
            out.push_str(&format!("{blank}Kỹ năng {}: +{pct}%\n", skill.name.trim()));
        }
    }

    /// `KSkillList::GetAddSkillDamage` (`0x10005fc0`): what the learned skills add to `id`.
    pub fn support(&mut self, stats: &PlayerStats, id: u16) -> i32 {
        let mut sum = 0;
        for s in stats.skills.iter().filter(|s| s.level > 0) {
            let Some(meta) = self.catalog.0.get(&s.id) else { continue };
            if !meta.lvl_settings.iter().any(|(n, _)| n.to_ascii_lowercase().starts_with("addskilldamage")) {
                continue;
            }
            let level = shown_level(s.level, stats.added_skill_level(s.id, meta.series));
            let ev = self.cache.eval(self.files, meta, level);
            sum += ev.synergies.iter().filter(|(target, _)| *target == id).map(|(_, pct)| pct).sum::<i32>();
        }
        sum
    }
}

/// The level that works: equipment adds only to a learned skill (`effective_skill_level`).
fn shown_level(level: i32, added: i32) -> i32 {
    if level > 0 { (level + added).min(LAST_LEVEL) } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_ui::{SkillBonus, SkillEntry};
    use std::path::Path;

    #[test]
    fn start_events_use_lua_flag_id_and_level_over_table_defaults() {
        for (parent, child) in [(328, 329), (380, 331)] {
            let settings = [
                ("skill_startevent".into(), String::new()),
                ("skill_eventskilllevel".into(), String::new()),
            ];
            let meta = SkillMeta {
                id: parent,
                start_skill_id: child,
                event_skill_level: 1,
                visual_levels: evaluate_visual_levels(&settings, |name, _, level| {
                    Some(match name {
                        "skill_startevent" => (i32::from(level >= 11), 0, i32::from(child)),
                        "skill_eventskilllevel" => (-1, 0, 0),
                        _ => unreachable!(),
                    })
                }),
                ..default()
            };
            assert_eq!(meta.effective_start_skill(10).0, 0);
            assert_eq!(meta.effective_start_skill(11), (child, 11));
            assert_eq!(meta.effective_start_skill(20), (child, 20));
        }
        let fixed = SkillMeta {
            id: 82,
            start_skill_id: 243,
            event_skill_level: 1,
            ..default()
        };
        assert_eq!(fixed.effective_start_skill(20), (243, 1));
    }

    #[test]
    fn frost_petal_count_uses_level_data_instead_of_static_four() {
        let settings = [("skill_misslenum_v".into(), String::new())];
        let meta = SkillMeta {
            id: 331,
            child_skill_num: 4,
            visual_levels: evaluate_visual_levels(&settings, |_, _, level| {
                let n = match level {
                    1..=14 => 1,
                    15..=19 => 2,
                    _ => 3,
                };
                Some((n, 0, 0))
            }),
            ..default()
        };
        for (level, count) in [(1, 1), (11, 1), (14, 1), (15, 2), (19, 2), (20, 3)] {
            assert_eq!(meta.effective_missile_count(level), count);
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn emei_start_events_match_client_scripts() {
        let Some(d) = data() else { return };
        if skill_lua_lib().is_err() {
            return;
        }
        let skills = &d.catalog;
        for (parent, child) in [(328, 329), (380, 331)] {
            assert_eq!(skills.0[&parent].effective_start_skill(10).0, 0);
            assert_eq!(skills.0[&parent].effective_start_skill(11), (child, 11));
        }
        assert_eq!(skills.0[&82].effective_start_skill(20), (243, 1));
        for (level, count) in [(1, 1), (14, 1), (15, 2), (19, 2), (20, 3)] {
            assert_eq!(skills.0[&331].effective_missile_count(level), count);
        }
    }

    const YELLOW: Color = Color::srgb_u8(255, 255, 0);
    const RED: Color = Color::srgb(1.0, 0.0, 0.0);
    const WHITE: Color = Color::srgb(1.0, 1.0, 1.0);

    struct Data {
        files: Files,
        catalog: SkillCatalog,
        texts: SkillTexts,
        cache: SkillLevelCache,
    }

    fn data() -> Option<Data> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return None;
        }
        let files = Files::scan(&root);
        let (catalog, texts) = (SkillCatalog::load(&files), SkillTexts::load(&files));
        Some(Data { files, catalog, texts, cache: SkillLevelCache::default() })
    }

    impl Data {
        fn source(&mut self) -> SkillTipSource<'_> {
            SkillTipSource { files: &self.files, catalog: &self.catalog, texts: &self.texts, cache: &mut self.cache }
        }

        /// The popup of a skill for a character of level 100, with the colour each line starts in.
        fn tip(&mut self, id: u16, level: i32, added: i32) -> Vec<(String, Color)> {
            let meta = self.catalog.0[&id].clone();
            shown(&self.source().lines(&meta, level, added, 0, 100))
        }
    }

    /// Without the rounding error of `LinearRgba`.
    fn rounded(c: Color) -> Color {
        let [r, g, b, _] = c.to_srgba().to_u8_array();
        Color::srgb_u8(r, g, b)
    }

    fn shown(lines: &[RichLine]) -> Vec<(String, Color)> {
        lines.iter().map(|l| (l.text(), rounded(l.label(12, None).color))).collect()
    }

    fn texts(tip: &[(String, Color)]) -> Vec<&str> {
        tip.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn at(tip: &[(String, Color)], text: &str) -> usize {
        tip.iter().position(|(t, _)| t == text).unwrap_or_else(|| panic!("no {text:?} in {tip:#?}"))
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn every_skill_script_of_the_client_gives_values() {
        let Some(mut d) = data() else { return };
        let metas: Vec<SkillMeta> = d.catalog.0.values().filter(|m| !m.lvl_set_script.is_empty()).cloned().collect();
        assert!(metas.len() >= 246, "{} scripts", metas.len());
        for meta in &metas {
            let lines = shown(&d.source().lines(meta, 1, 0, 0, 100));
            assert_eq!(lines[0].1, YELLOW, "{}", meta.id);
            assert!(lines.iter().all(|(t, _)| !t.contains("#d") && !t.contains('<')), "a tag is left: {lines:#?}");
        }
    }

    #[test]
    fn a_learned_skill_shows_its_lines_in_the_original_order_and_colours() {
        let Some(mut d) = data() else { return };
        // Hệ Mộc, needs a blade. Its name depends on whether another test loaded `vi_dict.tsv`.
        d.catalog.0.get_mut(&65).unwrap().name = "Độc Sát ".into();
        let tip = d.tip(65, 1, 0);
        assert_eq!(tip[0], ("Độc Sát (hệ Mộc)".into(), YELLOW));
        assert_eq!(tip[1].0, "", "a blank line stands where the needed level would be");
        assert_eq!(tip[2].1, WHITE);
        let order = [
            "Võ công lưu phái: Đao pháp (Ngoại công)",
            "Đẳng cấp hiện thời: 1",
            "Đơn Đao",
            "Đẳng cấp kế tiếp",
        ]
        .map(|t| at(&tip, t));
        assert!(order.is_sorted(), "{order:?} {tip:#?}");
        let [school, level, weapon, next] = order;
        assert_eq!((tip[level].1, tip[next].1), (WHITE, RED));
        assert_eq!(tip[weapon].1, Color::srgb_u8(0, 255, 0));
        assert_eq!([school + 1, level + 1, weapon - 1, next - 1, next + 1].map(|i| tip[i].0.as_str()), [""; 5]);
        let stats: Vec<_> = tip[level + 2..weapon - 1].to_vec();
        assert!(stats[0].0.starts_with("Ngũ hành tương khắc: ") && stats[1].0.starts_with("Tiêu hao nội lực: "), "{stats:#?}");
        assert!(stats[2].0.starts_with("Phạm vi hiệu quả: ") && stats[3].0.starts_with("Sát thương vật lý: "), "{stats:#?}");
        assert!(stats[4].0.starts_with("Độc sát: ") && stats[4].0.ends_with(" điểm/lần"), "{stats:#?}");
        assert!(stats.iter().any(|(t, _)| t.starts_with("Kỹ năng ") && t.ends_with('%')), "{stats:#?}");
        assert!(tip[next..].iter().all(|(t, c)| t.is_empty() || *c == RED), "{tip:#?}");
    }

    #[test]
    fn an_unlearned_skill_shows_only_the_next_level() {
        let Some(mut d) = data() else { return };
        let tip = d.tip(60, 0, 0);
        let level = at(&tip, "Đẳng cấp hiện thời: 0");
        let next = at(&tip, "Đẳng cấp kế tiếp");
        assert!(tip[level + 1..next].iter().all(|(t, _)| !t.contains('%')), "{tip:#?}");
        assert_eq!(d.tip(60, 0, 2), tip, "equipment adds nothing to a skill without a level");
        let first = texts(&d.tip(60, 1, 0)).iter().filter(|t| t.contains('%')).count();
        assert!(first >= 2);
    }

    #[test]
    fn levels_from_equipment_are_blue_and_count() {
        let Some(mut d) = data() else { return };
        let tip = d.tip(65, 5, 2);
        let level = at(&tip, "Đẳng cấp hiện thời: 7 (5+2)");
        assert_eq!(tip[level].1, Color::srgb_u8(100, 100, 255));
        let plain = d.tip(65, 7, 0);
        assert_eq!(tip[level + 1..], plain[at(&plain, "Đẳng cấp hiện thời: 7") + 1..]);
        assert_eq!(tip[level + 2].1, WHITE, "only that line is blue");
    }

    #[test]
    fn the_next_level_ends_at_63_and_not_at_the_last_bought_level() {
        let Some(mut d) = data() else { return };
        at(&d.tip(65, 20, 0), "Đẳng cấp kế tiếp");
        let last = d.tip(65, 20, 60);
        at(&last, "Đẳng cấp hiện thời: 63 (20+43)");
        assert!(!texts(&last).contains(&"Đẳng cấp kế tiếp"));
        assert!(!last.last().unwrap().0.is_empty(), "no blank line at the end");
    }

    #[test]
    fn sub_skills_have_a_blue_number_and_a_yellow_name() {
        let Some(mut d) = data() else { return };
        // 357 Phi Long Tại Thiên sets off a skill from level 10 on.
        assert!(!texts(&d.tip(357, 1, 0)).iter().any(|t| t.starts_with("Tầng")));
        let meta = d.catalog.0[&357].clone();
        let lines = d.source().lines(&meta, 20, 0, 0, 100);
        let sub = lines.iter().find(|l| l.text().starts_with("Tầng 2: ")).expect("a sub-skill");
        let label = sub.label(12, None);
        assert_eq!(label.color, Color::srgb_u8(100, 100, 255));
        assert_eq!(label.spans, [(7, YELLOW)]);
        let after = lines.iter().position(|l| l == sub).unwrap() + 1;
        assert!(!lines[after].text().contains("Tiêu hao"), "a sub-skill has no cost: {}", lines[after].text());
        // 367 sets off 366, and that one a third.
        let nested = d.tip(367, 20, 0);
        assert!(texts(&nested).iter().any(|t| t.starts_with("Tầng 2: ")), "{nested:#?}");
        assert!(texts(&nested).iter().any(|t| t.starts_with("Tầng phụ 2: ")), "{nested:#?}");
    }

    #[test]
    fn the_needed_level_shows_only_below_it() {
        let Some(mut d) = data() else { return };
        let meta = d.catalog.0[&65].clone();
        let at_level = |d: &mut Data, level| shown(&d.source().lines(&meta, 0, 0, 0, level));
        assert_eq!(at_level(&mut d, 9)[1], ("Đẳng cấp yêu cầu: 10".into(), WHITE));
        assert_eq!(at_level(&mut d, 10)[1].0, "");
    }

    #[test]
    fn horse_and_basic_attack_lines() {
        let Some(mut d) = data() else { return };
        at(&d.tip(210, 1, 0), "Trong lúc cưỡi ngựa không thể thi triển");
        at(&d.tip(210, 1, 0), "Tiêu hao thể lực: 50");
        let basic = d.tip(1, 1, 0);
        assert!(!basic.iter().any(|(t, _)| t.contains("hiện thời") || t.contains("lưu phái") || t.contains("hệ ")), "{basic:#?}");
    }

    #[test]
    fn supporting_skills_give_one_sum() {
        let Some(mut d) = data() else { return };
        let entry = |id, level| SkillEntry { id, level, max_level: 20, req_level: 0, skill_style: 0, is_aura: false };
        // The first two skills that support the same one.
        let mut by_target: HashMap<u16, Vec<(u16, i32)>> = HashMap::new();
        let metas: Vec<SkillMeta> = d.catalog.0.values().cloned().collect();
        for m in &metas {
            for (target, pct) in d.cache.eval(&d.files, m, 5).synergies {
                if pct > 0 {
                    by_target.entry(target).or_default().push((m.id, pct));
                }
            }
        }
        let (target, from) = by_target.into_iter().find(|(_, v)| v.len() >= 2 && v[0].0 != v[1].0).expect("data");
        let mut stats = PlayerStats { skills: from[..2].iter().map(|(id, _)| entry(*id, 5)).collect(), ..default() };
        assert_eq!(d.source().support(&stats, target), from[0].1 + from[1].1);
        stats.skills[1].level = 0;
        assert_eq!(d.source().support(&stats, target), from[0].1);
        let meta = d.catalog.0[&target].clone();
        at(&shown(&d.source().lines(&meta, 1, 0, 45, 100)), "Hỗ trợ từ các kỹ năng khác: 45%");
        assert!(!texts(&d.tip(target, 1, 0)).iter().any(|t| t.starts_with("Hỗ trợ từ")));
    }

    #[test]
    fn values_get_the_sign_of_their_tag() {
        let text = |t: &str, v1| magic_text(t, &SkillAttrib { name: String::new(), v1, v2: 18, v3: 9 });
        assert_eq!(text("Kháng lôi: #d1+%", 5), "Kháng lôi: +5%");
        assert_eq!(text("Kháng lôi: #d1+%", -5), "Kháng lôi: -5%");
        assert_eq!(text("Thời gian choáng: #d1~%", 5), "Thời gian choáng: -5%");
        assert_eq!(text("Thời gian trúng độc: #d1~%", -100), "Thời gian trúng độc: -100%");
        assert_eq!(text("Băng sát: #d1- đến #d3- điểm", 2), "Băng sát: 2 đến 9 điểm");
    }

    #[test]
    fn dynamic_magic_shield_falls_back_between_magicshield_keys_350() {
        let mut texts = SkillTexts::default();
        texts.magic.insert("magicshield".into(), "Nội lực hộ thân: #d1+ điểm".into());
        for name in ["magicshield", "dynamicmagicshield_v"] {
            let attr = SkillAttrib { name: name.into(), v1: 230, v2: -1, v3: 0 };
            assert_eq!(texts.attrib(&attr).as_deref(), Some("Nội lực hộ thân: +230 điểm"));
        }
    }

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn kunlun_630_tooltip_shows_magicshield_values_350() {
        let Some(mut d) = data() else { return };
        if skill_lua_lib().is_err() {
            return;
        }
        for (level, want) in [(1, 50), (10, 230), (15, 370), (20, 550)] {
            let tip = d.tip(630, level, 0);
            let line = format!("Nội lực hộ thân: +{want} điểm");
            assert!(
                texts(&tip).contains(&line.as_str()),
                "skill 630 lv {level} missing {line:?}: {tip:#?}"
            );
        }
    }

    #[test]
    fn the_added_level_is_the_sum_of_the_server() {
        let bonus = SkillBonus::parse(&["1", "0", "2", "0", "0", "0", "65:3"]).unwrap();
        let stats = PlayerStats { skill_bonus: bonus, ..default() };
        assert_eq!([(65, 1), (63, 1), (357, 3), (210, -1), (53, -1)].map(|(id, s)| stats.added_skill_level(id, s)), [6, 3, 1, 1, 0]);
        assert_eq!(SkillBonus::parse(&["1", "0"]), None);
    }
}
