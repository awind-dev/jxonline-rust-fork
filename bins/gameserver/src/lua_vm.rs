//! Embedded Lua 5.4 runtime (loaded at runtime from `liblua5.4.so.0` via `libloading`)
//! for executing `data/server/script/` NPC level formulas and NPC dialog/faction scripts.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_int, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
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
FoundryItem = function() return 0 end
GetExpPercent = function()
    local exp = GetExp() or 0
    local nxt = 1
    return math.floor(exp * 100 / nxt)
end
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
KillPlayer = function() end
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

#[derive(Clone, Debug)]
pub struct NpcLevelDataParams {
    pub life_replenish: String,
    pub fire_resist: String,
    pub cold_resist: String,
    pub light_resist: String,
    pub poison_resist: String,
    pub physics_resist: String,
}

impl Default for NpcLevelDataParams {
    fn default() -> Self {
        Self {
            life_replenish: "0|0".into(),
            fire_resist: "0|0".into(),
            cold_resist: "0|0".into(),
            light_resist: "0|0".into(),
            poison_resist: "0|0".into(),
            physics_resist: "0|0".into(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NpcComputedStats {
    pub hp_max: i32,
    pub exp: i32,
    pub ar: i32,
    pub def: i32,
    pub min_dmg: i32,
    pub max_dmg: i32,
    pub life_replenish: i32,
    pub phys_res: i32,
    pub fire_res: i32,
    pub cold_res: i32,
    pub light_res: i32,
    pub poison_res: i32,
}

/// Evaluates `NpcS.txt` level formulas via `\script\NpcLevelScript\*.lua` (cached per script file).
pub struct NpcLevelScriptEvaluator<'a> {
    root: &'a DataRoot,
    /// `(lua_state, key_data_takes_series, level_data_takes_series)`.
    states: HashMap<String, Option<(LuaState, bool, bool)>>,
}

fn detect_get_npc_key_data_takes_series(code: &str) -> bool {
    if let Some(pos) = code.find("GetNpcKeyData") {
        let rest = &code[pos + "GetNpcKeyData".len()..];
        if let Some(open) = rest.find('(') {
            if let Some(close) = rest[open + 1..].find(')') {
                let params = &rest[open + 1..open + 1 + close];
                return params.matches(',').count() >= 5;
            }
        }
    }
    false
}

fn detect_get_npc_level_data_takes_series(code: &str) -> bool {
    if let Some(pos) = code.find("GetNpcLevelData") {
        let rest = &code[pos + "GetNpcLevelData".len()..];
        if let Some(open) = rest.find('(') {
            if let Some(close) = rest[open + 1..].find(')') {
                let params = &rest[open + 1..open + 1 + close];
                return params.matches(',').count() >= 3;
            }
        }
    }
    false
}

fn extract_include_paths(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in code.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("--") {
            continue;
        }
        if let Some(pos) = trimmed.find("Include(") {
            let rest = &trimmed[pos + "Include(".len()..];
            if let Some(q1) = rest.find(['"', '\'']) {
                let quote = rest.as_bytes()[q1] as char;
                if let Some(q2) = rest[q1 + 1..].find(quote) {
                    let raw = &rest[q1 + 1..q1 + 1 + q2];
                    let norm = raw.replace("\\\\", "\\");
                    if !norm.is_empty() {
                        out.push(norm);
                    }
                }
            }
        }
    }
    out
}

impl<'a> NpcLevelScriptEvaluator<'a> {
    pub fn new(root: &'a DataRoot) -> Self {
        Self {
            root,
            states: HashMap::new(),
        }
    }

    pub fn eval(&mut self, script_vpath: &str, level: i32, p: &NpcFormulaParams) -> NpcComputedStats {
        self.eval_with_series(script_vpath, 0, level, p)
    }

    pub fn eval_with_series(
        &mut self,
        script_vpath: &str,
        series: i32,
        level: i32,
        p: &NpcFormulaParams,
    ) -> NpcComputedStats {
        self.eval_with_series_and_level_data(
            script_vpath,
            series,
            level,
            p,
            &NpcLevelDataParams::default(),
        )
    }

    pub fn eval_with_series_and_level_data(
        &mut self,
        script_vpath: &str,
        series: i32,
        level: i32,
        p: &NpcFormulaParams,
        ld: &NpcLevelDataParams,
    ) -> NpcComputedStats {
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
            let base = if let Some((st, key_takes_series, _)) = state {
                call_get_npc_key_data(st, *key_takes_series, series, lv, style, p1, p2, p3).unwrap_or_else(|| {
                    let l = lv as f64;
                    p1 * l * l + p2 * l + p3
                })
            } else {
                let l = lv as f64;
                p1 * l * l + p2 * l + p3
            };
            ((param * base) / 100.0).floor() as i32
        };

        // Mirrors `KNpcTemplate::GetNpcLevelDataFromScript` (`jx_linux_y` `0x080b8ec0`):
        // rounds the returned Lua number to int.
        let eval_level_data = |style: &str, param_str: &str| -> i32 {
            let s = if param_str.trim().is_empty() { "0|0" } else { param_str.trim() };
            if let Some((st, _, level_takes_series)) = state {
                call_get_npc_level_data(st, *level_takes_series, series, lv, style, s)
                    .map(|v| v.round() as i32)
                    .unwrap_or(0)
            } else {
                0
            }
        };

        let hp_max = eval_field("Life", p.life_param, p.life_p1, p.life_p2, p.life_p3).max(1);
        let exp = eval_field("Exp", p.exp_param, p.exp_p1, p.exp_p2, p.exp_p3).max(0);
        let ar = eval_field("AttackRating", p.ar_param, p.ar_p1, p.ar_p2, p.ar_p3).max(1);
        let def = eval_field("Defense", p.def_param, p.def_p1, p.def_p2, p.def_p3).max(0);
        let min_dmg = eval_field("MinDamage", p.min_dmg_param, p.min_dmg_p1, p.min_dmg_p2, p.min_dmg_p3).max(0);
        let max_dmg = eval_field("MaxDamage", p.max_dmg_param, p.max_dmg_p1, p.max_dmg_p2, p.max_dmg_p3).max(min_dmg);
        let life_replenish = eval_level_data("LifeReplenish", &ld.life_replenish);
        let fire_res = eval_level_data("FireResist", &ld.fire_resist);
        let cold_res = eval_level_data("ColdResist", &ld.cold_resist);
        let light_res = eval_level_data("LightResist", &ld.light_resist);
        let poison_res = eval_level_data("PoisonResist", &ld.poison_resist);
        let phys_res = eval_level_data("PhysicsResist", &ld.physics_resist);
        NpcComputedStats {
            hp_max,
            exp,
            ar,
            def,
            min_dmg,
            max_dmg,
            life_replenish,
            phys_res,
            fire_res,
            cold_res,
            light_res,
            poison_res,
        }
    }

    fn load_level_script(&self, vpath: &str) -> Option<(LuaState, bool, bool)> {
        let code = self.root.read_text(vpath).ok()?;
        let st = LuaState::new().ok()?;
        let _ = st.exec_chunk("include_noop", "function Include() end");
        let mut visited = HashSet::new();
        visited.insert(vpath.trim().replace('/', "\\").to_ascii_lowercase());
        let mut stack = extract_include_paths(&code);
        let mut key_takes_series = detect_get_npc_key_data_takes_series(&code);
        let mut level_takes_series = detect_get_npc_level_data_takes_series(&code);
        while let Some(inc) = stack.pop() {
            let k = inc.trim().replace('/', "\\").to_ascii_lowercase();
            if !visited.insert(k) {
                continue;
            }
            if let Ok(inc_code) = self.root.read_text(&inc) {
                if !key_takes_series {
                    key_takes_series = detect_get_npc_key_data_takes_series(&inc_code);
                }
                if !level_takes_series {
                    level_takes_series = detect_get_npc_level_data_takes_series(&inc_code);
                }
                for nested in extract_include_paths(&inc_code) {
                    stack.push(nested);
                }
                let _ = st.exec_chunk(&inc, &inc_code);
            }
        }
        if let Err(err) = st.exec_chunk(vpath, &code) {
            eprintln!("npc level script {vpath}: {err}");
            return None;
        }
        Some((st, key_takes_series, level_takes_series))
    }
}

fn call_get_npc_level_data(
    st: &LuaState,
    takes_series: bool,
    series: i32,
    level: i32,
    style: &str,
    param_str: &str,
) -> Option<f64> {
    let cname = CString::new("GetNpcLevelData").unwrap();
    let cstyle = CString::new(style).unwrap();
    let cparam = CString::new(param_str).unwrap();
    unsafe {
        let ty = (st.lib.getglobal)(st.ptr, cname.as_ptr());
        if ty != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return None;
        }
        let nargs = if takes_series {
            (st.lib.pushinteger)(st.ptr, series as i64);
            4
        } else {
            3
        };
        (st.lib.pushinteger)(st.ptr, level as i64);
        (st.lib.pushlstring)(st.ptr, cstyle.as_ptr(), style.len());
        (st.lib.pushlstring)(st.ptr, cparam.as_ptr(), param_str.len());
        reset_lua_budget();
        let rc = (st.lib.pcallk)(st.ptr, nargs, 1, 0, 0, ptr::null());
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

fn call_get_npc_key_data(
    st: &LuaState,
    takes_series: bool,
    series: i32,
    level: i32,
    style: &str,
    p1: f64,
    p2: f64,
    p3: f64,
) -> Option<f64> {
    let cname = CString::new("GetNpcKeyData").unwrap();
    let cstyle = CString::new(style).unwrap();
    unsafe {
        let ty = (st.lib.getglobal)(st.ptr, cname.as_ptr());
        if ty != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return None;
        }
        let nargs = if takes_series {
            (st.lib.pushinteger)(st.ptr, series as i64);
            6
        } else {
            5
        };
        (st.lib.pushinteger)(st.ptr, level as i64);
        (st.lib.pushlstring)(st.ptr, cstyle.as_ptr(), style.len());
        (st.lib.pushnumber)(st.ptr, p1);
        (st.lib.pushnumber)(st.ptr, p2);
        (st.lib.pushnumber)(st.ptr, p3);
        reset_lua_budget();
        let rc = (st.lib.pcallk)(st.ptr, nargs, 1, 0, 0, ptr::null());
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

/// Evaluates a skill's `LvlSetScript` (`GetSkillLevelData(setting, data, level)`) from `DataRoot`,
/// returning a map of `setting_name -> (v1, v2, v3)` for the requested skill level.
pub fn eval_skill_script_attribs(
    root: &DataRoot,
    script_vpath: &str,
    settings: &[(String, String)],
    level: i32,
) -> HashMap<String, (i32, i32, i32)> {
    let mut out = HashMap::new();
    let lv = level.max(1);
    let trimmed = script_vpath.trim();
    if trimmed.is_empty() || settings.is_empty() {
        return out;
    }
    let rel = trimmed.trim_start_matches(['\\', '/']).replace('\\', "/");
    let Ok(code) = root.read_text(&rel).or_else(|_| root.read_text(trimmed)) else {
        return out;
    };
    let Ok(st) = LuaState::new() else {
        return out;
    };
    if st.exec_chunk(&rel, &code).is_err() {
        return out;
    }
    for (setting, data) in settings {
        let s_name = setting.trim();
        if s_name.is_empty() {
            continue;
        }
        if let Some(vals) = call_get_skill_level_data(&st, s_name, data.trim(), lv) {
            out.insert(s_name.to_ascii_lowercase(), vals);
        }
    }
    out
}

fn call_get_skill_level_data(
    st: &LuaState,
    setting: &str,
    data: &str,
    level: i32,
) -> Option<(i32, i32, i32)> {
    let cfn = CString::new("GetSkillLevelData").unwrap();
    unsafe {
        let ty = (st.lib.getglobal)(st.ptr, cfn.as_ptr());
        if ty != LUA_TFUNCTION {
            (st.lib.settop)(st.ptr, -2);
            return None;
        }
        push_str(st.lib, st.ptr, setting);
        push_str(st.lib, st.ptr, data);
        (st.lib.pushinteger)(st.ptr, level as i64);
        if (st.lib.pcallk)(st.ptr, 3, 1, 0, 0, ptr::null()) != 0 {
            let _ = pop_err(st.lib, st.ptr);
            return None;
        }
        let parsed = if (st.lib.lua_type)(st.ptr, -1) == LUA_TNUMBER {
            let mut ok: c_int = 0;
            let v = (st.lib.tointegerx)(st.ptr, -1, &mut ok);
            (ok != 0).then_some((v as i32, 0, 0))
        } else {
            read_str(st.lib, st.ptr, -1).and_then(|s| parse_skill_level_triple(&s))
        };
        (st.lib.settop)(st.ptr, -2);
        parsed
    }
}

fn parse_skill_level_triple(raw: &str) -> Option<(i32, i32, i32)> {
    let clean = raw.trim().trim_matches('"');
    if clean.is_empty() {
        return None;
    }
    let mut parts = clean.split(',');
    let v1 = parts.next()?.trim().parse::<i32>().ok()?;
    let v2 = parts
        .next()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0);
    let v3 = parts
        .next()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(v1);
    Some((v1, v2, v3))
}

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
}

#[derive(Clone, Debug)]
pub struct ScriptPlayerView {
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
    pub skills_changed: bool,
    pub notes_changed: bool,
    pub warped: Option<(i32, i32, i32)>,
    pub open_shop: Option<i32>,
    pub open_box: bool,
    pub open_datau: bool,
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
    /// True if `SetTimer` or `StopTimer` modified the player's `timer_task_id` / `timer_rest_frames`.
    pub timer_changed: bool,
    /// Deferred mission operations queued by Lua (`OpenMission`, `StartMissionTimer`, ...).
    pub mission_ops: Vec<MissionOp>,
    /// Deferred NPC operations queued by Lua (`AddNpc`, `DelNpc`, `RevivalAllNpc`, ...).
    pub npc_ops: Vec<NpcOp>,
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
}

/// Read-only mission snapshot supplied to Lua callbacks during script execution.
#[derive(Clone, Debug, Default)]
pub struct MissionSnapshot {
    pub mission_id: u32,
    pub values: Vec<i32>,
    pub strings: HashMap<i32, String>,
    /// `(1-based_msd_idx, player_id_fnv1a, group)`.
    pub members: Vec<(usize, u32, u8)>,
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
        }
    }
}

thread_local! {
    static LUA_WORLD_SNAPSHOT: RefCell<LuaWorldSnapshot> = RefCell::new(LuaWorldSnapshot::default());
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
struct TabFileData {
    rows: Vec<Vec<String>>,
}

struct ScriptCtx<'a> {
    lib: &'static LuaLib,
    root: &'a DataRoot,
    tables: &'a PlayerTables,
    loaded_worlds: &'a HashMap<i32, (i32, i32)>,
    included: HashSet<String>,
    tab_files: HashMap<String, TabFileData>,
    player: &'a mut ScriptPlayerView,
    outcome: ScriptOutcome,
    /// Engine string stack used by `PushString` / `AppendString` / `ReplaceString` / `PopString`.
    str_stack: Vec<String>,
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

/// Strips VLTK `Describe(...)` rich-text tags (`<#>`, `<link=image...>...<link>`, `<color=...>`, `<enter>`).
pub fn strip_describe_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(rel_end) = raw[i + 1..].find('>') {
                let tag = &raw[i + 1..i + 1 + rel_end];
                let low = tag.to_ascii_lowercase();
                if low == "enter" {
                    out.push('\n');
                } else if low == "#"
                    || low == "link"
                    || low.starts_with("link=")
                    || low == "color"
                    || low.starts_with("color=")
                    || low == "bclr"
                    || low.starts_with("bclr=")
                    || low.starts_with("pic=")
                {
                    // drop markup tag, keeping any inner label text outside the tag
                } else {
                    out.push_str(&raw[i..=i + 1 + rel_end]);
                }
                i += rel_end + 2;
                continue;
            }
        }
        if let Some(ch) = raw[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out.trim().to_string()
}

lua_cb!(cb_describe, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let Some(raw_text) = read_str(lib, l, 1) else {
        return 0;
    };
    let text = strip_describe_tags(&raw_text);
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

fn strip_jx_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut tag = String::new();
            let mut closed = false;
            for tc in chars.by_ref() {
                if tc == '>' {
                    closed = true;
                    break;
                }
                tag.push(tc);
                if tag.len() > 24 {
                    break;
                }
            }
            if !closed {
                out.push('<');
                out.push_str(&tag);
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

lua_cb!(cb_add_note, |ctx, lib, l| {
    if let Some(raw) = read_str(lib, l, 1) {
        let clean = strip_jx_tags(&raw);
        if !clean.is_empty() {
            ctx.player.stats.add_note(&clean);
            ctx.outcome.notes_changed = true;
        }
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

fn normalize_faction_id(raw: &str) -> &str {
    match raw.trim() {
        "少林派" | "shaolin" => "shaolin",
        "天王帮" | "tianwang" => "tianwang",
        "唐门" | "tangmen" => "tangmen",
        "五毒教" | "wudu" => "wudu",
        "峨嵋派" | "emei" => "emei",
        "翠烟门" | "cuiyan" => "cuiyan",
        "丐帮" | "gaibang" => "gaibang",
        "天忍教" | "tianren" => "tianren",
        "武当派" | "wudang" => "wudang",
        "昆仑派" | "kunlun" => "kunlun",
        other => other,
    }
}

lua_cb!(cb_get_faction, |ctx, lib, l| {
    let fac = normalize_faction_id(&ctx.player.stats.faction);
    push_str(lib, l, fac);
    1
});

lua_cb!(cb_set_faction, |ctx, lib, l| {
    let name = read_str(lib, l, 1).unwrap_or_default();
    ctx.player.stats.faction = normalize_faction_id(&name).to_string();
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

lua_cb!(cb_get_team_size, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.team.size());
    1
});

lua_cb!(cb_is_captain, |ctx, lib, l| {
    let v = ctx.player.team.id != 0 && ctx.player.team.is_leader;
    (lib.pushinteger)(l, i64::from(v));
    1
});

lua_cb!(cb_get_team, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.team.id as i64);
    1
});

lua_cb!(cb_get_team_member, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut());
    (lib.pushinteger)(l, ctx.player.team.member(n));
    1
});

// LeaveTeam(): leave now in the view (camp restored, R7); the caller applies it to the party.
lua_cb!(cb_leave_team, |ctx, _lib, _l| {
    if ctx.player.team.id != 0 {
        ctx.player.team = ScriptTeamView::default();
        ctx.player.stats.cur_camp = ctx.player.stats.camp;
        ctx.outcome.leave_team = true;
    }
    0
});

lua_cb!(cb_add_repute, |ctx, lib, l| {
    let amount = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.add_repute(amount);
    0
});

lua_cb!(cb_get_repute, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.repute() as i64);
    1
});

