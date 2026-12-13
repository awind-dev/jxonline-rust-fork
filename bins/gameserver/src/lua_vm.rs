//! Embedded Lua 5.4 runtime (loaded at runtime from `liblua5.4.so.0` via `libloading`)
//! for executing `data/server/script/` NPC level formulas and NPC dialog/faction scripts.

use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_int, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::OnceLock;

use jx_data::DataRoot;
use libloading::{Library, Symbol};

use crate::player::{CharacterStats, PlayerTables};

const LUA_TNUMBER: c_int = 3;
const LUA_TSTRING: c_int = 4;
const LUA_TTABLE: c_int = 5;
const LUA_TFUNCTION: c_int = 6;

const CTX_GLOBAL: &[u8] = b"__jx_ctx\0";

const LUA4_PRELUDE: &str = r#"
strfind = string.find
strsub = string.sub
strlen = string.len
strlower = string.lower
strupper = string.upper
format = string.format
floor = math.floor
ceil = math.ceil
abs = math.abs
mod = math.fmod
random = math.random
getn = function(t) return #t end
tinsert = table.insert
tremove = table.remove
"#;

type FnNewState = unsafe extern "C" fn() -> *mut c_void;
type FnClose = unsafe extern "C" fn(*mut c_void);
type FnOpenLibs = unsafe extern "C" fn(*mut c_void);
type FnLoadBufferX = unsafe extern "C" fn(*mut c_void, *const c_char, usize, *const c_char, *const c_char) -> c_int;
type FnPCallK = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int, isize, *const c_void) -> c_int;
type FnGetGlobal = unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int;
type FnSetGlobal = unsafe extern "C" fn(*mut c_void, *const c_char);
type FnPushCClosure = unsafe extern "C" fn(*mut c_void, unsafe extern "C" fn(*mut c_void) -> c_int, c_int);
type FnPushLString = unsafe extern "C" fn(*mut c_void, *const c_char, usize) -> *const c_char;
type FnPushInteger = unsafe extern "C" fn(*mut c_void, i64);
type FnPushNumber = unsafe extern "C" fn(*mut c_void, f64);
type FnPushNil = unsafe extern "C" fn(*mut c_void);
type FnPushLightUserdata = unsafe extern "C" fn(*mut c_void, *mut c_void);
type FnToUserdata = unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void;
type FnToLString = unsafe extern "C" fn(*mut c_void, c_int, *mut usize) -> *const c_char;
type FnToIntegerX = unsafe extern "C" fn(*mut c_void, c_int, *mut c_int) -> i64;
type FnToNumberX = unsafe extern "C" fn(*mut c_void, c_int, *mut c_int) -> f64;
type FnType = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnGetTop = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnSetTop = unsafe extern "C" fn(*mut c_void, c_int);
type FnGetI = unsafe extern "C" fn(*mut c_void, c_int, i64) -> c_int;
type FnRawLen = unsafe extern "C" fn(*mut c_void, c_int) -> usize;

struct LuaLib {
    _lib: &'static Library,
    newstate: FnNewState,
    close: FnClose,
    openlibs: FnOpenLibs,
    loadbufferx: FnLoadBufferX,
    pcallk: FnPCallK,
    getglobal: FnGetGlobal,
    setglobal: FnSetGlobal,
    pushcclosure: FnPushCClosure,
    pushlstring: FnPushLString,
    pushinteger: FnPushInteger,
    pushnumber: FnPushNumber,
    pushnil: FnPushNil,
    pushlightuserdata: FnPushLightUserdata,
    touserdata: FnToUserdata,
    tolstring: FnToLString,
    tointegerx: FnToIntegerX,
    tonumberx: FnToNumberX,
    lua_type: FnType,
    gettop: FnGetTop,
    settop: FnSetTop,
    geti: FnGetI,
    rawlen: FnRawLen,
}

unsafe impl Send for LuaLib {}
unsafe impl Sync for LuaLib {}

static LUA_LIB: OnceLock<Result<LuaLib, String>> = OnceLock::new();

