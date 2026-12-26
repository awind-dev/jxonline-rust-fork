use super::*;

lua_cb!(cb_new_world, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 3 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tx = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let ty = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let loaded_target = ctx.loaded_worlds.get(&wid).copied();
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    if let Some((sx, sy)) = loaded_target {
        let (mps_x, mps_y) = if tx == 0 && ty == 0 {
            (sx, sy)
        } else {
            (tx.saturating_mul(32), ty.saturating_mul(32))
        };
        slot.view.world = wid;
        slot.view.x = mps_x;
        slot.view.y = mps_y;
        slot.outcome.warped = Some((wid, mps_x, mps_y));
        (lib.pushinteger)(l, 1);
    } else {
        slot.outcome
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
    let (w, tx, ty) = ctx
        .cur_player(l)
        .map(|p| (p.world, p.x / 32, p.y / 32))
        .unwrap_or((0, 0, 0));
    (lib.pushinteger)(l, w as i64);
    (lib.pushinteger)(l, tx as i64);
    (lib.pushinteger)(l, ty as i64);
    3
});

lua_cb!(cb_set_pos, |ctx, lib, l| {
    let tx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let ty = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let mps_x = tx.saturating_mul(32);
    let mps_y = ty.saturating_mul(32);
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.x = mps_x;
        slot.view.y = mps_y;
        slot.outcome.warped = Some((slot.view.world, mps_x, mps_y));
    }
    0
});

lua_cb!(cb_set_rev_pos, |ctx, lib, l| {
    // Mirrors `LuaSetPlayerRevivalPos` (`0x0812b660`) -> `KPlayer::SetRevivalPos` (`0x080c48c0`):
    // `SetRevPos(rev_id)` uses current world; `SetRevPos(world_id, rev_id)` uses explicit world_id (or current if < 0).
    // Valid lookup updates BOTH login `rev_pos` and session `death_rev_pos`; invalid lookup leaves both unchanged.
    let top = (lib.gettop)(l);
    let Some(slot) = ctx.cur_slot_mut(l) else {
        return 0;
    };
    let (wid, idx) = if top >= 2 {
        let w = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        let i = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
        (if w < 0 { slot.view.world } else { w }, i)
    } else if top == 1 {
        let i = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        (slot.view.world, i)
    } else {
        return 0;
    };
    let lookup = LUA_WORLD_SNAPSHOT.with(|cell| {
        let snap = cell.borrow();
        if snap.revive_positions.is_empty() {
            None
        } else {
            Some(snap.revive_positions.get(&(wid, idx)).copied())
        }
    });
    match lookup {
        Some(Some((x, y))) => {
            slot.view.stats.rev_pos = (wid, idx);
            slot.view.stats.death_rev_pos = Some(crate::player::DeathRevPos {
                world: wid,
                rev_id: idx,
                mps: Some((x, y)),
            });
        }
        Some(None) => {
            // Invalid `(wid, idx)` in RevivePos table: leave both points unchanged (`0x080c4936`).
        }
        None => {
            slot.view.stats.rev_pos = (wid, idx);
            slot.view.stats.death_rev_pos = Some(crate::player::DeathRevPos {
                world: wid,
                rev_id: idx,
                mps: None,
            });
        }
    }
    0
});

lua_cb!(cb_set_temp_rev_pos, |ctx, lib, l| {
    // Mirrors `LuaSetDeathRevivalPos` (`0x08123ce0`):
    // Only modifies `m_sDeathRevivalPos`, never `m_sLoginRevivalPos`.
    // - 0 or 2 args: no-op.
    // - 1 arg `(rev_id)`: lookup on current world; on failure fallback to map 57 (0xc720, 0x18f40).
    // - >= 3 args `(world, mps_x, mps_y)`: set directly without lookup.
    let top = (lib.gettop)(l);
    let Some(slot) = ctx.cur_slot_mut(l) else {
        return 0;
    };
    if top >= 3 {
        let wid = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        let mps_x = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
        let mps_y = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
        slot.view.stats.death_rev_pos = Some(crate::player::DeathRevPos {
            world: wid,
            rev_id: 0,
            mps: Some((mps_x, mps_y)),
        });
    } else if top == 1 {
        let wid = slot.view.world;
        let idx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
        let found = LUA_WORLD_SNAPSHOT.with(|cell| cell.borrow().revive_positions.get(&(wid, idx)).copied());
        slot.view.stats.death_rev_pos = Some(match found {
            Some((x, y)) => crate::player::DeathRevPos {
                world: wid,
                rev_id: idx,
                mps: Some((x, y)),
            },
            None => crate::player::DeathRevPos {
                world: 57,
                rev_id: 0,
                mps: Some((0xc720, 0x18f40)),
            },
        });
    }
    0
});

lua_cb!(cb_get_fight_state, |ctx, lib, l| {
    let val = ctx.cur_player(l).map(|p| p.stats.fight_state).unwrap_or(0);
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_fight_state, |ctx, lib, l| {
    let val = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.set_fight_state(val);
    }
    0
});

