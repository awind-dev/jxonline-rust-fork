use super::*;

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

/// Evaluates `NpcS.txt` level formulas via `\script\npclevelscript\*.lua` (cached per script file).
/// Always calls the 4-arg `GetNpcLevelData(Series, Level, StyleName, ParamStr)` and
/// 6-arg `GetNpcKeyData(Series, Level, StyleName, Param1, Param2, Param3)` matching `jx_linux_y`.
pub struct NpcLevelScriptEvaluator<'a> {
    root: &'a DataRoot,
    states: HashMap<String, Option<LuaState>>,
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
            let base = if let Some(st) = state {
                call_get_npc_key_data(st, series, lv, style, p1, p2, p3).unwrap_or_else(|| {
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
            if let Some(st) = state {
                call_get_npc_level_data(st, series, lv, style, s)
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

    fn load_level_script(&self, vpath: &str) -> Option<LuaState> {
        let code = self.root.read_text(vpath).ok()?;
        let st = LuaState::new().ok()?;
        let _ = st.exec_chunk("include_noop", "function Include() end");
        let mut visited = HashSet::new();
        visited.insert(vpath.trim().replace('/', "\\").to_ascii_lowercase());
        let mut stack = extract_include_paths(&code);
        while let Some(inc) = stack.pop() {
            let k = inc.trim().replace('/', "\\").to_ascii_lowercase();
            if !visited.insert(k) {
                continue;
            }
            if let Ok(inc_code) = self.root.read_text(&inc) {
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
        Some(st)
    }
}

fn call_get_npc_level_data(
    st: &LuaState,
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
        (st.lib.pushinteger)(st.ptr, series as i64);
        (st.lib.pushinteger)(st.ptr, level as i64);
        (st.lib.pushlstring)(st.ptr, cstyle.as_ptr(), style.len());
        (st.lib.pushlstring)(st.ptr, cparam.as_ptr(), param_str.len());
        reset_lua_budget();
        let rc = (st.lib.pcallk)(st.ptr, 4, 1, 0, 0, ptr::null());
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
        (st.lib.pushinteger)(st.ptr, series as i64);
        (st.lib.pushinteger)(st.ptr, level as i64);
        (st.lib.pushlstring)(st.ptr, cstyle.as_ptr(), style.len());
        (st.lib.pushnumber)(st.ptr, p1);
        (st.lib.pushnumber)(st.ptr, p2);
        (st.lib.pushnumber)(st.ptr, p3);
        reset_lua_budget();
        let rc = (st.lib.pcallk)(st.ptr, 6, 1, 0, 0, ptr::null());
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
    eval_skill_script_attribs_ordered(root, script_vpath, settings, level)
        .into_iter()
        .collect()
}

/// Evaluates `GetSkillLevelData` preserving the exact `LvlSetting1..N` declaration order.
/// Needed for `KSkill::AddMagicAttribute` (`re/dump/src/KSkill.c:776-783`) where later attributes
/// sharing `m_DamageAttribs[2]` overwrite earlier ones.
pub fn eval_skill_script_attribs_ordered(
    root: &DataRoot,
    script_vpath: &str,
    settings: &[(String, String)],
    level: i32,
) -> Vec<(String, (i32, i32, i32))> {
    let mut out = Vec::new();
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
            out.push((s_name.to_ascii_lowercase(), vals));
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
