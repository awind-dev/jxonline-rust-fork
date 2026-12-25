//! Khảm nạm: the item table of `KScriptEnchaser` and the item API that its scripts call.
//!
//! The rules, prices and chances are in `script/item/compound/*.lua` and
//! `script/item/itemvalue/*.lua`. The scripts change a [`Bench`], not the player: the caller
//! takes the result into the bag in one step.

use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use jx_data::IniFile;

use super::*;
use crate::item::{ItemCatalog, ItemInstance, ITEM_GENRE_EQUIP, QUALITY_PURPLE};

/// Items of the `004` tables; no older version exists here.
const ITEM_VERSION: i64 = 4;

/// `EQUIP_UPGRADE_TYPE` without the last one (Bạch Kim).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnchaseType {
    Refine = 0,
    UpgradeStone = 1,
    UpgradeOre = 2,
    Distill = 3,
    Forge = 4,
    Enchase = 5,
}

impl EnchaseType {
    pub fn from_id(id: u8) -> Option<Self> {
        use EnchaseType::*;
        [Refine, UpgradeStone, UpgradeOre, Distill, Forge, Enchase].into_iter().find(|t| *t as u8 == id)
    }

    /// Keys of `[ResScheme_1]` for each place on the table, in the order of the request.
    fn places(self) -> &'static [&'static str] {
        match self {
            Self::Refine => &["CompoundCryolite_Ring", "CompoundCryolite_Necklace", "CompoundCryolite_Pendant"],
            Self::UpgradeStone => &["UpgradeCryolite"; 3],
            Self::UpgradeOre => &["UpgradePropMine"; 3],
            Self::Distill => &["Distill_Equip", "Distill_Cryolite", "Distill_OrgMine"],
            Self::Forge => &["Forge_Equip", "Forge_Cryolite"],
            Self::Enchase => &["Enchase_Equip", "Enchase_Cryolite", "Enchase_PropMine"],
        }
    }

    fn extra_place(self) -> Option<&'static str> {
        match self {
            Self::Distill => Some("Distill_EnhanceItem"),
            Self::Enchase => Some("Enchase_EnhanceItem"),
            _ => None,
        }
    }
}

/// `FOUNDRY_RESULT_TYPE`, as `compound_header.lua` names them.
pub const RESULT_UNKNOWN: i32 = -1;
pub const RESULT_SUCCEED: i32 = 0;
pub const RESULT_LACK_RESOURCE: i32 = 4;
pub const RESULT_LEVEL_ERROR: i32 = 5;
pub const RESULT_SERIES_ERROR: i32 = 7;
pub const RESULT_RULE_ERROR: i32 = 8;

/// Most extra items in one request (`c2sFoundryRequest`).
pub const MAX_EXTRA: usize = 8;

/// Quality as the scripts count it: 0 white or blue, 1 Hoàng Kim, 2 purple.
fn script_quality(item: &ItemInstance) -> i64 {
    match item.quality {
        2 => 1,
        QUALITY_PURPLE => 2,
        _ => 0,
    }
}

/// `KFoundryTollgate` (`0x08164d30`-`0x081673b0`): which item may lie on which place.
pub struct EnchaseRules(IniFile);

impl EnchaseRules {
    pub fn load(root: &DataRoot) -> Result<Self, String> {
        root.read_text(r"\settings\item\foundryresdemand.ini")
            .map(|t| Self(IniFile::parse(&t)))
            .map_err(|e| format!("foundryresdemand.ini: {e}"))
    }

    /// `KFoundryTollgate::IsAccord` (`0x08164d30`).
    fn fits(&self, place: &str, item: &ItemInstance) -> bool {
        let kinds = self.0.get("ResScheme_1", place).unwrap_or_default();
        kinds.split(',').map(str::trim).filter(|k| !k.is_empty()).any(|kind| {
            (1..)
                .map(|i| format!("{kind}_{i}"))
                .take_while(|sec| self.0.get(sec, "Genre").is_some())
                .any(|sec| {
                    let is = |key: &str, have: i64| {
                        let want = self.0.get_int(&sec, key, -1);
                        want == -1 || i64::from(want) == have
                    };
                    is("Genre", item.genre.into())
                        && is("Quality", script_quality(item))
                        && is("DetailType", item.detail.into())
                        && is("PtcType", item.particular.into())
                        && (item.count <= 1 || self.0.get_int(&sec, "Stackable", 0) != 0)
                })
        })
    }

