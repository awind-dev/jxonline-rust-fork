//! Embedded Lua 5.4 runtime (loaded at runtime from `liblua5.4.so.0` via `libloading`)
//! for executing `data/server/script/` NPC level formulas and NPC dialog/faction scripts.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_int, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::rc::Rc;
use std::sync::OnceLock;

use jx_data::DataRoot;
use libloading::{Library, Symbol};

use crate::player::{CharacterStats, PlayerTables, StatKind};

const LUA_TNUMBER: c_int = 3;
const LUA_TSTRING: c_int = 4;
const LUA_TTABLE: c_int = 5;
const LUA_TFUNCTION: c_int = 6;

const CTX_GLOBAL: &[u8] = b"__jx_ctx\0";

const LUA_SANDBOX: &str = r#"
local _os_date, _os_time, _os_clock, _os_difftime = os.date, os.time, os.clock, os.difftime
os = { date = _os_date, time = _os_time, clock = _os_clock, difftime = _os_difftime }
io = nil
package = nil
require = nil
debug = nil
dofile = nil
loadfile = nil
load = nil
loadstring = nil
module = nil
collectgarbage = nil
newproxy = nil
coroutine = nil
jit = nil
ffi = nil
"#;

const LUA4_PRELUDE: &str = r#"
strfind = string.find
strsub = string.sub
strlen = string.len
strlower = string.lower
strupper = string.upper
gsub = string.gsub
format = string.format
getglobal = function(k) return _G[k] end
date = os.date
floor = math.floor
ceil = math.ceil
abs = math.abs
mod = math.fmod
random = math.random
Random = function(n)
    if not n or n <= 0 then return 0 end
    return math.random(0, math.floor(n) - 1)