fn lua_lib() -> Result<&'static LuaLib, String> {
    LUA_LIB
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
            #[cfg(not(target_os = "macos"))]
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
            let lib = opened.ok_or_else(|| format!("cannot load Lua 5.4 shared library ({last_err})"))?;
            let lib_ref: &'static Library = Box::leak(Box::new(lib));
            macro_rules! sym {
                ($name:literal) => {{
                    let s: Symbol<_> = lib_ref
                        .get($name)
                        .map_err(|e| format!("missing symbol {}: {e}", std::str::from_utf8($name).unwrap_or("?")))?;
                    *s
                }};
            }
            Ok(LuaLib {
                _lib: lib_ref,
                newstate: sym!(b"luaL_newstate\0"),
                close: sym!(b"lua_close\0"),
                openlibs: sym!(b"luaL_openlibs\0"),
                loadbufferx: sym!(b"luaL_loadbufferx\0"),
                pcallk: sym!(b"lua_pcallk\0"),
                getglobal: sym!(b"lua_getglobal\0"),
                setglobal: sym!(b"lua_setglobal\0"),
                pushcclosure: sym!(b"lua_pushcclosure\0"),
                pushlstring: sym!(b"lua_pushlstring\0"),
                pushinteger: sym!(b"lua_pushinteger\0"),
                pushnumber: sym!(b"lua_pushnumber\0"),
                pushnil: sym!(b"lua_pushnil\0"),
                pushlightuserdata: sym!(b"lua_pushlightuserdata\0"),
                touserdata: sym!(b"lua_touserdata\0"),
                tolstring: sym!(b"lua_tolstring\0"),
                tointegerx: sym!(b"lua_tointegerx\0"),
                tonumberx: sym!(b"lua_tonumberx\0"),
                lua_type: sym!(b"lua_type\0"),
                gettop: sym!(b"lua_gettop\0"),
                settop: sym!(b"lua_settop\0"),
                geti: sym!(b"lua_geti\0"),
                rawlen: sym!(b"lua_rawlen\0"),
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub struct LuaState {
    lib: &'static LuaLib,
    ptr: *mut c_void,
}

impl LuaState {
    fn new() -> Result<Self, String> {
        let lib = lua_lib()?;
        let ptr = unsafe { (lib.newstate)() };
        if ptr.is_null() {
            return Err("luaL_newstate returned null".into());
        }
        unsafe { (lib.openlibs)(ptr) };
        let st = Self { lib, ptr };
        st.exec_chunk("jx_prelude", LUA4_PRELUDE)?;
        Ok(st)
    }

    fn exec_chunk(&self, name: &str, code: &str) -> Result<(), String> {
        let cname = CString::new(name.replace('\0', "_")).unwrap_or_else(|_| CString::new("chunk").unwrap());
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
                return Err(pop_err(self.lib, self.ptr));
            }
            let rc = (self.lib.pcallk)(self.ptr, 0, 0, 0, 0, ptr::null());
            if rc != 0 {
                return Err(pop_err(self.lib, self.ptr));
            }
        }
        Ok(())
    }

    fn register_fn(&self, name: &str, f: unsafe extern "C" fn(*mut c_void) -> c_int) {
        let cname = CString::new(name).unwrap();
        unsafe {
            (self.lib.pushcclosure)(self.ptr, f, 0);
            (self.lib.setglobal)(self.ptr, cname.as_ptr());
        }
    }
}

impl Drop for LuaState {
    fn drop(&mut self) {
        unsafe {
            (self.lib.close)(self.ptr);
        }
    }
}

unsafe fn pop_err(lib: &LuaLib, l: *mut c_void) -> String {
    let mut len: usize = 0;
    let p = (lib.tolstring)(l, -1, &mut len);
    let msg = if p.is_null() {
        "lua error".to_string()
    } else {
        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
    };
    (lib.settop)(l, -2);
    msg
}

unsafe fn read_str(lib: &LuaLib, l: *mut c_void, idx: c_int) -> Option<String> {
    let t = (lib.lua_type)(l, idx);
    if t != LUA_TSTRING && t != LUA_TNUMBER {
        return None;
    }
    let mut len: usize = 0;
    let p = (lib.tolstring)(l, idx, &mut len);
    if p.is_null() {
        return None;
    }
    Some(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned())
}

unsafe fn push_str(lib: &LuaLib, l: *mut c_void, s: &str) {
    let b = s.as_bytes();
    (lib.pushlstring)(l, b.as_ptr() as *const c_char, b.len());
}

