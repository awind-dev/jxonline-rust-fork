use super::*;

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
    let Some(p) = ctx.cur_player(l) else {
        push_str(lib, l, "");
        return 1;
    };
    let fac = normalize_faction_id(&p.stats.faction);
    push_str(lib, l, fac);
    1
});

lua_cb!(cb_get_account, |ctx, lib, l| {
    if ctx.cur_player(l).is_none() {
        push_str(lib, l, "");
        return 1;
    }
    push_str(lib, l, "player");
    1
});

lua_cb!(cb_set_faction, |ctx, lib, l| {
    // Mirrors `LuaChangePlayerFaction` (`0x0812a860`):
    // 1. Always calls `LeaveCurFaction` (`0x080c3050`): clears current faction, sets camp = 4.
    // 2. Empty name returns 1.
    // 3. Otherwise calls `AddFaction(series, name)` (`0x080c3130` / `0x080d9b40` / `0x080d9a10`):
    //    on success sets faction, last_faction, camp (and cur_camp), returns 1;
    //    on failure returns 0 (leaving current faction cleared and camp = 4).
    let name = read_str(lib, l, 1).unwrap_or_default();
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    slot.view.stats.faction.clear();
    slot.view.stats.camp = 4;
    slot.view.stats.cur_camp = 4;
    if name.is_empty() {
        (lib.pushinteger)(l, 1);
        return 1;
    }
    let fid = crate::player::faction_id(&name);
    if fid >= 0 && crate::player::faction_matches_series(slot.view.stats.series, fid) {
        let norm = normalize_faction_id(&name).to_string();
        let camp = crate::player::faction_camp(&norm);
        slot.view.stats.faction = norm;
        slot.view.stats.last_faction = fid;
        slot.view.stats.camp = camp;
        slot.view.stats.cur_camp = camp;
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_get_series, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.series as i64);
    1
});

// `LuaGetLevel` (`0x08124430`): returns 0 values (`nil`) when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_get_level, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        return 0;
    };
    (lib.pushinteger)(l, p.stats.level as i64);
    1
});

// `LuaGetTeamSize` (`0x08127460`): returns 0 when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_get_team_size, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.team.size());
    1
});

lua_cb!(cb_is_captain, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let v = p.team.id != 0 && p.team.is_leader;
    (lib.pushinteger)(l, i64::from(v));
    1
});

lua_cb!(cb_get_team, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.team.id as i64);
    1
});

// `LuaGetTeamMemberId` (`0x08127510`): pushes `-1` when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_get_team_member, |ctx, lib, l| {
    let n = (lib.tointegerx)(l, 1, ptr::null_mut());
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, -1);
        return 1;
    };
    (lib.pushinteger)(l, p.team.member(n));
    1
});

// LeaveTeam(): leave now in the view (camp restored, R7); the caller applies it to the party.
lua_cb!(cb_leave_team, |ctx, _lib, l| {
    let Some(slot) = ctx.cur_slot_mut(l) else {
        return 0;
    };
    if slot.view.team.id != 0 {
        slot.view.team = ScriptTeamView::default();
        slot.view.stats.cur_camp = slot.view.stats.camp;
        slot.outcome.leave_team = true;
    }
    0
});

lua_cb!(cb_add_repute, |ctx, lib, l| {
    let amount = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.add_repute(amount);
    }
    0
});

lua_cb!(cb_get_repute, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.repute() as i64);
    1
});

lua_cb!(cb_get_lead_level, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.lead_level as i64);
    1
});

lua_cb!(cb_get_sex, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.sex as i64);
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
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.camp as i64);
    1
});

lua_cb!(cb_get_cur_camp, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.cur_camp as i64);
    1
});

lua_cb!(cb_set_camp, |ctx, lib, l| {
    let v = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.camp = v;
    }
    0
});

lua_cb!(cb_set_cur_camp, |ctx, lib, l| {
    let v = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.cur_camp = v;
    }
    0
});

lua_cb!(cb_get_rank, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.rank as i64);
    1
});

lua_cb!(cb_set_rank, |ctx, lib, l| {
    let v = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.rank = v;
    }
    0
});

lua_cb!(cb_get_magic_point, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.skill_points as i64);
    1
});

