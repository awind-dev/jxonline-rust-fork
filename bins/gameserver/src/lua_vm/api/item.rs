use super::*;

lua_cb!(cb_get_item_count_ex, |ctx, lib, l| {
    // `GetItemCountEx(questkey_id)` counts `questkey.txt` (`genre == 4`, `detail == id`) in bag
    // (e.g. Thủy Tinh 238/239/240, Tinh Hồng Bảo Thạch 353), with `event_items` fallback.
    let id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let bag_cnt: i32 = p
        .stats
        .bag
        .iter()
        .filter(|it| it.genre == 4 && it.detail as i32 == id)
        .map(|it| (it.count as i32).max(1))
        .sum();
    let total = if bag_cnt > 0 {
        bag_cnt
    } else {
        p.stats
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
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    if let Some(pos) = slot
        .view
        .stats
        .bag
        .iter()
        .position(|it| it.genre == 4 && it.detail as i32 == id)
    {
        if slot.view.stats.bag[pos].count > 1 {
            slot.view.stats.bag[pos].count -= 1;
        } else {
            slot.view.stats.bag.remove(pos);
        }
        (lib.pushinteger)(l, 1);
        return 1;
    }
    let key = id.to_string();
    if let Some(v) = slot.view.stats.event_items.get_mut(&key) {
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
    let Some(p) = ctx.cur_player(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let count: i32 = p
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
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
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
    let avail: i32 = slot
        .view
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
    while i < slot.view.stats.bag.len() && rem > 0 {
        if matches(&slot.view.stats.bag[i]) {
            let stack = (slot.view.stats.bag[i].count as i32).max(1);
            if stack <= rem {
                rem -= stack;
                slot.view.stats.bag.remove(i);
                continue;
            } else {
                slot.view.stats.bag[i].count = (stack - rem) as u16;
                rem = 0;
            }
        }
        i += 1;
    }
    (lib.pushinteger)(l, 1);
    1
});

lua_cb!(cb_ask_client_for_number, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome
            .messages
            .push("Hãy mở bảng Nhân Vật (phím F3) để trực tiếp cộng điểm tiềm năng.".to_string());
    }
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
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    if gold_id > 0 {
        slot.outcome.gold_items.push(gold_id);
        (lib.pushinteger)(l, 1);
    } else {
        (lib.pushinteger)(l, 0);
    }
    1
});

lua_cb!(cb_set_tire_time, |_ctx, _lib, _l| { 0 });

lua_cb!(cb_add_event_item, |ctx, lib, l| {
    let Some(name) = read_str(lib, l, 1) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let Some(slot) = ctx.cur_slot_mut(l) else {
        (lib.pushinteger)(l, 0);
        return 1;
    };
    let entry = slot.view.stats.event_items.entry(name).or_insert(0);
    *entry += 1;
    (lib.pushinteger)(l, 1);
    1
});

lua_cb!(cb_add_item, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top < 2 {
        let Some(name) = read_str(lib, l, 1) else {
            (lib.pushinteger)(l, 0);
            return 1;
        };
        let Some(slot) = ctx.cur_slot_mut(l) else {
            (lib.pushinteger)(l, 0);
            return 1;
        };
        let entry = slot.view.stats.event_items.entry(name).or_insert(0);
        *entry += 1;
        (lib.pushinteger)(l, 1);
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

lua_cb!(cb_del_item, |ctx, lib, l| {
    if let Some(name) = read_str(lib, l, 1) {
        if let Some(slot) = ctx.cur_slot_mut(l) {
            if let Some(v) = slot.view.stats.event_items.get_mut(&name) {
                if *v > 0 {
                    *v -= 1;
                    (lib.pushinteger)(l, 1);
                    return 1;
                }
            }
        }
    }
    (lib.pushinteger)(l, 0);
    1
});

// `LuaGetTaskItemCount` (`0x0812cc30`)
lua_cb!(cb_get_item_count, |ctx, lib, l| {
    let cnt = read_str(lib, l, 1)
        .and_then(|name| ctx.cur_player(l)?.stats.event_items.get(&name).copied())
        .unwrap_or(0);
    (lib.pushinteger)(l, i64::from(cnt));
    1
});

// `LuaHaveItem` (`0x0812c7b0`) returns 1 or 0, never the count. Scripts test
// `HaveItem(x) == 1`, so a count of 2 would stop the quest.
lua_cb!(cb_have_item, |ctx, lib, l| {
    let has = read_str(lib, l, 1)
        .and_then(|name| ctx.cur_player(l)?.stats.event_items.get(&name).copied())
        .is_some_and(|cnt| cnt > 0);
    (lib.pushinteger)(l, i64::from(has));
    1
});

lua_cb!(cb_sale, |ctx, lib, l| {
    let shop_id = (lib.tointegerx)(l, 1, ptr::null_mut()) as i32;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.open_shop = Some(shop_id);
    }
    0
});

// `LuaFoundryItem` (`0x08128450`): tells the client to open the window.
lua_cb!(cb_foundry_item, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.open_enchase = true;
    }
    0
});