#[derive(Clone, Copy, Debug)]
pub struct NpcFormulaParams {
    pub exp_param: f64,
    pub exp_p1: f64,
    pub exp_p2: f64,
    pub exp_p3: f64,
    pub life_param: f64,
    pub life_p1: f64,
    pub life_p2: f64,
    pub life_p3: f64,
    pub ar_param: f64,
    pub ar_p1: f64,
    pub ar_p2: f64,
    pub ar_p3: f64,
    pub def_param: f64,
    pub def_p1: f64,
    pub def_p2: f64,
    pub def_p3: f64,
    pub min_dmg_param: f64,
    pub min_dmg_p1: f64,
    pub min_dmg_p2: f64,
    pub min_dmg_p3: f64,
    pub max_dmg_param: f64,
    pub max_dmg_p1: f64,
    pub max_dmg_p2: f64,
    pub max_dmg_p3: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct NpcComputedStats {
    pub hp_max: i32,
    pub exp: i32,
    pub ar: i32,
    pub def: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
}

/// Evaluates `NpcS.txt` level formulas via `\script\NpcLevelScript\*.lua` (cached per script file).
pub struct NpcLevelScriptEvaluator<'a> {
    root: &'a DataRoot,
    states: HashMap<String, Option<LuaState>>,
}

impl<'a> NpcLevelScriptEvaluator<'a> {
    pub fn new(root: &'a DataRoot) -> Self {
        Self {
            root,
            states: HashMap::new(),
        }
    }

    pub fn eval(&mut self, script_vpath: &str, level: i32, p: &NpcFormulaParams) -> NpcComputedStats {
        let lv = level.max(1);
        let key = script_vpath.trim().replace('/', "\\").to_ascii_lowercase();
        let state = if key.is_empty() {
            None
        } else {
            if !self.states.contains_key(&key) {
                let loaded = self.load_level_script(script_vpath);
                self.states.insert(key.clone(), loaded);
            }
            self.states.get(&key).and_then(|o| o.as_ref())
        };

        let eval_field = |style: &str, param: f64, p1: f64, p2: f64, p3: f64| -> i32 {
            let base = if let Some(st) = state {
                call_get_npc_key_data(st, lv, style, p1, p2, p3).unwrap_or_else(|| {
                    let l = lv as f64;
                    p1 * l * l + p2 * l + p3
                })
            } else {
                let l = lv as f64;
                p1 * l * l + p2 * l + p3
            };
            ((param * base) / 100.0).floor() as i32
        };

        let hp_max = eval_field("Life", p.life_param, p.life_p1, p.life_p2, p.life_p3).max(1);
        let exp = eval_field("Exp", p.exp_param, p.exp_p1, p.exp_p2, p.exp_p3).max(0);
        let ar = eval_field("AttackRating", p.ar_param, p.ar_p1, p.ar_p2, p.ar_p3).max(1);
        let def = eval_field("Defense", p.def_param, p.def_p1, p.def_p2, p.def_p3).max(0);
        let min_dmg = eval_field("MinDamage", p.min_dmg_param, p.min_dmg_p1, p.min_dmg_p2, p.min_dmg_p3).max(0);
        let max_dmg = eval_field("MaxDamage", p.max_dmg_param, p.max_dmg_p1, p.max_dmg_p2, p.max_dmg_p3).max(min_dmg);
        NpcComputedStats {
            hp_max,
            exp,
            ar,
            def,
            min_dmg,
            max_dmg,
        }
    }

    fn load_level_script(&self, vpath: &str) -> Option<LuaState> {
        let code = self.root.read_text(vpath).ok()?;
        let st = LuaState::new().ok()?;
        if let Err(err) = st.exec_chunk(vpath, &code) {
            eprintln!("npc level script {vpath}: {err}");
            return None;
        }
        Some(st)
    }
}

fn call_get_npc_key_data(st: &LuaState, level: i32, style: &str, p1: f64, p2: f64, p3: f64) -> Option<f64> {
    let cname = CString::new("GetNpcKeyData").unwrap();
    let cstyle = CString::new(style).unwrap();
    unsafe {
        let ty = (st.lib.getglobal)(st.ptr, cname.as_ptr());
        if ty != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return None;
        }
        (st.lib.pushinteger)(st.ptr, level as i64);
        (st.lib.pushlstring)(st.ptr, cstyle.as_ptr(), style.len());
        (st.lib.pushnumber)(st.ptr, p1);
        (st.lib.pushnumber)(st.ptr, p2);
        (st.lib.pushnumber)(st.ptr, p3);
        let rc = (st.lib.pcallk)(st.ptr, 5, 1, 0, 0, ptr::null());
        if rc != 0 {
            let _ = pop_err(st.lib, st.ptr);
            return None;
        }
        let mut ok: c_int = 0;
        let val = (st.lib.tonumberx)(st.ptr, -1, &mut ok);
        (st.lib.settop)(st.ptr, -2);
        (ok != 0).then_some(val)
    }
}

