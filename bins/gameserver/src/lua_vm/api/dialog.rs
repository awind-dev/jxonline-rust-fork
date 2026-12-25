use super::*;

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
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.dialog = Some(LuaDialog::Select { text, options });
    }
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
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.dialog = Some(LuaDialog::Select { text, options });
    }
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
        if let Some(slot) = ctx.cur_slot_mut(l) {
            slot.outcome.dialog = Some(LuaDialog::Talk { pages, callback });
        }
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
            if let Some(slot) = ctx.cur_slot_mut(l) {
                slot.view.stats.add_note(&clean);
                slot.outcome.notes_changed = true;
            }
        }
    }
    0
});

lua_cb!(cb_show_ladder, |ctx, lib, l| {
    // Matches `LuaShowLadder` (`0x081236e0`): `ShowLadder(nLadderCount, id1, id2, ...)`,
    // clamps `count = min(nLadderCount, argc - 1)`, sends opcode `0x97`, always returns 0.
    let argc = (lib.gettop)(l);
    if argc > 1 {
        let mut ok = 0;
        let requested = (lib.tonumberx)(l, 1, &mut ok);
        let raw_count = if ok != 0 { requested.round() as i64 } else { 0 };
        if raw_count > 0 {
            let count = raw_count.min((argc - 1) as i64).min(51) as usize;
            let mut boards = Vec::with_capacity(count);
            for i in 0..count {
                let mut id_ok = 0;
                let raw_id = (lib.tonumberx)(l, (i + 2) as c_int, &mut id_ok);
                if id_ok != 0 {
                    let id = raw_id.round() as i64;
                    if (1..=jx_role::LADDER_COUNT as i64).contains(&id) {
                        boards.push(id as usize);
                    }
                }
            }
            if !boards.is_empty() {
                if let Some(slot) = ctx.cur_slot_mut(l) {
                    slot.outcome.ladder_boards = boards;
                }
            }
        }
    }
    0
});

pub(crate) fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

lua_cb!(cb_msg2player, |ctx, lib, l| {
    if let Some(msg) = read_str(lib, l, 1) {
        if !msg.trim().is_empty() {
            if let Some(slot) = ctx.cur_slot_mut(l) {
                slot.outcome.messages.push(msg);
            }
        }
    }
    0
});

/// `Prise(title, opt1, opt2, opt3)` (`0x8130740`): 3-choice reward dialog where each option is
/// `"<label>/<icon>/<args>/<callback>"`.
lua_cb!(cb_prise, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    let text = read_str(lib, l, 1).unwrap_or_default();
    let mut options = Vec::new();
    for i in 2..=top {
        let Some(raw) = read_str(lib, l, i) else { continue };
        let parts: Vec<&str> = raw.split('/').collect();
        if parts.len() >= 4 {
            let label = parts[0].trim().to_string();
            let icon = parts[1].trim().parse::<u8>().unwrap_or(0);
            let args = parts[2].trim();
            let cb = parts[3].trim();
            let cb_call = if args.is_empty() {
                cb.to_string()
            } else {
                format!("#{cb}({args})")
            };
            options.push((label, cb_call, icon));
        } else {
            let (l, c) = split_opt(&raw);
            options.push((l, c, 0));
        }
    }
    if let Some(slot) = ctx.cur_slot_mut(l) {
        slot.outcome.dialog = Some(LuaDialog::Prise { text, options });
    }
    0
});

lua_cb!(cb_msg2subworld, |ctx, lib, l| {
    if let Some(msg) = read_str(lib, l, 1) {
        if !msg.trim().is_empty() {
            ctx.world_broadcasts.push(BroadcastOp::SystemInfo {
                msg: truncate_utf8_bytes(&msg, 256),
            });
        }
    }
    0
});

lua_cb!(cb_add_global_news, |ctx, lib, l| {
    if (lib.gettop)(l) >= 1 {
        if let Some(msg) = read_str(lib, l, 1) {
            if !msg.trim().is_empty() {
                ctx.world_broadcasts.push(BroadcastOp::GlobalNews {
                    msg: truncate_utf8_bytes(&msg, 300),
                });
            }
        }
    }
    0
});

lua_cb!(cb_add_global_count_news, |ctx, lib, l| {
    let top = (lib.gettop)(l);
    if top >= 1 {
        let count = if top >= 2 {
            let v = (lib.tointegerx)(l, 2, ptr::null_mut()) as i32;
            if v <= 0 { 1 } else { v }
        } else {
            1
        };
        if let Some(msg) = read_str(lib, l, 1) {
            if !msg.trim().is_empty() {
                ctx.world_broadcasts.push(BroadcastOp::GlobalCountNews {
                    msg: truncate_utf8_bytes(&msg, 300),
                    count,
                });
            }
        }
    }
    0
});