end
getn = function(t) return t and #t or 0 end
tinsert = table.insert
tremove = table.remove
unpack = table.unpack
call = function(f, t)
    t = t or {}
    return f(table.unpack(t, 1, t.n or #t))
end
nt_getTask = function(id) return GetTask(id) end
nt_setTask = function(id, v) return SetTask(id, v) end
nt_getCamp = function() return GetCamp() end
GetTong = function() return "", 0 end
HaveBeginWar = function() return 0 end
WhichWarBegin = function() return 0 end
GetGlbValue = function() return 0 end
SetGlbValue = function() end
PARTNER_Count = function() return 0 end
tongwar_checkinphase = function() return 0 end
CheckGlobalTradeFlag = function() return 1 end
FALSE = function(v) return v == 0 or v == nil end
TRUE = function(v) return v ~= 0 and v ~= nil end
LG_GetLeagueObj = function() return 0 end
LG_GetLeagueTask = function() return 0 end
LG_CreateLeagueObj = function() return 0 end
LGM_CreateMemberObj = function() return 0 end
LG_SetLeagueInfo = function() end
LGM_SetMemberInfo = function() end
LG_AddMemberToObj = function() end
LG_ApplyAddLeague = function() end
LG_FreeLeagueObj = function() end
LG_ApplySetLeagueTask = function() end
LG_ApplyDoScript = function() end
LG_GetMemberTask = function() return 0 end
LG_ApplyAppendMemberTask = function() end
CheckIsCanGet150SkillTask = function() return 0 end
GetTimerId = function() return 0 end
GetReputeLevel = function() return 0 end
GetByte = function(val, idx)
    val = math.floor(val or 0)
    idx = math.floor(idx or 1)
    if idx < 1 or idx > 4 then return 0 end
    return (val >> ((idx - 1) * 8)) & 0xFF
end
SetByte = function(val, idx, b)
    val = math.floor(val or 0)
    idx = math.floor(idx or 1)
    b = math.floor(b or 0) & 0xFF
    if idx < 1 or idx > 4 then return val end
    local shift = (idx - 1) * 8
    local mask = ~(0xFF << shift)
    return (val & mask) | (b << shift)
end
GetBit = function(val, idx)
    val = math.floor(val or 0)
    idx = math.floor(idx or 1)
    if idx < 1 or idx > 32 then return 0 end
    return (val >> (idx - 1)) & 1
end
SetBit = function(val, idx, b)
    val = math.floor(val or 0)
    idx = math.floor(idx or 1)
    if idx < 1 or idx > 32 then return val end
    local bit = 1 << (idx - 1)
    if b and b ~= 0 then
        return val | bit
    else
        return val & (~bit)
    end
end
ReturnRepute = function(default_repute, max_level, reduce_rate)
    local lv = GetLevel()
    if lv <= (max_level or 0) then return default_repute or 0 end
    local r = (default_repute or 0) - (lv - max_level) * (reduce_rate or 0)
    if r < 1 then r = 1 end
    return r
end
allbrother_0801_CheckIsDialog = function() return 0 end
allbrother_0801_FindNpcTaskDialog = function() return 0 end
vt06_isactive = function() return 0 end
sf06_isactive = function() return 0 end
tbVNG_LY2011 = { isActive = function() return 0 end }
tbMasterGift = { getGift = function() end }
EventSys = {
    GetType = function()
        return { OnEvent = function() end }
    end,
}
G_ACTIVITY = { OnMessage = function() end }
GetLocalDate = function(fmt) return os.date(fmt or "%Y%m%d%H%M") end
GetExtPoint = function() return 0 end
GetServerName = function() return "jxonline" end
GetAccount = function() return "" end
GetTongName = function() return "", 0 end
WriteLog = function() end
ITEM_GetLatestItemVersion = function() return 0 end
LV120_SKILL_STATE = 2450
lvl120skill_learn = function()
    Say("Nhiệm vụ kỹ năng cấp 120 sẽ sớm được mở.", 0)
end
NpcName2Replace = function(s) return s or "" end
GetLastDiagNpc = function() return 0 end
GetNpcId = function() return 0 end
GetNpcName = function() return "" end
CheckStoreBoxState = function() return 0 end
CalcEquiproomItemCount = function() return 0 end
GetMateName = function() return "" end
daiyitoushi_main = function()
    Say("Đái nghệ đầu sư: Hiện tại tính năng chuyển môn phái chưa mở, mong hiệp sĩ chuyên tâm tu luyện võ công bản môn.", 0)
end
liqiushui = function()
    Talk(1, "", "Lệ Thu Thủy: Ngươi chưa đủ điều kiện nhận nhiệm vụ chính tuyến này.")
end
PlayMusic = function() end
wdnpc07_Default = function() Say("Đạo khả đạo, phi thường đạo.", 0) end
OnCancel = function() end
PrePay = function(n)
    n = math.floor(n or 0)
    if n <= 0 then return 1 end
    if GetCash() >= n then
        Pay(n)
        return 1
    end
    return 0
end
Skill150Dialog = function() return 0 end
CreateTaskSay = function(tb)
    if type(tb) ~= "table" or #tb == 0 then return end
    local title = tostring(tb[1] or ""):gsub("<dec><npc>", ""):gsub("<dec>", ""):gsub("<npc>", "")
    local opts = {}
    for i = 2, #tb do
        opts[#opts + 1] = tb[i]
    end
    Say(title, #opts, opts)
end
Describe = function(text, n, ...)
    Say(tostring(text or ""), n or 0, ...)
end
local function __jx_find_global_fn(fn)
    if type(fn) == "string" then return fn end
    if type(fn) ~= "function" then return "no" end
    for k, v in pairs(_G) do
        if v == fn and type(k) == "string" then
            return k
        end
    end
    return "no"
end
DailogClass = {}
function DailogClass:new(name)
    local obj = { szTitleMsg = "", tbOptionList = {}, szNpcName = name or "" }
    setmetatable(obj, { __index = self })
    return obj
end
function DailogClass:AddOptEntry(title, fn, params)
    self.tbOptionList[#self.tbOptionList + 1] = { title = title, fn = fn, params = params }
end
function DailogClass:Show()
    local title = tostring(self.szTitleMsg or ""):gsub("<npc>", ""):gsub("<dec>", "")
    local opts = {}
    for i = 1, #self.tbOptionList do
        local e = self.tbOptionList[i]
        local cb = __jx_find_global_fn(e.fn)
        opts[i] = tostring(e.title or "") .. "/" .. cb
    end
    Say(title, #opts, opts)
end
tbDailog = DailogClass
G_TASK = {
    OnMessage = function() return 0 end,
    ExecEx = function() return 0 end,
}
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
type FnCreateTable = unsafe extern "C" fn(*mut c_void, c_int, c_int);
type FnSetI = unsafe extern "C" fn(*mut c_void, c_int, i64);
type FnRawLen = unsafe extern "C" fn(*mut c_void, c_int) -> usize;
type FnSetHook = unsafe extern "C" fn(*mut c_void, Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>, c_int, c_int);
type FnError = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnGC = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;

const LUA_MASKCOUNT: c_int = 8;
const LUA_GCCOUNT: c_int = 3;
const LUA_HOOK_COUNT: c_int = 10_000; // instructions per hook call
const MAX_HOOK_ISLAND_KB: c_int = 65_536; // 64 MB memory ceiling
// Remaining hook islands (each = 10k instructions) for the current eval call.
thread_local! {
    static LUA_BUDGET_ISLANDS: std::cell::Cell<i64> = const { std::cell::Cell::new(200) };
}
fn reset_lua_budget() {
    LUA_BUDGET_ISLANDS.with(|b| b.set(200)); // 2M VM instructions per call
}
unsafe extern "C" fn lua_guard_hook(l: *mut c_void, _ar: *mut c_void) {
    let exhausted = LUA_BUDGET_ISLANDS.with(|b| {
        let v = b.get();
        if v <= 0 {
            true
        } else {
            b.set(v - 1);
            false
        }
    });
    let over_mem = match lua_lib() {
        Ok(lib) => (lib.gc)(l, LUA_GCCOUNT, 0) > MAX_HOOK_ISLAND_KB,
        Err(_) => false,
    };
    if exhausted || over_mem {
        if let Ok(lib) = lua_lib() {
            let msg: &[u8] = if over_mem {
                b"script memory limit exceeded"
            } else {
                b"script instruction budget exceeded"
            };
            (lib.pushlstring)(l, msg.as_ptr() as *const c_char, msg.len());
            (lib.error)(l);
        }
    }
}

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
    createtable: FnCreateTable,
    seti: FnSetI,
    rawlen: FnRawLen,
    sethook: FnSetHook,
    error: FnError,
    gc: FnGC,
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
                createtable: sym!(b"lua_createtable\0"),
                seti: sym!(b"lua_seti\0"),
                rawlen: sym!(b"lua_rawlen\0"),
                sethook: sym!(b"lua_sethook\0"),
                error: sym!(b"lua_error\0"),
                gc: sym!(b"lua_gc\0"),
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Lua 4 iterates tables with `for k, v in t`. Lua 5.4 treats `t` as an iterator
/// function, so original JX scripts must be rewritten to `pairs(t)` at load.
fn lua4_compat_source(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len() + 32);
    let mut i = 0;
    while i < bytes.len() {
        if let Some(next) = skip_lua_trivia(bytes, i) {
            out.push_str(&src[i..next]);
            i = next;
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let next = skip_lua4_block_comment(bytes, i);
            out.push_str("--[[");
            out.push_str(&src[i + 2..next.saturating_sub(2).max(i + 2)]);
            out.push_str("]]");
            i = next;
            continue;
        }
        if bytes[i] == b'%' && lua4_upvalue_at(bytes, i) {
            i += 1;
            continue;
        }
        if is_lua_keyword_at(bytes, i, b"function") {
            if let Some((rewritten, next)) = rewrite_lua4_vararg_function(src, i) {
                out.push_str(&rewritten);
                i = next;
                continue;
            }
        }
        if is_lua_keyword_at(bytes, i, b"for") {
            if let Some((rewritten, next)) = rewrite_lua4_forin(src, i) {
                out.push_str(&rewritten);
                i = next;
                continue;
            }
        }
        if bytes[i] == b'%' && lua4_upvalue_at(bytes, i) {
            i += 1;
            continue;
        }
        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn skip_lua_trivia(bytes: &[u8], i: usize) -> Option<usize> {
    if i >= bytes.len() {
        return None;
    }
    if bytes[i] == b'-' && bytes.get(i + 1) == Some(&b'-') {
        if let Some(end) = skip_lua_long_bracket(bytes, i + 2) {
            return Some(end);
        }
        let mut j = i + 2;
        while j < bytes.len() && bytes[j] != b'\n' {
            j += 1;
        }
        return Some(j);
    }
    if bytes[i] == b'\'' || bytes[i] == b'"' {
        return Some(skip_lua_quoted(bytes, i));
    }
    if bytes[i] == b'[' {
        return skip_lua_long_bracket(bytes, i);
    }
    None
}

fn skip_lua_quoted(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i = (i + 2).min(bytes.len());
            continue;
        }
        if bytes[i] == quote {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

fn skip_lua4_block_comment(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 2;
    while i + 1 < bytes.len() {
        if bytes[i] == b'*' && bytes[i + 1] == b'/' {
            return i + 2;
        }
        i += 1;
    }
    bytes.len()
}

fn rewrite_lua4_vararg_function(src: &str, fn_at: usize) -> Option<(String, usize)> {
    let bytes = src.as_bytes();
    let mut i = skip_lua_ws_and_comments(bytes, fn_at + 8);
    // Optional function name, including method syntax `Class:method`.
    if let Some(name_end) = read_lua_name(bytes, i) {
        i = name_end;
        if bytes.get(i) == Some(&b'.') || bytes.get(i) == Some(&b':') {
            i += 1;
            i = read_lua_name(bytes, i)?;
        }
        i = skip_lua_ws_and_comments(bytes, i);
    }
    if bytes.get(i) != Some(&b'(') {
        return None;
    }
    let params_start = i;
    let mut depth = 0i32;
    while i < bytes.len() {
        if let Some(next) = skip_lua_trivia(bytes, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    let params = &src[params_start + 1..i];
                    if !params.contains("...") {
                        return None;
                    }
                    let mut rewritten = String::new();
                    rewritten.push_str(&src[fn_at..=i]);
                    rewritten.push_str(" local arg={...}; arg.n=#arg; ");
                    return Some((rewritten, i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn skip_lua_long_bracket(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start) != Some(&b'[') {
        return None;
    }
    let mut i = start + 1;
    let mut eq = 0;
    while bytes.get(i) == Some(&b'=') {
        eq += 1;
        i += 1;
    }
    if bytes.get(i) != Some(&b'[') {
        return None;
    }
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b']' {
            let mut j = i + 1;
            let mut close_eq = 0;
            while bytes.get(j) == Some(&b'=') {
                close_eq += 1;
                j += 1;
            }
            if close_eq == eq && bytes.get(j) == Some(&b']') {
                return Some(j + 1);
            }
        }
        i += 1;
    }
    Some(bytes.len())
}

fn is_lua_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_lua_keyword_at(bytes: &[u8], i: usize, kw: &[u8]) -> bool {
    if i + kw.len() > bytes.len() || &bytes[i..i + kw.len()] != kw {
        return false;
    }
    let before_ok = i == 0 || !is_lua_ident_byte(bytes[i - 1]);
    let after_ok = i + kw.len() == bytes.len() || !is_lua_ident_byte(bytes[i + kw.len()]);
    before_ok && after_ok
}

fn skip_lua_ws_and_comments(bytes: &[u8], mut i: usize) -> usize {
    loop {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if bytes.get(i) == Some(&b'-') && bytes.get(i + 1) == Some(&b'-') {
            i = skip_lua_trivia(bytes, i).unwrap_or(bytes.len());
            continue;
        }
        return i;
    }
}

fn read_lua_name(bytes: &[u8], i: usize) -> Option<usize> {
    if i >= bytes.len() || !(bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') {
        return None;
    }
    let mut j = i + 1;
    while j < bytes.len() && is_lua_ident_byte(bytes[j]) {
        j += 1;
    }
    Some(j)
}

fn rewrite_lua4_forin(src: &str, for_at: usize) -> Option<(String, usize)> {
    let bytes = src.as_bytes();
    let mut i = skip_lua_ws_and_comments(bytes, for_at + 3);
    let name_end = read_lua_name(bytes, i)?;
    i = skip_lua_ws_and_comments(bytes, name_end);
    let mut saw_comma = false;
    while bytes.get(i) == Some(&b',') {
        saw_comma = true;
        i = skip_lua_ws_and_comments(bytes, i + 1);
        i = read_lua_name(bytes, i)?;
        i = skip_lua_ws_and_comments(bytes, i);
    }
    if !saw_comma || !is_lua_keyword_at(bytes, i, b"in") {
        return None;
    }
    let expr_start = skip_lua_ws_and_comments(bytes, i + 2);
    let (expr_end, do_end) = find_lua_forin_do(bytes, expr_start)?;
    let expr = src[expr_start..expr_end].trim();
    let expr = expr.strip_prefix('%').unwrap_or(expr).trim();
    if expr.is_empty() || lua5_forin_expr(expr) {
        return None;
    }
    let mut rewritten = String::new();
    rewritten.push_str(&src[for_at..expr_start]);
    rewritten.push_str("pairs(");
    rewritten.push_str(expr);
    rewritten.push_str(") ");
    rewritten.push_str(&src[expr_end..do_end]);
    Some((rewritten, do_end))
}

fn find_lua_forin_do(bytes: &[u8], start: usize) -> Option<(usize, usize)> {
    let mut i = start;
    let mut depth = 0i32;
    while i < bytes.len() {
        if let Some(next) = skip_lua_trivia(bytes, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' | b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b')' | b'}' | b']' => {
                depth -= 1;
                i += 1;
            }
            _ if depth == 0 && is_lua_keyword_at(bytes, i, b"do") => {
                return Some((i, i + 2));
            }
            _ => i += 1,
        }
    }
    None
}

fn lua4_upvalue_at(bytes: &[u8], i: usize) -> bool {
    if bytes.get(i) != Some(&b'%') || read_lua_name(bytes, i + 1).is_none() {
        return false;
    }
    let mut j = i;
    while j > 0 && bytes[j - 1].is_ascii_whitespace() {
        j -= 1;
    }
    if j == 0 {
        return true;
    }
    let prev = bytes[j - 1];
    if prev == b')' || prev == b']' || prev == b'}' || prev.is_ascii_digit() {
        return false;
    }
    if is_lua_ident_byte(prev) {
        let mut start = j - 1;
        while start > 0 && is_lua_ident_byte(bytes[start - 1]) {
            start -= 1;
        }
        let word = &bytes[start..j];
        return matches!(
            word,
            b"and" | b"or" | b"not" | b"return" | b"then" | b"do" | b"else" | b"elseif"
                | b"until" | b"in" | b"if" | b"while" | b"repeat" | b"local" | b"function"
        );
    }
    true
}

fn lua5_forin_expr(expr: &str) -> bool {
    let bytes = expr.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < bytes.len() {
        if let Some(next) = skip_lua_trivia(bytes, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' | b'{' | b'[' => depth += 1,
            b')' | b'}' | b']' => depth -= 1,
            b',' if depth == 0 => return true,
            _ => {}
        }
        i += 1;
    }
    let trimmed = expr.trim_start();
    for name in ["pairs", "ipairs", "next"] {
        if let Some(rest) = trimmed.strip_prefix(name) {
            let rest = rest.trim_start();
            if rest.starts_with('(') || rest.is_empty() || rest.starts_with(',') {
                return true;
            }
        }
    }
    false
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
        unsafe {
            (lib.openlibs)(ptr);
            (lib.sethook)(ptr, Some(lua_guard_hook), LUA_MASKCOUNT, LUA_HOOK_COUNT);
        }
        let st = Self { lib, ptr };
        st.exec_chunk("jx_sandbox", LUA_SANDBOX)?;
        st.exec_chunk("jx_prelude", LUA4_PRELUDE)?;
        Ok(st)
    }

    fn exec_chunk(&self, name: &str, code: &str) -> Result<(), String> {
        let cname = CString::new(name.replace('\0', "_")).unwrap_or_else(|_| CString::new("chunk").unwrap());
        let rewritten = lua4_compat_source(code);
        let bytes = rewritten.as_bytes();
        reset_lua_budget();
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


mod eval;
pub use eval::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LuaDialog {
    Talk {
        pages: Vec<String>,
        callback: String,
    },
    Select {
        text: String,
        options: Vec<(String, String)>,
    },
    Prise {
        text: String,
        options: Vec<(String, String, u8)>,
    },
}

#[derive(Clone, Debug)]
pub struct ScriptPlayerView {
    /// Character name of the player running the script; empty when there is no player.
    pub name: String,
    /// Party of the player (spec R9); default = no party.
    pub team: ScriptTeamView,
    pub world: i32,
    pub x: i32,
    pub y: i32,
    pub stats: CharacterStats,
}

/// What scripts see of the player's party.
#[derive(Clone, Debug, Default)]
pub struct ScriptTeamView {
    /// Party id, 0 = no party.
    pub id: u32,
    pub is_leader: bool,
    /// Player ids (`fnv1a(account)`), leader first, then members in join order.
    pub members: Vec<u32>,
}

impl ScriptTeamView {
    /// `GetTeamSize()`: people in the party, leader included; 0 without a party.
    pub fn size(&self) -> i64 {
        if self.id == 0 { 0 } else { self.members.len() as i64 }
    }

    /// `GetTeamMember(n)`: player id of slot `n` (1 = leader), 0 when there is no such slot.
    pub fn member(&self, n: i64) -> i64 {
        if self.id == 0 || n < 1 {
            return 0;
        }
        self.members.get(n as usize - 1).map(|&id| id as i64).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuaAddItem {
    pub genre: u8,
    pub detail: u16,
    pub particular: u16,
    pub level: i32,
    pub series: u8,
    pub luck: i32,
    /// Optional explicit magic-attribute levels (`nItemLevel[0..6]`) from `AddItem` params 7..=12.
    pub magic_levels: Option<[i32; 6]>,
}

#[derive(Clone, Debug, Default)]
pub struct ScriptOutcome {
    /// `LeaveTeam()` was called; the caller removes the player from the party.
    pub leave_team: bool,
    pub dialog: Option<LuaDialog>,
    pub messages: Vec<String>,
    pub ladder_boards: Vec<usize>,
    pub skills_changed: bool,
    pub notes_changed: bool,
    pub warped: Option<(i32, i32, i32)>,
    pub open_shop: Option<i32>,
    pub open_box: bool,
    /// `FoundryItem()`: the client opens the khảm nạm window.
    pub open_enchase: bool,
    pub open_datau: bool,
    /// `KillPlayer()` killed the player while in fight mode.
    pub killed_player: bool,
    /// 1-based `goldequip.txt` IDs granted via `AddGoldItem(0, gold_id)`.
    pub gold_items: Vec<i32>,
    /// Items granted via `AddItem(genre, detail, particular, level, series, luck)`.
    pub added_items: Vec<LuaAddItem>,
    /// `(genre, detail, particular, count)` granted via `AddVerItem`.
    pub ver_items: Vec<(i32, i32, i32, i32)>,
    /// `(item_id, durability)` requested via `SetCurDurability`.
    pub durability_updates: Vec<(i32, i32)>,
    /// `(skill_id, level, frames)` skill states applied via `AddSkillState`.
    pub skill_states: Vec<(i32, i32, i32)>,
    /// `(event_type, callback)` registered via `AddPlayerEvent`.
    pub player_events: Vec<(i32, String)>,
    /// `(title, prompt, callback)` for `GiveItemUI`.
    pub give_item_ui: Option<(String, String, String)>,
    /// Mini-map object sync markers `(obj_id, world, x, y, label)`.
    pub minimap_objs: Vec<(i32, i32, i32, i32, String)>,
    /// Optional integer return value from calling a Lua function (e.g. `PickUp` returning `0`).
    pub return_int: Option<i64>,
    /// `PutMessage(msg)` global/local banner messages.
    pub put_messages: Vec<String>,
    /// Server-wide broadcasts queued by `Msg2SubWorld`, `AddGlobalNews`, `AddGlobalCountNews`.
    pub broadcasts: Vec<BroadcastOp>,
    /// True if `SetTimer` or `StopTimer` modified the player's `timer_task_id` / `timer_rest_frames`.
    pub timer_changed: bool,
    /// Deferred mission operations queued by Lua (`OpenMission`, `StartMissionTimer`, ...).
    pub mission_ops: Vec<MissionOp>,
    /// Deferred NPC operations queued by Lua (`AddNpc`, `DelNpc`, `RevivalAllNpc`, ...).
    pub npc_ops: Vec<NpcOp>,
}

impl ScriptOutcome {
    /// Number of server-wide news broadcasts (`AddGlobalNews` / `AddGlobalCountNews`) emitted by this script call.
    pub fn global_news_count(&self) -> usize {
        self.broadcasts
            .iter()
            .filter(|op| {
                matches!(
                    op,
                    BroadcastOp::GlobalNews { .. } | BroadcastOp::GlobalCountNews { .. }
                )
            })
            .count()
    }

    /// True if this script call emitted at least one `AddGlobalNews` or `AddGlobalCountNews`.
    pub fn has_global_news(&self) -> bool {
        self.global_news_count() > 0
    }
}

pub(crate) use api::dialog::truncate_utf8_bytes;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BroadcastOp {
    /// `Msg2SubWorld(msg)` (`0x0811bd10`) -> `KPlayerChat::SendSystemInfo(0, 0, ...)`.
    /// Sent to all online players in this gameserver; capped at 256 bytes.
    SystemInfo { msg: String },
    /// `AddGlobalNews(msg)` (`0x081325c0`) -> `BroadcastGlobal` (`bType = 0`); capped at 300 bytes.
    GlobalNews { msg: String },
    /// `AddGlobalCountNews(msg, count)` (`0x081323e0`) -> `BroadcastGlobal` (`bType = 1`);
    /// capped at 300 bytes; omitted or `<= 0` count defaults to `1`.
    GlobalCountNews { msg: String, count: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MissionOp {
    Open { world_id: i32, mission_id: u32 },
    Close { world_id: i32, mission_id: u32 },
    Run { world_id: i32, mission_id: u32 },
    StartTimer { world_id: i32, mission_id: u32, timer_id: u32, interval_frames: u64 },
    StopTimer { world_id: i32, mission_id: u32, timer_id: u32 },
    SetV { world_id: i32, mission_id: u32, idx: usize, val: i32 },
    SetS { world_id: i32, mission_id: u32, idx: i32, val: String },
    AddPlayer { world_id: i32, mission_id: u32, group: u8 },
    DelPlayer { world_id: i32, mission_id: u32, group: u8 },
    MsgAll { world_id: i32, mission_id: u32, msg: String },
    MsgGroup { world_id: i32, mission_id: u32, group: u8, msg: String },
    MsgPlayer { world_id: i32, mission_id: u32, msg: String },
    SetParam { world_id: i32, mission_id: u32, msd_idx: usize, param_idx: i32, val: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NpcOp {
    Add {
        template_id: i32,
        level: i32,
        world_id: i32,
        mps_x: i32,
        mps_y: i32,
        is_boss: i32,
        name: String,
    },
    Del { npc_id: u32 },
    RevivalAll { world_id: i32 },
    SetCurCamp { npc_id: u32, camp: i32 },
    SetScript { npc_id: u32, script: String },
    Hide { world_id: i32, name: String, frames: u64 },
}

/// Read-only mission snapshot supplied to Lua callbacks during script execution.
#[derive(Clone, Debug, Default)]
pub struct MissionSnapshot {
    #[allow(dead_code)]
    pub mission_id: u32,
    pub values: Vec<i32>,
    pub strings: HashMap<i32, String>,
    /// `(1-based_msd_idx, player_id_fnv1a, group)`.
    pub members: Vec<(usize, u32, u8)>,
    /// `1-based_msd_idx -> (param1, param2)` for `GetPMParam` (`0x08148380`).
    pub member_params: HashMap<usize, (i32, i32)>,
    /// `(timer_id, rest_frames)`.
    pub timers: Vec<(u32, u64)>,
}

/// World-level snapshot supplied to Lua callbacks (`GetPlayerCount`, `GetServerName`, mission queries).
#[derive(Clone, Debug)]
pub struct LuaWorldSnapshot {
    pub player_count: usize,
    pub server_name: String,
    pub self_player_id: u32,
    /// `(world_id, mission_id) -> snapshot`
    pub missions: HashMap<(i32, u32), MissionSnapshot>,
    /// Map-level `SubWorld.m_MissionArray.m_MissionValue[100]` (`LuaGetMissionValue`, `0x0811d730`).
    pub world_mission_values: HashMap<i32, Vec<i32>>,
    /// Map-level `SubWorld.m_MissionArray.m_szMissionString[100][200]` (`LuaGetMissionString`, `0x0811d5a0`).
    pub world_mission_strings: HashMap<i32, HashMap<i32, String>>,
    /// `(world_id, revive_id) -> (mps_x, mps_y)` from `RevivePos.ini` (`GetRevivalPosFromId`).
    pub revive_positions: HashMap<(i32, i32), (i32, i32)>,
}

impl Default for LuaWorldSnapshot {
    fn default() -> Self {
        Self {
            player_count: 1,
            server_name: "JXOnline".to_string(),
            self_player_id: 0,
            missions: HashMap::new(),
            world_mission_values: HashMap::new(),
            world_mission_strings: HashMap::new(),
            revive_positions: HashMap::new(),
        }
    }
}

thread_local! {
    static LUA_WORLD_SNAPSHOT: RefCell<LuaWorldSnapshot> = RefCell::new(LuaWorldSnapshot::default());
    static GIVE_ITEMS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

pub struct GiveItemsGuard(Vec<u32>);

impl Drop for GiveItemsGuard {
    fn drop(&mut self) {
        GIVE_ITEMS.with(|cell| {
            *cell.borrow_mut() = std::mem::take(&mut self.0);
        });
    }
}

pub fn push_give_items(uids: Vec<u32>) -> GiveItemsGuard {
    let prev = GIVE_ITEMS.with(|cell| std::mem::replace(&mut *cell.borrow_mut(), uids));
    GiveItemsGuard(prev)
}

pub struct LuaWorldSnapshotGuard(LuaWorldSnapshot);

impl Drop for LuaWorldSnapshotGuard {
    fn drop(&mut self) {
        LUA_WORLD_SNAPSHOT.with(|cell| {
            *cell.borrow_mut() = std::mem::take(&mut self.0);
        });
    }
}

pub fn push_world_snapshot(snap: LuaWorldSnapshot) -> LuaWorldSnapshotGuard {
    let prev = LUA_WORLD_SNAPSHOT.with(|cell| std::mem::replace(&mut *cell.borrow_mut(), snap));
    LuaWorldSnapshotGuard(prev)
}

#[derive(Clone, Debug, Default)]
struct IniFileData {
    sections: HashMap<String, HashMap<String, String>>,
}

#[derive(Clone, Debug, Default)]
struct TabFileData {
    rows: Vec<Vec<String>>,
}

pub(super) struct PlayerSlot {
    pub(super) view: ScriptPlayerView,
    pub(super) outcome: ScriptOutcome,
    pub(super) dirty: bool,
}

impl PlayerSlot {
    pub(super) fn new(view: ScriptPlayerView) -> Self {
        Self {
            view,
            outcome: ScriptOutcome::default(),
            dirty: false,
        }
    }
}

/// Output of a multi-player Lua script execution: the caller's outcome (which also carries
/// world-level `broadcasts`, `mission_ops`, `npc_ops`, `return_int`) plus every other online
/// player that was mutated or sent messages/dialogs via `PlayerIndex`.
#[derive(Clone, Debug)]
pub struct MultiScriptOutcome {
    pub caller: ScriptOutcome,
    pub others: HashMap<u32, (ScriptPlayerView, ScriptOutcome)>,
}

struct ScriptCtx<'a> {
    lib: &'static LuaLib,
    root: &'a DataRoot,
    tables: &'a PlayerTables,
    loaded_worlds: &'a HashMap<i32, (i32, i32)>,
    included: HashSet<String>,
    tab_files: HashMap<String, Rc<TabFileData>>,
    ini_files: HashMap<String, IniFileData>,
    caller_pid: u32,
    players: HashMap<u32, PlayerSlot>,
    world_broadcasts: Vec<BroadcastOp>,
    world_mission_ops: Vec<MissionOp>,
    world_npc_ops: Vec<NpcOp>,
    return_int: Option<i64>,
    /// Engine string stack used by `PushString` / `AppendString` / `ReplaceString` / `PopString`.
    str_stack: Vec<String>,
    rand_seed: u64,
    /// Items on the enchasing table; only set while a script of `script/item/compound` runs.
    bench: Option<enchase::Bench<'a>>,
}

impl<'a> ScriptCtx<'a> {
    /// Mirrors `GetPlayerIndex(lua_State*)` (`0x0811db20`): reads Lua global `PlayerIndex`.
    /// Returns `None` if `nil`, non-numeric, `<= 0`, or refers to an offline / unknown player.
    pub(super) unsafe fn current_player_id(&self, l: *mut c_void) -> Option<u32> {
        let top = (self.lib.gettop)(l);
        (self.lib.getglobal)(l, c"PlayerIndex".as_ptr());
        let ty = (self.lib.lua_type)(l, -1);
        let mut ok: c_int = 0;
        let val = if ty == LUA_TNUMBER {
            (self.lib.tonumberx)(l, -1, &mut ok)
        } else {
            0.0
        };
        (self.lib.settop)(l, top);
        if ok == 0 || !val.is_finite() {
            return None;
        }
        let trunc = val.trunc() as i64;
        if trunc <= 0 || trunc > u32::MAX as i64 {
            return None;
        }
        let pid = trunc as u32;
        self.players.contains_key(&pid).then_some(pid)
    }

    pub(super) unsafe fn cur_player(&self, l: *mut c_void) -> Option<&ScriptPlayerView> {
        let pid = self.current_player_id(l)?;
        self.players.get(&pid).map(|s| &s.view)
    }

    pub(super) unsafe fn cur_slot_mut(&mut self, l: *mut c_void) -> Option<&mut PlayerSlot> {
        let pid = self.current_player_id(l)?;
        let slot = self.players.get_mut(&pid)?;
        slot.dirty = true;
        Some(slot)
    }

    pub(super) fn caller_view(&self) -> &ScriptPlayerView {
        &self.players.get(&self.caller_pid).expect("caller slot").view
    }

    pub(super) fn caller_slot_mut(&mut self) -> &mut PlayerSlot {
        self.players.get_mut(&self.caller_pid).expect("caller slot")
    }

    pub(super) unsafe fn cur_world(&self, l: *mut c_void) -> i32 {
        self.cur_player(l).unwrap_or_else(|| self.caller_view()).world
    }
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
        pub(in crate::lua_vm) unsafe extern "C" fn $name(l: *mut c_void) -> c_int {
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


mod enchase;
pub use enchase::{describe_item, preview_enchase, run_enchase, EnchaseEnv, EnchaseType, MAX_EXTRA, RESULT_UNKNOWN};

mod api;
use api::*;
pub use api::dialog::strip_describe_tags;

fn register_jx_api(st: &LuaState) {
    let funcs: &[(&str, unsafe extern "C" fn(*mut c_void) -> c_int)] = &[
        ("Include", cb_include),
        ("Say", cb_say),
        ("Describe", cb_describe),
        ("Talk", cb_talk),
        ("Msg2Player", cb_msg2player),
        ("ShowLadder", cb_show_ladder),
        ("GetFaction", cb_get_faction),
        ("SetFaction", cb_set_faction),
        ("GetSeries", cb_get_series),
        ("GetLevel", cb_get_level),
        ("GetSex", cb_get_sex),
        ("GetCamp", cb_get_camp),
        ("GetCurCamp", cb_get_cur_camp),
        ("SetCamp", cb_set_camp),
        ("SetCurCamp", cb_set_cur_camp),
        ("GetRank", cb_get_rank),
        ("SetRank", cb_set_rank),
        ("GetTask", cb_get_task),
        ("SetTask", cb_set_task),
        ("SyncTaskValue", cb_noop_zero),
        ("GetTaskTemp", cb_get_task_temp),
        ("SetTaskTemp", cb_set_task_temp),
        ("GetCash", cb_get_cash),
        ("Pay", cb_pay),
        ("Earn", cb_earn),
        ("AddMagic", cb_add_magic),
        ("DelMagic", cb_del_magic),
        ("HaveMagic", cb_have_magic),
        ("GetMagicPoint", cb_get_magic_point),
        ("AddMagicPoint", cb_add_magic_point),
        ("RollbackSkill", cb_rollback_skill),
        ("ClearMagicPoint", cb_clear_magic_point),
        ("KickOutSelf", cb_kick_out_self),
        ("UpdateSkill", cb_update_skill),
        ("GetStrg", cb_get_strg),
        ("GetDex", cb_get_dex),
        ("GetVit", cb_get_vit),
        ("GetEng", cb_get_eng),
        ("GetProp", cb_get_prop),
        ("AddStrg", cb_add_strg),
        ("AddDex", cb_add_dex),
        ("AddVit", cb_add_vit),
        ("AddEng", cb_add_eng),
        ("DisabledUseTownP", cb_disabled_use_town_p),
        ("IsDisabledUseTownP", cb_is_disabled_use_town_p),
        ("DisabledTeam", cb_disabled_team),
        ("IsDisabledTeam", cb_is_disabled_team),
        ("DisabledUseHeart", cb_noop_zero),
        ("DisabledStall", cb_noop_zero),
        ("SetPunish", cb_set_punish),
        ("SetLogoutRV", cb_set_logout_rv),
        ("SetPKFlag", cb_noop_zero),
        ("ForbidChangePK", cb_forbid_change_pk),
        ("SetCreateTeam", cb_set_create_team),
        ("AskClientForNumber", cb_ask_client_for_number),
        ("GetPlayerRev", cb_get_player_rev),
        ("AddLeadExp", cb_add_lead_exp),
        ("GetItemCountEx", cb_get_item_count_ex),
        ("DelItemEx", cb_del_item_ex),
        ("CalcItemCount", cb_calc_item_count),
        ("ConsumeItem", cb_consume_item),
        ("Msg2Faction", cb_msg2faction),
        ("Msg2SubWorld", cb_msg2subworld),
        ("AddGlobalNews", cb_add_global_news),
        ("AddGlobalCountNews", cb_add_global_count_news),
        ("NewWorld", cb_new_world),
        ("IsWorldLoaded", cb_is_world_loaded),
        ("GetWorldPos", cb_get_world_pos),
        ("SetPos", cb_set_pos),
        ("SetRevPos", cb_set_rev_pos),
        ("SetTempRevPos", cb_set_temp_rev_pos),
        ("GetFightState", cb_get_fight_state),
        ("SetFightState", cb_set_fight_state),
        ("SetProtectTime", cb_set_protect_time),
        ("AddStation", cb_add_station),
        ("AddTermini", cb_add_termini),
        ("GetStation", cb_get_station),
        ("GetStationCount", cb_get_station_count),
        ("GetWayPoint", cb_get_waypoint),
        ("GetStationName", cb_get_station_name),
        ("GetWayPointName", cb_get_waypoint_name),
        ("GetPrice2Station", cb_get_price_station),
        ("GetPrice2WayPoint", cb_get_price_waypoint),
        ("GetStationPos", cb_get_station_pos),
        ("GetWayPointPos", cb_get_waypoint_pos),
        ("GetWharfName", cb_get_wharf_name),
        ("GetWharfCount", cb_get_wharf_count),
        ("GetWharfPrice", cb_get_wharf_price),
        ("GetWharf", cb_get_wharf),
        ("GetWharfPos", cb_get_wharf_pos),
        ("GetTerminiFState", cb_get_termini_fstate),
        ("ReturnFromPortal", cb_return_from_portal),
        ("UseTownPortal", cb_use_town_portal),
        ("SetTireTime", cb_set_tire_time),
        ("AddEventItem", cb_add_event_item),
        ("AddItem", cb_add_item),
        ("AddGoldItem", cb_add_gold_item),
        ("DelItem", cb_del_item),
        ("HaveItem", cb_have_item),
        ("GetItemCount", cb_get_item_count),
        ("Sale", cb_sale),
        ("OpenBox", cb_open_box),
        ("FoundryItem", cb_foundry_item),
        ("OpenDaTau", cb_open_datau),
        ("SetTimer", cb_set_timer),
        ("StopTimer", cb_stop_timer),
        ("GetRestTime", cb_get_rest_time),
        ("GetTimerId", cb_get_timer_id),
        ("RestoreLife", cb_restore_life),
        ("KillPlayer", cb_kill_player),
        ("RestoreMana", cb_restore_mana),
        ("RestoreStamina", cb_restore_stamina),
        ("AddProp", cb_add_prop),
        ("PutMessage", cb_put_message),
        ("GetPos", cb_get_pos),
        ("GetPlayerCount", cb_get_player_count),
        ("GetServerName", cb_get_server_name),
        ("SetDeathScript", cb_set_death_script),
        ("AddNpc", cb_add_npc),
        ("DelNpc", cb_del_npc),
        ("RevivalAllNpc", cb_revival_all_npc),
        ("HideNpc", cb_hide_npc),
        ("NpcIdx2PIdx", cb_npc_idx2pidx),
        ("SetNpcCurCamp", cb_set_npc_cur_camp),
        ("SetNpcScript", cb_set_npc_script),
        ("OpenMission", cb_open_mission),
        ("CloseMission", cb_close_mission),
        ("RunMission", cb_run_mission),
        ("StartMissionTimer", cb_start_mission_timer),
        ("StopMissionTimer", cb_stop_mission_timer),
        ("GetMissionV", cb_get_mission_v),
        ("SetMissionV", cb_set_mission_v),
        ("GetMissionS", cb_get_mission_s),
        ("SetMissionS", cb_set_mission_s),
        ("GetMSRestTime", cb_get_ms_rest_time),
        ("AddMSPlayer", cb_add_ms_player),
        ("DelMSPlayer", cb_del_ms_player),
        ("GetMSPlayerCount", cb_get_ms_player_count),
        ("GetMSIdxGroup", cb_get_ms_idx_group),
        ("GetPMParam", cb_get_pm_param),
        ("SetPMParam", cb_set_pm_param),
        ("GetNextPlayer", cb_get_next_player),
        ("PIdx2MSDIdx", cb_pidx2msdidx),
        ("MSDIdx2PIdx", cb_msdidx2pidx),
        ("Msg2MSAll", cb_msg2ms_all),
        ("Msg2MSGroup", cb_msg2ms_group),
        ("Msg2MSPlayer", cb_msg2ms_player),
        ("SetPropState", cb_noop_zero),
        ("IncludeLib", cb_noop_zero),
        ("IL", cb_noop_zero),
        ("IncludeForRegionVer", cb_noop_zero),
        ("ST_GetTransLifeCount", cb_noop_zero),
        ("Ladder_NewLadder", cb_noop_zero),
        ("GetMasterTaskState", cb_noop_zero),
        ("IsArenaBegin", cb_noop_zero),
        ("BT_LeaveBattle", cb_noop_zero),
        ("BT_SetType2Task", cb_noop_zero),
        ("BT_GetGameData", cb_noop_zero),
        ("AddNote", cb_add_note),
        ("GetLastFactionNumber", cb_get_last_faction_number),
        ("SetLastFactionNumber", cb_set_last_faction_number),
        ("AddOwnExp", cb_add_own_exp),
        ("AddRepute", cb_add_repute),
        ("GetRepute", cb_get_repute),
        ("LeaveTeam", cb_leave_team),
        ("GetTeamSize", cb_get_team_size),
        ("IsCaptain", cb_is_captain),
        ("GetTeam", cb_get_team),
        ("GetTeamMember", cb_get_team_member),
        ("GetLeadLevel", cb_get_lead_level),
        ("GetName", cb_get_name),
        ("SubWorldIdx2ID", cb_subworld_idx2id),
        ("SubWorldID2Idx", cb_subworld_id2idx),
        ("dofile", cb_dofile),
        ("ST_SyncMiniMapObj", cb_st_sync_minimap_obj),
        ("TabFile_Load", cb_tabfile_load),
        ("IniFile_Load", cb_inifile_load),
        ("IniFile_GetData", cb_inifile_get_data),
        ("IniFile_SetData", cb_inifile_set_data),
        ("IniFile_Save", cb_inifile_save),
        ("IniFile_UnLoad", cb_inifile_unload),
        ("TabFile_GetCell", cb_tabfile_get_cell),
        ("TabFile_Search", cb_tabfile_search),
        ("TabFile_GetRowCount", cb_tabfile_get_row_count),
        ("GetExp", cb_get_exp),
        ("GetExpPercent", cb_get_exp_percent),
        ("GetPK", cb_get_pk),
        ("SetPK", cb_set_pk),
        ("GetLucky", cb_get_lucky),
        ("HaveCommonItem", cb_have_common_item),
        ("AddVerItem", cb_add_ver_item),
        ("SetCurDurability", cb_set_cur_durability),
        ("AddSkillState", cb_add_skill_state),
        ("AddPlayerEvent", cb_add_player_event),
        ("BT_GetData", cb_bt_get_data),
        ("GiveItemUI", cb_give_item_ui),
        ("GetGiveItemUnit", cb_get_give_item_unit),
        ("GetItemProp", cb_get_item_prop),
        ("GetItemMagicAttrib", cb_get_item_magic_attrib),
        ("RemoveItemByIndex", cb_remove_item_by_index),
        ("Prise", cb_prise),
        ("GetByte", cb_get_byte),
        ("SetByte", cb_set_byte),
        ("SetRandSeed", cb_set_rand_seed),
        ("C_Random", cb_c_random),
        ("GetTiredDegree", cb_noop_zero),
        ("GetAccount", cb_get_account),
        ("WriteLog", cb_write_log),
        ("CalcFreeItemCellCount", cb_calc_free_item_cell_count),
        ("GetGameTime", cb_get_game_time),
        ("PARTNER_GetCurPartner", cb_partner_get_cur_partner),
        ("PARTNER_GetSettingIdx", cb_partner_get_setting_idx),
        ("PARTNER_GetName", cb_partner_get_name),
        ("GetLastDiagNpc", cb_get_last_diag_npc),
        ("GetLastDlgNpc", cb_get_last_diag_npc),
        ("GetNpcSettingIdx", cb_get_npc_setting_idx),
        ("GetNpcName", cb_get_npc_name),
        ("PushString", cb_push_string),
        ("AppendString", cb_append_string),
        ("ReplaceString", cb_replace_string),
        ("PopString", cb_pop_string),
    ];
    for &(name, f) in funcs {
        st.register_fn(name, f);
    }
}

#[allow(dead_code)]
pub fn run_script(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    player: &mut ScriptPlayerView,
) -> Result<ScriptOutcome, String> {
    run_script_with_arg(root, tables, loaded_worlds, script_vpath, func_name, 0, player)
}

thread_local! {
    /// Original GameServer keeps one Lua state per script file (`g_GetScript`).
    /// Dialog callbacks such as `#g_DailogBack(n)` read tables filled by `main`.
    static SCRIPT_VMS: RefCell<HashMap<String, LuaState>> = RefCell::new(HashMap::new());
    /// `TabFile_Load` tables live in the engine, so later callbacks can still read them.
    static TAB_FILES: RefCell<HashMap<String, Rc<TabFileData>>> = RefCell::new(HashMap::new());
    static INI_FILES: RefCell<HashMap<String, IniFileData>> = RefCell::new(HashMap::new());
}

fn script_cache_key(script_vpath: &str) -> String {
    script_vpath.trim().replace('/', "\\").to_ascii_lowercase()
}

/// Checks whether `script_vpath` or any transitively `Include(...)`d script references
/// `PlayerIndex` (or contains a dynamic `Include(expr)` whose target cannot be resolved statically).
/// Used by `run_role_script_arg_at` to avoid snapshotting all online players for scripts that
/// never switch `PlayerIndex`.
pub fn script_may_switch_player_index(root: &DataRoot, script_vpath: &str) -> bool {
    let mut visited = HashSet::new();
    let mut stack = vec![script_vpath.to_string()];
    while let Some(vpath) = stack.pop() {
        let key = script_cache_key(&vpath);
        if !visited.insert(key) {
            continue;
        }
        let Ok(code) = root.read_text(&vpath) else {
            continue;
        };
        if code.contains("PlayerIndex") {
            return true;
        }
        for line in code.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("--") {
                continue;
            }
            // Strip trailing single-line comments when scanning for `Include(...)`.
            let active = trimmed.split("--").next().unwrap_or("");
            let mut rest = active;
            while let Some(pos) = rest.find("Include") {
                let before_ok = pos == 0
                    || !rest.as_bytes()[pos - 1].is_ascii_alphanumeric()
                        && rest.as_bytes()[pos - 1] != b'_';
                let after = &rest[pos + "Include".len()..];
                let after_ws = after.trim_start();
                if before_ok && after_ws.starts_with('(') {
                    let arg = after_ws[1..].trim_start();
                    if let Some(quote) = arg.bytes().next().filter(|&b| b == b'"' || b == b'\'') {
                        let qchar = quote as char;
                        if let Some(end_q) = arg[1..].find(qchar) {
                            let raw = &arg[1..1 + end_q];
                            let norm = raw.replace("\\\\", "\\");
                            if !norm.is_empty() {
                                stack.push(norm);
                            }
                        } else {
                            return true;
                        }
                    } else {
                        // Dynamic `Include(var)`: cannot prove it does not use `PlayerIndex`.
                        return true;
                    }
                }
                rest = after;
            }
        }
    }
    false
}

pub fn run_script_with_arg(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    arg_idx: i64,
    player: &mut ScriptPlayerView,
) -> Result<ScriptOutcome, String> {
    let snap_pid = LUA_WORLD_SNAPSHOT.with(|s| s.borrow().self_player_id);
    let caller_pid = if snap_pid > 0 { snap_pid } else { 1 };
    let res = run_script_multi(
        root,
        tables,
        loaded_worlds,
        script_vpath,
        func_name,
        arg_idx,
        caller_pid,
        player,
        HashMap::new(),
    )?;
    Ok(res.caller)
}

#[allow(clippy::too_many_arguments)]
pub fn run_script_multi(
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    func_name: &str,
    arg_idx: i64,
    caller_pid: u32,
    caller: &mut ScriptPlayerView,
    other_players: HashMap<u32, ScriptPlayerView>,
) -> Result<MultiScriptOutcome, String> {
    let code = root
        .read_text(script_vpath)
        .map_err(|e| format!("read {script_vpath}: {e}"))?;
    let key = script_cache_key(script_vpath);
    SCRIPT_VMS.with(|vms| {
        let mut map = vms.borrow_mut();
        let existed = map.contains_key(&key);
        if !existed {
            let st = LuaState::new()?;
            register_jx_api(&st);
            map.insert(key.clone(), st);
        }
        let st = map.get(&key).expect("script vm");
        // Keep Lua globals from `main` when the player picks a dialog option.
        let reload_script = !existed || func_name.trim() == "main" || func_name.trim().is_empty();
        run_loaded_script_multi(
            st,
            root,
            tables,
            loaded_worlds,
            script_vpath,
            &code,
            func_name,
            arg_idx,
            caller_pid,
            caller,
            other_players,
            reload_script,
        )
    })
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn run_loaded_script(
    st: &LuaState,
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    code: &str,
    func_name: &str,
    arg_idx: i64,
    player: &mut ScriptPlayerView,
    reload_script: bool,
) -> Result<ScriptOutcome, String> {
    let snap_pid = LUA_WORLD_SNAPSHOT.with(|s| s.borrow().self_player_id);
    let caller_pid = if snap_pid > 0 { snap_pid } else { 1 };
    run_loaded_script_multi(
        st,
        root,
        tables,
        loaded_worlds,
        script_vpath,
        code,
        func_name,
        arg_idx,
        caller_pid,
        player,
        HashMap::new(),
        reload_script,
    )
    .map(|m| m.caller)
}

#[allow(clippy::too_many_arguments)]
fn run_loaded_script_multi(
    st: &LuaState,
    root: &DataRoot,
    tables: &PlayerTables,
    loaded_worlds: &HashMap<i32, (i32, i32)>,
    script_vpath: &str,
    code: &str,
    func_name: &str,
    arg_idx: i64,
    caller_pid: u32,
    caller: &mut ScriptPlayerView,
    other_players: HashMap<u32, ScriptPlayerView>,
    reload_script: bool,
) -> Result<MultiScriptOutcome, String> {
    let caller_pid = if caller_pid > 0 { caller_pid } else { 1 };
    let player_world = caller.world;
    let subworld_id = if loaded_worlds.contains_key(&player_world) {
        player_world
    } else {
        0
    };
    let mut players = HashMap::with_capacity(other_players.len() + 1);
    for (pid, view) in other_players {
        if pid > 0 && pid != caller_pid {
            players.insert(pid, PlayerSlot::new(view));
        }
    }
    players.insert(caller_pid, PlayerSlot::new(caller.clone()));

    let mut ctx = ScriptCtx {
        lib: st.lib,
        root,
        tables,
        loaded_worlds,
        included: HashSet::new(),
        tab_files: TAB_FILES.with(|t| t.borrow().clone()),
        ini_files: INI_FILES.with(|t| t.borrow().clone()),
        caller_pid,
        players,
        world_broadcasts: Vec::new(),
        world_mission_ops: Vec::new(),
        world_npc_ops: Vec::new(),
        return_int: None,
        str_stack: Vec::new(),
        rand_seed: 1,
        bench: None,
    };
    ctx.included
        .insert(script_vpath.trim().replace('/', "\\").to_ascii_lowercase());

    unsafe {
        (st.lib.pushlightuserdata)(st.ptr, (&mut ctx as *mut ScriptCtx<'_>).cast());
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
        (st.lib.pushnumber)(st.ptr, subworld_id as f64);
        (st.lib.setglobal)(st.ptr, c"SubWorld".as_ptr());
        // Mirrors `SetPlayerIndex(L, caller_pid)` (`0x08115910`): matches `GetTeamMember(n)`.
        (st.lib.pushinteger)(st.ptr, caller_pid as i64);
        (st.lib.setglobal)(st.ptr, c"PlayerIndex".as_ptr());
        // SHXT has no chuyển sinh/trùng sinh; `task_addplayerexp.lua` strips the
        // post-SHXT `metempsychosis/task_head.lua` include that defined this cap.
        (st.lib.pushinteger)(st.ptr, 0);
        (st.lib.setglobal)(st.ptr, c"NTRANSLIFE_MAX".as_ptr());
    }

    let exec_res = if reload_script {
        st.exec_chunk(script_vpath, code)
    } else {
        Ok(())
    };
    let call_res = if exec_res.is_ok() {
        let trimmed = func_name.trim();
        if let Some(expr) = trimmed.strip_prefix('#') {
            st.exec_chunk("dialog_cb", expr)
        } else if trimmed.contains('(') && trimmed.ends_with(')') {
            st.exec_chunk("dialog_cb", trimmed)
        } else {
            let cfn = CString::new(trimmed).map_err(|_| "invalid function name".to_string())?;
            unsafe {
                let ty = (st.lib.getglobal)(st.ptr, cfn.as_ptr());
                if ty == LUA_TFUNCTION {
                    (st.lib.pushinteger)(st.ptr, arg_idx);
                    reset_lua_budget();
                    if (st.lib.pcallk)(st.ptr, 1, 1, 0, 0, ptr::null()) != 0 {
                        Err(pop_err(st.lib, st.ptr))
                    } else {
                        if (st.lib.lua_type)(st.ptr, -1) == LUA_TNUMBER {
                            let mut ok: c_int = 0;
                            let v = (st.lib.tointegerx)(st.ptr, -1, &mut ok);
                            if ok != 0 {
                                ctx.return_int = Some(v);
                            }
                        }
                        (st.lib.settop)(st.ptr, -2);
                        Ok(())
                    }
                } else {
                    (st.lib.settop)(st.ptr, -2);
                    Ok(())
                }
            }
        }
    } else {
        Ok(())
    };

    unsafe {
        (st.lib.pushnil)(st.ptr);
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
    }

    TAB_FILES.with(|t| *t.borrow_mut() = ctx.tab_files.clone());
    INI_FILES.with(|t| *t.borrow_mut() = ctx.ini_files.clone());
    // Atomicity: on script error, neither caller nor any teammate is modified.
    exec_res?;
    call_res?;

    let mut caller_slot = ctx.players.remove(&caller_pid).expect("caller slot");
    *caller = caller_slot.view;
    caller_slot.outcome.return_int = ctx.return_int;
    caller_slot.outcome.broadcasts = ctx.world_broadcasts;
    caller_slot.outcome.mission_ops = ctx.world_mission_ops;
    caller_slot.outcome.npc_ops = ctx.world_npc_ops;

    let mut others = HashMap::new();
    for (pid, slot) in ctx.players {
        if slot.dirty {
            others.insert(pid, (slot.view, slot.outcome));
        }
    }

    Ok(MultiScriptOutcome {
        caller: caller_slot.outcome,
        others,
    })
}



#[cfg(test)]
mod tests;