#[derive(Clone, Debug)]
pub enum LuaDialog {
    Talk {
        pages: Vec<String>,
        callback: String,
    },
    Select {
        text: String,
        options: Vec<(String, String)>,
    },
}

#[derive(Clone, Debug)]
pub struct ScriptPlayerView {
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub stats: CharacterStats,
}

#[derive(Clone, Debug, Default)]
pub struct ScriptOutcome {
    pub dialog: Option<LuaDialog>,
    pub messages: Vec<String>,
    pub skills_changed: bool,
    pub warped: Option<(i32, i32, i32)>,
    pub open_shop: Option<i32>,
}

struct ScriptCtx<'a> {
    lib: &'static LuaLib,
    root: &'a DataRoot,
    tables: &'a PlayerTables,
    loaded_worlds: &'a HashMap<i32, (i32, i32)>,
    included: HashSet<String>,
    player: &'a mut ScriptPlayerView,
    outcome: ScriptOutcome,
}

unsafe fn get_ctx<'a>(l: *mut c_void) -> Option<&'a mut ScriptCtx<'a>> {
    let lib = lua_lib().ok()?;
    let top = (lib.gettop)(l);
    (lib.getglobal)(l, CTX_GLOBAL.as_ptr() as *const c_char);
    let ptr = (lib.touserdata)(l, -1) as *mut ScriptCtx<'a>;
    (lib.settop)(l, top);
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

macro_rules! lua_cb {
    ($name:ident, |$ctx:ident, $lib:ident, $l:ident| $body:block) => {
        unsafe extern "C" fn $name(l: *mut c_void) -> c_int {
            match catch_unwind(AssertUnwindSafe(|| {
                let Some($ctx) = get_ctx(l) else {
                    return 0;
                };
                let $lib = $ctx.lib;
                let $l = l;
                $body
            })) {
                Ok(n) => n,
                Err(_) => 0,
            }
        }
    };
}

fn split_opt(raw: &str) -> (String, String) {
    match raw.split_once('/') {
        Some((label, cb)) => (label.trim().to_string(), cb.trim().to_string()),
        None => (raw.trim().to_string(), String::new()),
    }
}

lua_cb!(cb_say, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let Some(text) = read_str(lib, l, 1) else {
        return 0;
    };
    let mut count: i64 = 0;
    if top >= 2 {
        count = (lib.tointegerx)(l, 2, ptr::null_mut());
    }
    let mut options = Vec::new();
    if count > 0 && top >= 3 {
        if (lib.lua_type)(l, 3) == LUA_TTABLE {
            let tlen = (lib.rawlen)(l, 3) as i64;
            let n = count.min(tlen);
            for i in 1..=n {
                (lib.geti)(l, 3, i);
                if let Some(opt) = read_str(lib, l, -1) {
                    options.push(split_opt(&opt));
                }
                (lib.settop)(l, top);
            }
        } else {
            let available = (top - 2) as i64;
            let n = count.min(available);
            for i in 0..n {
                if let Some(opt) = read_str(lib, l, 3 + i as c_int) {
                    options.push(split_opt(&opt));
                }
            }
        }
    }
    ctx.outcome.dialog = Some(LuaDialog::Select { text, options });
    0
});

lua_cb!(cb_talk, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 3 {
        return 0;
    }
    let count = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0);
    let callback = read_str(lib, l, 2).unwrap_or_default();
    let n = count.min((top - 2) as i64);
    let mut pages = Vec::new();
    for i in 0..n {
        if let Some(page) = read_str(lib, l, 3 + i as c_int) {
            pages.push(page);
        }
    }
    if !pages.is_empty() {
        ctx.outcome.dialog = Some(LuaDialog::Talk { pages, callback });
    }
    0
});

lua_cb!(cb_msg2player, |ctx, lib, l| {
    if let Some(msg) = read_str(lib, l, 1) {
        if !msg.trim().is_empty() {
            ctx.outcome.messages.push(msg);
        }
    }
    0
});