    /// `KFoundryTollgate::MatchRule` (`0x08164e30`). The original does not check the extra
    /// items here, only its client does; a wrong one would be lost, so it is refused.
    pub fn check(&self, kind: EnchaseType, main: &[ItemInstance], extra: &[ItemInstance]) -> Result<(), i32> {
        let places = kind.places();
        if main.len() < places.len() {
            return Err(RESULT_LACK_RESOURCE);
        }
        if main.len() > places.len()
            || extra.len() > MAX_EXTRA
            || !places.iter().zip(main).all(|(place, item)| self.fits(place, item))
            || !extra.iter().all(|item| kind.extra_place().is_some_and(|place| self.fits(place, item)))
        {
            return Err(RESULT_RULE_ERROR);
        }
        match kind {
            EnchaseType::UpgradeStone | EnchaseType::UpgradeOre if main.iter().any(|i| i.level != main[0].level) => {
                Err(RESULT_LEVEL_ERROR)
            }
            // The ores of the hidden lines (even slots) carry an element.
            EnchaseType::Distill | EnchaseType::Enchase
                if matches!(main[2].particular, 150 | 152 | 154 | 201 | 203 | 205)
                    && main[2].series != main[0].series =>
            {
                Err(RESULT_SERIES_ERROR)
            }
            _ => Ok(()),
        }
    }
}

/// The items on the table. A script knows an item by its place in `items`, counted from 1.
pub(super) struct Bench<'a> {
    catalog: &'a ItemCatalog,
    next_uid: &'a AtomicU32,
    items: Vec<ItemInstance>,
    removed: Vec<bool>,
    /// Value scripts that already run for this request.
    values: HashMap<String, LuaState>,
    roll: Option<f64>,
    log: Vec<String>,
}

impl<'a> Bench<'a> {
    fn new(catalog: &'a ItemCatalog, next_uid: &'a AtomicU32, items: Vec<ItemInstance>, roll: Option<f64>) -> Self {
        let removed = vec![false; items.len()];
        Self { catalog, next_uid, items, removed, values: HashMap::new(), roll, log: Vec::new() }
    }

    fn get(&self, idx: i64) -> Option<&ItemInstance> {
        usize::try_from(idx).ok()?.checked_sub(1).and_then(|i| self.items.get(i))
    }

    fn get_mut(&mut self, idx: i64) -> Option<&mut ItemInstance> {
        usize::try_from(idx).ok()?.checked_sub(1).and_then(|i| self.items.get_mut(i))
    }
}

/// `GetGlbValue` / `SetGlbValue` of the daily value limit. The original keeps them in memory.
static GLOBAL_VALUES: Mutex<Option<HashMap<i64, f64>>> = Mutex::new(None);

pub struct EnchaseOutcome {
    /// `FOUNDRY_RESULT_TYPE`.
    pub code: i32,
    pub result: Option<ItemInstance>,
    /// IDs of the items that the script took.
    pub removed: Vec<u32>,
    pub paid: i32,
    pub messages: Vec<String>,
    pub log: Vec<String>,
}

/// What a script needs from the world.
#[derive(Clone, Copy)]
pub struct EnchaseEnv<'a> {
    pub root: &'a DataRoot,
    pub tables: &'a PlayerTables,
    pub loaded_worlds: &'a HashMap<i32, (i32, i32)>,
    pub catalog: &'a ItemCatalog,
    pub next_uid: &'a AtomicU32,
}