lua_cb!(cb_add_own_exp, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tables = ctx.tables;
    if amt > 0 {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.view.stats.add_exp(amt, tables);
        }
    }
    0
});

lua_cb!(cb_msg2faction, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let idx = if top >= 2 { 2 } else { 1 };
    if let Some(msg) = read_str(lib, l, idx) {
        if !msg.trim().is_empty() {
            if let Some(slot) = ctx.cur_slot_mut(l) {
                slot.outcome.messages.push(msg);
            }
        }
    }
    0
});

// `LuaGetTaskValue` (`0x0813aaf0`): pushes `nil` when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_get_task, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushnil)(l);
        return 1;
    };
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = p.stats.tasks.get(&id).copied().unwrap_or(0);
    (lib.pushinteger)(l, val as i64);
    1
});

// `LuaSetTaskValue` (`0x08127fb0`): no-op when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_set_task, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.tasks.insert(id, val);
    }
    0
});

lua_cb!(cb_get_task_temp, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = if (0..=255).contains(&id) {
        p.stats.task_temps.get(&id).copied().unwrap_or(0)
    } else {
        0
    };
    (lib.pushinteger)(l, val as i64);
    1
});

lua_cb!(cb_set_task_temp, |ctx, lib, l| {
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let val = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
    if (0..=255).contains(&id) {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.view.stats.task_temps.insert(id, val);
        }
    }
    0
});

// `LuaGetPlayerCashMoney` (`0x081246c0`): returns 0 when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_get_cash, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.cash as i64);
    1
});

// `LuaPlayerPayMoney` (`0x08129140`): returns 0 and leaves everyone untouched when invalid.
lua_cb!(cb_pay, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    if amt >= 0 && slot.view.stats.cash >= amt {
        slot.view.stats.cash -= amt;
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

// `LuaPlayerEarnMoney` (`0x081290d0`): no-op when `GetPlayerIndex(L) <= 0`.
lua_cb!(cb_earn, |ctx, lib, l| {
    let amt = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if amt > 0 {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.view.stats.cash = slot.view.stats.cash.saturating_add(amt);
        }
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
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.learn_magic(skill_id, level);
        slot.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_del_magic, |ctx, _lib, l| {
    if let Some(skill_id) = resolve_skill_arg(ctx, l, 1) {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.view.stats.del_magic(skill_id);
            slot.outcome.skills_changed = true;
        }
    }
    0
});

lua_cb!(cb_have_magic, |ctx, lib, l| {
    let skill_id = resolve_skill_arg(ctx, l, 1);
    let lv = ctx
        .cur_player(l)
        .and_then(|p| skill_id.map(|sid| p.stats.have_magic(sid)))
        .unwrap_or(-1);
    (lib.pushinteger)(l, lv as i64);
    1
});

lua_cb!(cb_add_magic_point, |ctx, lib, l| {
    let pts = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.skill_points = slot.view.stats.skill_points.saturating_add(pts).max(0);
    }
    0
});

lua_cb!(cb_rollback_skill, |ctx, lib, l| {
    // Mirrors `KSkillList::ClearSkillLevel(true)` (`KSkillList.cpp:574`):
    // reset non-physical skill levels to 0 while keeping every learned skill entry
    // so the player can re-allocate points without re-learning from the sect master.
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let refunded = slot.view.stats.reset_skill_levels();
    slot.outcome.skills_changed = true;
    (lib.pushinteger)(l, refunded as i64);
    1
});

lua_cb!(cb_clear_magic_point, |ctx, _lib, l| {
    let Some(slot) = ctx.cur_slot_mut(l) else {
        return 0;
    };
    let mut refunded: i32 = 0;
    for s in &mut slot.view.stats.skills {
        if !matches!(s.id, 1 | 2 | 53 | 210 | 400) {
            refunded = refunded.saturating_add(s.level.max(0));
            s.level = 0;
        }
    }
    slot.view.stats.skill_points = slot.view.stats.skill_points.saturating_add(refunded).max(0);
    slot.outcome.skills_changed = true;
    0
});

lua_cb!(cb_kick_out_self, |ctx, _lib, l| {
    // Original JX1 `KickOutSelf()` forced a relog to re-sync skill/stat tables after Tẩy Tủy;
    // our server syncs skills live via `skills_changed`, so avoid dropping the connection.
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.skills_changed = true;
    }
    0
});