lua_cb!(cb_get_faction, |ctx, lib, l| {
    push_str(lib, l, &ctx.player.stats.faction);
    1
});

lua_cb!(cb_set_faction, |ctx, lib, l| {
    let name = read_str(lib, l, 1).unwrap_or_default();
    ctx.player.stats.faction = name.trim().to_string();
    (lib.pushinteger)(l, 1);
    1
});

lua_cb!(cb_get_series, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.series as i64);
    1
});

lua_cb!(cb_get_level, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.level as i64);
    1
});

lua_cb!(cb_get_sex, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.sex as i64);
    1
});

lua_cb!(cb_get_camp, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.camp as i64);
    1
});

lua_cb!(cb_set_camp, |ctx, lib, l| {
    ctx.player.stats.camp = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_set_cur_camp, |ctx, lib, l| {
    ctx.player.stats.cur_camp = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_set_rank, |ctx, lib, l| {
    ctx.player.stats.rank = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_get_task, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = ctx.player.stats.tasks.get(&id).copied().unwrap_or(0);
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_task, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    ctx.player.stats.tasks.insert(id, val);
    0
});

lua_cb!(cb_get_task_temp, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = ctx.player.stats.task_temps.get(&id).copied().unwrap_or(0);
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_task_temp, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    ctx.player.stats.task_temps.insert(id, val);
    0
});

lua_cb!(cb_get_cash, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.cash as i64);
    1
});

lua_cb!(cb_pay, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if amt >= 0 && ctx.player.stats.cash >= amt {
        ctx.player.stats.cash -= amt;
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_earn, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if amt > 0 {
        ctx.player.stats.cash = ctx.player.stats.cash.saturating_add(amt);
    }
    0
});

fn resolve_skill_arg(ctx: &ScriptCtx<'_>, l: *mut c_void, idx: c_int) -> Option<u16> {
    unsafe {
        if (ctx.lib.lua_type)(l, idx) == LUA_TNUMBER {
            let id = (ctx.lib.tointegerx)(l, idx, ptr::null_mut());
            (1..=u16::MAX as i64).contains(&id).then_some(id as u16)
        } else {
            let name = read_str(ctx.lib, l, idx)?;
            ctx.tables.skill_id_by_name(&name)
        }
    }
}

lua_cb!(cb_add_magic, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 1 {
        return 0;
    }
    let Some(skill_id) = resolve_skill_arg(ctx, l, 1) else {
        return 0;
    };
    let level = if top >= 2 {
        (lib.tointegerx)(l, 2, ptr::null_mut()) as i32
    } else {
        0
    };
    ctx.player.stats.learn_magic(skill_id, level);
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_del_magic, |ctx, _lib, l| {
    if let Some(skill_id) = resolve_skill_arg(ctx, l, 1) {
        ctx.player.stats.del_magic(skill_id);
        ctx.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_have_magic, |ctx, lib, l| {
    let lv = resolve_skill_arg(ctx, l, 1)
        .map(|sid| ctx.player.stats.have_magic(sid))
        .unwrap_or(-1);
    (lib.pushinteger)(l, lv as i64);
    1
});

lua_cb!(cb_add_magic_point, |ctx, lib, l| {
    let pts = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.skill_points = ctx.player.stats.skill_points.saturating_add(pts).max(0);
    0
});

lua_cb!(cb_new_world, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 3 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tx = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let ty = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let mps_x = tx.saturating_mul(32);
    let mps_y = ty.saturating_mul(32);
    if ctx.loaded_worlds.contains_key(&wid) {
        ctx.player.world = wid;
        ctx.player.x = mps_x;
        ctx.player.y = mps_y;
        ctx.outcome.warped = Some((wid, mps_x, mps_y));
        (lib.pushinteger)(l, 1);
    } else {
        ctx.outcome
            .messages
            .push(format!("Bản đồ {wid} chưa được tải, tạm ở lại bản đồ hiện tại."));
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_get_world_pos, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.world as i64);
    (lib.pushinteger)(l, (ctx.player.x / 32) as i64);
    (lib.pushinteger)(l, (ctx.player.y / 32) as i64);
    3
});

lua_cb!(cb_set_pos, |ctx, lib, l| {
    let tx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let ty = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let mps_x = tx.saturating_mul(32);
    let mps_y = ty.saturating_mul(32);
    ctx.player.x = mps_x;
    ctx.player.y = mps_y;
    ctx.outcome.warped = Some((ctx.player.world, mps_x, mps_y));
    0
});

lua_cb!(cb_set_rev_pos, |ctx, lib, l| {
    let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let idx = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    ctx.player.stats.rev_pos = (wid, idx);
    0
});

lua_cb!(cb_get_fight_state, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.fight_state as i64);
    1
});

