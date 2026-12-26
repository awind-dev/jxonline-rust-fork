use super::*;

lua_cb!(cb_get_last_faction_number, |ctx, lib, l| {
    if (lib.gettop)(l) != 0 {
        (lib.pushinteger)(l, -1);
    } else if let Some(p) = ctx.cur_player(l) {
        (lib.pushinteger)(l, p.stats.last_faction as i64);
    } else {
        (lib.pushinteger)(l, -1);
    }
    1
});

lua_cb!(cb_set_last_faction_number, |ctx, lib, l| {
    if (lib.gettop)(l) >= 1 {
        let v = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.view.stats.last_faction = v;
        }
    }
    0
});

// `LuaGetPlayerName` (`0x08124d50`): pushes `nil` when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_get_name, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushnil)(l);
        return 1;
    };
    if p.name.is_empty() {
        (lib.pushnil)(l);
    } else {
        push_str(lib, l, &p.name);
    }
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

pub(in crate::lua_vm) unsafe fn arg_string(lib: &LuaLib, l: *mut c_void, idx: c_int) -> String {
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
    if let Some(slot) = ctx.cur_slot_mut(l) {
        if timer_id == 0 || frames == 0 {
            slot.view.stats.timer_task_id = 0;
            slot.view.stats.timer_rest_frames = 0;
        } else {
            slot.view.stats.timer_task_id = timer_id;
            slot.view.stats.timer_rest_frames = frames;
        }
        slot.outcome.timer_changed = true;
    }
    0
});

lua_cb!(cb_stop_timer, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.timer_task_id = 0;
        slot.view.stats.timer_rest_frames = 0;
        slot.outcome.timer_changed = true;
    }
    0
});

lua_cb!(cb_get_rest_time, |ctx, lib, l| {
    let arg_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    let rest = ctx
        .cur_player(l)
        .map(|p| {
            if arg_id == 0 || arg_id == p.stats.timer_task_id {
                p.stats.timer_rest_frames
            } else {
                0
            }
        })
        .unwrap_or(0);
    (lib.pushinteger)(l, rest as i64);
    1
});

lua_cb!(cb_get_timer_id, |ctx, lib, l| {
    let id = ctx.cur_player(l).map(|p| p.stats.timer_task_id).unwrap_or(0);
    (lib.pushinteger)(l, id as i64);
    1
});

// --- Missing core player/world/NPC Lua APIs ---

lua_cb!(cb_restore_life, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.life = slot.view.stats.life_max;
        slot.outcome.skills_changed = true;
    }
    0
});

// `KillPlayer()` (`0x08135e30`) + `KNpc::DoDeath` (`0x0809def0`):
// deals 200,000,000 physical self-damage ignoring defense.
// In non-fight mode (`fight_state == 0`), `KNpc::DoDeath` clamps life to 1 and returns alive.
lua_cb!(cb_kill_player, |ctx, _lib, l| {
    let Some(slot) = ctx.cur_slot_mut(l) else {
        return 0;
    };
    if slot.view.stats.life <= 0 {
        return 0;
    }
    if slot.view.stats.fight_state == 0 {
        slot.view.stats.life = 1;
    } else {
        slot.view.stats.life = 0;
        slot.outcome.killed_player = true;
    }
    0
});

lua_cb!(cb_restore_mana, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.mana = slot.view.stats.mana_max;
        slot.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_restore_stamina, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.stamina = slot.view.stats.stamina_max;
        slot.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_add_prop, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.attr_points = slot.view.stats.attr_points.saturating_add(n).max(0);
        slot.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_put_message, |ctx, lib, l| {
    let msg = arg_string(lib, l, 1);
    if !msg.is_empty() {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.outcome.put_messages.push(msg.clone());
            slot.outcome.messages.push(msg);
        }
    }
    0
});

lua_cb!(cb_get_pos, |ctx, lib, l| {
    let (x, y, w) = ctx
        .cur_player(l)
        .map(|p| (p.x, p.y, p.world))
        .unwrap_or((0, 0, 0));
    (lib.pushinteger)(l, x as i64);
    (lib.pushinteger)(l, y as i64);
    (lib.pushinteger)(l, w as i64);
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
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.logout_rv = flag != 0;
    }
    0
});

lua_cb!(cb_set_death_script, |ctx, lib, l| {
    let script = arg_string(lib, l, 1);
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.death_script = script.replace('/', "\\");
    }
    0
});

lua_cb!(cb_set_punish, |ctx, lib, l| {
    let flag = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.death_punish = flag != 0;
    }
    0
});

lua_cb!(cb_forbid_change_pk, |ctx, lib, l| {
    let flag = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.forbid_change_pk = flag != 0;
    }
    0
});

lua_cb!(cb_set_create_team, |ctx, lib, l| {
    let flag = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.allow_create_team = flag != 0;
    }
    0
});

fn parse_ini_data(text: &str) -> IniFileData {
    let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut cur = String::new();
    for raw_line in text.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') || line.starts_with("//") {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            cur = rest.trim().to_ascii_lowercase();
            sections.entry(cur.clone()).or_default();
        } else if let Some((k, v)) = line.split_once('=') {
            sections
                .entry(cur.clone())
                .or_default()
                .insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    IniFileData { sections }
}