/// `KScriptEnchaser::EnchaseItem` (`0x08168b30`): `Compound(main, extra, preview)` of the script
/// that `compoundscript.txt` names. `roll` fixes the random number for tests.
pub fn run_enchase(
    env: EnchaseEnv<'_>,
    kind: EnchaseType,
    main: Vec<ItemInstance>,
    extra: Vec<ItemInstance>,
    player: &mut ScriptPlayerView,
    roll: Option<f64>,
) -> Result<EnchaseOutcome, String> {
    let none = |code| EnchaseOutcome {
        code,
        result: None,
        removed: Vec::new(),
        paid: 0,
        messages: Vec::new(),
        log: Vec::new(),
    };
    if let Err(code) = EnchaseRules::load(env.root)?.check(kind, &main, &extra) {
        return Ok(none(code));
    }
    let script = action_script(env.root, kind)?;

    let (n_main, n_all) = (main.len(), main.len() + extra.len());
    let cash = player.stats.cash;
    let items = main.into_iter().chain(extra).collect();
    let mut ctx = bench_ctx(env, player, Bench::new(env.catalog, env.next_uid, items, roll))?;
    let st = bench_vm(roll)?;
    let ret = call(&st, &mut ctx, &script, "Compound", 2, |lib, l| unsafe {
        push_list(lib, l, 1..=n_main as i64);
        push_list(lib, l, n_main as i64 + 1..=n_all as i64);
        (lib.pushinteger)(l, 0);
        3
    })?;
    let caller_slot = ctx.caller_slot_mut();
    let paid = cash - caller_slot.view.stats.cash;
    *player = caller_slot.view.clone();
    let mut messages = std::mem::take(&mut caller_slot.outcome.messages);
    messages.extend(caller_slot.outcome.dialog.take().map(|d| match d {
        LuaDialog::Select { text, .. } => text,
        LuaDialog::Talk { pages, .. } => pages.join(" "),
        LuaDialog::Prise { text, .. } => text,
    }));
    let bench = ctx.bench.take().ok_or("bench is gone")?;
    let result = usize::try_from(ret[0] as i64).ok().filter(|i| *i > n_all).and_then(|i| bench.items.get(i - 1).cloned());
    let code = ret[1] as i32;
    if (code == RESULT_SUCCEED) != result.is_some() {
        return Err(format!("{script}: result {code} does not fit the item {}", ret[0]));
    }
    let removed = bench.items.iter().zip(&bench.removed).take(n_all).filter(|(_, gone)| **gone).map(|(i, _)| i.uid).collect();
    Ok(EnchaseOutcome { code, result, removed, paid, messages, log: bench.log })
}

/// The script of an action in `compoundscript.txt`.
fn action_script(root: &DataRoot, kind: EnchaseType) -> Result<String, String> {
    let list = root.read_text(r"\settings\item\compoundscript.txt").map_err(|e| e.to_string())?;
    parse_tab_rows(&list)
        .into_iter()
        .find(|r| r[0].parse() == Ok(kind as i32))
        .and_then(|r| r.into_iter().nth(1))
        .ok_or_else(|| "compoundscript.txt has no script for this action".into())
}

/// Runs in place of the last step of a script: the chances that the script computed go to the
/// player, and nothing is taken. The `previewProb` of the 6.0 scripts returns at once.
/// `random` gives 0, so a script always takes the branch of a success.
const PREVIEW_HOOKS: &str = r#"
Pay = function() return 1 end
SetGlbValue = function() end
local final, trans, probs = finalCompound, TransItemVal, nil
TransItemVal = function(sum, vals)
    local i, p, total = trans(sum, vals)
    probs = p
    return i, p, total
end
writeCompoundLog = function(main, extra, sum, info, val, prob)
    if probs == nil then probs = { prob } end
end
local kinds = {
    level = { "Cấp", function(info) return info[7] end },
    slots = { "Số ô khảm", function(info)
        local n = 0
        for i = 1, 6 do if info[10][i] ~= 0 then n = n + 1 end end
        return n
    end },
    line = { "Dòng thuộc tính cấp", function(info)
        local path = makeItemFilePath(g_nEquipVer, FILE_MAGIC_VAL)
        return tonumber(TabFile_GetCell(path, info[10][g_nEnchasePos] + 1, "LEVEL", 0))
    end },
}
finalCompound = function(main, extra, sum, infos, vals)
    local count = getn(infos)
    final(main, extra, sum, infos, vals)
    local label, key = kinds[PREVIEW_UNIT][1], kinds[PREVIEW_UNIT][2]
    local order, chance, all = {}, {}, 0
    for i = 1, count do
        local p = math.max(0, math.min(1, probs[i] or 0))
        local k = key(infos[i])
        if chance[k] == nil then table.insert(order, k); chance[k] = 0 end
        chance[k] = chance[k] + p
        all = all + p
    end
    Msg2Player(format("Xem tỷ lệ: phí %d lượng, thành công %.2f%%. Chưa trừ tiền và nguyên liệu.", COMPOUND_COST, all * 100))
    for i = 1, getn(order) do
        if chance[order[i]] >= 0.00005 then
            Msg2Player(format("%s %d: %.2f%%", label, order[i], chance[order[i]] * 100))
        end
    end
    return -1, RESULT_SUCCEED