lua_cb!(cb_set_fight_state, |ctx, lib, l| {
    ctx.player.stats.fight_state = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_add_station, |_ctx, _lib, _l| { 0 });

lua_cb!(cb_add_event_item, |ctx, lib, l| {
    if let Some(name) = read_str(lib, l, 1) {
        let entry = ctx.player.stats.event_items.entry(name).or_insert(0);
        *entry += 1;
        (lib.pushinteger)(l, 1);
        return 1;
    }
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_del_item, |ctx, lib, l| {
    if let Some(name) = read_str(lib, l, 1) {
        if let Some(v) = ctx.player.stats.event_items.get_mut(&name) {
            if *v > 0 {
                *v -= 1;
                (lib.pushinteger)(l, 1);
                return 1;
            }
        }
    }
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_have_item, |ctx, lib, l| {
    let cnt = read_str(lib, l, 1)
        .and_then(|name| ctx.player.stats.event_items.get(&name).copied())
        .unwrap_or(0);
    (lib.pushinteger)(l, cnt as i64);
    1
});

lua_cb!(cb_sale, |ctx, lib, l| {
    let shop_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.outcome.open_shop = Some(shop_id);
    0
});

lua_cb!(cb_open_box, |ctx, _lib, _l| {
    ctx.outcome.messages.push("Tính năng rương chứa đồ chưa mở.".into());
    0
});

lua_cb!(cb_noop_zero, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_include, |ctx, lib, l| {
    let Some(vpath) = read_str(lib, l, 1) else {
        return 0;
    };
    let key = vpath.trim().replace('/', "\\").to_ascii_lowercase();
    if !ctx.included.insert(key) {
        return 0;
    }
    let Ok(code) = ctx.root.read_text(&vpath) else {
        return 0;
    };
    let cname = CString::new(vpath.replace('\0', "_")).unwrap_or_else(|_| CString::new("inc").unwrap());
    let bytes = code.as_bytes();
    let rc = (lib.loadbufferx)(l, bytes.as_ptr() as *const c_char, bytes.len(), cname.as_ptr(), ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
        return 0;
    }
    let rc = (lib.pcallk)(l, 0, 0, 0, 0, ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
    }
    0
});

fn register_jx_api(st: &LuaState) {
    let funcs: &[(&str, unsafe extern "C" fn(*mut c_void) -> c_int)] = &[
        ("Include", cb_include),
        ("Say", cb_say),
        ("Talk", cb_talk),
        ("Msg2Player", cb_msg2player),
        ("GetFaction", cb_get_faction),
        ("SetFaction", cb_set_faction),
        ("GetSeries", cb_get_series),
        ("GetLevel", cb_get_level),
        ("GetSex", cb_get_sex),
        ("GetCamp", cb_get_camp),
        ("SetCamp", cb_set_camp),
        ("SetCurCamp", cb_set_cur_camp),
        ("SetRank", cb_set_rank),
        ("GetTask", cb_get_task),
        ("SetTask", cb_set_task),
        ("GetTaskTemp", cb_get_task_temp),
        ("SetTaskTemp", cb_set_task_temp),
        ("GetCash", cb_get_cash),
        ("Pay", cb_pay),
        ("Earn", cb_earn),
        ("AddMagic", cb_add_magic),
        ("DelMagic", cb_del_magic),
        ("HaveMagic", cb_have_magic),
        ("AddMagicPoint", cb_add_magic_point),
        ("NewWorld", cb_new_world),
        ("GetWorldPos", cb_get_world_pos),
        ("SetPos", cb_set_pos),
        ("SetRevPos", cb_set_rev_pos),
        ("GetFightState", cb_get_fight_state),
        ("SetFightState", cb_set_fight_state),
        ("AddStation", cb_add_station),
        ("AddTermini", cb_noop_zero),
        ("AddEventItem", cb_add_event_item),
        ("AddItem", cb_add_event_item),
        ("DelItem", cb_del_item),
        ("HaveItem", cb_have_item),
        ("Sale", cb_sale),
        ("OpenBox", cb_open_box),
        ("SetTimer", cb_noop_zero),
        ("StopTimer", cb_noop_zero),
        ("GetRestTime", cb_noop_zero),
        ("SetPropState", cb_noop_zero),
    ];
    for &(name, f) in funcs {
        st.register_fn(name, f);
    }
}

pub fn run_script(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    player: &mut ScriptPlayerView,
) -> Result<ScriptOutcome, String> {
    let code = root
        .read_text(script_vpath)
        .map_err(|e| format!("read {script_vpath}: {e}"))?;
    let st = LuaState::new()?;
    register_jx_api(&st);

    let mut ctx = ScriptCtx {
        lib: st.lib,
        root,
        tables,
        loaded_worlds,
        included: HashSet::new(),
        player,
        outcome: ScriptOutcome::default(),
    };
    ctx.included
        .insert(script_vpath.trim().replace('/', "\\").to_ascii_lowercase());

    unsafe {
        (st.lib.pushlightuserdata)(st.ptr, (&mut ctx as *mut ScriptCtx<'_>).cast());
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
    }

    let exec_res = st.exec_chunk(script_vpath, &code);
    let call_res = if exec_res.is_ok() {
        let cfn = CString::new(func_name).map_err(|_| "invalid function name".to_string())?;
        unsafe {
            let ty = (st.lib.getglobal)(st.ptr, cfn.as_ptr());
            if ty == LUA_TFUNCTION {
                let nargs = if func_name == "main" {
                    (st.lib.pushinteger)(st.ptr, 0);
                    1
                } else {
                    0
                };
                if (st.lib.pcallk)(st.ptr, nargs, 0, 0, 0, ptr::null()) != 0 {
                    Err(pop_err(st.lib, st.ptr))
                } else {
                    Ok(())
                }
            } else {
                (st.lib.settop)(st.ptr, -2);
                Ok(())
            }
        }
    } else {
        Ok(())
    };

    unsafe {
        (st.lib.pushnil)(st.ptr);
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
    }

    exec_res?;
    call_res?;
    Ok(ctx.outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn server_data() -> Option<DataRoot> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    #[test]
    fn tangmen_script_blocks_under_lv10_and_teaches_skill_45_at_lv10() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (50432, 100864));
        let script = r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua";

        // 1. Lv 5 Wood novice -> Talk -> select -> yes -> rejected ("十级"), no skill 45
        let mut pv5 = ScriptPlayerView {
            world: 53,
            x: 50432,
            y: 100864,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 5;
                s
            },
        };
        let out = run_script(&root, &tables, &loaded_worlds, script, "yes", &mut pv5).unwrap();
        let Some(LuaDialog::Select { text, options }) = out.dialog else {
            panic!("expected reject Say dialog, got {:?}", out.dialog);
        };
        assert!(text.contains("十级"), "unexpected text: {text}");
        assert!(options.is_empty());
        assert_eq!(pv5.stats.faction, "");
        assert_eq!(pv5.stats.have_magic(45), -1);

        // 2. Lv 10 Wood -> main (Talk) -> select -> yes -> go -> faction="唐门" + skill 45 added!
        let mut pv10 = ScriptPlayerView {
            world: 53,
            x: 50432,
            y: 100864,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 10;
                s
            },
        };
        let out_main = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv10).unwrap();
        assert!(matches!(out_main.dialog, Some(LuaDialog::Talk { callback, .. }) if callback == "select"));

        let out_sel = run_script(&root, &tables, &loaded_worlds, script, "select", &mut pv10).unwrap();
        assert!(matches!(out_sel.dialog, Some(LuaDialog::Select { .. })));

        let out_yes = run_script(&root, &tables, &loaded_worlds, script, "yes", &mut pv10).unwrap();
        let Some(LuaDialog::Select { options, .. }) = out_yes.dialog else {
            panic!("expected confirm dialog at Lv 10");
        };
        assert_eq!(options[0].1, "go");

        let out_go = run_script(&root, &tables, &loaded_worlds, script, "go", &mut pv10).unwrap();
        assert_eq!(pv10.stats.faction, "唐门");
        assert!(out_go.skills_changed);
        assert_eq!(pv10.stats.have_magic(45), 0);
        assert!(out_go.messages.iter().any(|m| m.contains("唐门") || m.contains("霹雳弹")));
    }

    #[test]
    fn standard_lua_computes_deer_and_hedgehog_stats() {
        let Some(root) = server_data() else { return };
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let animal_params = NpcFormulaParams {
            exp_param: 100.0, exp_p1: 0.0, exp_p2: 10.0, exp_p3: 50.0,
            life_param: 100.0, life_p1: 0.5, life_p2: 20.0, life_p3: 50.0,
            ar_param: 100.0, ar_p1: 0.07, ar_p2: 2.5, ar_p3: 10.0,
            def_param: 100.0, def_p1: 0.1, def_p2: 2.5, def_p3: 10.0,
            min_dmg_param: 100.0, min_dmg_p1: 0.01, min_dmg_p2: 0.1, min_dmg_p3: 3.0,
            max_dmg_param: 100.0, max_dmg_p1: 0.01, max_dmg_p2: 0.3, max_dmg_p3: 3.0,
        };
        let stats = eval.eval(r"\script\npclevelscript\standard.lua", 1, &animal_params);
        assert_eq!(stats.hp_max, 53);
        assert_eq!(stats.exp, 45);
        assert!(stats.min_dmg >= 3, "expected min_dmg >= 3, got {}", stats.min_dmg);
    }

    #[test]
    fn baling_east_gate_trap_toggles_fight_state_and_pos() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let script = r"\script\两湖区\巴陵县\trap\巴陵县东门.lua";
        let mut pv = ScriptPlayerView {
            world: 53,
            x: 52864,
            y: 103680,
            stats: CharacterStats::new_wood(&tables),
        };
        assert_eq!(pv.stats.fight_state, 0);

        let out_leave = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.fight_state, 1);
        assert_eq!(out_leave.warped, Some((53, 1654 * 32, 3242 * 32)));

        let out_enter = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.fight_state, 0);
        assert_eq!(out_enter.warped, Some((53, 1652 * 32, 3237 * 32)));
    }

    #[test]
    fn baling_martial_master_quest_teaches_khinh_cong_210() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let master = r"\script\两湖区\巴陵县\npc\巴陵县武师.lua";
        let stake = r"\script\两湖区\巴陵县\npc\巴陵县木桩.lua";
        let sandbag = r"\script\两湖区\巴陵县\npc\巴陵县沙袋.lua";
        let dummy = r"\script\两湖区\巴陵县\npc\巴陵县木人.lua";

        let mut pv = ScriptPlayerView {
            world: 53,
            x: 53493,
            y: 95313,
            stats: CharacterStats::new_wood(&tables),
        };

        // Step 0: Say("Võ Sư: ...", 2, "Học/yes", "Không học/no"); cash == 0 -> rejected, Task(33) stays 0
        let o0 = run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert!(matches!(
            o0.dialog,
            Some(LuaDialog::Select { ref text, ref options })
                if text.contains("Võ Sư:") && options.iter().any(|(l, _)| l == "Học") && options.iter().any(|(l, _)| l == "Không học")
        ));
        run_script(&root, &tables, &loaded_worlds, master, "yes", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 0);

        // Give 50 silver -> pay 50, Task(33) becomes 2
        pv.stats.cash = 50;
        run_script(&root, &tables, &loaded_worlds, master, "yes", &mut pv).unwrap();
        assert_eq!(pv.stats.cash, 0);
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 2);

        // Step 1: Kill 50 木桩 -> Task(33) advances to 4
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, stake, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.task_temps.get(&28).copied().unwrap_or(0), 50);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 4);

        // Step 2: Kill 50 沙袋 -> Task(33) advances to 6
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, sandbag, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.task_temps.get(&29).copied().unwrap_or(0), 50);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 6);

        // Step 3: Kill 50 木人 -> Martial Master teaches Khinh Công (210, lv 1) and Task(33) = 10
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, dummy, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.task_temps.get(&30).copied().unwrap_or(0), 50);
        let fin = run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert!(fin.skills_changed);
        assert!(fin.messages.iter().any(|m| m == "Chúc mừng ngươi đã học thành Khinh Công!"));
        assert_eq!(pv.stats.have_magic(210), 1);
        assert_eq!(pv.stats.tasks.get(&33).copied().unwrap_or(0), 10);
    }
}