lua_cb!(cb_inifile_load, |ctx, lib, l| {
    let Some(path) = read_str(lib, l, 1) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    let key = path.trim().replace('/', "\\").to_ascii_lowercase();
    let alias = read_str(lib, l, 2)
        .map(|s| s.trim().replace('/', "\\").to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    if ctx.ini_files.contains_key(&key) || alias.as_ref().is_some_and(|a| ctx.ini_files.contains_key(a)) {
        if let Some(data) = ctx
            .ini_files
            .get(&key)
            .cloned()
            .or_else(|| alias.as_ref().and_then(|a| ctx.ini_files.get(a).cloned()))
        {
            ctx.ini_files.insert(key, data.clone());
            if let Some(a) = alias {
                ctx.ini_files.insert(a, data);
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
            let data = parse_ini_data(&text);
            ctx.ini_files.insert(key, data.clone());
            if let Some(a) = alias {
                ctx.ini_files.insert(a, data);
            }
            (lib.pushnumber)(l, 1.0);
        }
        Err(_) => (lib.pushnumber)(l, 0.0),
    }
    1
});

lua_cb!(cb_inifile_get_data, |ctx, lib, l| {
    let key = read_str(lib, l, 1)
        .map(|s| s.trim().replace('/', "\\").to_ascii_lowercase())
        .unwrap_or_default();
    let sect = read_str(lib, l, 2)
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let field = read_str(lib, l, 3)
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let val = ctx
        .ini_files
        .get(&key)
        .and_then(|ini| ini.sections.get(&sect))
        .and_then(|sec| sec.get(&field))
        .map(String::as_str)
        .unwrap_or("");
    push_str(lib, l, val);
    1
});

lua_cb!(cb_inifile_set_data, |ctx, lib, l| {
    let Some(path) = read_str(lib, l, 1) else {
        return 0;
    };
    let key = path.trim().replace('/', "\\").to_ascii_lowercase();
    let sect = read_str(lib, l, 2)
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let field = read_str(lib, l, 3)
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let val = read_str(lib, l, 4).unwrap_or_default();
    ctx.ini_files
        .entry(key)
        .or_default()
        .sections
        .entry(sect)
        .or_default()
        .insert(field, val);
    0
});

lua_cb!(cb_inifile_save, |_ctx, lib, l| {
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_inifile_unload, |ctx, lib, l| {
    if let Some(path) = read_str(lib, l, 1) {
        let key = path.trim().replace('/', "\\").to_ascii_lowercase();
        ctx.ini_files.remove(&key);
    }
    0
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
            let data = Rc::new(TabFileData { rows: parse_tab_rows(&text) });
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
    // `KTabFile::GetString` answers the fourth argument for a missing or empty cell.
    match read_str(lib, l, 4) {
        Some(default) if val.is_empty() => push_str(lib, l, &default),
        _ => push_str(lib, l, val),
    }
    1
});

// `TabFile_Search(file, column, value, first_row = 2)` (`0x0815f8b0`): the first row, or -1.
lua_cb!(cb_tabfile_search, |ctx, lib, l| {
    let key = read_str(lib, l, 1).unwrap_or_default().trim().replace('/', "\\").to_ascii_lowercase();
    let want = read_str(lib, l, 3).unwrap_or_default();
    let want_num = ((lib.lua_type)(l, 3) == LUA_TNUMBER).then(|| (lib.tonumberx)(l, 3, ptr::null_mut()) as i64);
    let first = if (lib.gettop)(l) >= 4 { (lib.tointegerx)(l, 4, ptr::null_mut()).max(1) } else { 2 };
    let row = ctx.tab_files.get(&key).and_then(|t| {
        let col = if (lib.lua_type)(l, 2) == LUA_TNUMBER {
            usize::try_from((lib.tointegerx)(l, 2, ptr::null_mut()) - 1).ok()?
        } else {
            let name = read_str(lib, l, 2)?;
            t.rows.first()?.iter().position(|h| h.eq_ignore_ascii_case(name.trim()))?
        };
        t.rows.iter().enumerate().skip(first as usize - 1).find_map(|(i, r)| {
            let cell = r.get(col)?;
            let hit = match want_num {
                Some(n) => cell.parse::<i64>() == Ok(n),
                None => *cell == want,
            };
            hit.then_some(i as i64 + 1)
        })
    });
    (lib.pushinteger)(l, row.unwrap_or(-1));
    1
});

lua_cb!(cb_get_exp, |ctx, lib, l| {
    let v = ctx.cur_player(l).map(|p| p.stats.exp).unwrap_or(0);
    (lib.pushnumber)(l, v as f64);
    1
});

lua_cb!(cb_get_pk, |ctx, lib, l| {
    let v = ctx.cur_player(l).map(|p| p.stats.pk_value).unwrap_or(0);
    (lib.pushnumber)(l, v as f64);
    1
});

// SetPK(n): KPlayerPK::SetPKValue.
lua_cb!(cb_set_pk, |ctx, lib, l| {
    let v = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.set_pk_value(v);
    }
    0
});

lua_cb!(cb_get_lucky, |ctx, lib, l| {
    let v = ctx.cur_player(l).map(|p| p.stats.lucky()).unwrap_or(0);
    (lib.pushnumber)(l, v as f64);
    1
});

lua_cb!(cb_have_common_item, |ctx, lib, l| {
    let genre = (lib.tointegerx)(l, 1, ptr::null_mut()) as u8;
    let detail = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let particular = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let count = ctx
        .cur_player(l)
        .map(|p| {
            p.stats
                .bag
                .iter()
                .filter(|it| {
                    it.genre == genre
                        && (detail < 0 || it.detail as i32 == detail)
                        && (particular < 0 || it.particular as i32 == particular)
                })
                .map(|it| (it.count as i32).max(1))
                .sum::<i32>()
        })
        .unwrap_or(0);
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
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    slot.outcome.added_items.push(LuaAddItem {
        genre,
        detail,
        particular,
        level,
        series,
        luck,
        magic_levels,
    });
    (lib.pushinteger)(l, slot.outcome.added_items.len() as i64);
    1
});

lua_cb!(cb_set_cur_durability, |ctx, lib, l| {
    let item_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let dur = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    slot.outcome.durability_updates.push((item_id, dur));
    if let Some(it) = slot.view.stats.bag.iter_mut().find(|it| it.uid == item_id as u32) {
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
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    slot.outcome.skill_states.push((skill_id, level, frames));
    slot.outcome.skills_changed = true;
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_add_player_event, |ctx, lib, l| {
    let ev_type = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let cb = read_str(lib, l, 2).unwrap_or_default();
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    slot.outcome.player_events.push((ev_type, cb));
    (lib.pushnumber)(l, 1.0);
    1
});

lua_cb!(cb_bt_get_data, |ctx, lib, l| {
    let key = (lib.tointegerx)(l, 1, ptr::null_mut());
    let val = ctx
        .cur_player(l)
        .and_then(|p| p.stats.tasks.get(&(9000 + key as i32)).copied())
        .unwrap_or(0);
    (lib.pushnumber)(l, val as f64);
    1
});

lua_cb!(cb_calc_free_item_cell_count, |ctx, lib, l| {
    let free = ctx
        .cur_player(l)
        .map(|p| {
            crate::item::grid_free_cells(
                &p.stats.bag,
                crate::item::BAG_TABS,
                crate::item::BAG_GRID_W,
                crate::item::BAG_GRID_H,
            )
        })
        .unwrap_or(0);
    (lib.pushinteger)(l, free as i64);
    1
});

lua_cb!(cb_give_item_ui, |ctx, lib, l| {
    let title = read_str(lib, l, 1).unwrap_or_else(|| "Giao vật phẩm".to_string());
    let prompt = read_str(lib, l, 2).unwrap_or_default();
    let cb = read_str(lib, l, 3).unwrap_or_default();
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    slot.outcome.give_item_ui = Some((title, prompt, cb));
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

/// `GetByte(val, idx)` (`0x81172a0`): 1-based byte index (`1..=4`).
lua_cb!(cb_get_byte, |_ctx, lib, l| {
    let val = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    let idx = (lib.tointegerx)(l, 2, ptr::null_mut());
    let byte = if (1..=4).contains(&idx) {
        ((val >> ((idx - 1) * 8)) & 0xFF) as i64
    } else {
        0
    };
    (lib.pushinteger)(l, byte);
    1
});

/// `SetByte(val, idx, byte)` (`0x81171e0`): 1-based byte index (`1..=4`).
lua_cb!(cb_set_byte, |_ctx, lib, l| {
    let val = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    let idx = (lib.tointegerx)(l, 2, ptr::null_mut());
    let b = ((lib.tointegerx)(l, 3, ptr::null_mut()) as u32) & 0xFF;
    let out = if (1..=4).contains(&idx) {
        let shift = (idx - 1) * 8;
        (val & !(0xFF << shift)) | (b << shift)
    } else {
        val
    };
    (lib.pushinteger)(l, out as i32 as i64);
    1
});

lua_cb!(cb_set_rand_seed, |ctx, lib, l| {
    let seed = (lib.tointegerx)(l, 1, ptr::null_mut()) as u64;
    let prev = ctx.rand_seed;
    ctx.rand_seed = seed;
    (lib.pushinteger)(l, prev as i64);
    1
});

lua_cb!(cb_c_random, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let (lo, hi) = if top >= 2 {
        (
            (lib.tointegerx)(l, 1, ptr::null_mut()),
            (lib.tointegerx)(l, 2, ptr::null_mut()),
        )
    } else if top == 1 {
        (1, (lib.tointegerx)(l, 1, ptr::null_mut()))
    } else {
        (0, 1)
    };
    let next = ctx.rand_seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ctx.rand_seed = next;
    let r = if hi > lo {
        lo + ((next >> 16) as i64 % (hi - lo + 1)).abs()
    } else {
        lo
    };
    (lib.pushinteger)(l, r);
    1
});

lua_cb!(cb_write_log, |_ctx, _lib, _l| {
    0
});
