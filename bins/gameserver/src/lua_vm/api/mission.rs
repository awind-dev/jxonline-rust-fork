use super::*;

lua_cb!(cb_open_mission, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 {
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::Open {
            world_id,
            mission_id,
        });
    }
    0
});

lua_cb!(cb_close_mission, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 {
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::Close {
            world_id,
            mission_id,
        });
    }
    0
});

lua_cb!(cb_run_mission, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    if mission_id > 0 {
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::Run {
            world_id,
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::StartTimer {
            world_id,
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::StopTimer {
            world_id,
            mission_id,
            timer_id,
        });
    }
    0
});

lua_cb!(cb_get_mission_v, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as usize;
    let mission_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    let world_id = ctx.cur_world(l);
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
    let world_id = ctx.cur_world(l);
    ctx.world_mission_ops.push(MissionOp::SetV {
        world_id,
        mission_id,
        idx,
        val,
    });
    0
});

lua_cb!(cb_get_mission_s, |ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let mission_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32;
    let world_id = ctx.cur_world(l);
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
    let world_id = ctx.cur_world(l);
    ctx.world_mission_ops.push(MissionOp::SetS {
        world_id,
        mission_id,
        idx,
        val,
    });
    0
});

lua_cb!(cb_get_ms_rest_time, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let timer_id = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as u32 & 0xff;
    let world_id = ctx.cur_world(l);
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::AddPlayer {
            world_id,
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::DelPlayer {
            world_id,
            mission_id,
            group,
        });
    }
    0
});

lua_cb!(cb_get_ms_player_count, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let group = (lib.tointegerx)(l, 2, ptr::null_mut()).clamp(0, 255) as u8;
    let world_id = ctx.cur_world(l);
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
    let world_id = ctx.cur_world(l);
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
    let world_id = ctx.cur_world(l);
    let active_pid = ctx.current_player_id(l);
    let idx = LUA_WORLD_SNAPSHOT.with(|cell| {
        let snap = cell.borrow();
        let target_pid = if pid > 0 {
            pid
        } else {
            active_pid.unwrap_or(snap.self_player_id)
        };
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
    let world_id = ctx.cur_world(l);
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::MsgAll {
            world_id,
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::MsgGroup {
            world_id,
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
        let world_id = ctx.cur_world(l);
        ctx.world_mission_ops.push(MissionOp::MsgPlayer {
            world_id,
            mission_id,
            msg,
        });
    }
    0
});

// `GetMSIdxGroup(mission_id, msd_idx)` (`0x08145f10`).
lua_cb!(cb_get_ms_idx_group, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msd_idx = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as usize;
    let world_id = ctx.cur_player(l).map(|p| p.world).unwrap_or(0);
    let group = LUA_WORLD_SNAPSHOT.with(|cell| {
        cell.borrow()
            .missions
            .get(&(world_id, mission_id))
            .and_then(|m| m.members.iter().find(|(i, _, _)| *i == msd_idx).map(|(_, _, g)| *g))
            .unwrap_or(0)
    });
    (lib.pushinteger)(l, group as i64);
    1
});

// `GetPMParam(mission_id, msd_idx, param_idx)` (`0x08148380`).
lua_cb!(cb_get_pm_param, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msd_idx = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as usize;
    let param_idx = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let world_id = ctx.cur_player(l).map(|p| p.world).unwrap_or(0);
    let val = LUA_WORLD_SNAPSHOT.with(|cell| {
        cell.borrow()
            .missions
            .get(&(world_id, mission_id))
            .and_then(|m| m.member_params.get(&msd_idx).copied())
            .map(|(p1, p2)| match param_idx {
                1 => p1,
                2 => p2,
                _ => 0,
            })
            .unwrap_or(0)
    });
    (lib.pushinteger)(l, val as i64);
    1
});

// `SetPMParam(mission_id, msd_idx, param_idx, value)` (`0x081486b0`).
lua_cb!(cb_set_pm_param, |ctx, lib, l| {
    let mission_id = (lib.tointegerx)(l, 1, ptr::null_mut()).max(0) as u32;
    let msd_idx = (lib.tointegerx)(l, 2, ptr::null_mut()).max(0) as usize;
    let param_idx = (lib.tointegerx)(l, 3, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 4, ptr::null_mut()) as i32;
    if mission_id > 0 && msd_idx > 0 && (param_idx == 1 || param_idx == 2) {
        if let Some(world_id) = ctx.cur_player(l).map(|p| p.world) {
            ctx.world_mission_ops.push(MissionOp::SetParam {
                world_id,
                mission_id,
                msd_idx,
                param_idx,
                val,
            });
        }
    }
    0
});