end
"#;

/// The result code and the chances of each outcome as messages. Nothing changes.
pub fn preview_enchase(
    env: EnchaseEnv<'_>,
    kind: EnchaseType,
    main: Vec<ItemInstance>,
    extra: Vec<ItemInstance>,
    player: &mut ScriptPlayerView,
) -> Result<(i32, Vec<String>), String> {
    if let Err(code) = EnchaseRules::load(env.root)?.check(kind, &main, &extra) {
        return Ok((code, Vec::new()));
    }
    let script = action_script(env.root, kind)?;
    let (n_main, n_all) = (main.len(), main.len() + extra.len());
    let items = main.into_iter().chain(extra).collect();
    let mut ctx = bench_ctx(env, player, Bench::new(env.catalog, env.next_uid, items, Some(0.0)))?;
    let st = bench_vm(Some(0.0))?;
    let unit = match kind {
        EnchaseType::Forge => "slots",
        EnchaseType::Enchase => "line",
        _ => "level",
    };
    // `with_function` loads the script first, so the hooks replace its functions.
    with_function(&st, &mut ctx, &script, "Compound", |_, _| {
        st.exec_chunk("preview", &format!("PREVIEW_UNIT = '{unit}'\n{PREVIEW_HOOKS}"))
    })?;
    let ret = call(&st, &mut ctx, &script, "Compound", 2, |lib, l| unsafe {
        push_list(lib, l, 1..=n_main as i64);
        push_list(lib, l, n_main as i64 + 1..=n_all as i64);
        (lib.pushinteger)(l, 0);
        3
    })?;
    Ok((ret[1] as i32, std::mem::take(&mut ctx.caller_slot_mut().outcome.messages)))
}

/// `GetDesc(item)` of the item's own script: the lines under the name in the tooltip.
pub fn describe_item(
    env: EnchaseEnv<'_>,
    script: &str,
    item: ItemInstance,
    player: &mut ScriptPlayerView,
) -> Result<String, String> {
    let mut ctx = bench_ctx(env, player, Bench::new(env.catalog, env.next_uid, vec![item], None))?;
    let st = bench_vm(None)?;
    let mut text = String::new();
    with_function(&st, &mut ctx, script, "GetDesc", |lib, l| unsafe {
        (lib.pushinteger)(l, 1);
        if (lib.pcallk)(l, 1, 1, 0, 0, ptr::null()) != 0 {
            return Err(pop_err(lib, l));
        }
        text = read_str(lib, l, -1).unwrap_or_default();
        Ok(())
    })?;
    Ok(text)
}

fn bench_ctx<'a>(
    env: EnchaseEnv<'a>,
    player: &ScriptPlayerView,
    bench: Bench<'a>,
) -> Result<ScriptCtx<'a>, String> {
    let mut players = HashMap::with_capacity(1);
    players.insert(1, PlayerSlot::new(player.clone()));
    Ok(ScriptCtx {
        lib: lua_lib()?,
        root: env.root,
        tables: env.tables,
        loaded_worlds: env.loaded_worlds,
        included: HashSet::new(),
        tab_files: TAB_FILES.with(|t| t.borrow().clone()),
        ini_files: HashMap::new(),
        caller_pid: 1,
        players,
        world_broadcasts: Vec::new(),
        world_mission_ops: Vec::new(),
        world_npc_ops: Vec::new(),
        return_int: None,
        str_stack: Vec::new(),
        rand_seed: 1,
        bench: Some(bench),
    })
}