lua_cb!(cb_get_lead_level, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.lead_level as i64);
    1
});

lua_cb!(cb_get_sex, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.sex as i64);
    1
});

// `PARTNER_GetCurPartner()`: `(partnerIndex, partnerState)`.
// Index `< 1` or state `0` means no companion is summoned. This server has no
// partner runtime yet, so the original "no current partner" result is returned.
lua_cb!(cb_partner_get_cur_partner, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    (lib.pushinteger)(l, 0);
    2
});

lua_cb!(cb_partner_get_setting_idx, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_partner_get_name, |_ctx, lib, l| {
    push_str(lib, l, "");
    1
});

lua_cb!(cb_get_last_diag_npc, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_get_npc_setting_idx, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_get_npc_name, |_ctx, lib, l| {
    push_str(lib, l, "");
    1
});

lua_cb!(cb_push_string, |ctx, lib, l| {
    ctx.str_stack.push(read_str(lib, l, 1).unwrap_or_default());
    0
});

lua_cb!(cb_append_string, |ctx, lib, l| {
    let extra = read_str(lib, l, 1).unwrap_or_default();
    if let Some(top) = ctx.str_stack.last_mut() {
        top.push_str(&extra);
    } else {
        ctx.str_stack.push(extra);
    }
    0
});

lua_cb!(cb_replace_string, |ctx, lib, l| {
    let pattern = read_str(lib, l, 1).unwrap_or_default();
    let repl = read_str(lib, l, 2).unwrap_or_default();
    if pattern.is_empty() {
        return 0;
    }
    if let Some(top) = ctx.str_stack.last_mut() {
        *top = top.replace(&pattern, &repl);
    }
    0
});

lua_cb!(cb_pop_string, |ctx, lib, l| {
    let s = ctx.str_stack.pop().unwrap_or_default();
    push_str(lib, l, &s);
    1
});

lua_cb!(cb_get_camp, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.camp as i64);
    1
});

lua_cb!(cb_get_cur_camp, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.cur_camp as i64);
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

lua_cb!(cb_get_rank, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.rank as i64);
    1
});

lua_cb!(cb_set_rank, |ctx, lib, l| {
    ctx.player.stats.rank = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    0
});

lua_cb!(cb_get_magic_point, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.skill_points as i64);
    1
});

lua_cb!(cb_add_own_exp, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if amt > 0 {
        ctx.player.stats.add_exp(amt, ctx.tables);
    }
    0
});

lua_cb!(cb_msg2faction, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let idx = if top >= 2 { 2 } else { 1 };
    if let Some(msg) = read_str(lib, l, idx) {
        if !msg.trim().is_empty() {
            ctx.outcome.messages.push(msg);
        }
    }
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

lua_cb!(cb_rollback_skill, |ctx, lib, l| {
    // Mirrors `KSkillList::ClearSkillLevel(true)` (`KSkillList.cpp:574`):
    // reset non-physical skill levels to 0 while keeping every learned skill entry
    // so the player can re-allocate points without re-learning from the sect master.
    let refunded = ctx.player.stats.reset_skill_levels();
    ctx.outcome.skills_changed = true;
    (lib.pushinteger)(l, refunded as i64);
    1
});

lua_cb!(cb_clear_magic_point, |ctx, _lib, _l| {
    let mut refunded: i32 = 0;
    for s in &mut ctx.player.stats.skills {
        if !matches!(s.id, 1 | 2 | 53 | 210 | 400) {
            refunded = refunded.saturating_add(s.level.max(0));
            s.level = 0;
        }
    }
    ctx.player.stats.skill_points = ctx.player.stats.skill_points.saturating_add(refunded).max(0);
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_kick_out_self, |ctx, _lib, _l| {
    // Original JX1 `KickOutSelf()` forced a relog to re-sync skill/stat tables after Tẩy Tủy;
    // our server syncs skills live via `skills_changed`, so avoid dropping the connection.
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_update_skill, |ctx, _lib, _l| {
    ctx.outcome.skills_changed = true;
    0
});

fn read_stat_for_lua(stats: &CharacterStats, kind: StatKind, mode: i32) -> Option<i32> {
    let base = match kind {
        StatKind::Strength => stats.strength,
        StatKind::Dexterity => stats.dexterity,
        StatKind::Vitality => stats.vitality,
        StatKind::Energy => stats.energy,
    };
    match mode {
        0 => {
            let b = stats.compute_equip_bonuses();
            let bonus = match kind {
                StatKind::Strength => b.str_b,
                StatKind::Dexterity => b.dex_b,
                StatKind::Vitality => b.vit_b,
                StatKind::Energy => b.eng_b,
            };
            Some(base + bonus)
        }
        1 | 2 => Some(base),
        _ => None,
    }
}

lua_cb!(cb_get_strg, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = read_stat_for_lua(&ctx.player.stats, StatKind::Strength, mode) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_dex, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = read_stat_for_lua(&ctx.player.stats, StatKind::Dexterity, mode) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_vit, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = read_stat_for_lua(&ctx.player.stats, StatKind::Vitality, mode) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_eng, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = read_stat_for_lua(&ctx.player.stats, StatKind::Energy, mode) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_prop, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.attr_points as i64);
    1
});

lua_cb!(cb_add_strg, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.adjust_stat_delta(StatKind::Strength, delta, ctx.tables);
    0
});

lua_cb!(cb_add_dex, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.adjust_stat_delta(StatKind::Dexterity, delta, ctx.tables);
    0
});

lua_cb!(cb_add_vit, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.adjust_stat_delta(StatKind::Vitality, delta, ctx.tables);
    0
});

lua_cb!(cb_add_eng, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.adjust_stat_delta(StatKind::Energy, delta, ctx.tables);
    0
});

lua_cb!(cb_disabled_use_town_p, |ctx, lib, l| {
    let flag = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.disabled_use_town_p = flag != 0;
    0
});

lua_cb!(cb_is_disabled_use_town_p, |ctx, lib, l| {
    (lib.pushinteger)(l, if ctx.player.stats.disabled_use_town_p { 1 } else { 0 });
    1
});

lua_cb!(cb_get_player_rev, |ctx, lib, l| {
    let (wid, rev_id) = ctx.player.stats.rev_pos;
    (lib.pushinteger)(l, wid as i64);
    (lib.pushinteger)(l, rev_id as i64);
    2
});

lua_cb!(cb_get_item_count_ex, |ctx, lib, l| {
    // `GetItemCountEx(questkey_id)` counts `questkey.txt` (`genre == 4`, `detail == id`) in bag
    // (e.g. Thủy Tinh 238/239/240, Tinh Hồng Bảo Thạch 353), with `event_items` fallback.
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let bag_cnt: i32 = ctx
        .player
        .stats
        .bag
        .iter()
        .filter(|it| it.genre == 4 && it.detail as i32 == id)
        .map(|it| (it.count as i32).max(1))
        .sum();
    let total = if bag_cnt > 0 {
        bag_cnt
    } else {
        ctx.player
            .stats
            .event_items
            .get(&id.to_string())
            .copied()
            .unwrap_or(0)
    };
    (lib.pushinteger)(l, total as i64);
    1
});

lua_cb!(cb_del_item_ex, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(pos) = ctx
        .player
        .stats
        .bag
        .iter()
        .position(|it| it.genre == 4 && it.detail as i32 == id)
    {
        if ctx.player.stats.bag[pos].count > 1 {
            ctx.player.stats.bag[pos].count -= 1;
        } else {
            ctx.player.stats.bag.remove(pos);
        }
        (lib.pushinteger)(l, 1);
        return 1;
    }
    let key = id.to_string();
    if let Some(v) = ctx.player.stats.event_items.get_mut(&key) {
        if *v > 0 {
            *v -= 1;
            (lib.pushinteger)(l, 1);
            return 1;
        }
    }
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_calc_item_count, |ctx, lib, l| {
    // `CalcItemCount(room, genre, detail, particular, level)`
    let genre = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let detail = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let particular = (lib.tointegerx)(l, 4, ptr::null_mut()) as i32;
    let level = (lib.tointegerx)(l, 5, ptr::null_mut()) as i32;
    let count: i32 = ctx
        .player
        .stats
        .bag
        .iter()
        .filter(|it| {
            (genre < 0 || it.genre as i32 == genre)
                && (detail < 0 || it.detail as i32 == detail)
                && (particular < 0 || it.particular as i32 == particular)
                && (level < 0 || it.level == level)
        })
        .map(|it| (it.count as i32).max(1))
        .sum();
    (lib.pushinteger)(l, count as i64);
    1
});

lua_cb!(cb_consume_item, |ctx, lib, l| {
    // `ConsumeItem(room, count, genre, detail, particular, level)` -> 1 on success, 0 otherwise
    let need = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let genre = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let detail = (lib.tointegerx)(l, 4, ptr::null_mut()) as i32;
    let particular = (lib.tointegerx)(l, 5, ptr::null_mut()) as i32;
    let level = (lib.tointegerx)(l, 6, ptr::null_mut()) as i32;
    if need <= 0 {
        (lib.pushinteger)(l, 1);
        return 1;
    }
    let matches = |it: &crate::item::ItemInstance| -> bool {
        (genre < 0 || it.genre as i32 == genre)
            && (detail < 0 || it.detail as i32 == detail)
            && (particular < 0 || it.particular as i32 == particular)
            && (level < 0 || it.level == level)
    };
    let avail: i32 = ctx
        .player
        .stats
        .bag
        .iter()
        .filter(|it| matches(it))
        .map(|it| (it.count as i32).max(1))
        .sum();
    if avail < need {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let mut rem = need;
    let mut i = 0;
    while i < ctx.player.stats.bag.len() && rem > 0 {
        if matches(&ctx.player.stats.bag[i]) {
            let stack = (ctx.player.stats.bag[i].count as i32).max(1);
            if stack <= rem {
                rem -= stack;
                ctx.player.stats.bag.remove(i);
                continue;
            } else {
                ctx.player.stats.bag[i].count = (stack - rem) as u16;
                rem = 0;
            }
        }
        i += 1;
    }
    (lib.pushinteger)(l, 1);
    1
});

lua_cb!(cb_ask_client_for_number, |ctx, _lib, _l| {
    ctx.outcome
        .messages
        .push("Hãy mở bảng Nhân Vật (phím F3) để trực tiếp cộng điểm tiềm năng.".to_string());
    0
});

lua_cb!(cb_add_gold_item, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let gold_id = if top >= 2 {
        (lib.tointegerx)(l, 2, ptr::null_mut()) as i32
    } else if top == 1 {
        (lib.tointegerx)(l, 1, ptr::null_mut()) as i32
    } else {
        0
    };
    if gold_id > 0 {
        ctx.outcome.gold_items.push(gold_id);
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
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
    if let Some(&(sx, sy)) = ctx.loaded_worlds.get(&wid) {
        let (mps_x, mps_y) = if tx == 0 && ty == 0 {
            (sx, sy)
        } else {
            (tx.saturating_mul(32), ty.saturating_mul(32))
        };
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

lua_cb!(cb_is_world_loaded, |ctx, lib, l| {
    let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, if ctx.loaded_worlds.contains_key(&wid) { 1 } else { 0 });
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
    // Mirrors `LuaSetPlayerRevivalPos` (`ScriptFuns.cpp:2120`):
    // `SetRevPos(rev_id)` uses current world; `SetRevPos(world_id, rev_id)` uses explicit world_id (or current if < 0).
    let top = (lib.gettop)(l);
    let (wid, idx) = if top >= 2 {
        let w = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        let i = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
        (if w < 0 { ctx.player.world } else { w }, i)
    } else if top == 1 {
        let i = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        (ctx.player.world, i)
    } else {
        return 0;
    };
    ctx.player.stats.rev_pos = (wid, idx);
    0
});

lua_cb!(cb_get_fight_state, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.fight_state as i64);
    1
});

lua_cb!(cb_set_fight_state, |ctx, lib, l| {
    ctx.player.stats.set_fight_state((lib.tointegerx)(l, 1, ptr::null_mut()) as i32);
    0
});

lua_cb!(cb_add_station, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if id > 0 && !ctx.player.stats.stations.contains(&id) {
        ctx.player.stats.stations.push(id);
    }
    0
});

lua_cb!(cb_add_termini, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if id > 0 && !ctx.player.stats.waypoints.contains(&id) {
        ctx.player.stats.waypoints.push(id);
        while ctx.player.stats.waypoints.len() > 3 {
            ctx.player.stats.waypoints.remove(0);
        }
    }
    0
});

lua_cb!(cb_get_station_count, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.stations.len() as i64);
    1
});

lua_cb!(cb_get_station, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let cur = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let mut visit = 0;
    let mut found = 0;
    for &id in &ctx.player.stats.stations {
        if id != cur && travel_price(ctx.root, "StationPrice.txt", cur, id) > 0 {
            visit += 1;
            if visit == n {
                found = id;
                break;
            }
        }
    }
    (lib.pushinteger)(l, found as i64);
    1
});

lua_cb!(cb_get_waypoint, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut()) as usize;
    let id = ctx.player.stats.waypoints.get(n.saturating_sub(1)).copied().unwrap_or(0);
    (lib.pushinteger)(l, id as i64);
    1
});

lua_cb!(cb_get_station_name, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_str(lib, l, &travel_desc(ctx.root, "Station.txt", id, "无名城"));
    1
});

lua_cb!(cb_get_waypoint_name, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_str(lib, l, &travel_desc(ctx.root, "WayPoint.txt", id, "未记录"));
    1
});

lua_cb!(cb_get_price_station, |ctx, lib, l| {
    let cur = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let next = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, travel_price(ctx.root, "StationPrice.txt", cur, next) as i64);
    1
});

lua_cb!(cb_get_price_waypoint, |ctx, lib, l| {
    let cur = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let wp = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, travel_price_allow_same(ctx.root, "WayPointPrice.txt", cur, wp) as i64);
    1
});

lua_cb!(cb_get_station_pos, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_travel_pos(lib, l, ctx.root, "Station.txt", id);
    3
});

lua_cb!(cb_get_waypoint_pos, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_travel_pos(lib, l, ctx.root, "WayPoint.txt", id);
    3
});

lua_cb!(cb_get_wharf_count, |ctx, lib, l| {
    let cur = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let total = travel_row_count(ctx.root, "Wharf.txt");
    let mut count = 0;
    for id in 1..=total {
        if travel_price(ctx.root, "WharfPrice.txt", cur, id) > 0 {
            count += 1;
        }
    }
    (lib.pushinteger)(l, count);
    1
});

lua_cb!(cb_get_wharf, |ctx, lib, l| {
    let cur = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let n = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let total = travel_row_count(ctx.root, "Wharf.txt");
    let mut count = 0;
    let mut found = 0;
    for id in 1..=total {
        if travel_price(ctx.root, "WharfPrice.txt", cur, id) > 0 {
            count += 1;
            if count == n {
                found = id;
                break;
            }
        }
    }
    (lib.pushinteger)(l, found as i64);
    1
});

lua_cb!(cb_get_wharf_price, |ctx, lib, l| {
    let cur = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let next = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, travel_price(ctx.root, "WharfPrice.txt", cur, next) as i64);
    1
});

lua_cb!(cb_get_wharf_name, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_str(lib, l, &travel_desc(ctx.root, "Wharf.txt", id, "未知码头"));
    1
});

lua_cb!(cb_get_wharf_pos, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    push_travel_pos(lib, l, ctx.root, "Wharf.txt", id);
    3
});

lua_cb!(cb_get_termini_fstate, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    (lib.pushinteger)(l, travel_fight_state(ctx.root, id) as i64);
    1
});

// `LuaReturnFromTownPortal` (`0x8128ab0`) -> `KPlayer::BackToTownPortal` (`0x080c22d0`).
lua_cb!(cb_return_from_portal, |ctx, _lib, _l| {
    if let Some(p) = ctx.player.stats.portal_pos.take() {
        if p.remaining_frames > 0 {
            ctx.player.world = p.world;
            ctx.player.x = p.x;
            ctx.player.y = p.y;
            ctx.player.stats.fight_state = 1;
            ctx.outcome.warped = Some((p.world, p.x, p.y));
        }
    }
    0
});

// `LuaUseTownPortal` (`0x8128af0`) -> `KPlayer::UseTownPortal` (`0x080c6c20`).
lua_cb!(cb_use_town_portal, |ctx, _lib, _l| {
    if ctx.player.stats.fight_state != 0 {
        ctx.player.stats.portal_pos = Some(crate::player::PortalPos {
            world: ctx.player.world,
            x: ctx.player.x,
            y: ctx.player.y,
            remaining_frames: crate::player::TOWN_PORTAL_TIME_FRAMES,
        });
        ctx.player.stats.fight_state = 0;
        let rev_world = ctx.player.stats.rev_pos.0;
        let rw = if rev_world > 0 { rev_world } else { 53 };
        ctx.outcome.warped = Some((rw, 0, 0));
    }
    0
});

lua_cb!(cb_set_tire_time, |_ctx, _lib, _l| { 0 });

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

lua_cb!(cb_add_item, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 2 {
        if let Some(name) = read_str(lib, l, 1) {
            let entry = ctx.player.stats.event_items.entry(name).or_insert(0);
            *entry += 1;
            (lib.pushinteger)(l, 1);
            return 1;
        }
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let genre = (lib.tointegerx)(l, 1, ptr::null_mut()).clamp(0, 255) as u8;
    let detail = (lib.tointegerx)(l, 2, ptr::null_mut()).clamp(0, u16::MAX as i64) as u16;
    let particular = if top >= 3 {
        (lib.tointegerx)(l, 3, ptr::null_mut()).clamp(0, u16::MAX as i64) as u16
    } else {
        0
    };
    let level = if top >= 4 {
        (lib.tointegerx)(l, 4, ptr::null_mut()) as i32
    } else {
        1
    };
    let series = if top >= 5 {
        (lib.tointegerx)(l, 5, ptr::null_mut()).clamp(0, 4) as u8
    } else {
        0
    };
    let luck = if top >= 6 {
        (lib.tointegerx)(l, 6, ptr::null_mut()) as i32
    } else {
        0
    };
    let magic_levels = if top >= 12 {
        Some([
            (lib.tointegerx)(l, 7, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 8, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 9, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 10, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 11, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 12, ptr::null_mut()) as i32,
        ])
    } else if top >= 7 {
        let m0 = (lib.tointegerx)(l, 7, ptr::null_mut()) as i32;
        Some([m0; 6])
    } else {
        None
    };
    ctx.outcome.added_items.push(LuaAddItem {
        genre,
        detail,
        particular,
        level,
        series,
        luck,
        magic_levels,
    });
    (lib.pushinteger)(l, ctx.outcome.added_items.len() as i64);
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
    ctx.outcome.open_box = true;
    0
});

lua_cb!(cb_open_datau, |ctx, _lib, _l| {
    ctx.outcome.open_datau = true;
    0
});