lua_cb!(cb_update_skill, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.skills_changed = true;
    }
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
    if let Some(v) = ctx.cur_player(l).and_then(|p| read_stat_for_lua(&p.stats, StatKind::Strength, mode)) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_dex, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = ctx.cur_player(l).and_then(|p| read_stat_for_lua(&p.stats, StatKind::Dexterity, mode)) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_vit, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = ctx.cur_player(l).and_then(|p| read_stat_for_lua(&p.stats, StatKind::Vitality, mode)) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_eng, |ctx, lib, l| {
    let mode = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(v) = ctx.cur_player(l).and_then(|p| read_stat_for_lua(&p.stats, StatKind::Energy, mode)) {
        (lib.pushinteger)(l, v as i64);
    } else {
        (lib.pushnil)(l);
    }
    1
});

lua_cb!(cb_get_prop, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    (lib.pushinteger)(l, p.stats.attr_points as i64);
    1
});

lua_cb!(cb_add_strg, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tables = ctx.tables;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.adjust_stat_delta(StatKind::Strength, delta, tables);
    }
    0
});

lua_cb!(cb_add_dex, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tables = ctx.tables;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.adjust_stat_delta(StatKind::Dexterity, delta, tables);
    }
    0
});

lua_cb!(cb_add_vit, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tables = ctx.tables;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.adjust_stat_delta(StatKind::Vitality, delta, tables);
    }
    0
});

lua_cb!(cb_add_eng, |ctx, lib, l| {
    let delta = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let tables = ctx.tables;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.adjust_stat_delta(StatKind::Energy, delta, tables);
    }
    0
});

lua_cb!(cb_disabled_use_town_p, |ctx, lib, l| {
    let flag = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.view.stats.disabled_use_town_p = flag != 0;
    }
    0
});

lua_cb!(cb_is_disabled_use_town_p, |ctx, lib, l| {
    let disabled = ctx.cur_player(l).is_some_and(|p| p.stats.disabled_use_town_p);
    (lib.pushinteger)(l, i64::from(disabled));
    1
});

// `DisabledTeam(flag)` (`0x08132aa0`): bit `0x0400` in `KPlayer::m_dwDisabledFuncFlag`.
lua_cb!(cb_disabled_team, |ctx, lib, l| {
    if (lib.gettop)(l) <= 0 {
        (lib.pushinteger)(l, 0);
        return 1;
    }
    let flag = (lib.tonumberx)(l, 1, ptr::null_mut()) as i32;
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    slot.view.stats.disabled_team = flag != 0;
    (lib.pushinteger)(l, 1);
    1
});

// `IsDisabledTeam()` (`0x08145740`): returns 1 if bit `0x0400` is set, else 0.
lua_cb!(cb_is_disabled_team, |ctx, lib, l| {
    let disabled = ctx.cur_player(l).is_some_and(|p| p.stats.disabled_team);
    (lib.pushinteger)(l, i64::from(disabled));
    1
});

// `GetExpPercent()` (`0x0812e810` -> `KPlayer::GetExpPercent` `0x080bf7f0`): `-100..=100`.
lua_cb!(cb_get_exp_percent, |ctx, lib, l| {
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let pct = crate::pk::exp_percent(p.stats.exp, p.stats.next_exp);
    (lib.pushinteger)(l, pct as i64);
    1
});

lua_cb!(cb_get_player_rev, |ctx, lib, l| {
    let (wid, rev_id) = ctx.cur_player(l).map(|p| p.stats.rev_pos).unwrap_or((0, 0));
    (lib.pushinteger)(l, wid as i64);
    (lib.pushinteger)(l, rev_id as i64);
    2
});
// `AddLeadExp(amount)` (`0x08123270`): adds leadership experience to the player.
lua_cb!(cb_add_lead_exp, |ctx, lib, l| {
    let amount = (lib.tointegerx)(l, 1, ptr::null_mut()) as i64;
    if amount > 0 {
        let tables = ctx.tables;
        if let Some(slot) = ctx.cur_slot_mut(l) {
            let _ = slot.view.stats.add_lead_exp(amount, tables);
        }
    }
    0
});