/// A Lua state of its own for each request, so nothing stays from the last one.
fn bench_vm(roll: Option<f64>) -> Result<LuaState, String> {
    let st = LuaState::new()?;
    register_jx_api(&st);
    for (name, f) in BENCH_API {
        st.register_fn(name, *f);
    }
    // Lua 4 `getn` is the largest index in use; `equip_enchase.lua` leaves a hole in its list.
    // `AllowCheTaoDoTim` is the switch for purple items in a settings file of the 6.0 server.
    let seed = std::collections::hash_map::RandomState::new().build_hasher().finish() as i64;
    let random = roll.map(|r| format!("random = function() return {r:.17} end")).unwrap_or_default();
    st.exec_chunk(
        "bench",
        &format!(
            "getn = function(t) local n = 0; for k, v in pairs(t or {{}}) do \
               if type(k) == 'number' and k > n then n = k end end return n end\n\
             PlayerIndex = 1\nAllowCheTaoDoTim = 1\nmath.randomseed({seed})\n{random}"
        ),
    )?;
    Ok(st)
}

/// Loads `script` once in `st`, then lets `run` call the function `func` that lies on the stack.
fn with_function(
    st: &LuaState,
    ctx: &mut ScriptCtx<'_>,
    script: &str,
    func: &str,
    run: impl FnOnce(&LuaLib, *mut c_void) -> Result<(), String>,
) -> Result<(), String> {
    let (lib, l) = (st.lib, st.ptr);
    let name = CString::new(func).map_err(|e| e.to_string())?;
    let code = ctx.root.read_text(script).map_err(|e| format!("read {script}: {e}"))?;
    unsafe {
        (lib.pushlightuserdata)(l, (ctx as *mut ScriptCtx<'_>).cast());
        (lib.setglobal)(l, CTX_GLOBAL.as_ptr() as *const c_char);
        let top = (lib.gettop)(l);
        let mut res = Ok(());
        if (lib.getglobal)(l, name.as_ptr()) != LUA_TFUNCTION {
            (lib.settop)(l, top);
            res = st.exec_chunk(script, &code);
            if res.is_ok() && (lib.getglobal)(l, name.as_ptr()) != LUA_TFUNCTION {
                res = Err(format!("{script} has no {func}"));
            }
        }
        if res.is_ok() {
            reset_lua_budget();
            res = run(lib, l);
        }
        (lib.settop)(l, top);
        (lib.pushnil)(l);
        (lib.setglobal)(l, CTX_GLOBAL.as_ptr() as *const c_char);
        TAB_FILES.with(|t| *t.borrow_mut() = ctx.tab_files.clone());
        res.map_err(|e| format!("{script}: {e}"))
    }
}

/// Calls `func` with what `push` puts on the stack and reads `n_ret` numbers.
fn call(
    st: &LuaState,
    ctx: &mut ScriptCtx<'_>,
    script: &str,
    func: &str,
    n_ret: c_int,
    push: impl FnOnce(&LuaLib, *mut c_void) -> c_int,
) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    with_function(st, ctx, script, func, |lib, l| unsafe {
        let n_arg = push(lib, l);
        if (lib.pcallk)(l, n_arg, n_ret, 0, 0, ptr::null()) != 0 {
            return Err(pop_err(lib, l));
        }
        for i in -n_ret..0 {
            if (lib.lua_type)(l, i) != LUA_TNUMBER {
                return Err(format!("{func} did not return {n_ret} numbers"));
            }
            out.push((lib.tonumberx)(l, i, ptr::null_mut()));
        }
        Ok(())
    })?;
    Ok(out)
}

unsafe fn push_list(lib: &LuaLib, l: *mut c_void, values: impl IntoIterator<Item = i64>) {
    (lib.createtable)(l, 0, 0);
    for (i, v) in values.into_iter().enumerate() {
        (lib.pushinteger)(l, v);
        (lib.seti)(l, -2, i as i64 + 1);
    }
}

unsafe fn arg_int(lib: &LuaLib, l: *mut c_void, idx: c_int) -> i64 {
    (lib.tonumberx)(l, idx, ptr::null_mut()) as i64
}

/// `{id, p1, p2, p3}` of one line, as `GetItemMagicAttrib` returns it.
fn magic_params(item: &ItemInstance, slot: usize) -> [i64; 4] {
    item.magic
        .get(slot)
        .filter(|_| item.genre == ITEM_GENRE_EQUIP)
        .map_or([0; 4], |m| [m.attr_id.into(), m.val.into(), 0, m.param3.into()])
}

/// Arguments of `CalcItemValue` in a value script.
struct ValueQuery {
    /// version, quality, genre, detail, particular, level, series, luck
    head: [i64; 8],
    levels: Option<[i64; 6]>,
    magic: Option<Vec<i64>>,
    param: Option<String>,
}

/// `KItemValuator::CalcItemValue` (`0x08169900`): the first row of `itemvaluescript.txt` that
/// fits gives a fixed value or a script.
fn item_value(ctx: &mut ScriptCtx<'_>, q: ValueQuery) -> Result<f64, String> {
    let list = ctx.root.read_text(r"\settings\item\itemvaluescript.txt").map_err(|e| e.to_string())?;
    let mut fixed = 0.0;
    let mut script = None;
    for row in parse_tab_rows(&list).into_iter().skip(1) {
        let cell = |i: usize| row.get(i).map_or("", |c| c.as_str());
        // ITEM_QUALITY, GENRE, DETAILTYPE, PARTICULAR, LEVEL, SERIES; an empty cell fits all.
        if !(0..6).all(|i| cell(i + 1).is_empty() || cell(i + 1).parse() == Ok(q.head[i + 1])) {
            continue;
        }
        if !cell(8).is_empty() {
            script = Some(cell(8).to_string());
            break;
        }
        fixed = cell(7).parse().unwrap_or(fixed);
    }
    let Some(script) = script else {
        return Ok(fixed);
    };
    let (env_root, env_tables, env_worlds, lib) = (ctx.root, ctx.tables, ctx.loaded_worlds, ctx.lib);
    let caller_view = ctx.caller_view().clone();
    let bench = ctx.bench.as_mut().ok_or("no bench")?;
    let st = match bench.values.remove(&script) {
        Some(st) => st,
        None => bench_vm(bench.roll)?,
    };
    let mut inner_players = HashMap::with_capacity(1);
    inner_players.insert(1, PlayerSlot::new(caller_view));
    let mut inner = ScriptCtx {
        lib,
        root: env_root,
        tables: env_tables,
        loaded_worlds: env_worlds,
        included: HashSet::new(),
        tab_files: ctx.tab_files.clone(),
        ini_files: HashMap::new(),
        caller_pid: 1,
        players: inner_players,
        world_broadcasts: Vec::new(),
        world_mission_ops: Vec::new(),
        world_npc_ops: Vec::new(),
        return_int: None,
        str_stack: Vec::new(),
        rand_seed: 1,
        bench: None,
    };
    let value = call(&st, &mut inner, &script, "CalcItemValue", 1, |lib, l| unsafe {
        for v in q.head {
            (lib.pushinteger)(l, v);
        }
        match q.levels {
            Some(levels) => push_list(lib, l, levels),
            None => (lib.pushnil)(l),
        }
        match q.magic {
            Some(magic) => push_list(lib, l, magic),
            None => (lib.pushnil)(l),
        }
        push_str(lib, l, q.param.as_deref().unwrap_or_default());
        11
    });
    // The tables that the script opened stay open for its next call.
    ctx.tab_files = inner.tab_files;
    bench.values.insert(script, st);
    Ok(value?[0])
}

/// The item of argument 1, or a log line and a zero.
macro_rules! bench_cb {
    ($name:ident, |$item:ident, $lib:ident, $l:ident| $body:block) => {
        lua_cb!($name, |ctx, $lib, $l| {
            let idx = arg_int($lib, $l, 1);
            let Some($item) = ctx.bench.as_mut().and_then(|b| b.get_mut(idx)) else {
                ($lib.pushinteger)($l, 0);
                return 1;
            };
            $body
        });
    };
}

bench_cb!(cb_item_prop, |item, lib, l| {
    let luck = 0;
    let props =
        [item.genre.into(), item.detail.into(), item.particular.into(), item.level.into(), item.series.into(), luck];
    for v in props {
        (lib.pushinteger)(l, v);
    }
    6
});

bench_cb!(cb_item_quality, |item, lib, l| {
    (lib.pushinteger)(l, script_quality(item));
    1
});

bench_cb!(cb_item_all_params, |item, lib, l| {
    push_list(lib, l, item.ma_levels.map(i64::from));
    1
});

bench_cb!(cb_item_param, |item, lib, l| {
    let n = usize::try_from(arg_int(lib, l, 2) - 1).ok().and_then(|n| item.ma_levels.get(n));
    (lib.pushinteger)(l, n.copied().unwrap_or(0).into());
    1
});

bench_cb!(cb_item_magic, |item, lib, l| {
    let line = usize::try_from(arg_int(lib, l, 2) - 1).map_or([0; 4], |slot| magic_params(item, slot));
    for v in line {
        (lib.pushinteger)(l, v);
    }
    4
});

bench_cb!(cb_stack_count, |item, lib, l| {
    (lib.pushinteger)(l, item.count.max(1).into());
    1
});

// `AddItemEx` gets this number back as the seed and finds the source item by it.
bench_cb!(cb_rand_seed, |item, lib, l| {
    (lib.pushinteger)(l, item.uid.into());
    1
});

bench_cb!(cb_max_durability, |item, lib, l| {
    (lib.pushinteger)(l, item.max_durability.into());
    1
});

bench_cb!(cb_cur_durability, |item, lib, l| {
    (lib.pushinteger)(l, item.durability.into());
    1
});

bench_cb!(cb_set_max_durability, |item, lib, l| {
    item.max_durability = arg_int(lib, l, 2) as i32;
    0
});

bench_cb!(cb_set_cur_durability, |item, lib, l| {
    item.durability = arg_int(lib, l, 2) as i32;
    0
});

lua_cb!(cb_item_version, |_ctx, lib, l| {
    (lib.pushinteger)(l, ITEM_VERSION);
    1
});

lua_cb!(cb_remove_item, |ctx, lib, l| {
    let idx = arg_int(lib, l, 1);
    if let Some(bench) = ctx.bench.as_mut() {
        if let Some(gone) = usize::try_from(idx - 1).ok().and_then(|i| bench.removed.get_mut(i)) {
            *gone = true;
        }
    }
    0
});

// `ITEM_CalcItemValue` (`0x0816b470`): an item with a parameter, or the data of a new item.
lua_cb!(cb_calc_item_value, |ctx, lib, l| {
    let by_index = (lib.gettop)(l) < 9;
    let (query, count) = if by_index {
        let idx = arg_int(lib, l, 1);
        let Some(item) = ctx.bench.as_ref().and_then(|b| b.get(idx)) else {
            (lib.pushinteger)(l, 0);
            return 1;
        };
        let equip = item.genre == ITEM_GENRE_EQUIP;
        let query = ValueQuery {
            head: [
                ITEM_VERSION,
                script_quality(item),
                item.genre.into(),
                item.detail.into(),
                item.particular.into(),
                item.level.into(),
                item.series.into(),
                0,
            ],
            levels: equip.then(|| item.ma_levels.map(i64::from)),
            magic: equip.then(|| (0..6).flat_map(|slot| magic_params(item, slot)).collect()),
            param: read_str(lib, l, 2),
        };
        // `0x08169d30`: a stack is worth all its items.
        (query, if equip { 1 } else { item.count.max(1) })
    } else {
        let mut head = [0; 8];
        for (i, v) in head.iter_mut().enumerate() {
            *v = arg_int(lib, l, i as c_int + 1);
        }
        let query = ValueQuery { head, levels: read_levels(lib, l, 9), magic: None, param: read_str(lib, l, 11) };
        (query, 1)
    };
    match item_value(ctx, query) {
        Ok(v) => (lib.pushnumber)(l, v * f64::from(count)),
        // Not a number: the script stops, and the request ends with an error and no change.
        Err(e) => push_str(lib, l, &format!("no value: {e}")),
    }
    1
});

unsafe fn read_levels(lib: &LuaLib, l: *mut c_void, idx: c_int) -> Option<[i64; 6]> {
    if (lib.lua_type)(l, idx) != LUA_TTABLE {
        return None;
    }
    let top = (lib.gettop)(l);
    let mut out = [0; 6];
    for (i, v) in out.iter_mut().enumerate() {
        (lib.geti)(l, idx, i as i64 + 1);
        *v = arg_int(lib, l, -1);
        (lib.settop)(l, top);
    }
    Some(out)
}

// `AddItemEx(version, seed, quality, genre, detail, particular, level, series, luck, p1..p6)`
// (`0x0812dd20`): the new item lies on the table until the request ends.
lua_cb!(cb_add_item_ex, |ctx, lib, l| {
    let arg = |i: c_int| arg_int(lib, l, i);
    let idx = ctx.bench.as_mut().and_then(|bench| {
        let mut levels = [0i16; 6];
        for (i, v) in levels.iter_mut().enumerate() {
            *v = i16::try_from(arg(10 + i as c_int)).ok()?;
        }
        let uid = bench.next_uid.fetch_add(1, Ordering::Relaxed);
        let item = if arg(4) == i64::from(ITEM_GENRE_EQUIP) {
            let src = bench.items.iter().find(|i| i64::from(i.uid) == arg(2) && arg(3) == 2)?;
            bench.catalog.enchase_from(src, levels, uid)?
        } else {
            let detail = u16::try_from(arg(5)).ok()?;
            let particular = u16::try_from(arg(6)).ok()?;
            bench.catalog.make_ore(detail, particular, arg(7) as i32, arg(8) as u8, levels[0], uid)?
        };
        bench.items.push(item);
        bench.removed.push(false);
        Some(bench.items.len() as i64)
    });
    (lib.pushinteger)(l, idx.unwrap_or(0));
    1
});

lua_cb!(cb_compound_log, |ctx, lib, l| {
    if let (Some(bench), Some(line)) = (ctx.bench.as_mut(), read_str(lib, l, 1)) {
        bench.log.push(line.trim_end().to_string());
    }
    0
});

lua_cb!(cb_get_glb, |_ctx, lib, l| {
    let map = GLOBAL_VALUES.lock().unwrap_or_else(|e| e.into_inner());
    let v = map.as_ref().and_then(|m| m.get(&arg_int(lib, l, 1))).copied().unwrap_or(0.0);
    (lib.pushnumber)(l, v);
    1
});

lua_cb!(cb_set_glb, |_ctx, lib, l| {
    let mut map = GLOBAL_VALUES.lock().unwrap_or_else(|e| e.into_inner());
    map.get_or_insert_with(HashMap::new).insert(arg_int(lib, l, 1), (lib.tonumberx)(l, 2, ptr::null_mut()));
    0
});

const BENCH_API: &[(&str, unsafe extern "C" fn(*mut c_void) -> c_int)] = &[
    ("GetItemProp", cb_item_prop),
    ("GetItemQuality", cb_item_quality),
    ("GetItemAllParams", cb_item_all_params),
    ("GetItemParam", cb_item_param),
    ("GetItemMagicAttrib", cb_item_magic),
    ("GetItemStackCount", cb_stack_count),
    ("GetItemGenTime", cb_noop_zero),
    ("ITEM_GetItemRandSeed", cb_rand_seed),
    ("ITEM_GetItemVersion", cb_item_version),
    ("ITEM_GetLatestItemVersion", cb_item_version),
    ("ITEM_CalcItemValue", cb_calc_item_value),
    ("GetMaxDurability", cb_max_durability),
    ("GetCurDurability", cb_cur_durability),
    ("SetMaxDurability", cb_set_max_durability),
    ("SetCurDurability", cb_set_cur_durability),
    ("RemoveItemByIndex", cb_remove_item),
    ("AddItemEx", cb_add_item_ex),
    ("WriteCompoundLog", cb_compound_log),
    ("GetGlbValue", cb_get_glb),
    ("SetGlbValue", cb_set_glb),
];