lua_cb!(cb_noop_zero, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_get_last_faction_number, |ctx, lib, l| {
    let num = match ctx.player.stats.faction.as_str() {
        "少林派" | "shaolin" => 0,
        "天王帮" | "tianwang" => 1,
        "唐门" | "tangmen" => 2,
        "五毒教" | "wudu" => 3,
        "峨嵋派" | "emei" => 4,
        "翠烟门" | "cuiyan" => 5,
        "丐帮" | "gaibang" => 6,
        "天忍教" | "tianren" => 7,
        "武当派" | "wudang" => 8,
        "昆仑派" | "kunlun" => 9,
        _ => -1,
    };
    (lib.pushinteger)(l, num);
    1
});

lua_cb!(cb_get_name, |_ctx, lib, l| {
    push_str(lib, l, "Thiếu hiệp");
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
    let rewritten = lua4_compat_source(&code);
    let bytes = rewritten.as_bytes();
    let rc = (lib.loadbufferx)(l, bytes.as_ptr() as *const c_char, bytes.len(), cname.as_ptr(), ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
        return 0;
    }
    reset_lua_budget();
    let rc = (lib.pcallk)(l, 0, 0, 0, 0, ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
    }
    0
});

// --- Player Timer (`KTimerTaskFun`) ---

unsafe fn arg_string(lib: &LuaLib, l: *mut c_void, idx: c_int) -> String {
    let mut len: usize = 0;
    let ptr = (lib.tolstring)(l, idx, &mut len);
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    let slice = std::slice::from_raw_parts(ptr as *const u8, len);
    String::from_utf8_lossy(slice).into_owned()
}

lua_cb!(cb_set_timer, |ctx, lib, l| {
    let frames = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u64;
    let timer_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    if timer_id == 0 || frames == 0 {
        ctx.player.stats.timer_task_id = 0;
        ctx.player.stats.timer_rest_frames = 0;
    } else {
        ctx.player.stats.timer_task_id = timer_id;
        ctx.player.stats.timer_rest_frames = frames;
    }
    ctx.outcome.timer_changed = true;
    0
});

lua_cb!(cb_stop_timer, |ctx, _lib, _l| {
    ctx.player.stats.timer_task_id = 0;
    ctx.player.stats.timer_rest_frames = 0;
    ctx.outcome.timer_changed = true;
    0
});

lua_cb!(cb_get_rest_time, |ctx, lib, l| {
    let arg_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    let rest = if arg_id == 0 || arg_id == ctx.player.stats.timer_task_id {
        ctx.player.stats.timer_rest_frames
    } else {
        0
    };
    (lib.pushinteger)(l, rest as i64);
    1
});

lua_cb!(cb_get_timer_id, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.stats.timer_task_id as i64);
    1
});

// --- Missing core player/world/NPC Lua APIs ---

lua_cb!(cb_restore_life, |ctx, _lib, _l| {
    ctx.player.stats.life = ctx.player.stats.life_max;
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_restore_mana, |ctx, _lib, _l| {
    ctx.player.stats.mana = ctx.player.stats.mana_max;
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_restore_stamina, |ctx, _lib, _l| {
    ctx.player.stats.stamina = ctx.player.stats.stamina_max;
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_add_prop, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.attr_points = ctx.player.stats.attr_points.saturating_add(n).max(0);
    ctx.outcome.skills_changed = true;
    0
});

lua_cb!(cb_put_message, |ctx, lib, l| {
    let msg = arg_string(lib, l, 1);
    if !msg.is_empty() {
        ctx.outcome.put_messages.push(msg.clone());
        ctx.outcome.messages.push(msg);
    }
    0
});

lua_cb!(cb_get_pos, |ctx, lib, l| {
    (lib.pushinteger)(l, ctx.player.x as i64);
    (lib.pushinteger)(l, ctx.player.y as i64);
    (lib.pushinteger)(l, ctx.player.world as i64);
    3
});

lua_cb!(cb_get_player_count, |_ctx, lib, l| {
    let count = LUA_WORLD_SNAPSHOT.with(|s| s.borrow().player_count);
    (lib.pushinteger)(l, count as i64);
    1
});

lua_cb!(cb_get_server_name, |_ctx, lib, l| {
    let name = LUA_WORLD_SNAPSHOT.with(|s| s.borrow().server_name.clone());
    (lib.pushlstring)(l, name.as_ptr() as *const c_char, name.len());
    1
});

lua_cb!(cb_set_logout_rv, |ctx, lib, l| {
    let flag = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    ctx.player.stats.logout_rv = flag != 0;
    0
});

lua_cb!(cb_set_death_script, |ctx, lib, l| {
    let script = arg_string(lib, l, 1);
    ctx.player.stats.death_script = script.replace('/', "\\");
    0
});

lua_cb!(cb_add_npc, |ctx, lib, l| {
    let template_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let level = (lib.tointegerx)(l, 2, ptr::null_mut()).max(1) as i32;
    let world_id = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let mps_x = (lib.tointegerx)(l, 4, ptr::null_mut()) as i32;
    let mps_y = (lib.tointegerx)(l, 5, ptr::null_mut()) as i32;
    let is_boss = (lib.tointegerx)(l, 7, ptr::null_mut()) as i32;
    let name = arg_string(lib, l, 8);
    ctx.outcome.npc_ops.push(NpcOp::Add {
        template_id,
        level,
        world_id: if world_id > 0 { world_id } else { ctx.player.world },
        mps_x,
        mps_y,
        is_boss,
        name,
    });
    (lib.pushinteger)(l, 0);
    1
});

lua_cb!(cb_del_npc, |ctx, lib, l| {
    let npc_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if npc_id > 0 {
        ctx.outcome.npc_ops.push(NpcOp::Del { npc_id });
    }
    0
});

lua_cb!(cb_revival_all_npc, |ctx, _lib, _l| {
    ctx.outcome.npc_ops.push(NpcOp::RevivalAll {
        world_id: ctx.player.world,
    });
    0
});

lua_cb!(cb_set_npc_cur_camp, |ctx, lib, l| {
    let npc_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let camp = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    if npc_id > 0 {
        ctx.outcome.npc_ops.push(NpcOp::SetCurCamp { npc_id, camp });
    }
    0
});

lua_cb!(cb_set_npc_script, |ctx, lib, l| {
    let npc_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let script = arg_string(lib, l, 2).replace('/', "\\");
    if npc_id > 0 {
        ctx.outcome.npc_ops.push(NpcOp::SetScript { npc_id, script });
    }
    0
});

// --- Mission (`KMission` / `KMissionArray`) Lua APIs ---

lua_cb!(cb_open_mission, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::Open {
            world_id: ctx.player.world,
            mission_id,
        });
    }
    0
});

lua_cb!(cb_close_mission, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::Close {
            world_id: ctx.player.world,
            mission_id,
        });
    }
    0
});

lua_cb!(cb_run_mission, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::Run {
            world_id: ctx.player.world,
            mission_id,
        });
    }
    0
});

lua_cb!(cb_start_mission_timer, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let timer_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    let interval_frames = (lib.tointegerx)(l, 3, ptr::null_mut()).max(0) as u64;
    if mission_id > 0 && timer_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::StartTimer {
            world_id: ctx.player.world,
            mission_id,
            timer_id,
            interval_frames,
        });
    }
    0
});

lua_cb!(cb_stop_mission_timer, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let timer_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 && timer_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::StopTimer {
            world_id: ctx.player.world,
            mission_id,
            timer_id,
        });
    }
    0
});

lua_cb!(cb_get_mission_v, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as usize;
    let mission_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    let world_id = ctx.player.world;
    let val = if idx == 0 || idx >= 100 {
        0
    } else {
        LUA_WORLD_SNAPSHOT.with(|cell| {
            let snap = cell.borrow();
            if mission_id > 0 {
                snap.missions
                    .get(&(world_id, mission_id))
                    .and_then(|m| m.values.get(idx).copied())
                    .or_else(|| {
                        snap.world_mission_values
                            .get(&world_id)
                            .and_then(|v| v.get(idx).copied())
                    })
                    .unwrap_or(0)
            } else {
                snap.world_mission_values
                    .get(&world_id)
                    .and_then(|v| v.get(idx).copied())
                    .or_else(|| {
                        snap.missions
                            .iter()
                            .find(|((w, _), _)| *w == world_id)
                            .and_then(|(_, m)| m.values.get(idx).copied())
                    })
                    .unwrap_or(0)
            }
        })
    };
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_mission_v, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as usize;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let mission_id = (lib.tointegerx)(l, 3, ptr::null_mut()).max(0) as u32;
    ctx.outcome.mission_ops.push(MissionOp::SetV {
        world_id: ctx.player.world,
        mission_id,
        idx,
        val,
    });
    0
});

lua_cb!(cb_get_mission_s, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let mission_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    let world_id = ctx.player.world;
    let val = if !(1..=100).contains(&idx) {
        String::new()
    } else {
        LUA_WORLD_SNAPSHOT.with(|cell| {
            let snap = cell.borrow();
            // `LuaGetMissionString` (`0x0811d5a0`) reads map-level `m_szMissionString[idx - 1]` (1..=100).
            snap.world_mission_strings
                .get(&world_id)
                .and_then(|m| m.get(&idx))
                .cloned()
                .or_else(|| {
                    let ms = if mission_id > 0 {
                        snap.missions.get(&(world_id, mission_id))
                    } else {
                        None
                    };
                    ms.and_then(|m| m.strings.get(&idx).cloned())
                })
                .unwrap_or_default()
        })
    };
    (lib.pushlstring)(l, val.as_ptr() as *const c_char, val.len());
    1
});

lua_cb!(cb_set_mission_s, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = arg_string(lib, l, 2);
    let mission_id = (lib.tointegerx)(l, 3, ptr::null_mut()).max(0) as u32;
    ctx.outcome.mission_ops.push(MissionOp::SetS {
        world_id: ctx.player.world,
        mission_id,
        idx,
        val,
    });
    0
});

lua_cb!(cb_get_ms_rest_time, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let timer_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32 & 0xff;
    let world_id = ctx.player.world;
    let rest = LUA_WORLD_SNAPSHOT.with(|cell| {
        let snap = cell.borrow();
        snap.missions
            .get(&(world_id, mission_id))
            .and_then(|m| m.timers.iter().find(|(t, _)| *t == timer_id).map(|(_, r)| *r))
            .unwrap_or(0)
    });
    (lib.pushinteger)(l, rest as i64);
    1
});

lua_cb!(cb_add_ms_player, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let group = (lib.tointegerx)(l, 2, ptr::null_mut()).clamp(0, 255) as u8;
    if mission_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::AddPlayer {
            world_id: ctx.player.world,
            mission_id,
            group,
        });
    }
    0
});

lua_cb!(cb_del_ms_player, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let group = (lib.tointegerx)(l, 2, ptr::null_mut()).clamp(0, 255) as u8;
    if mission_id > 0 {
        ctx.outcome.mission_ops.push(MissionOp::DelPlayer {
            world_id: ctx.player.world,
            mission_id,
            group,
        });
    }
    0
});

lua_cb!(cb_get_ms_player_count, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let group = (lib.tointegerx)(l, 2, ptr::null_mut()).clamp(0, 255) as u8;
    let world_id = ctx.player.world;
    let cnt = LUA_WORLD_SNAPSHOT.with(|cell| {
        cell.borrow()
            .missions
            .get(&(world_id, mission_id))
            .map(|m| m.members.iter().filter(|(_, _, g)| group == 0 || *g == group).count())
            .unwrap_or(0)
    });
    (lib.pushinteger)(l, cnt as i64);
    1
});

lua_cb!(cb_get_next_player, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let prev_idx = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as usize;
    let group = (lib.tointegerx)(l, 3, ptr::null_mut()).clamp(0, 255) as u8;
    let world_id = ctx.player.world;
    let (next_idx, pid) = LUA_WORLD_SNAPSHOT.with(|cell| {
        let snap = cell.borrow();
        let Some(m) = snap.missions.get(&(world_id, mission_id)) else {
            return (0usize, 0u32);
        };
        for &(idx, pid, g) in &m.members {
            if idx > prev_idx && (group == 0 || g == group) {
                return (idx, pid);
            }
        }
        (0, 0)
    });
    (lib.pushinteger)(l, next_idx as i64);
    (lib.pushinteger)(l, pid as i64);
    2
});

lua_cb!(cb_pidx2msdidx, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let pid = (lib.tointegerx)(l, 2, ptr::null_mut()) as u32;
    let world_id = ctx.player.world;
    let idx = LUA_WORLD_SNAPSHOT.with(|cell| {
        let snap = cell.borrow();
        let target_pid = if pid > 0 { pid } else { snap.self_player_id };
        snap.missions
            .get(&(world_id, mission_id))
            .and_then(|m| m.members.iter().find(|(_, p, _)| *p == target_pid).map(|(i, _, _)| *i))
            .unwrap_or(0)
    });
    (lib.pushinteger)(l, idx as i64);
    1
});

lua_cb!(cb_msdidx2pidx, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msd_idx = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as usize;
    let world_id = ctx.player.world;
    let pid = LUA_WORLD_SNAPSHOT.with(|cell| {
        cell.borrow()
            .missions
            .get(&(world_id, mission_id))
            .and_then(|m| m.members.iter().find(|(i, _, _)| *i == msd_idx).map(|(_, p, _)| *p))
            .unwrap_or(0)
    });
    (lib.pushinteger)(l, pid as i64);
    1
});

lua_cb!(cb_msg2ms_all, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msg = arg_string(lib, l, 2);
    if mission_id > 0 && !msg.is_empty() {
        ctx.outcome.mission_ops.push(MissionOp::MsgAll {
            world_id: ctx.player.world,
            mission_id,
            msg,
        });
    }
    0
});

lua_cb!(cb_msg2ms_group, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msg = arg_string(lib, l, 2);
    let group = (lib.tointegerx)(l, 3, ptr::null_mut()).clamp(0, 255) as u8;
    if mission_id > 0 && !msg.is_empty() {
        ctx.outcome.mission_ops.push(MissionOp::MsgGroup {
            world_id: ctx.player.world,
            mission_id,
            group,
            msg,
        });
    }
    0
});

lua_cb!(cb_msg2ms_player, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msg = arg_string(lib, l, 2);
    if mission_id > 0 && !msg.is_empty() {
        ctx.outcome.mission_ops.push(MissionOp::MsgPlayer {
            world_id: ctx.player.world,
            mission_id,
            msg,
        });
    }
    0
});

