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

