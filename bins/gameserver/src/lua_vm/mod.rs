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
        ("IncludeForRegionVer", cb_noop_zero),
        ("GetMasterTaskState", cb_noop_zero),
        ("IsArenaBegin", cb_noop_zero),
        ("BT_LeaveBattle", cb_noop_zero),
        ("BT_SetType2Task", cb_noop_zero),
        ("BT_GetGameData", cb_noop_zero),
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
mod tests;