fn register_jx_api(st: &LuaState) {
    let funcs: &[(&str, unsafe extern "C" fn(*mut c_void) -> c_int)] = &[
        ("Include", cb_include),
        ("Say", cb_say),
        ("Describe", cb_describe),
        ("Talk", cb_talk),
        ("Msg2Player", cb_msg2player),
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
        ("DisabledUseHeart", cb_noop_zero),
        ("DisabledStall", cb_noop_zero),
        ("SetPunish", cb_noop_zero),
        ("SetLogoutRV", cb_set_logout_rv),
        ("SetPKFlag", cb_noop_zero),
        ("ForbidChangePK", cb_noop_zero),
        ("AskClientForNumber", cb_ask_client_for_number),
        ("GetPlayerRev", cb_get_player_rev),
        ("GetItemCountEx", cb_get_item_count_ex),
        ("DelItemEx", cb_del_item_ex),
        ("CalcItemCount", cb_calc_item_count),
        ("ConsumeItem", cb_consume_item),
        ("Msg2Faction", cb_msg2faction),
        ("Msg2SubWorld", cb_msg2player),
        ("AddGlobalNews", cb_msg2player),
        ("AddGlobalCountNews", cb_msg2player),
        ("NewWorld", cb_new_world),
        ("IsWorldLoaded", cb_is_world_loaded),
        ("GetWorldPos", cb_get_world_pos),
        ("SetPos", cb_set_pos),
        ("SetRevPos", cb_set_rev_pos),
        ("GetFightState", cb_get_fight_state),
        ("SetFightState", cb_set_fight_state),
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
        ("GetItemCount", cb_have_item),
        ("Sale", cb_sale),
        ("OpenBox", cb_open_box),
        ("OpenDaTau", cb_open_datau),
        ("SetTimer", cb_set_timer),
        ("StopTimer", cb_stop_timer),
        ("GetRestTime", cb_get_rest_time),
        ("GetTimerId", cb_get_timer_id),
        ("RestoreLife", cb_restore_life),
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
        ("GetNextPlayer", cb_get_next_player),
        ("PIdx2MSDIdx", cb_pidx2msdidx),
        ("MSDIdx2PIdx", cb_msdidx2pidx),
        ("Msg2MSAll", cb_msg2ms_all),
        ("Msg2MSGroup", cb_msg2ms_group),
        ("Msg2MSPlayer", cb_msg2ms_player),
        ("SetPropState", cb_noop_zero),
        ("IncludeLib", cb_noop_zero),
        ("AddNote", cb_add_note),
        ("GetLastFactionNumber", cb_get_last_faction_number),
        ("SetLastFactionNumber", cb_noop_zero),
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
        ("TabFile_GetCell", cb_tabfile_get_cell),
        ("TabFile_GetRowCount", cb_tabfile_get_row_count),
        ("GetExp", cb_get_exp),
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
    static TAB_FILES: RefCell<HashMap<String, TabFileData>> = RefCell::new(HashMap::new());
}

fn script_cache_key(script_vpath: &str) -> String {
    script_vpath.trim().replace('/', "\\").to_ascii_lowercase()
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
        run_loaded_script(
            st,
            root,
            tables,
            loaded_worlds,
            script_vpath,
            &code,
            func_name,
            arg_idx,
            player,
            reload_script,
        )
    })
}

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
    let player_world = player.world;
    let subworld_id = if loaded_worlds.contains_key(&player_world) {
        player_world
    } else {
        0
    };
    let mut ctx = ScriptCtx {
        lib: st.lib,
        root,
        tables,
        loaded_worlds,
        included: HashSet::new(),
        tab_files: TAB_FILES.with(|t| t.borrow().clone()),
        player,
        outcome: ScriptOutcome::default(),
        str_stack: Vec::new(),
    };
    ctx.included
        .insert(script_vpath.trim().replace('/', "\\").to_ascii_lowercase());

    unsafe {
        (st.lib.pushlightuserdata)(st.ptr, (&mut ctx as *mut ScriptCtx<'_>).cast());
        (st.lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
        (st.lib.pushnumber)(st.ptr, subworld_id as f64);
        (st.lib.setglobal)(st.ptr, c"SubWorld".as_ptr());
        // Original KPlayer sets SCRIPT_PLAYERINDEX before NPC scripts run.
        (st.lib.pushnumber)(st.ptr, 1.0);
        (st.lib.setglobal)(st.ptr, c"PlayerIndex".as_ptr());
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
                                ctx.outcome.return_int = Some(v);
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
    exec_res?;
    call_res?;
    Ok(ctx.outcome)
}


fn travel_table(root: &DataRoot, name: &str) -> Vec<Vec<String>> {
    let path = format!("\\settings\\{name}");
    root.read_text(&path)
        .map(|text| parse_tab_rows(&text))
        .unwrap_or_default()
}

fn travel_row_count(root: &DataRoot, name: &str) -> i32 {
    travel_table(root, name).len().saturating_sub(1) as i32
}

fn travel_desc(root: &DataRoot, name: &str, id: i32, fallback: &str) -> String {
    if id <= 0 {
        return fallback.to_string();
    }
    travel_table(root, name)
        .get(id as usize)
        .and_then(|row| row.get(1))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

/// `g_GetPriceToStation` (`0x08112dc0`) & `g_GetPriceToDock` (`0x08112bc0`): same ID returns 0.
fn travel_price(root: &DataRoot, name: &str, cur: i32, next: i32) -> i32 {
    if cur <= 0 || next <= 0 || cur == next {
        return 0;
    }
    travel_price_allow_same(root, name, cur, next)
}

/// `g_GetPriceToWayPoint` (`0x08112ac0`): station ID and waypoint ID are separate spaces, so `cur == next` is valid.
fn travel_price_allow_same(root: &DataRoot, name: &str, cur: i32, next: i32) -> i32 {
    if cur <= 0 || next <= 0 {
        return 0;
    }
    travel_table(root, name)
        .get(next as usize)
        .and_then(|row| row.get(cur as usize))
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0)
}

fn parse_travel_sect(raw: &str) -> (i32, i32, i32) {
    let mut parts = raw.split(',').map(|p| p.trim().parse::<i32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn push_travel_pos(lib: &LuaLib, l: *mut c_void, root: &DataRoot, name: &str, id: i32) {
    let rows = travel_table(root, name);
    let (world, x, y) = rows
        .get(id.max(0) as usize)
        .map(|row| {
            if name == "WayPoint.txt" {
                parse_travel_sect(row.get(2).map(String::as_str).unwrap_or("0,0,0"))
            } else {
                parse_travel_sect(row.get(3).map(String::as_str).unwrap_or("0,0,0"))
            }
        })
        .unwrap_or((0, 0, 0));
    unsafe {
        (lib.pushinteger)(l, world as i64);
        (lib.pushinteger)(l, x as i64);
        (lib.pushinteger)(l, y as i64);
    }
}

fn travel_fight_state(root: &DataRoot, id: i32) -> i32 {
    travel_table(root, "WayPoint.txt")
        .get(id.max(0) as usize)
        .and_then(|row| row.get(3))
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0)
}

fn parse_tab_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

fn resolve_tab_path(root: &DataRoot, raw_path: &str) -> Option<String> {
    let norm = raw_path.trim().replace('/', "\\");
    let candidates = [
        norm.clone(),
        format!("\\settings\\{}", norm.trim_start_matches('\\')),
        format!("\\settings\\task\\{}", norm.rsplit('\\').next().unwrap_or("")),
    ];
    for c in candidates {
        if root.exists(&c) {
            return Some(c);
        }
    }
    None
}

lua_cb!(cb_subworld_idx2id, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let id = if idx == 0 {
        if ctx.loaded_worlds.contains_key(&ctx.player.world) {
            ctx.player.world
        } else {
            0
        }
    } else if ctx.loaded_worlds.contains_key(&idx) {
        idx
    } else {
        -1
    };
    (lib.pushnumber)(l, id as f64);
    1
});

lua_cb!(cb_subworld_id2idx, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let idx = if ctx.loaded_worlds.contains_key(&id) {
        id
    } else {
        -1
    };
    (lib.pushnumber)(l, idx as f64);
    1
});

lua_cb!(cb_dofile, |ctx, lib, l| {
    let Some(vpath) = read_str(lib, l, 1) else {
        return 0;
    };
    let Ok(code) = ctx.root.read_text(&vpath) else {
        return 0;
    };
    let cname = CString::new(vpath.replace('\0', "_")).unwrap_or_else(|_| CString::new("dofile").unwrap());
    let rewritten = lua4_compat_source(&code);
    let bytes = rewritten.as_bytes();
    let rc = (lib.loadbufferx)(l, bytes.as_ptr() as *const c_char, bytes.len(), cname.as_ptr(), ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
        return 0;
    }
    reset_lua_budget();
    let rc = (lib.pcallk)(l, 0, 0, 0, 0, ptr::null());
    if rc != 0 {
        let _ = pop_err(lib, l);
    }
    0
});

lua_cb!(cb_st_sync_minimap_obj, |ctx, lib, l| {
    let obj_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let world = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let x = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let y = (lib.tointegerx)(l, 4, ptr::null_mut()) as i32;
    let label = read_str(lib, l, 5).unwrap_or_default();
    let w = if world == 0 { ctx.player.world } else { world };
    ctx.outcome.minimap_objs.push((obj_id, w, x, y, label));
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_tabfile_load, |ctx, lib, l| {
    let Some(path) = read_str(lib, l, 1) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    let key = path.trim().replace('/', "\\").to_ascii_lowercase();
    let alias = read_str(lib, l, 2)
        .map(|s| s.trim().replace('/', "\\").to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    if ctx.tab_files.contains_key(&key) || alias.as_ref().is_some_and(|a| ctx.tab_files.contains_key(a)) {
        if let Some(data) = ctx.tab_files.get(&key).cloned().or_else(|| {
            alias.as_ref().and_then(|a| ctx.tab_files.get(a).cloned())
        }) {
            ctx.tab_files.insert(key.clone(), data.clone());
            if let Some(a) = alias {
                ctx.tab_files.insert(a, data);
            }
        }
        (lib.pushnumber)(l, 1.0);
        return 1;
    }
    let Some(resolved) = resolve_tab_path(ctx.root, &path) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    match ctx.root.read_text(&resolved) {
        Ok(text) => {
            let data = TabFileData { rows: parse_tab_rows(&text) };
            ctx.tab_files.insert(key, data.clone());
            if let Some(a) = alias {
                ctx.tab_files.insert(a, data);
            }
            (lib.pushnumber)(l, 1.0);
        }
        Err(_) => {
            (lib.pushnumber)(l, 0.0);
        }
    }
    1
});

lua_cb!(cb_tabfile_get_row_count, |ctx, lib, l| {
    let Some(path) = read_str(lib, l, 1) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    let key = path.trim().replace('/', "\\").to_ascii_lowercase();
    let count = ctx.tab_files.get(&key).map(|t| t.rows.len()).unwrap_or(0);
    (lib.pushnumber)(l, count as f64);
    1
});

lua_cb!(cb_tabfile_get_cell, |ctx, lib, l| {
    let Some(path) = read_str(lib, l, 1) else {
        push_str(lib, l, "");
        return 1;
    };
    let row_idx = (lib.tointegerx)(l, 2, ptr::null_mut());
    let key = path.trim().replace('/', "\\").to_ascii_lowercase();
    let col_name = if (lib.lua_type)(l, 3) == LUA_TSTRING {
        read_str(lib, l, 3)
    } else {
        None
    };
    let col_idx = (lib.tointegerx)(l, 3, ptr::null_mut());
    let val = ctx
        .tab_files
        .get(&key)
        .and_then(|t| {
            if row_idx < 1 {
                return None;
            }
            let col = if let Some(name) = col_name.as_deref() {
                t.rows.first().and_then(|header| {
                    header.iter().position(|h| h.eq_ignore_ascii_case(name.trim()))
                })?
            } else if col_idx >= 1 {
                (col_idx - 1) as usize
            } else {
                return None;
            };
            t.rows
                .get((row_idx - 1) as usize)
                .and_then(|r| r.get(col))
        })
        .map(|s| s.as_str())
        .unwrap_or("");
    push_str(lib, l, val);
    1
});

lua_cb!(cb_get_exp, |ctx, lib, l| {
    (lib.pushnumber)(l, ctx.player.stats.exp as f64);
    1
});

lua_cb!(cb_get_pk, |ctx, lib, l| {
    (lib.pushnumber)(l, ctx.player.stats.pk_value as f64);
    1
});

// SetPK(n): KPlayerPK::SetPKValue.
lua_cb!(cb_set_pk, |ctx, lib, l| {
    ctx.player.stats.set_pk_value((lib.tointegerx)(l, 1, ptr::null_mut()) as i32);
    0
});

lua_cb!(cb_get_lucky, |ctx, lib, l| {
    (lib.pushnumber)(l, ctx.player.stats.lucky() as f64);
    1
});

lua_cb!(cb_have_common_item, |ctx, lib, l| {
    let genre = (lib.tointegerx)(l, 1, ptr::null_mut()) as u8;
    let detail = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let particular = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let count = ctx
        .player
        .stats
        .bag
        .iter()
        .filter(|it| {
            it.genre == genre
                && (detail < 0 || it.detail as i32 == detail)
                && (particular < 0 || it.particular as i32 == particular)
        })
        .map(|it| (it.count as i32).max(1))
        .sum::<i32>();
    (lib.pushnumber)(l, count as f64);
    1
});

lua_cb!(cb_add_ver_item, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 4 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    // AddVerItem(version, seed, genre, detail, particular, level, series, luck, ...)
    let _version = (lib.tointegerx)(l, 1, ptr::null_mut());
    let _seed = (lib.tointegerx)(l, 2, ptr::null_mut());
    let genre = (lib.tointegerx)(l, 3, ptr::null_mut()).clamp(0, 255) as u8;
    let detail = (lib.tointegerx)(l, 4, ptr::null_mut()).clamp(0, u16::MAX as i64) as u16;
    let particular = if top >= 5 {
        (lib.tointegerx)(l, 5, ptr::null_mut()).clamp(0, u16::MAX as i64) as u16
    } else {
        0
    };
    let level = if top >= 6 {
        (lib.tointegerx)(l, 6, ptr::null_mut()) as i32
    } else {
        1
    };
    let series = if top >= 7 {
        (lib.tointegerx)(l, 7, ptr::null_mut()).clamp(0, 4) as u8
    } else {
        0
    };
    let luck = if top >= 8 {
        (lib.tointegerx)(l, 8, ptr::null_mut()) as i32
    } else {
        0
    };
    let magic_levels = if top >= 14 {
        Some([
            (lib.tointegerx)(l, 9, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 10, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 11, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 12, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 13, ptr::null_mut()) as i32,
            (lib.tointegerx)(l, 14, ptr::null_mut()) as i32,
        ])
    } else if top >= 9 {
        let m0 = (lib.tointegerx)(l, 9, ptr::null_mut()) as i32;
        Some([m0; 6])
    } else {
        None
    };
    ctx.outcome.added_items.push(LuaAddItem {
        genre,
        detail,
        particular,
        level,
        series,
        luck,
        magic_levels,
    });
    (lib.pushinteger)(l, ctx.outcome.added_items.len() as i64);
    1
});

lua_cb!(cb_set_cur_durability, |ctx, lib, l| {
    let item_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let dur = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    ctx.outcome.durability_updates.push((item_id, dur));
    if let Some(it) = ctx.player.stats.bag.iter_mut().find(|it| it.uid == item_id as u32) {
        it.durability = dur;
    }
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_add_skill_state, |ctx, lib, l| {
    // Authentic JX1 signature: `AddSkillState(nSkillID, nLevel, nType, nTime[, bIsNoClearOnDeath])`
    // Some legacy scripts pass 3 args `(nSkillID, nLevel, nTime)`.
    let top = (lib.gettop)(l);
    let skill_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let level = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let frames = if top >= 4 {
        (lib.tointegerx)(l, 4, ptr::null_mut()) as i32
    } else {
        (lib.tointegerx)(l, 3, ptr::null_mut()) as i32
    };
    ctx.outcome.skill_states.push((skill_id, level, frames));
    ctx.outcome.skills_changed = true;
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_add_player_event, |ctx, lib, l| {
    let ev_type = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let cb = read_str(lib, l, 2).unwrap_or_default();
    ctx.outcome.player_events.push((ev_type, cb));
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_bt_get_data, |ctx, lib, l| {
    let key = (lib.tointegerx)(l, 1, ptr::null_mut());
    let val = ctx.player.stats.tasks.get(&(9000 + key as i32)).copied().unwrap_or(0);
    (lib.pushnumber)(l, val as f64);
    1
});

lua_cb!(cb_calc_free_item_cell_count, |ctx, lib, l| {
    let free = crate::item::grid_free_cells(
        &ctx.player.stats.bag,
        crate::item::BAG_TABS,
        crate::item::BAG_GRID_W,
        crate::item::BAG_GRID_H,
    );
    (lib.pushinteger)(l, free as i64);
    1
});

lua_cb!(cb_give_item_ui, |ctx, lib, l| {
    let title = read_str(lib, l, 1).unwrap_or_else(|| "Giao vật phẩm".to_string());
    let prompt = read_str(lib, l, 2).unwrap_or_default();
    let cb = read_str(lib, l, 3).unwrap_or_default();
    ctx.outcome.give_item_ui = Some((title, prompt, cb));
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_get_game_time, |_ctx, lib, l| {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (lib.pushnumber)(l, secs as f64);
    1
});

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn team_view_values_match_spec_r9() {
        let none = ScriptTeamView::default();
        assert_eq!((none.size(), none.member(1)), (0, 0));
        let v = ScriptTeamView { id: 7, is_leader: true, members: vec![11, 22] };
        assert_eq!(v.size(), 2);
        assert_eq!((v.member(1), v.member(2), v.member(3), v.member(0)), (11, 22, 0, 0));
    }

    #[test]
    fn lua_team_functions_and_leave_team() {
        let Some(base) = server_data() else { return };
        let tables = PlayerTables::load(&base);
        let dir = std::env::temp_dir().join(format!("jx_team_lua_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("script")).unwrap();
        std::fs::write(
            dir.join("script").join("team_probe.lua"),
            "function main()\n\
             Msg2Player(GetTeamSize()..\" \"..IsCaptain()..\" \"..GetTeam()..\" \"..GetTeamMember(1)..\" \"..GetTeamMember(3)..\" \"..GetLeadLevel())\n\
             SetPK(12) SetTaskTemp(1, GetPK()) LeaveTeam()\n\
             Msg2Player(GetTeamSize())\n\
             end\n",
        )
        .unwrap();
        let root = DataRoot::open(&dir).unwrap();
        let mut stats = CharacterStats::new_wood(&tables);
        stats.lead_level = 6;
        stats.camp = 1;
        stats.cur_camp = 3;
        let mut pv = ScriptPlayerView {
           team: ScriptTeamView { id: 7, is_leader: true, members: vec![11, 22] },
            world: 53,
            x: 0,
            y: 0,
            stats,
        };
        let out = match run_script(&root, &tables, &HashMap::new(), r"\script\team_probe.lua", "main", &mut pv) {
            Ok(o) => o,
            Err(e) if e.contains("cannot load Lua") => return, // liblua 5.4 not installed
            Err(e) => panic!("{e}"),
        };
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out.messages, vec!["2 1 7 11 0 6".to_string(), "0".to_string()]);
        assert!(out.leave_team);
        assert_eq!((pv.stats.pk_value, pv.stats.task_temps.get(&1)), (10, Some(&10)), "SetPK is limited to 10");
        assert_eq!(pv.stats.cur_camp, 1, "LeaveTeam restores the own camp in the view");
    }

    fn server_data() -> Option<DataRoot> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        DataRoot::open(path).ok()
    }

    #[test]
    fn tangmen_script_blocks_under_lv10_and_requires_sect_entry_quest() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (50432, 100864));
        loaded_worlds.insert(99, (52160, 102368));
        loaded_worlds.insert(25, (3982 * 32, 5235 * 32));

        for (wid, pos, script) in [
            (53, (50432, 100864), r"\script\两湖区\巴陵县\npc\巴陵县_唐门弟子对话.lua"),
            (99, (52160, 102368), r"\script\西北南区\永乐镇\npc\永乐镇_唐门弟子对话.lua"),
        ] {
            // 1. Lv 5 Wood novice -> Talk -> select -> rejected ("cấp 10"), no skill 45
            let mut pv5 = ScriptPlayerView {
                team: Default::default(),
                world: wid,
                x: pos.0,
                y: pos.1,
                stats: {
                    let mut s = CharacterStats::new_wood(&tables);
                    s.level = 5;
                    s
                },
            };
            run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv5).unwrap();
            let out = run_script(&root, &tables, &loaded_worlds, script, "select", &mut pv5).unwrap();
            match out.dialog {
                Some(LuaDialog::Talk { pages, .. }) => {
                    assert!(
                        pages.iter().any(|p| p.contains("cấp 10")),
                        "unexpected text: {pages:?}"
                    );
                }
                Some(LuaDialog::Select { text, options }) => {
                    assert!(text.contains("cấp 10"), "unexpected text: {text}");
                    assert!(options.is_empty());
                }
                other => panic!("expected reject dialog, got {other:?}"),
            }
            assert_eq!(pv5.stats.faction, "");
            assert_eq!(pv5.stats.have_magic(45), -1);

            // 2. Lv 10 Wood -> recruiter inducts into Tangmen (camp=3, task2=10*256, entry skill 45 only)
            let mut pv10 = ScriptPlayerView {
                team: Default::default(),
                world: wid,
                x: pos.0,
                y: pos.1,
                stats: {
                    let mut s = CharacterStats::new_wood(&tables);
                    s.level = 10;
                    s
                },
            };
            let out_main = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv10).unwrap();
            assert!(matches!(out_main.dialog, Some(LuaDialog::Talk { callback, .. }) if callback == "select"));

            let out_sel = run_script(&root, &tables, &loaded_worlds, script, "select", &mut pv10).unwrap();
            let Some(LuaDialog::Select { options, .. }) = out_sel.dialog else {
                panic!("expected join dialog at Lv 10, got {:?}", out_sel.dialog);
            };
            assert_eq!(options[0].1, "go");

            let out_go = run_script(&root, &tables, &loaded_worlds, script, "go", &mut pv10).unwrap();
            assert_eq!(pv10.stats.faction, "tangmen");
            assert_eq!(pv10.stats.camp, 3);
            assert_eq!(pv10.stats.cur_camp, 3);
            assert!(out_go.skills_changed);
            assert_eq!(pv10.stats.have_magic(45), 0);
            assert_eq!(pv10.stats.have_magic(43), -1); // Lv.10 sect quest skill NOT granted in village
            assert_eq!(pv10.stats.tasks.get(&2).copied(), Some(10 * 256));

            // 3. After joining, return_yes warps to Tangmen (world 25)
            let out_warp = run_script(&root, &tables, &loaded_worlds, script, "return_yes", &mut pv10).unwrap();
            assert_eq!(out_warp.warped, Some((25, 3982 * 32, 5235 * 32)));
        }
    }

    #[test]
    fn tianren_script_is_identical_across_all_5_starter_villages() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(49, (1644 * 32, 3215 * 32));
        let villages = [
            (53, r"\script\两湖区\巴陵县\npc\巴陵县_天忍教徒对话.lua"),
            (20, r"\script\西南北区\江津村\职能npc\西南北区--江津村-天忍教徒对话.lua"),
            (99, r"\script\西北南区\永乐镇\npc\永乐镇_天忍教徒对话.lua"),
            (100, r"\script\中原北区\朱仙镇\npc\朱仙镇_天忍教徒对话.lua"),
            (101, r"\script\中原南区\稻香村\npc\稻香村_天忍教徒对话.lua"),
        ];
        let mut expected_main: Option<LuaDialog> = None;
        for (wid, script) in villages {
            let mut pv = ScriptPlayerView {
                team: Default::default(),
                world: wid,
                x: 50000,
                y: 100000,
                stats: {
                    let mut s = CharacterStats::new_wood(&tables);
                    s.series = 3; // Hỏa
                    s.level = 10;
                    s
                },
            };
            let out_main = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv).unwrap();
            if let Some(ref exp) = expected_main {
                assert_eq!(out_main.dialog.as_ref(), Some(exp), "world {wid} dialog mismatch");
            } else {
                expected_main = out_main.dialog.clone();
            }
            run_script(&root, &tables, &loaded_worlds, script, "select", &mut pv).unwrap();
            let out_go = run_script(&root, &tables, &loaded_worlds, script, "yes", &mut pv).unwrap();
            assert_eq!(pv.stats.faction, "tianren", "world {wid}");
            assert_eq!(pv.stats.camp, 2, "world {wid}");
            assert_eq!(pv.stats.cur_camp, 2, "world {wid}");
            assert!(out_go.skills_changed, "world {wid}");
            assert_eq!(pv.stats.have_magic(135), 0, "world {wid}");
            assert_eq!(pv.stats.have_magic(145), 0, "world {wid}");
            assert_eq!(pv.stats.tasks.get(&4).copied(), Some(10 * 256), "world {wid}");
            assert!(out_go.messages.iter().any(|m| m.contains("Thiên Nhẫn")));

            let out_warp = run_script(&root, &tables, &loaded_worlds, script, "return_yes", &mut pv).unwrap();
            assert_eq!(out_warp.warped, Some((49, 1644 * 32, 3215 * 32)), "world {wid}");
        }
    }

    #[test]
    fn lua4_forin_rewrites_table_iteration_to_pairs() {
        let src = "for k, v in self do tb[k] = v end\nfor i = 1, 3 do end\nfor k, v in pairs(t) do end\nlocal s = \"for k, v in self do\"\n-- for k, v in hidden do\n";
        let out = lua4_compat_source(src);
        assert!(out.contains("for k, v in pairs(self) do"), "{out}");
        assert!(out.contains("pairs(self) do"), "{out}");
        assert!(out.contains("for i = 1, 3 do"), "{out}");
        assert!(out.contains("for k, v in pairs(t) do"), "{out}");
        assert!(!out.contains("pairs(pairs(t))"), "{out}");
        assert!(out.contains("\"for k, v in self do\""), "{out}");
        assert!(out.contains("-- for k, v in hidden do"), "{out}");
        let up = lua4_compat_source("PlayerFunLib:AddTask(%nExpTaskId, %pExpValue)\nlocal x = a % b\n");
        assert!(up.contains("AddTask(nExpTaskId, pExpValue)"), "{up}");
        assert!(up.contains("a % b"), "{up}");
        let comment = lua4_compat_source("function f()\n/* hidden */\nreturn 1\nend\n");
        assert!(comment.contains("--[[ hidden ]]"), "{comment}");
        assert!(!comment.contains("/*"), "{comment}");
        let vararg = lua4_compat_source("function tb:new(...)\nreturn unpack(arg)\nend\n");
        assert!(vararg.contains("local arg={...}; arg.n=#arg;"), "{vararg}");
        let up_for = lua4_compat_source("for key , value in %TaskGroup do\nend\n");
        assert!(up_for.contains("pairs(TaskGroup)"), "{up_for}");
        let up_if = lua4_compat_source("if %tbNeedBind[szGDP] == 1 then\nend\n");
        assert!(up_if.contains("if tbNeedBind[szGDP] == 1"), "{up_if}");
        assert!(!up_if.contains("%tbNeedBind"), "{up_if}");
    }

    #[test]
    fn sandbox_blocks_dangerous_libraries() {
        let Ok(st) = LuaState::new() else { return };
        st.exec_chunk(
            "sandbox_check",
            r#"
            assert(io == nil, "io must be blocked")
            assert(package == nil, "package must be blocked")
            assert(require == nil, "require must be blocked")
            assert(debug == nil, "debug must be blocked")
            assert(loadfile == nil and dofile == nil, "file loaders must be blocked")
            assert(os.execute == nil and os.remove == nil and os.rename == nil, "unsafe os functions must be blocked")
            assert(type(os.date) == "function" and type(os.time) == "function", "safe os time helpers must remain")
            "#,
        )
        .expect("sandbox assertions failed");
    }

    #[test]
    fn sandbox_blocks_infinite_loop() {
        let Ok(st) = LuaState::new() else { return };
        let res = st.exec_chunk(
            "infinite_loop",
            "local x = 0; while true do x = x + 1 end",
        );
        assert!(res.is_err(), "infinite loop must be stopped by instruction budget");
    }

    #[test]
    fn animal_lua_six_arg_computes_nonzero_damage_and_hp() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = jx_data::DataRoot::open(path) else { return };
        let mut eval = NpcLevelScriptEvaluator::new(&root);
        let params = NpcFormulaParams {
            exp_param: 100.0, exp_p1: 0.0, exp_p2: 10.0, exp_p3: 50.0,
            life_param: 100.0, life_p1: 0.5, life_p2: 20.0, life_p3: 50.0,
            ar_param: 100.0, ar_p1: 0.07, ar_p2: 2.5, ar_p3: 10.0,
            def_param: 100.0, def_p1: 0.1, def_p2: 2.5, def_p3: 10.0,
            min_dmg_param: 100.0, min_dmg_p1: 0.0, min_dmg_p2: 0.0, min_dmg_p3: 0.0,
            max_dmg_param: 100.0, max_dmg_p1: 0.0, max_dmg_p2: 0.0, max_dmg_p3: 0.0,
        };
        let stats = eval.eval_with_series(r"\script\npclevelscript\animal.lua", 1, 14, &params);
        assert!(stats.hp_max > 100, "expected hp_max > 100, got {:?}", stats);
        assert!(stats.min_dmg > 0, "expected min_dmg > 0, got {:?}", stats);
        assert!(stats.max_dmg >= stats.min_dmg && stats.max_dmg > 0, "expected max_dmg > 0, got {:?}", stats);
        assert!(stats.exp > 0, "expected exp > 0, got {:?}", stats);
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
            team: Default::default(),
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
            team: Default::default(),
            world: 53,
            x: 53493,
            y: 95313,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 2;
                s
            },
        };

        let pick = |dialog: Option<LuaDialog>, needle: &str| -> String {
            match dialog {
                Some(LuaDialog::Select { options, .. }) => options
                    .into_iter()
                    .find(|(lbl, _)| lbl.contains(needle))
                    .unwrap_or_else(|| panic!("missing option {needle}"))
                    .1,
                other => panic!("expected Select dialog, got {other:?}"),
            }
        };

        // Step 0: Top-level Võ Sư menu offers Sơ nhập, bán thịt tươi, and học Khinh công
        let o_menu = run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        assert!(matches!(
            o_menu.dialog,
            Some(LuaDialog::Select { ref text, ref options })
                if text.contains("Võ sư")
                    && options.iter().any(|(l, _)| l.contains("Sơ nhập"))
                    && options.iter().any(|(l, _)| l.contains("thịt tươi"))
                    && options.iter().any(|(l, _)| l.contains("Khinh công"))
        ));
        let fly_cb = pick(o_menu.dialog.clone(), "Khinh công");
        let o0 = run_script(&root, &tables, &loaded_worlds, master, &fly_cb, &mut pv).unwrap();
        assert!(matches!(
            o0.dialog,
            Some(LuaDialog::Select { ref options, .. })
                if options.iter().any(|(l, _)| l == "Học") && options.iter().any(|(l, _)| l == "Không học")
        ));
        run_script(&root, &tables, &loaded_worlds, master, "yes", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 0);

        // Give 100 silver -> pay 100, Task(32) becomes 20
        pv.stats.cash = 100;
        run_script(&root, &tables, &loaded_worlds, master, "yes", &mut pv).unwrap();
        assert_eq!(pv.stats.cash, 0);
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 20);

        // Step 1: Kill 50 木桩 -> Task(32) advances to 70
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, stake, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 70);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        run_script(&root, &tables, &loaded_worlds, master, "education_fly", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 80);

        // Step 2: Kill 50 沙袋 -> Task(32) advances to 130
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, sandbag, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 130);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        run_script(&root, &tables, &loaded_worlds, master, "education_fly", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 140);

        // Step 3: Kill 50 木人 -> Martial Master teaches Khinh Công (210, lv 1) and Task(32) = 200
        for _ in 0..50 {
            run_script(&root, &tables, &loaded_worlds, dummy, "OnDeath", &mut pv).unwrap();
        }
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 190);
        run_script(&root, &tables, &loaded_worlds, master, "main", &mut pv).unwrap();
        let fin = run_script(&root, &tables, &loaded_worlds, master, "education_fly", &mut pv).unwrap();
        assert!(fin.skills_changed);
        assert!(fin.messages.iter().any(|m| m == "Chúc mừng bạn học được khinh công!"));
        assert_eq!(pv.stats.have_magic(210), 1);
        assert_eq!(pv.stats.tasks.get(&32).copied().unwrap_or(0), 200);

        // Verify Vĩnh Lạc Trấn Võ Sư opens the exact same "Võ Sư:" dialog via shared template
        let mut pv_yl = ScriptPlayerView {
            team: Default::default(),
            world: 99,
            x: 52160,
            y: 102368,
            stats: CharacterStats::new_wood(&tables),
        };
        let o_yl = run_script(
            &root,
            &tables,
            &loaded_worlds,
            r"\script\西北南区\永乐镇\npc\永乐镇武师.lua",
            "main",
            &mut pv_yl,
        )
        .unwrap();
        assert_eq!(o_yl.dialog, o_menu.dialog);
    }

    #[test]
    fn all_10_sect_masters_run_without_vng_event_errors() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let masters = [
            r"\script\两湖区\天王帮\寝宫\npc\twnpc10\twnpc10.lua",
            r"\script\中原北区\少林派\方丈禅室\npc\路人_方丈玄因.lua",
            r"\script\中原北区\天忍教\天忍教室内3\npc\trnpc09\trnpc09.lua",
            r"\script\中原南区\丐帮\丐帮\npc\路人_何人我.lua",
            r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua",
            r"\script\江南区\五毒教\总寨\npc\路人_教主黑面郎君.lua",
            r"\script\西北北区\昆仑派\正殿\npc\路人_璇玑子.lua",
            r"\script\西南北区\唐门\会客大厅\npc\tmnpc07\tmnpc07.lua",
            r"\script\西南北区\峨嵋派\正殿\npc\emnpc01\emnpc01.lua",
            r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua",
        ];
        for script in masters {
            let mut pv = ScriptPlayerView {
                team: Default::default(),
                world: 189,
                x: 51484,
                y: 101995,
                stats: {
                    let mut s = CharacterStats::new_wood(&tables);
                    s.level = 10;
                    s
                },
            };
            let out = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv)
                .unwrap_or_else(|e| panic!("master {script} failed: {e}"));
            assert!(out.dialog.is_some(), "master {script} produced no dialog");
            if let Some(LuaDialog::Select { options, .. }) = out.dialog {
                // Ensure DailogClass resolved Lua function callbacks (e.g. "oldentence", "common_talk") rather than "no"
                if let Some((_, cb)) = options.iter().find(|(l, _)| l.contains("thỉnh")) {
                    assert!(
                        !cb.is_empty() && cb != "no",
                        "master {script} unresolved callback: {cb}"
                    );
                }
            }
        }
    }

    #[test]
    fn wudu_lv10_sangzhu_accept_and_complete() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let script = r"\script\江南区\五毒教\墨蛛寨\npc\路人_桑珠.lua";

        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 186,
            x: 51111,
            y: 102122,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.series = 1;
                s.level = 10;
                s.faction = "wudu".into();
                s.tasks.insert(10, 10 * 256);
                s
            },
        };

        // 1. Talking to Tang Châu at Lv.10 offers the Lv.10 quest without crashing on nt_getCamp()
        let out_main = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv)
            .expect("Sangzhu main should not fail");
        assert!(
            matches!(out_main.dialog, Some(LuaDialog::Select { ref options, .. }) if options.iter().any(|(_, cb)| cb == "L10_get_yes")),
            "expected Lv.10 quest Say dialog, got {:?}",
            out_main.dialog
        );

        // 2. Accepting sets Task(10) = 10*256 + 10 and records quest note
        let out_acc = run_script(&root, &tables, &loaded_worlds, script, "L10_get_yes", &mut pv)
            .expect("L10_get_yes should not fail");
        assert_eq!(pv.stats.tasks.get(&10).copied(), Some(10 * 256 + 10));
        assert!(out_acc.notes_changed);
        assert!(pv.stats.notes.iter().any(|n| n.contains("Tang Châu")));

        // 3. Handing in 10 spiders ("86") + 10 arsenic ("220") advances via GetItemCount(86) & L10_prise
        pv.stats.event_items.insert("86".into(), 10);
        pv.stats.event_items.insert("220".into(), 1);
        let out_check = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv)
            .expect("Sangzhu hand-in check should not fail");
        assert!(
            matches!(out_check.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "L10_prise"),
            "expected Talk -> L10_prise, got {:?}",
            out_check.dialog
        );

        let out_done = run_script(&root, &tables, &loaded_worlds, script, "L10_prise", &mut pv)
            .expect("L10_prise should not fail");
        assert_eq!(pv.stats.tasks.get(&10).copied(), Some(20 * 256));
        assert!(out_done.skills_changed);
        assert!(pv.stats.have_magic(62) >= 0, "expected skill 62");
        assert!(pv.stats.have_magic(60) >= 0, "expected skill 60");
        assert!(pv.stats.have_magic(67) >= 0, "expected skill 67");
    }

    #[test]
    fn wudu_lv20_la_tieu_that_quy_ondeath_and_handin() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::new();
        let boss_script = r"\script\江南区\罗霄山\罗霄山\npc\战斗_wul20_罗宵七鬼.lua";
        let npc_script = r"\script\江南区\五毒教\银蟾寨\npc\路人_白莹莹.lua";

        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 179,
            x: 57909,
            y: 83279,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 20;
                s.series = 1;
                s.faction = "wudu".into();
                s.tasks.insert(10, 20 * 256 + 10);
                s
            },
        };

        // 7 kills increment event item "85" from 1 to 7 and emit progress messages; 7th kill adds note
        for expected in 1..=7 {
            let out = run_script(&root, &tables, &loaded_worlds, boss_script, "OnDeath", &mut pv)
                .expect("La Tieu That Quy OnDeath should succeed");
            assert_eq!(pv.stats.event_items.get("85").copied(), Some(expected));
            assert!(
                !out.messages.is_empty(),
                "expected Msg2Player on kill {expected}/7"
            );
            if expected == 7 {
                assert!(out.notes_changed, "7th kill should call AddNote");
            }
        }

        // 8th kill must not exceed 7 heads
        let out_extra = run_script(&root, &tables, &loaded_worlds, boss_script, "OnDeath", &mut pv)
            .expect("8th OnDeath should succeed");
        assert_eq!(pv.stats.event_items.get("85").copied(), Some(7));
        assert!(out_extra.messages.is_empty());

        // Returning to Bạch Doanh Doanh with 7/7 heads completes Lv.20 quest
        let out_handin = run_script(&root, &tables, &loaded_worlds, npc_script, "L20_prise", &mut pv)
            .expect("Bai Yingying L20_prise should succeed");
        assert_eq!(pv.stats.tasks.get(&10).copied(), Some(30 * 256));
        assert_eq!(pv.stats.event_items.get("85").copied().unwrap_or(0), 0);
        assert!(out_handin.skills_changed);
    }

    #[test]
    fn all_117_worlds_dialog_npcs_and_callbacks_work() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let slots = crate::world::load_worlds(&root);
        let mut loaded_worlds: HashMap<i32, (i32, i32)> = HashMap::new();
        for s in &slots {
            loaded_worlds.insert(s.id, (50432, 100864));
        }
        let mut total = 0usize;
        let mut lua_err = Vec::new();
        let mut empty_out = Vec::new();
        let mut cb_err = Vec::new();
        let mut seen_scripts: HashSet<String> = HashSet::new();

        for slot in &slots {
            let wid = slot.id;
            let Some(map) = crate::region::load_map(&root, slot) else { continue };
            for npc in &map.npcs {
                if npc.kind != 3 {
                    continue;
                }
                total += 1;
                if npc.script.is_empty() || !seen_scripts.insert(npc.script.clone()) {
                    continue;
                }
                let mut pv = ScriptPlayerView {
                    team: Default::default(),
                    world: wid,
                    x: npc.x,
                    y: npc.y,
                    stats: {
                        let mut s = CharacterStats::new_wood(&tables);
                        s.level = 150;
                        s.cash = 1_000_000;
                        s
                    },
                };
                match run_script(&root, &tables, &loaded_worlds, &npc.script, "main", &mut pv) {
                    Ok(out) => {
                        if out.dialog.is_none()
                            && out.open_shop.is_none()
                            && !out.open_box
                            && !out.open_datau
                            && out.messages.is_empty()
                            && out.warped.is_none()
                        {
                            // Original boatman scripts in these cities comment out Say().
                            let silent_original = matches!(
                                npc.script.as_str(),
                                r"\script\中原北区\汴京\汴京\npc\汴京_码头船夫1对话.lua"
                                    | r"\script\中原北区\汴京\汴京\npc\汴京_码头船夫2对话.lua"
                                    | r"\script\中原北区\汴京\汴京\npc\汴京_码头船夫3对话.lua"
                                    | r"\script\西南南区\大理府\大理府\npc\职能_船夫.lua"
                                    | r"\script\江南区\临安\临安\npc\职能_船夫.lua"
                            );
                            if !silent_original {
                                empty_out.push(format!("[W{wid}] {:?} ({})", npc.name, npc.script));
                            }
                            continue;
                        }
                        let cbs: Vec<String> = match &out.dialog {
                            Some(LuaDialog::Select { options, .. }) => {
                                options.iter().map(|(_, c)| c.clone()).collect()
                            }
                            Some(LuaDialog::Talk { callback, .. }) => vec![callback.clone()],
                            None => Vec::new(),
                        };
                        for (idx, cb) in cbs.iter().enumerate() {
                            let trimmed = cb.trim();
                            if trimmed.is_empty()
                                || matches!(trimmed, "no" | "OnCancel" | "Cancel" | "NoChoice")
                            {
                                continue;
                            }
                            let mut pv2 = pv.clone();
                            match run_script_with_arg(
                                &root,
                                &tables,
                                &loaded_worlds,
                                &npc.script,
                                trimmed,
                                idx as i64,
                                &mut pv2,
                            ) {
                                Err(e) => cb_err.push(format!(
                                    "[W{wid}] {:?} cb={trimmed:?} ({}) -> {e}",
                                    npc.name, npc.script
                                )),
                                Ok(out2) => {
                                    if matches!(wid, 53 | 20 | 99 | 100 | 101 | 174) {
                                        if let Some(LuaDialog::Select { options: opts2, .. }) =
                                            out2.dialog
                                        {
                                            for (idx2, (_, cb2)) in opts2.iter().enumerate() {
                                                let t2 = cb2.trim();
                                                if t2.is_empty()
                                                    || matches!(
                                                        t2,
                                                        "no" | "OnCancel" | "Cancel" | "NoChoice"
                                                    )
                                                {
                                                    continue;
                                                }
                                                let mut pv3 = pv2.clone();
                                                if let Err(e2) = run_script_with_arg(
                                                    &root,
                                                    &tables,
                                                    &loaded_worlds,
                                                    &npc.script,
                                                    t2,
                                                    idx2 as i64,
                                                    &mut pv3,
                                                ) {
                                                    cb_err.push(format!(
                                                        "[W{wid}] {:?} cb={trimmed:?}->{t2:?} ({}) -> {e2}",
                                                        npc.name, npc.script
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        lua_err.push(format!("[W{wid}] {:?} ({}) -> {e}", npc.name, npc.script));
                    }
                }
            }
        }
        assert!(total >= 450, "expected >=450 dialog NPCs across all maps, got {total}");
        assert!(lua_err.is_empty(), "Lua errors in dialog NPCs: {lua_err:#?}");
        assert!(empty_out.is_empty(), "Empty dialog NPCs: {empty_out:#?}");
        assert!(cb_err.is_empty(), "Callback errors in dialog NPCs: {cb_err:#?}");

        // End-to-end check on Ba Lăng Huyện key NPCs: Xa Phu, Chủ Tiệm Tạp Hóa, Thuyền Phu.
        let mk_pv = || ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: {
                let mut s = CharacterStats::new_wood(&tables);
                s.level = 50;
                s.cash = 10_000;
                s
            },
        };

        // 1. Xa Phu warps to Giang Tân Thôn (world 20)
        let xaphu = r"\script\两湖区\巴陵县\npc\巴陵县_驿站车夫对话.lua";
        let mut pv = mk_pv();
        let o1 = run_script(&root, &tables, &loaded_worlds, xaphu, "main", &mut pv).unwrap();
        let town_cb = match o1.dialog {
            Some(LuaDialog::Select { options, .. }) => options
                .into_iter()
                .find(|(l, _)| l.contains("thành thị"))
                .expect("Xa Phu should offer visited cities")
                .1,
            other => panic!("unexpected Xa Phu main dialog: {other:?}"),
        };
        let o2 = run_script_with_arg(&root, &tables, &loaded_worlds, xaphu, &town_cb, 0, &mut pv).unwrap();
        let (giangtan_idx, giangtan_cb) = match o2.dialog {
            Some(LuaDialog::Select { options, .. }) => options
                .into_iter()
                .enumerate()
                .find(|(_, (l, _))| l.contains("Giang Tân"))
                .map(|(i, (_, cb))| (i as i64, cb))
                .expect("Xa Phu should offer Giang Tân Thôn"),
            other => panic!("unexpected Xa Phu town list: {other:?}"),
        };
        let o3 = run_script_with_arg(&root, &tables, &loaded_worlds, xaphu, &giangtan_cb, giangtan_idx, &mut pv).unwrap();
        assert_eq!(o3.warped.map(|(w, _, _)| w), Some(20));
        assert_eq!(pv.world, 20);
        assert_eq!(pv.stats.cash, 9_980);

        // 2. Chủ Tiệm Tạp Hóa opens shop 38
        let taphoa = r"\script\两湖区\巴陵县\npc\巴陵县_杂货店老板对话.lua";
        let mut pv = mk_pv();
        let o1 = run_script(&root, &tables, &loaded_worlds, taphoa, "main", &mut pv).unwrap();
        let shop_cb = match o1.dialog {
            Some(LuaDialog::Select { options, .. }) => options
                .into_iter()
                .find(|(l, _)| l.contains("Giao dịch"))
                .expect("Tạp Hóa should offer Giao dịch")
                .1,
            other => panic!("unexpected Tạp Hóa main dialog: {other:?}"),
        };
        let o2 = run_script_with_arg(&root, &tables, &loaded_worlds, taphoa, &shop_cb, 0, &mut pv).unwrap();
        assert_eq!(o2.open_shop, Some(38));

        // 3. Thuyền Phu sails to Giang Tân Thôn (world 20)
        let thuyenphu = r"\script\两湖区\巴陵县\npc\巴陵县_长江码头船夫对话.lua";
        let mut pv = mk_pv();
        let o1 = run_script(&root, &tables, &loaded_worlds, thuyenphu, "main", &mut pv).unwrap();
        let boat_cb = match o1.dialog {
            Some(LuaDialog::Select { options, .. }) => options
                .into_iter()
                .find(|(l, _)| l.contains("Ngồi thuyền"))
                .expect("Thuyền Phu should offer Ngồi thuyền")
                .1,
            other => panic!("unexpected Thuyền Phu main dialog: {other:?}"),
        };
        let o2 = run_script_with_arg(&root, &tables, &loaded_worlds, thuyenphu, &boat_cb, 0, &mut pv).unwrap();
        let (dest_idx, dest_cb) = match o2.dialog {
            Some(LuaDialog::Select { options, .. }) => options
                .into_iter()
                .enumerate()
                .find(|(_, (l, _))| l.contains("Giang Tân"))
                .map(|(i, (_, cb))| (i as i64, cb))
                .expect("Thuyền Phu should offer Giang Tân Thôn"),
            other => panic!("unexpected Thuyền Phu wharf list: {other:?}"),
        };
        let o3 = run_script_with_arg(&root, &tables, &loaded_worlds, thuyenphu, &dest_cb, dest_idx, &mut pv).unwrap();
        assert_eq!(o3.warped.map(|(w, _, _)| w), Some(20));
        assert_eq!(pv.world, 20);
    }

    #[test]
    fn describe_strips_tags_and_newtask_hoang_kim_apis_work() {
        assert_eq!(
            strip_describe_tags("<#><link=image[0,13]:\\spr\\foo.spr>Mạc Sầu<link>: Xin chào<enter><color=red>Hoàng Kim<color>"),
            "Mạc Sầu: Xin chào\nHoàng Kim"
        );

        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        if !root.exists(r"\script\task\newtask\master\newtaskprize.lua") {
            return;
        }
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::from([(53, (51200, 102400))]);

        // 1. Long Ngũ (dragonfive.lua) opens Sơ nhập / Chính tuyến dialog cleanly
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };
        let o = run_script(
            &root,
            &tables,
            &loaded_worlds,
            r"\script\task\newtask\education\路人_龙五.lua",
            "main",
            &mut pv,
        )
        .expect("Long Ngũ main should run without error");
        match o.dialog {
            Some(LuaDialog::Select { options, .. }) => {
                assert!(!options.is_empty(), "Long Ngũ should show task options");
            }
            other => panic!("unexpected Long Ngũ dialog: {other:?}"),
        }

        // 2. newtaskprize.lua grants gold_id 184 (Kim Phong boots) when Uworld1001 == 50, Chính phái (shaolin -> camp 0)
        pv.stats.faction = "shaolin".into();
        pv.stats.camp = 1;
        pv.stats.tasks.insert(1001, 50);
        let o_prize = run_script(
            &root,
            &tables,
            &loaded_worlds,
            r"\script\task\newtask\master\newtaskprize.lua",
            "prize",
            &mut pv,
        )
        .expect("newtaskprize.prize should run");
        assert_eq!(o_prize.gold_items, vec![184]);
        assert_eq!(pv.stats.tasks.get(&1001).copied(), Some(60));

        // 3. newtaskprize.lua ClearMagicPoint (via RollbackSkill) at Uworld1001 == 190
        pv.stats.tasks.insert(1001, 190);
        pv.stats.skill_points = 0;
        pv.stats.learn_magic(210, 5); // Khinh Công -> preserved
        pv.stats.learn_magic(63, 12); // Độc Sa Chưởng -> refunded
        let o_clear = run_script(
            &root,
            &tables,
            &loaded_worlds,
            r"\script\task\newtask\master\newtaskprize.lua",
            "prize",
            &mut pv,
        )
        .expect("newtaskprize.prize clear should run");
        assert!(o_clear.skills_changed);
        assert_eq!(pv.stats.have_magic(210), 5);
        assert_eq!(pv.stats.have_magic(63), 0);
        assert_eq!(pv.stats.skill_points, 12);
    }
#[test]
    fn collectmeat_pickup_increments_uworld1065_and_consumes_item() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        if !root.exists(r"\script\item\collectmeat.lua") {
            return;
        }
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::from([(53, (51200, 102400))]);
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };
        pv.stats.tasks.insert(1000, 10);

        for expected in 1..=3 {
            let o = run_script_with_arg(
                &root,
                &tables,
                &loaded_worlds,
                r"\script\item\collectmeat.lua",
                "PickUp",
                100 + expected,
                &mut pv,
            )
            .expect("collectmeat PickUp should run");
            assert_eq!(o.return_int, Some(0), "PickUp must return 0 to consume meat");
            assert_eq!(pv.stats.tasks.get(&1065).copied(), Some(expected as i32));
            if expected == 3 {
                assert!(
                    o.messages.iter().any(|m| m.contains("3 miếng thịt tươi")),
                    "expected 3-meat notice, got {:?}",
                    o.messages
                );
            }
        }
    }
#[test]
    fn long_wu_collectmeat_wushi_to_long_wu_flow() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let long_wu = r"\script\task\newtask\education\路人_龙五.lua";
        let master = r"\script\两湖区\巴陵县\npc\巴陵县武师.lua";
        let meat = r"\script\item\collectmeat.lua";
        if !root.exists(long_wu) || !root.exists(master) || !root.exists(meat) {
            return;
        }
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::from([(53, (51200, 102400))]);
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };

        // 1. Accept Sơ nhập from Long Ngũ -> Uworld1000 = 10
        run_script(&root, &tables, &loaded_worlds, long_wu, "Uworld1000_find", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(10));

        // 2. Pick up 3 Thịt tươi -> Uworld1065 = 3
        for idx in 1..=3 {
            let o = run_script_with_arg(&root, &tables, &loaded_worlds, meat, "PickUp", idx, &mut pv).unwrap();
            assert_eq!(o.return_int, Some(0));
        }
        assert_eq!(pv.stats.tasks.get(&1065).copied(), Some(3));

        // 3. Turn in 3 Thịt tươi at Võ Sư (education_wushi -> Uworld1000_end1 -> Uworld1000_wuxing)
        let o_ws = run_script(&root, &tables, &loaded_worlds, master, "education_wushi", &mut pv).unwrap();
        assert!(matches!(
            o_ws.dialog,
            Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_end1"
        ));
        let o_end1 = run_script(&root, &tables, &loaded_worlds, master, "Uworld1000_end1", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1065).copied(), Some(0));
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(30));
        assert!(matches!(
            o_end1.dialog,
            Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_wuxing"
        ));
        let o_wx = run_script(&root, &tables, &loaded_worlds, master, "Uworld1000_wuxing", &mut pv).unwrap();
        assert!(o_wx.skills_changed);
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(40));
        assert!(pv.stats.have_magic(446) >= 0, "Wood character should learn skill 446");

        // 4. Return to Long Ngũ -> Uworld1000 advances 40 -> 50 -> 60
        let o_lw = run_script(&root, &tables, &loaded_worlds, long_wu, "iwantdotask", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(50));
        assert!(matches!(
            o_lw.dialog,
            Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_good2"
        ));
        run_script(&root, &tables, &loaded_worlds, long_wu, "Uworld1000_good2", &mut pv).unwrap();
        run_script(&root, &tables, &loaded_worlds, long_wu, "Uworld1000_high3", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(60));

        // 5. Side quest bán Thịt tươi at Võ Sư
        let o_cm = run_script(&root, &tables, &loaded_worlds, master, "education_collectmeat", &mut pv).unwrap();
        assert!(matches!(
            o_cm.dialog,
            Some(LuaDialog::Select { ref options, .. })
                if options.iter().any(|(_, cb)| cb == "education_givemeat")
                    && options.iter().any(|(_, cb)| cb == "education_havemeat")
        ));
        run_script(&root, &tables, &loaded_worlds, master, "education_givemeat", &mut pv).unwrap();
        let req = pv.stats.tasks.get(&1066).copied().unwrap_or(0);
        assert!((5..=20).contains(&req), "expected 5..=20 meat target, got {req}");
        pv.stats.tasks.insert(1065, req);
        run_script(&root, &tables, &loaded_worlds, master, "education_havemeat", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1065).copied(), Some(0));
        assert_eq!(pv.stats.tasks.get(&1066).copied(), Some(0));
    }

    #[test]
    fn yboss_tboss_zboss_grant_real_items_via_add_item_and_catalog() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let jiaoyu = r"\script\task\newtask\education\jiaoyutasknpc.lua";
        if !root.exists(jiaoyu) {
            return;
        }
        let tables = PlayerTables::load(&root);
        let cat = crate::item::ItemCatalog::load(&root);
        let loaded_worlds = HashMap::from([(53, (51200, 102400))]);
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };
        pv.stats.level = 3;
        pv.stats.tasks.insert(1000, 80);

        // 1. Chủ Dược Điếm (yboss -> Uworld1000_high5): 3 HP potions (1,0,0,2) + 200 EXP, 80 -> 90 -> 100
        let o_y = run_script(&root, &tables, &loaded_worlds, jiaoyu, "yboss", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(90));
        assert!(matches!(
            o_y.dialog,
            Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_high5"
        ));
        let o_y5 = run_script(&root, &tables, &loaded_worlds, jiaoyu, "Uworld1000_high5", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(100));
        assert_eq!(o_y5.added_items.len(), 3);
        let mut next_uid = 5000u32;
        for spec in &o_y5.added_items {
            assert_eq!((spec.genre, spec.detail, spec.particular, spec.level), (1, 0, 0, 2));
            let item = cat
                .make_lua_item(spec.genre, spec.detail, spec.particular, spec.level, spec.series, next_uid)
                .expect("potion (1,0,0,2) must build from ItemCatalog");
            next_uid += 1;
            assert_eq!(item.genre, crate::item::ITEM_GENRE_MEDICINE);
            pv.stats.add_to_bag(item).expect("potion fits in bag");
        }

        // 2. Thợ Rèn (tboss -> Uworld1000_high6): 200 EXP, 100 -> 110 -> 120
        let o_t = run_script(&root, &tables, &loaded_worlds, jiaoyu, "tboss", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(110));
        assert!(matches!(
            o_t.dialog,
            Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_high6"
        ));
        let o_t6 = run_script(&root, &tables, &loaded_worlds, jiaoyu, "Uworld1000_high6", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(120));
        assert!(o_t6.added_items.is_empty());

        // 3. Chủ Tiệm Tạp Hóa (zboss -> Uworld1000_high7): 1 boot (0,5,1,1) + 2 TownPortals (5,0,0,0) + 200 EXP, 120 -> 130 -> 140
        let o_z = run_script(&root, &tables, &loaded_worlds, jiaoyu, "zboss", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(130));
        assert!(matches!(
            o_z.dialog,
            Some(LuaDialog::Select { ref options, .. })
                if options.iter().any(|(_, cb)| cb == "Uworld1000_high7")
        ));
        let o_z7 = run_script(&root, &tables, &loaded_worlds, jiaoyu, "Uworld1000_high7", &mut pv).unwrap();
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(140));
        assert_eq!(o_z7.added_items.len(), 3);
        let mut got_boot = false;
        let mut got_tp = 0usize;
        for spec in &o_z7.added_items {
            let item = cat
                .make_lua_item_with_luck(
                    spec.genre,
                    spec.detail,
                    spec.particular,
                    spec.level,
                    spec.series,
                    spec.luck,
                    next_uid,
                )
                .unwrap_or_else(|| panic!("failed to build AddItem {spec:?}"));
            next_uid += 1;
            if item.genre == crate::item::ITEM_GENRE_EQUIP && item.detail == 5 {
                assert_eq!(item.quality, 1, "zboss boot with luck=20 should be blue");
                assert!(!item.magic.is_empty(), "zboss boot should have magic lines");
                got_boot = true;
            } else if item.genre == crate::item::ITEM_GENRE_TOWNPORTAL {
                got_tp += 1;
            }
            pv.stats.add_to_bag(item).expect("reward fits in bag");
        }
        assert!(got_boot, "expected boot from zboss Uworld1000_high7");
        assert_eq!(got_tp, 2, "expected 2 TownPortals from zboss Uworld1000_high7");

        // 4. Verify magicscript (6,1,131) and questkey (4,0,0) also resolve via make_lua_item
        let ms = cat
            .make_lua_item(6, 1, 131, 1, 0, next_uid)
            .expect("magicscript (6,1,131) must resolve");
        assert_eq!(ms.genre, crate::item::ITEM_GENRE_MAGIC);
        let qk = cat
            .make_lua_item(4, 0, 0, 1, 0, next_uid + 1)
            .expect("questkey (4,0,0) must resolve");
        assert_eq!(qk.genre, crate::item::ITEM_GENRE_QUEST);
    }

    #[test]
    fn wushi_uworld1000_high9_grants_blue_sword_and_amulet() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let jiaoyu = r"\script\task\newtask\education\jiaoyutasknpc.lua";
        if !root.exists(jiaoyu) {
            return;
        }
        let tables = PlayerTables::load(&root);
        let cat = crate::item::ItemCatalog::load(&root);
        let loaded_worlds = HashMap::from([(53, (51200, 102400))]);
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };
        pv.stats.level = 5;
        pv.stats.tasks.insert(1000, 190);

        let o = run_script(&root, &tables, &loaded_worlds, jiaoyu, "Uworld1000_high9", &mut pv)
            .expect("Uworld1000_high9 should run");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(200));
        assert!(o.ver_items.is_empty(), "AddVerItem must route to added_items, not ver_items");
        assert_eq!(o.added_items.len(), 2, "expected 1 sword + 1 amulet");

        let sword_spec = o.added_items[0];
        assert_eq!(
            (sword_spec.genre, sword_spec.detail, sword_spec.particular, sword_spec.level, sword_spec.series, sword_spec.luck),
            (0, 0, 0, 1, 2, 50)
        );
        let sword = cat
            .make_lua_item_with_luck(
                sword_spec.genre,
                sword_spec.detail,
                sword_spec.particular,
                sword_spec.level,
                sword_spec.series,
                sword_spec.luck,
                7001,
            )
            .expect("sword must build from ItemCatalog");
        assert_eq!(sword.genre, crate::item::ITEM_GENRE_EQUIP);
        assert_eq!(sword.detail, 0);
        assert_eq!(sword.quality, 1, "Bảo kiếm must be blue");
        assert!(sword.magic.len() >= 2, "luck=50 sword must have >= 2 magic lines");
        assert_ne!(sword.name, "Bích Thường Phụng Điệp");

        let amulet_spec = o.added_items[1];
        assert_eq!(
            (amulet_spec.genre, amulet_spec.detail, amulet_spec.particular, amulet_spec.level, amulet_spec.series, amulet_spec.luck),
            (0, 4, 1, 1, 0, 60)
        );
        let amulet = cat
            .make_lua_item_with_luck(
                amulet_spec.genre,
                amulet_spec.detail,
                amulet_spec.particular,
                amulet_spec.level,
                amulet_spec.series,
                amulet_spec.luck,
                7002,
            )
            .expect("amulet must build from ItemCatalog");
        assert_eq!(amulet.genre, crate::item::ITEM_GENRE_EQUIP);
        assert_eq!(amulet.detail, 4);
        assert_eq!(amulet.quality, 1, "Dây chuyền must be blue");
        assert!(amulet.magic.len() >= 2, "luck=60 amulet must have >= 2 magic lines");
    }

    #[test]
    fn sect_entry_advances_uworld1000_to_260_and_unlocks_long_wu_next_step() {
        let Ok(root) = DataRoot::open("../../data/server") else {
            return;
        };
        let wudu_guide = r"\script\两湖区\巴陵县\npc\巴陵_职能_五毒散人.lua";
        let long_wu = r"\script\task\newtask\education\路人_龙五.lua";
        let faction_entry = r"\script\Global\faction_entry.lua";
        if !root.exists(wudu_guide) || !root.exists(long_wu) || !root.exists(faction_entry) {
            return;
        }
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::from([(53, (51200, 102400)), (183, (55872, 85536))]);

        // 1. Fresh Lv.10 player at Uworld1000 == 240 joins Wudu via village sect guide -> 260
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };
        pv.stats.level = 10;
        pv.stats.tasks.insert(1000, 240);

        run_script(&root, &tables, &loaded_worlds, wudu_guide, "go", &mut pv)
            .expect("wudu guide go should succeed");
        assert_eq!(pv.stats.faction, "wudu");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(260));

        // Talking to Long Ngũ (iwantdotask) now enters the 260/270 inner/outer lesson branch
        let o_lw = run_script(&root, &tables, &loaded_worlds, long_wu, "iwantdotask", &mut pv)
            .expect("Long Ngũ iwantdotask should succeed");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(270));
        assert!(
            matches!(o_lw.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_good"),
            "expected Uworld1000_good dialog from Long Ngũ, got {:?}",
            o_lw.dialog
        );
        run_script(&root, &tables, &loaded_worlds, long_wu, "Uworld1000_high12", &mut pv)
            .expect("Uworld1000_high12 should succeed");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(280));

        // 2. Already-joined Wudu player stuck at Uworld1000 == 240 talks to Wudu guide -> 250 -> 260
        let mut pv2 = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 51200,
            y: 102400,
            stats: CharacterStats::new_wood(&tables),
        };
        pv2.stats.level = 10;
        pv2.stats.faction = "wudu".to_string();
        pv2.stats.tasks.insert(1000, 240);

        let o_talk = run_script(&root, &tables, &loaded_worlds, wudu_guide, "main", &mut pv2)
            .expect("wudu guide main should succeed");
        assert_eq!(pv2.stats.tasks.get(&1000).copied(), Some(250));
        assert!(
            matches!(o_talk.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "jx_sect_uworld1000_done"),
            "expected jx_sect_uworld1000_done callback, got {:?}",
            o_talk.dialog
        );
        run_script(&root, &tables, &loaded_worlds, wudu_guide, "jx_sect_uworld1000_done", &mut pv2)
            .expect("jx_sect_uworld1000_done should succeed");
        assert_eq!(pv2.stats.tasks.get(&1000).copied(), Some(260));

        // 3. faction_entry.lua helper also advances Uworld1000 240 -> 260
        let mut pv3 = ScriptPlayerView {
            team: Default::default(),
            world: 183,
            x: 55872,
            y: 85536,
            stats: CharacterStats::new_wood(&tables),
        };
        pv3.stats.level = 10;
        pv3.stats.tasks.insert(1000, 240);
        // Verify via a direct call to jx_complete_entry_quest("wudu") in Lua
        run_script_with_arg(&root, &tables, &loaded_worlds, faction_entry, "#jx_complete_entry_quest('wudu')", 0, &mut pv3)
            .expect("jx_complete_entry_quest should succeed");
        assert_eq!(pv3.stats.faction, "wudu");
        assert_eq!(pv3.stats.tasks.get(&1000).copied(), Some(260));
    }

    #[test]
    fn uworld1000_city_chain_300_to_440_end_to_end() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let slots = crate::world::load_worlds(&root);
        let mut loaded_worlds: HashMap<i32, (i32, i32)> = HashMap::new();
        for s in &slots {
            loaded_worlds.insert(s.id, (50432, 100864));
        }

        // Verify the 5 newly added city NPCs are spawned in Biện Kinh (37) and Lâm An (176)
        for (wid, expected_scripts) in [
            (
                37,
                &[
                    r"\script\global\路人_武林盟传人.lua",
                    r"\script\中原北区\汴京\汴京\npc\汴京_铁匠1对话.lua",
                ][..],
            ),
            (
                176,
                &[
                    r"\script\global\路人_武林盟传人.lua",
                    r"\script\江南区\临安\临安\npc\职能_钱庄老板.lua",
                    r"\script\江南区\临安\临安\npc\职能_铁匠.lua",
                ][..],
            ),
        ] {
            let slot = slots.iter().find(|s| s.id == wid).expect("city slot");
            let mut map = crate::region::load_map(&root, slot).expect("city map");
            crate::map_spawns::populate_missing_spawns(std::slice::from_mut(&mut map));
            for script in expected_scripts {
                assert!(
                    map.npcs.iter().any(|n| n.kind == 3 && n.script.eq_ignore_ascii_case(script)),
                    "world {wid} missing autoexec NPC for {script}"
                );
            }
        }

        // Walk a Wudu Lv.20 character through Uworld1000: 300 -> 320 -> 340 -> 360 -> 380 -> 400 -> 420 -> 440
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 37,
            x: 1679 * 32,
            y: 3045 * 32,
            stats: CharacterStats::new_wood(&tables),
        };
        pv.stats.faction = "wudu".into();
        pv.stats.level = 20;
        pv.stats.tasks.insert(1000, 300);

        let tuoba = r"\script\中原北区\汴京\汴京\npc\passerby_tuoba.lua";
        let wlm = r"\script\global\路人_武林盟传人.lua";
        let qianzhuang = r"\script\江南区\临安\临安\npc\职能_钱庄老板.lua";
        let bj_smith = r"\script\中原北区\汴京\汴京\npc\汴京_铁匠1对话.lua";

        // 300 -> 310 -> 320 (Thác Bạt Hoài Xuyên)
        let o1 = run_script(&root, &tables, &loaded_worlds, tuoba, "main", &mut pv).expect("tuoba 300");
        assert!(matches!(o1.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_xfz1"));
        run_script(&root, &tables, &loaded_worlds, tuoba, "Uworld1000_xfz1", &mut pv).expect("xfz1");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(320));

        // 320 -> 330 -> 340 (Thác Bạt Hoài Xuyên)
        let o2 = run_script(&root, &tables, &loaded_worlds, tuoba, "main", &mut pv).expect("tuoba 320");
        assert!(matches!(o2.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_xfz2"));
        run_script(&root, &tables, &loaded_worlds, tuoba, "Uworld1000_xfz2", &mut pv).expect("xfz2");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(340));

        // 340 -> 350 -> 360 (Truyền Nhân Võ Lâm Minh)
        let o3 = run_script(&root, &tables, &loaded_worlds, wlm, "main", &mut pv).expect("wlm 340");
        assert!(matches!(o3.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_goon3"));
        run_script(&root, &tables, &loaded_worlds, wlm, "Uworld1000_goon3", &mut pv).expect("goon3");
        run_script(&root, &tables, &loaded_worlds, wlm, "Uworld1000_queding", &mut pv).expect("queding");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(360));

        // 360 -> 370 -> 380 (Chủ Tiền Trang Lâm An)
        pv.world = 176;
        let o4 = run_script(&root, &tables, &loaded_worlds, qianzhuang, "main", &mut pv).expect("qianzhuang 360");
        assert!(matches!(o4.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_yinpiao"));
        run_script(&root, &tables, &loaded_worlds, qianzhuang, "Uworld1000_yinpiao", &mut pv).expect("yinpiao");
        run_script(&root, &tables, &loaded_worlds, qianzhuang, "Uworld1000_get", &mut pv).expect("get");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(380));

        // 380 -> 390 -> 400 -> 410 -> 420 (Thợ Rèn Biện Kinh)
        pv.world = 37;
        let o5 = run_script(&root, &tables, &loaded_worlds, bj_smith, "main", &mut pv).expect("smith 380");
        let has_edu = matches!(
            o5.dialog,
            Some(LuaDialog::Select { ref options, .. }) if options.iter().any(|(lbl, _)| lbl.contains("Sơ nhập"))
        );
        assert!(has_edu, "expected Sơ nhập option on city blacksmith, got {:?}", o5.dialog);
        run_script(&root, &tables, &loaded_worlds, bj_smith, "education_tiejiang", &mut pv).expect("edu_tj 380");
        let o_rep = run_script(&root, &tables, &loaded_worlds, bj_smith, "Uworld1000_repair", &mut pv).expect("repair");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(400));
        let armor_spec = o_rep
            .added_items
            .iter()
            .find(|it| it.genre == 0 && it.detail == 2)
            .expect("Uworld1000_repair should grant armor");
        assert_eq!(armor_spec.luck, 255);
        assert_eq!(armor_spec.magic_levels, Some([7; 6]));

        run_script(&root, &tables, &loaded_worlds, bj_smith, "education_tiejiang", &mut pv).expect("edu_tj 400");
        run_script(&root, &tables, &loaded_worlds, bj_smith, "Uworld1000_luck1", &mut pv).expect("luck1");
        run_script(&root, &tables, &loaded_worlds, bj_smith, "Uworld1000_luck2", &mut pv).expect("luck2");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(420));

        // 420 -> 430 -> 440 (Thác Bạt Hoài Xuyên grants Túi thư của Long Ngũ)
        let o6 = run_script(&root, &tables, &loaded_worlds, tuoba, "main", &mut pv).expect("tuoba 420");
        assert!(matches!(o6.dialog, Some(LuaDialog::Talk { ref callback, .. }) if callback == "Uworld1000_xfz3"));
        run_script(&root, &tables, &loaded_worlds, tuoba, "Uworld1000_xfz3", &mut pv).expect("xfz3");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(440));
        assert_eq!(pv.stats.tasks.get(&189).copied(), Some(10));

        // Use Túi thư của Long Ngũ (6,1,131 -> pack.lua): consumes pack (return 0), grants Thư Tà phái (6,1,134), Uworld1000 -> 1000
        let pack = r"\script\item\pack.lua";
        let o_pack = run_script(&root, &tables, &loaded_worlds, pack, "main", &mut pv).expect("pack.lua");
        assert_eq!(o_pack.return_int, Some(0), "pack.lua should return 0 to consume item");
        assert_eq!(pv.stats.tasks.get(&1000).copied(), Some(1000));
        assert_eq!(pv.stats.tasks.get(&189).copied(), Some(20));
        assert!(
            o_pack.added_items.iter().any(|it| it.genre == 6 && it.detail == 1 && it.particular == 134),
            "expected Thư Tà phái (6,1,134) from pack.lua, got {:?}",
            o_pack.added_items
        );

        // Calling pack.lua again when Uworld189 != 10 returns 1 (keep item, do not consume)
        let o_pack_noop = run_script(&root, &tables, &loaded_worlds, pack, "main", &mut pv).expect("pack.lua noop");
        assert_eq!(o_pack_noop.return_int, Some(1));

        // Use Thư Tà phái (6,1,134 -> letter2.lua): opens Describe dialog and starts Uworld1003 = 10
        let letter2 = r"\script\item\letter2.lua";
        let o_l2 = run_script(&root, &tables, &loaded_worlds, letter2, "main", &mut pv).expect("letter2.lua");
        assert_eq!(o_l2.return_int, Some(0));
        assert_eq!(pv.stats.tasks.get(&189).copied(), Some(30));
        assert_eq!(pv.stats.tasks.get(&1003).copied(), Some(10));
        assert!(matches!(o_l2.dialog, Some(LuaDialog::Select { .. })));
        assert!(
            o_l2.messages.iter().any(|m| m.contains("Chu Tiên Trấn") && m.contains("Vân Nhi")),
            "expected Msg2Player hint from letter2.lua, got {:?}",
            o_l2.messages
        );
    }

    #[test]
    fn partner_get_cur_partner_reports_no_summoned_companion() {
        let Some(base) = server_data() else { return };
        let tables = PlayerTables::load(&base);
        let dir = std::env::temp_dir().join(format!("jx_partner_lua_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("script")).unwrap();
        std::fs::write(
            dir.join("script").join("partner_probe.lua"),
            "function main()\n\
             local idx, state = PARTNER_GetCurPartner()\n\
             Msg2Player(tostring(idx)..\" \"..tostring(state)..\" \"..tostring(PARTNER_GetSettingIdx(idx)))\n\
             end\n",
        )
        .unwrap();
        let root = DataRoot::open(&dir).unwrap();
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
        };
        let out = match run_script(&root, &tables, &HashMap::new(), r"\script\partner_probe.lua", "main", &mut pv) {
            Ok(o) => o,
            Err(e) if e.contains("cannot load Lua") => return,
            Err(e) => panic!("{e}"),
        };
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out.messages, vec!["0 0 0".to_string()]);
    }

    #[test]
    fn activity_functionlib_loads_lib_table() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 0,
            y: 0,
            stats: CharacterStats::new_wood(&tables),
        };
        let out = run_script(
            &root,
            &tables,
            &HashMap::new(),
            r"\script\activitysys\functionlib.lua",
            "main",
            &mut pv,
        );
        assert!(out.is_ok(), "functionlib.lua should load: {out:?}");
    }

    #[test]
    fn baling_grocery_opens_dailog_class_dialog() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (50432, 100864));
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: CharacterStats::new_wood(&tables),
        };
        let script = r"\script\两湖区\巴陵县\npc\巴陵县_杂货店老板对话.lua";
        let out = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv)
            .expect("Ba Lang grocery dialog should load real DailogClass");
        let trade_cb = match out.dialog {
            Some(LuaDialog::Select { text, options }) => {
                assert!(!text.is_empty(), "expected grocery greeting, got {text:?}");
                options
                    .into_iter()
                    .find(|(lbl, _)| lbl.contains("Giao"))
                    .unwrap_or_else(|| panic!("expected trade option, got dialog without Giao"))
                    .1
            }
            other => panic!("unexpected grocery dialog: {other:?}"),
        };
        let shop = run_script_with_arg(&root, &tables, &loaded_worlds, script, &trade_cb, 0, &mut pv)
            .expect("grocery trade callback should run");
        assert_eq!(shop.open_shop, Some(38));
    }

    #[test]
    fn baling_blacksmith_opens_task_say_dialog() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (50432, 100864));
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 50432,
            y: 100864,
            stats: CharacterStats::new_wood(&tables),
        };
        let script = r"\script\两湖区\巴陵县\npc\巴陵县_铁匠对话.lua";
        let out = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv)
            .expect("Ba Lang blacksmith dialog should run through task_string.lua");
        match out.dialog {
            Some(LuaDialog::Select { text, options }) => {
                assert!(
                    text.contains("Thiên Vương") || text.contains("thợ rèn") || !text.is_empty(),
                    "expected blacksmith greeting, got {text:?}"
                );
                assert!(
                    options.iter().any(|(lbl, cb)| lbl.contains("Giao") || cb == "yes"),
                    "expected trade option, got {options:?}"
                );
            }
            other => panic!("expected Select dialog, got {other:?}"),
        }
    }

    /// `repute_head.lua` must win over the stub of the prelude, or reputation opens no quest.
    #[test]
    fn reputation_opens_the_quest_that_asks_for_it() {
        let Some(root) = server_data() else { return };
        let script = r"\script\中原北区\汴京\汴京\npc\汴京_路人15刘员外对话.lua";
        if !root.exists(script) {
            return;
        }
        let tables = PlayerTables::load(&root);
        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 90;
        stats.tasks.insert(30, 127);
        let mut pv = ScriptPlayerView { team: Default::default(), world: 37, x: 0, y: 0, stats };
        let mut offered = |repute: i32| {
            pv.stats.add_repute(repute);
            let out = run_script(&root, &tables, &HashMap::new(), script, "main", &mut pv).expect("main should run");
            matches!(out.dialog, Some(LuaDialog::Talk { callback, .. }) if callback == "Uworld127_step1")
        };
        assert!(!offered(239));
        assert!(offered(1), "240 is reputation level 5");
    }

    #[test]
    fn clear_skill_island_full_flow() {
        let Some(root) = server_data() else { return };
        if !root.exists(r"\script\global\特殊用地\梦境\npc\路人_叛僧.lua") {
            return;
        }
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(1, (1557 * 32, 3112 * 32));
        loaded_worlds.insert(242, (1615 * 32, 3200 * 32));

        let mut stats = CharacterStats::new_wood(&tables);
        stats.level = 60;
        stats.faction = "wudu".into();
        stats.camp = 2;
        stats.cur_camp = 2;
        stats.rev_pos = (1, 1);
        // Simulate allocated stats on top of Wood base (20, 35, 20, 25)
        stats.attr_points = 100;
        stats.add_stat(StatKind::Strength, 30, &tables).unwrap();
        stats.add_stat(StatKind::Dexterity, 20, &tables).unwrap();
        stats.add_stat(StatKind::Vitality, 40, &tables).unwrap();
        stats.add_stat(StatKind::Energy, 10, &tables).unwrap();
        assert_eq!(stats.attr_points, 0);
        let life_before_clear = stats.life_max;
        let mana_before_clear = stats.mana_max;

        // Learned skills: Khinh Công (210) lv5 + Độc Sa Chưởng (63) lv15 + Ngũ Độc Chưởng Pháp (64) lv10
        stats.learn_magic(210, 5);
        stats.learn_magic(63, 15);
        stats.learn_magic(64, 10);
        stats.skill_points = 3;

        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 1,
            x: 1557 * 32,
            y: 3112 * 32,
            stats,
        };

        // 1. Enter Đảo Tẩy Tủy from Phượng Tường (city index 1) via free pass
        let clearhole = r"\script\missions\clearskill\clearhole.lua";
        pv.stats.task_temps.insert(101, 1);
        let o_enter = run_script(
            &root,
            &tables,
            &loaded_worlds,
            clearhole,
            "CSP_FreeEnterClearMap",
            &mut pv,
        )
        .expect("CSP_FreeEnterClearMap should run");
        assert_eq!(pv.world, 242);
        assert!(pv.stats.disabled_use_town_p);
        assert_eq!(pv.stats.rev_pos, (242, 1));
        assert_eq!(pv.stats.tasks.get(&204).copied(), Some(1));
        assert_eq!(pv.stats.tasks.get(&205).copied(), Some(1));
        assert_eq!(o_enter.warped, Some((242, 1615 * 32, 3200 * 32)));

        // 2. Talk to Thích Minh (路人_叛僧.lua) — must pass CSP_CheckValid()
        let monk = r"\script\global\特殊用地\梦境\npc\路人_叛僧.lua";
        let o_monk = run_script(&root, &tables, &loaded_worlds, monk, "main", &mut pv)
            .expect("monk main should run");
        match o_monk.dialog {
            Some(LuaDialog::Select { options, .. }) => {
                assert!(
                    options.iter().any(|(_, cb)| cb == "DoClearSkill"),
                    "expected DoClearSkill option, got {options:?}"
                );
                assert!(
                    options.iter().any(|(_, cb)| cb == "DoClearProp"),
                    "expected DoClearProp option, got {options:?}"
                );
            }
            other => panic!("expected Select dialog from Thích Minh, got {other:?}"),
        }

        // 3. Clear skills: refunds 15 + 10 = 25 points, preserves Khinh Công (210) lv5,
        // keeps 63 & 64 learned at level 0 so player can immediately add_skill again.
        let o_skill = run_script(&root, &tables, &loaded_worlds, monk, "DoClearSkillCore", &mut pv)
            .expect("DoClearSkillCore should run");
        assert!(o_skill.skills_changed);
        assert_eq!(pv.stats.skill_points, 3 + 25);
        assert_eq!(pv.stats.have_magic(210), 5);
        assert_eq!(pv.stats.have_magic(63), 0);
        assert_eq!(pv.stats.have_magic(64), 0);
        assert_eq!(pv.stats.add_skill(63, &tables), Ok(1));

        // 4. Clear attributes: resets Wood stats back to (20, 35, 20, 25), refunds 100 attr_points,
        // and lowers life_max / mana_max accordingly.
        run_script(&root, &tables, &loaded_worlds, monk, "DoClearPropCore", &mut pv)
            .expect("DoClearPropCore should run");
        assert_eq!(pv.stats.strength, 20);
        assert_eq!(pv.stats.dexterity, 35);
        assert_eq!(pv.stats.vitality, 20);
        assert_eq!(pv.stats.energy, 25);
        assert_eq!(pv.stats.attr_points, 100);
        assert!(pv.stats.life_max < life_before_clear);
        assert!(pv.stats.mana_max < mana_before_clear);

        // 5. Leave Đảo Tẩy Tủy: warps back to Phượng Tường (1), re-enables Town Portal,
        // restores rev_pos (1, 1), and increments free clear count Task(144).
        let o_leave = run_script(&root, &tables, &loaded_worlds, monk, "LeaveHere_yes", &mut pv)
            .expect("LeaveHere_yes should run");
        assert_eq!(pv.world, 1);
        assert!(!pv.stats.disabled_use_town_p);
        assert_eq!(pv.stats.rev_pos, (1, 1));
        assert_eq!(pv.stats.tasks.get(&144).copied(), Some(1));
        assert_eq!(o_leave.warped, Some((1, 1557 * 32, 3112 * 32)));
    }

    #[test]
    fn all_seven_city_stations_offer_clear_skill_island() {
        let Some(root) = server_data() else { return };
        let tables = PlayerTables::load(&root);
        let cities: &[(i32, i32, &str)] = &[
            (1, 242, r"\script\西北南区\凤翔\职能npc\西北南区-凤翔府-驿站车夫对话.lua"),
            (11, 243, r"\script\西南北区\成都\成都\职能npc\西南北区-成都府--驿站车夫对话.lua"),
            (162, 244, r"\script\西南南区\大理府\大理府\npc\职能_车夫.lua"),
            (37, 245, r"\script\中原北区\汴京\汴京\npc\汴京_驿站车夫对话.lua"),
            (78, 246, r"\script\中原南区\襄阳\襄阳\npc\襄阳_驿站车夫对话.lua"),
            (80, 247, r"\script\中原南区\扬州\npc\扬州_驿站车夫对话.lua"),
            (176, 248, r"\script\江南区\临安\临安\npc\职能_车夫.lua"),
        ];
        let mut loaded_worlds = HashMap::new();
        for &(city_w, island_w, _) in cities {
            loaded_worlds.insert(city_w, (1600 * 32, 3200 * 32));
            loaded_worlds.insert(island_w, (1615 * 32, 3200 * 32));
        }

        for &(city_w, expected_island_w, script) in cities {
            let mut stats = CharacterStats::new_wood(&tables);
            stats.level = 55;
            stats.faction = "wudu".into();
            stats.camp = 2;
            stats.cur_camp = 2;
            let mut pv = ScriptPlayerView {
                team: Default::default(),
                world: city_w,
                x: 1600 * 32,
                y: 3200 * 32,
                stats,
            };

            let o_main = run_script(&root, &tables, &loaded_worlds, script, "main", &mut pv)
                .unwrap_or_else(|e| panic!("city {city_w} ({script}) main failed: {e}"));
            match o_main.dialog {
                Some(LuaDialog::Select { options, .. }) => {
                    assert!(
                        options.iter().any(|(_, cb)| cb == "GotoClearSkillMap"),
                        "city {city_w} ({script}) missing GotoClearSkillMap in {options:?}"
                    );
                    assert!(
                        !options.iter().any(|(lbl, _)| lbl.contains("Chiến Long Động") || lbl.contains("ác Lang Cốc")),
                        "city {city_w} ({script}) still exposes unported options: {options:?}"
                    );
                }
                other => panic!("city {city_w} ({script}) expected Select dialog, got {other:?}"),
            }

            let o_goto = run_script(
                &root,
                &tables,
                &loaded_worlds,
                script,
                "GotoClearSkillMap",
                &mut pv,
            )
            .unwrap_or_else(|e| panic!("city {city_w} GotoClearSkillMap failed: {e}"));
            match o_goto.dialog {
                Some(LuaDialog::Select { options, .. }) => {
                    assert!(
                        options.iter().any(|(_, cb)| cb == "CSP_FreeEnterClearMap"),
                        "city {city_w} GotoClearSkillMap did not offer CSP_FreeEnterClearMap: {options:?}"
                    );
                }
                other => panic!("city {city_w} GotoClearSkillMap expected Select, got {other:?}"),
            }

            let o_enter = run_script(
                &root,
                &tables,
                &loaded_worlds,
                script,
                "CSP_FreeEnterClearMap",
                &mut pv,
            )
            .unwrap_or_else(|e| panic!("city {city_w} CSP_FreeEnterClearMap failed: {e}"));
            assert_eq!(
                pv.world, expected_island_w,
                "city {city_w} should warp to island {expected_island_w}, got {}",
                pv.world
            );
            assert_eq!(o_enter.warped, Some((expected_island_w, 1615 * 32, 3200 * 32)));
        }
    }

    #[test]
    fn get_price_to_waypoint_allows_same_station_and_waypoint_id() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (100, 100));
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 100,
            y: 100,
            stats: CharacterStats::new_wood(&tables),
        };
        let expected = travel_price_allow_same(&root, "WayPointPrice.txt", 1, 1);
        assert!(expected > 0, "WayPointPrice.txt (1,1) should be positive");
        let script = r#"