// `LuaSetProtectTime(nFrames)` (`0x08121ea0`): sets `Player[idx].m_nProtectTime = round(nFrames)`.
// Role-level spawn-protection timer is not wired yet, so accept cleanly without Lua error.
lua_cb!(cb_set_protect_time, |_ctx, lib, l| {
    let _frames = (lib.tonumberx)(l, 1, ptr::null_mut()).round() as i32;
    0
});

lua_cb!(cb_add_station, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if id > 0 {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            if !slot.view.stats.stations.contains(&id) {
                slot.view.stats.stations.push(id);
            }
        }
    }
    0
});

lua_cb!(cb_add_termini, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if id > 0 {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            if !slot.view.stats.waypoints.contains(&id) {
                slot.view.stats.waypoints.push(id);
                while slot.view.stats.waypoints.len() > 3 {
                    slot.view.stats.waypoints.remove(0);
                }
            }
        }
    }
    0
});

lua_cb!(cb_get_station_count, |ctx, lib, l| {
    let cnt = ctx.cur_player(l).map(|p| p.stats.stations.len()).unwrap_or(0);
    (lib.pushinteger)(l, cnt as i64);
    1
});

lua_cb!(cb_get_station, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let cur = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let mut visit = 0;
    let mut found = 0;
    for &id in &p.stats.stations {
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
    let id = ctx
        .cur_player(l)
        .and_then(|p| p.stats.waypoints.get(n.saturating_sub(1)).copied())
        .unwrap_or(0);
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
lua_cb!(cb_return_from_portal, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        if let Some(p) = slot.view.stats.portal_pos.take() {
            if p.remaining_frames > 0 {
                slot.view.world = p.world;
                slot.view.x = p.x;
                slot.view.y = p.y;
                slot.view.stats.fight_state = 1;
                slot.outcome.warped = Some((p.world, p.x, p.y));
            }
        }
    }
    0
});

// `LuaUseTownPortal` (`0x8128af0`) -> `KPlayer::UseTownPortal` (`0x080c6c20`).
lua_cb!(cb_use_town_portal, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        if slot.view.stats.fight_state != 0 {
            slot.view.stats.portal_pos = Some(crate::player::PortalPos {
                world: slot.view.world,
                x: slot.view.x,
                y: slot.view.y,
                remaining_frames: crate::player::TOWN_PORTAL_TIME_FRAMES,
            });
            slot.view.stats.fight_state = 0;
            let rev_world = slot.view.stats.rev_pos.0;
            let rw = if rev_world > 0 { rev_world } else { 53 };
            slot.outcome.warped = Some((rw, 0, 0));
        }
    }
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
    let cur_w = ctx.cur_world(l);
    ctx.world_npc_ops.push(NpcOp::Add {
        template_id,
        level,
        world_id: if world_id > 0 { world_id } else { cur_w },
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
        ctx.world_npc_ops.push(NpcOp::Del { npc_id });
    }
    0
});

lua_cb!(cb_revival_all_npc, |ctx, _lib, l| {
    let world_id = ctx.cur_world(l);
    ctx.world_npc_ops.push(NpcOp::RevivalAll { world_id });
    0
});

lua_cb!(cb_set_npc_cur_camp, |ctx, lib, l| {
    let npc_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let camp = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    if npc_id > 0 {
        ctx.world_npc_ops.push(NpcOp::SetCurCamp { npc_id, camp });
    }
    0
});

lua_cb!(cb_set_npc_script, |ctx, lib, l| {
    let npc_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let script = arg_string(lib, l, 2).replace('/', "\\");
    if npc_id > 0 {
        ctx.world_npc_ops.push(NpcOp::SetScript { npc_id, script });
    }
    0
});

// --- Mission (`KMission` / `KMissionArray`) Lua APIs ---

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
pub(in crate::lua_vm) fn travel_price_allow_same(root: &DataRoot, name: &str, cur: i32, next: i32) -> i32 {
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

pub(in crate::lua_vm) fn parse_tab_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

pub(in crate::lua_vm) fn resolve_tab_path(root: &DataRoot, raw_path: &str) -> Option<String> {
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
    let cur_world = ctx.cur_world(l);
    let id = if idx == 0 {
        if ctx.loaded_worlds.contains_key(&cur_world) {
            cur_world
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
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushnumber)(l, 0.0);
        return 1;
    };
    let w = if world == 0 { slot.view.world } else { world };
    slot.outcome.minimap_objs.push((obj_id, w, x, y, label));
    (lib.pushnumber)(l, 1.0);
    1
});

// `HideNpc(name, frames)` (`0x0811d400`): hides matching NPCs in current subworld.
lua_cb!(cb_hide_npc, |ctx, lib, l| {
    let name = arg_string(lib, l, 1);
    let frames = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u64;
    if !name.is_empty() {
        if let Some(world_id) = ctx.cur_player(l).map(|p| p.world) {
            ctx.world_npc_ops.push(NpcOp::Hide {
                world_id,
                name,
                frames,
            });
        }
    }
    0
});

// `NpcIdx2PIdx(npc_idx)` (`0x08138fb0`): maps player NPC index/id to player index.
lua_cb!(cb_npc_idx2pidx, |_ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i64;
    (lib.pushinteger)(l, if idx > 0 { idx } else { 0 });
    1
});