lua_cb!(cb_open_box, |ctx, _lib, l| {
    // Mirrors `LuaOpenBox` (`0x0813ee70`): refuse when player is in fight mode (`m_FightMode != 0`).
    if let Some(slot) = ctx.cur_slot_mut(l) {
        if slot.view.stats.fight_state == 0 {
            slot.outcome.open_box = true;
        }
    }
    0
});

lua_cb!(cb_open_datau, |ctx, _lib, l| {
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.open_datau = true;
    }
    0
});

lua_cb!(cb_get_give_item_unit, |_ctx, lib, l| {
    let idx = (lib.tointegerx)(l, 1, ptr::null_mut());
    let uid = GIVE_ITEMS.with(|g| {
        if idx >= 1 {
            g.borrow().get(idx as usize - 1).copied().unwrap_or(0)
        } else {
            0
        }
    });
    (lib.pushinteger)(l, uid as i64);
    1
});

lua_cb!(cb_get_item_prop, |ctx, lib, l| {
    // Verified `jx_linux_y::LuaGetItemProp` (`0x081399a0`): returns
    // (genre, detail, particular, level, series, nLuck).
    // Note: `ItemInstance` does not currently store `m_GeneratorParam.nLuck` (+0x200);
    // `seasonnpc.lua` / `tasklink_head.lua` ignore `nLuck`, so the 6th return value is 0.
    let uid = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    if let Some(it) = ctx
        .cur_player(l)
        .and_then(|p| p.stats.bag.iter().find(|it| it.uid == uid))
    {
        (lib.pushinteger)(l, it.genre as i64);
        (lib.pushinteger)(l, it.detail as i64);
        (lib.pushinteger)(l, it.particular as i64);
        (lib.pushinteger)(l, it.level as i64);
        (lib.pushinteger)(l, it.series as i64);
        (lib.pushinteger)(l, 0);
        6
    } else {
        for _ in 0..6 {
            (lib.pushinteger)(l, 0);
        }
        6
    }
});

lua_cb!(cb_get_item_magic_attrib, |ctx, lib, l| {
    // Verified `jx_linux_y::LuaGetItemMagicAttrib` (`0x08138770`): only equipment (`genre == 0`)
    // and 1-based slot index `1..=6` return (nAttribType, nValue[0], nValue[1], nValue[2]).
    // Note: `MagicLine` stores `(attr_id, val, param3)` without `nValue[1]` (`p2` at +0x08),
    // and `tasklink_head.lua` only compares `magictype` and `p1`, so `p2` returns 0.
    let uid = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    let idx = (lib.tointegerx)(l, 2, ptr::null_mut());
    if let Some(m) = (1..=6)
        .contains(&idx)
        .then(|| {
            ctx.cur_player(l).and_then(|p| {
                p.stats
                    .bag
                    .iter()
                    .find(|it| it.uid == uid && it.genre == crate::item::ITEM_GENRE_EQUIP)
            })
        })
        .flatten()
        .and_then(|it| it.magic.get(idx as usize - 1))
    {
        (lib.pushinteger)(l, m.attr_id as i64);
        (lib.pushinteger)(l, m.val as i64);
        (lib.pushinteger)(l, 0);
        (lib.pushinteger)(l, m.param3 as i64);
    } else {
        for _ in 0..4 {
            (lib.pushinteger)(l, 0);
        }
    }
    4
});

lua_cb!(cb_remove_item_by_index, |ctx, lib, l| {
    // Verified `jx_linux_y::LuaRemoveItemByIndex` (`0x081270e0`): calls
    // `KItemList::Remove(int)` (`0x0807af60`) and `KItemSet::Remove(idx, player, 0x0d, 1)`
    // (`0x080825b0`). Removes the entire `KItem` slot/stack from the player's inventory
    // (does not decrement count by 1, and is not restricted to `GIVE_ITEMS`).
    let uid = (lib.tointegerx)(l, 1, ptr::null_mut()) as u32;
    let mut removed = false;
    if let Some(slot) = ctx.cur_slot_mut(l) {
        if let Some(pos) = slot.view.stats.bag.iter().position(|it| it.uid == uid) {
            slot.view.stats.bag.remove(pos);
            removed = true;
        }
    }
    (lib.pushinteger)(l, i64::from(removed));
    1
});

lua_cb!(cb_noop_zero, |_ctx, lib, l| {
    (lib.pushinteger)(l, 0);
    1
});