function main()
    SetTask(9001, GetPrice2WayPoint(1, 1))
    SetTask(9002, GetPrice2Station(1, 1))
end
"#;
        let st = LuaState::new().expect("lua state");
        register_jx_api(&st);
        run_loaded_script(&st, &root, &tables, &loaded_worlds, "test_wp_price", script, "main", 0, &mut pv, true).unwrap();
        assert_eq!(pv.stats.tasks.get(&9001).copied(), Some(expected));
        assert_eq!(pv.stats.tasks.get(&9002).copied(), Some(0));
    }

    #[test]
    fn use_town_portal_and_return_from_portal_match_jx_linux_y() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
        let Ok(root) = DataRoot::open(path) else { return };
        let tables = PlayerTables::load(&root);
        let mut loaded_worlds = HashMap::new();
        loaded_worlds.insert(53, (100, 100));
        loaded_worlds.insert(195, (100, 100));
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 195,
            x: 12345,
            y: 67890,
            stats: CharacterStats::new_wood(&tables),
        };
        pv.stats.rev_pos = (53, 19);
        pv.stats.fight_state = 1;

        let script = r#"
function go_town()
    UseTownPortal()
end
function go_back()
    ReturnFromPortal()
end
"#;
        let st = LuaState::new().expect("lua state");
        register_jx_api(&st);
        let o1 = run_loaded_script(&st, &root, &tables, &loaded_worlds, "test_portal", script, "go_town", 0, &mut pv, true).unwrap();
        assert_eq!(o1.warped.map(|(w, _, _)| w), Some(53));
        assert_eq!(pv.stats.fight_state, 0);
        assert_eq!(
            pv.stats.portal_pos,
            Some(crate::player::PortalPos {
                world: 195,
                x: 12345,
                y: 67890,
                remaining_frames: crate::player::TOWN_PORTAL_TIME_FRAMES,
            })
        );

        let o2 = run_loaded_script(&st, &root, &tables, &loaded_worlds, "test_portal", script, "go_back", 0, &mut pv, false).unwrap();
        assert_eq!(o2.warped, Some((195, 12345, 67890)));
        assert_eq!(pv.world, 195);
        assert_eq!(pv.x, 12345);
        assert_eq!(pv.y, 67890);
        assert_eq!(pv.stats.fight_state, 1);
        assert_eq!(pv.stats.portal_pos, None);

        // Expired portal_pos must not warp.
        pv.stats.portal_pos = Some(crate::player::PortalPos {
            world: 195,
            x: 111,
            y: 222,
            remaining_frames: 1,
        });
        pv.stats.tick_skill_states();
        assert_eq!(pv.stats.portal_pos, None);
        let o3 = run_loaded_script(&st, &root, &tables, &loaded_worlds, "test_portal", script, "go_back", 0, &mut pv, false).unwrap();
        assert_eq!(o3.warped, None);
    }

    #[test]
    fn player_timer_mission_and_missing_lua_apis_work() {
        let root_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("server");
        if !root_dir.exists() {
            return;
        }
        let root = DataRoot::open(&root_dir).expect("open data/server");
        let tables = PlayerTables::load(&root);
        let loaded_worlds = HashMap::from([(53, (1600 * 32, 3200 * 32))]);
        let mut stats = CharacterStats::new_wood(&tables);
        stats.life = 1;
        stats.mana = 1;
        stats.stamina = 1;
        let base_attr = stats.attr_points;
        let mut pv = ScriptPlayerView {
            team: Default::default(),
            world: 53,
            x: 1600 * 32,
            y: 3200 * 32,
            stats,
        };

        let mut ms = MissionSnapshot {
            mission_id: 10,
            values: vec![0; 10],
            strings: HashMap::new(),
            members: vec![(1, 111, 1), (2, 222, 2), (3, 333, 1)],
            timers: vec![(20, 180)],
        };
        ms.values[2] = 77;
        ms.strings.insert(1, "tong_kim".into());
        let snap = LuaWorldSnapshot {
            player_count: 9,
            server_name: "TestServer".into(),
            self_player_id: 222,
            missions: HashMap::from([((53, 10), ms)]),
            world_mission_values: HashMap::new(),
            world_mission_strings: HashMap::new(),
        };
        let _guard = push_world_snapshot(snap);

        let st = LuaState::new().expect("lua state");
        register_jx_api(&st);
        let src = r#"
function main()
    SetTimer(180, 1)
    assert(GetTimerId() == 1)
    assert(GetRestTime() == 180)
    assert(GetRestTime(1) == 180)
    assert(GetRestTime(2) == 0)

    RestoreLife()
    RestoreMana()
    RestoreStamina()
    AddProp(5)
    SetLogoutRV(1)
    SetDeathScript("\\script\\death.lua")
    PutMessage("hello_banner")

    local px, py, pw = GetPos()
    assert(px == 51200 and py == 102400 and pw == 53)
    assert(GetPlayerCount() == 9)
    assert(GetServerName() == "TestServer")

    AddNpc(100, 10, 53, 1000, 2000, 0, 1, "Boss")
    DelNpc(55)
    RevivalAllNpc()
    SetNpcCurCamp(55, 2)
    SetNpcScript(55, "\\script\\npc.lua")

    OpenMission(10)
    SetMissionV(2, 88, 10)
    assert(GetMissionV(2, 10) == 77)
    SetMissionS(1, "abc", 10)
    assert(GetMissionS(1, 10) == "tong_kim")
    StartMissionTimer(10, 20, 90)
    assert(GetMSRestTime(10, 20) == 180)
    AddMSPlayer(10, 1)
    assert(GetMSPlayerCount(10, 0) == 3)
    assert(GetMSPlayerCount(10, 1) == 2)
    local idx, pid = GetNextPlayer(10, 0, 1)
    assert(idx == 1 and pid == 111)
    local idx2, pid2 = GetNextPlayer(10, idx, 1)
    assert(idx2 == 3 and pid2 == 333)
    assert(PIdx2MSDIdx(10, 222) == 2)
    assert(MSDIdx2PIdx(10, 2) == 222)
    Msg2MSAll(10, "all")
    Msg2MSGroup(10, "grp", 1)
    CloseMission(10)
    StopTimer()
    assert(GetTimerId() == 0 and GetRestTime() == 0)
end
"#;
        let mut ctx = ScriptCtx {
            lib: lua_lib().expect("lib"),
            root: &root,
            tables: &tables,
            loaded_worlds: &loaded_worlds,
            included: HashSet::new(),
            tab_files: HashMap::new(),
            player: &mut pv,
            outcome: ScriptOutcome::default(),
            str_stack: Vec::new(),
        };
        unsafe {
            let lib = ctx.lib;
            (lib.pushlightuserdata)(st.ptr, &mut ctx as *mut _ as *mut c_void);
            (lib.setglobal)(st.ptr, CTX_GLOBAL.as_ptr() as *const c_char);
            st.exec_chunk("test_timer_mission", src).expect("load chunk");
            let rc = (lib.getglobal)(st.ptr, b"main\0".as_ptr() as *const c_char);
            let _ = rc;
            let call_rc = (lib.pcallk)(st.ptr, 0, 0, 0, 0, ptr::null());
            if call_rc != 0 {
                panic!("lua error: {}", pop_err(lib, st.ptr));
            }
        }
        assert_eq!(ctx.player.stats.life, ctx.player.stats.life_max);
        assert_eq!(ctx.player.stats.mana, ctx.player.stats.mana_max);
        assert_eq!(ctx.player.stats.stamina, ctx.player.stats.stamina_max);
        assert_eq!(ctx.player.stats.attr_points, base_attr + 5);
        assert!(ctx.player.stats.logout_rv);
        assert_eq!(ctx.player.stats.death_script, r"\script\death.lua");
        assert!(ctx.outcome.timer_changed);
        assert_eq!(ctx.outcome.put_messages, vec!["hello_banner".to_string()]);
        assert_eq!(ctx.outcome.npc_ops.len(), 5);
        assert_eq!(ctx.outcome.mission_ops.len(), 8);
    }

    #[test]
    fn scan_scripts_reports_unregistered_original_lua_calls() {
        let repo = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let lua_list_path = repo.join("re").join("dump").join("lua_functions.txt");
        let scripts_dir = repo.join("data").join("server").join("script").join("missions");
        if !lua_list_path.exists() || !scripts_dir.exists() {
            return;
        }
        let known_orig: HashSet<String> = std::fs::read_to_string(&lua_list_path)
            .expect("read lua_functions.txt")
            .lines()
            .filter_map(|l| l.split('\t').nth(1).map(str::to_string))
            .collect();

        let self_src = std::fs::read_to_string(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join("lua_vm.rs"),
        )
        .expect("read lua_vm.rs");
        let mut registered: HashSet<String> = HashSet::new();
        if let Some(start) = self_src.find("fn register_jx_api") {
            let tail = &self_src[start..];
            if let Some(end) = tail.find("];") {
                let block = &tail[..end];
                for part in block.split("(\"") {
                    if let Some((name, _)) = part.split_once("\",") {
                        if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                            registered.insert(name.to_string());
                        }
                    }
                }
            }
        }

        let mut stack = vec![scripts_dir];
        let mut missing_counts: HashMap<String, usize> = HashMap::new();
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for ent in entries.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|s| s.to_str()) == Some("lua") {
                    let bytes = std::fs::read(&p).unwrap_or_default();
                    let text = String::from_utf8_lossy(&bytes);
                    let chars: Vec<char> = text.chars().collect();
                    let mut i = 0;
                    while i < chars.len() {
                        if chars[i].is_ascii_alphabetic() || chars[i] == '_' {
                            let s = i;
                            while i < chars.len()
                                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
                            {
                                i += 1;
                            }
                            let word: String = chars[s..i].iter().collect();
                            let mut j = i;
                            while j < chars.len() && chars[j] == ' ' {
                                j += 1;
                            }
                            if j < chars.len()
                                && chars[j] == '('
                                && known_orig.contains(&word)
                                && !registered.contains(&word)
                            {
                                *missing_counts.entry(word).or_insert(0) += 1;
                            }
                        } else {
                            i += 1;
                        }
                    }
                }
            }
        }

        let mut missing: Vec<(String, usize)> = missing_counts.into_iter().collect();
        missing.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        println!(
            "script/missions scan: {} registered, {} missing original Lua APIs called",
            registered.len(),
            missing.len()
        );
        for (name, cnt) in missing.iter().take(25) {
            println!("  MISSING {name}: {cnt} calls");
        }
        // Assert core timer & mission APIs are all registered.
        for req in [
            "SetTimer",
            "StopTimer",
            "GetRestTime",
            "GetTimerId",
            "OpenMission",
            "CloseMission",
            "RunMission",
            "StartMissionTimer",
            "StopMissionTimer",
            "GetMissionV",
            "SetMissionV",
            "AddMSPlayer",
            "GetNextPlayer",
            "GetMSPlayerCount",
            "Msg2MSAll",
        ] {
            assert!(registered.contains(req), "{req} should be registered");
        }
    }
}
