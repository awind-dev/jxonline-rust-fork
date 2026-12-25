//! Khảm nạm requests of the client (`c2sFoundryRequest`, `0x080f5b30`).
//!
//! The scripts work on copies. The bag, the money and the result change together, and only
//! when the materials are still as the scripts saw them.

use std::collections::HashSet;

use crate::item::ItemInstance;
use crate::listen::World;
use crate::lua_vm::{self, EnchaseEnv, EnchaseType, ScriptPlayerView, MAX_EXTRA, RESULT_UNKNOWN};
use crate::player::CharacterStats;

/// Action, main items in the order of the window, extra items.
type Request = (EnchaseType, Vec<u32>, Vec<u32>);

fn parse<'a>(mut args: impl Iterator<Item = &'a str>) -> Result<Request, String> {
    let list = |v: &str| -> Option<Vec<u32>> { v.split(',').map(|v| v.parse().ok()).collect() };
    let kind = args.next().and_then(|v| v.parse().ok()).and_then(EnchaseType::from_id);
    let main = args.next().and_then(list);
    let extra = args.next().map_or(Some(Vec::new()), list);
    let (Some(kind), Some(main), Some(extra)) = (kind, main, extra) else {
        return Err("fail enchase <type> <uid,...> [<uid,...>]\n".into());
    };
    if main.len() > 3 || extra.len() > MAX_EXTRA {
        return Err("fail enchase_too_many\n".into());
    }
    let mut seen = HashSet::new();
    if !main.iter().chain(&extra).all(|uid| seen.insert(*uid)) {
        return Err("fail enchase_same_item\n".into());
    }
    Ok((kind, main, extra))
}

/// `enchase <type> <uid,uid,...> [<extra uid,...>]`: places in the order of the window.
/// Answers `enchase_result <type> <code> <uid of the new item or 0>`.
pub(crate) fn request<'a>(world: &World, account: &str, args: impl Iterator<Item = &'a str>) -> String {
    match parse(args) {
        Ok((kind, main, extra)) => run(world, account, kind, &main, &extra, None),
        Err(e) => e,
    }
}

/// `enchase_preview` with the same arguments: the chances as `msg` lines. Nothing changes.
/// Materials that do not fit give the same `enchase_result` code as the action.
pub(crate) fn preview<'a>(world: &World, account: &str, args: impl Iterator<Item = &'a str>) -> String {
    let (kind, main, extra) = match parse(args) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let mut view = match player_view(world, account) {
        Ok(view) => view,
        Err(e) => return e,
    };
    let (Some(main), Some(extra)) = (find(&view.stats, &main), find(&view.stats, &extra)) else {
        return "fail no_item\n".into();
    };
    let root = world.root.lock().expect("root");
    match lua_vm::preview_enchase(env(world, &root), kind, main, extra, &mut view) {
        Ok((0, lines)) => lines.iter().map(|l| format!("msg {l}\n")).collect::<String>() + "ok enchase_preview\n",
        Ok((code, _)) => format!("enchase_result {} {code} 0\nok enchase_preview\n", kind as u8),
        Err(e) => {
            eprintln!("enchase_preview: {e}");
            "fail enchase_script\n".into()
        }
    }
}

fn find(stats: &CharacterStats, uids: &[u32]) -> Option<Vec<ItemInstance>> {
    uids.iter().map(|uid| stats.bag.iter().find(|i| i.uid == *uid).cloned()).collect()
}

fn run(
    world: &World,
    account: &str,
    kind: EnchaseType,
    main: &[u32],
    extra: &[u32],
    roll: Option<f64>,
) -> String {
    if crate::trade::is_trading(world, account) {
        return "msg Không thể khảm nạm khi đang giao dịch!\nfail trading\n".into();
    }
    let mut view = match player_view(world, account) {
        Ok(view) => view,
        Err(e) => return e,
    };
    let (Some(main), Some(extra)) = (find(&view.stats, main), find(&view.stats, extra)) else {
        return "fail no_item\n".into();
    };
    let used: Vec<ItemInstance> = main.iter().chain(&extra).cloned().collect();
    let outcome = {
        let root = world.root.lock().expect("root");
        lua_vm::run_enchase(env(world, &root), kind, main, extra, &mut view, roll)
    };
    let outcome = match outcome {
        Ok(o) => o,
        Err(e) => {
            eprintln!("enchase: {e}");
            return format!("enchase_result {} {RESULT_UNKNOWN} 0\nfail enchase_script\n", kind as u8);
        }
    };

    let mut reply = String::new();
    let mut new_uid = 0;
    {
        let mut accounts = world.accounts.lock().expect("accounts");
        let Some(role) = accounts.get_mut(account).and_then(|a| a.role.as_mut()) else {
            return "fail enter first\n".into();
        };
        // Another request may have used the items or the money while the script ran.
        // Lock order: accounts -> trades.
        if role.stats.is_dead() || crate::trade::is_trading(world, account) {
            return "fail enchase_busy\n".into();
        }
        let changed = !outcome.removed.is_empty() || outcome.result.is_some() || outcome.paid != 0;
        if changed {
            let Some((bag, uid)) = settle(&role.stats, &used, &outcome.removed, outcome.result) else {
                return "msg Hành trang đã thay đổi, xin thử lại.\nfail enchase_changed\n".into();
            };
            let Some(cash) = role.stats.cash.checked_sub(outcome.paid).filter(|c| *c >= 0) else {
                return "fail enchase_changed\n".into();
            };
            role.stats.bag = bag;
            role.stats.cash = cash;
            new_uid = uid;
            reply.push_str(&role.stats.stat_line(&world.player_tables));
            reply.push_str(&role.stats.inv_lines());
        }
    }
    for line in &outcome.log {
        println!("enchase {account}: {line}");
    }
    let mut out: String =
        outcome.messages.iter().map(|m| format!("msg {}\n", m.replace(['\r', '\n'], " "))).collect();
    out.push_str(&reply);
    out.push_str(&format!("enchase_result {} {} {new_uid}\nok enchase\n", kind as u8, outcome.code));
    out
}

/// The bag after the exchange, or `None` when an item changed or the result has no room.
fn settle(
    stats: &CharacterStats,
    used: &[ItemInstance],
    removed: &[u32],
    result: Option<ItemInstance>,
) -> Option<(Vec<ItemInstance>, u32)> {
    if !used.iter().all(|item| stats.bag.contains(item)) {
        return None;
    }
    let mut staged = stats.clone();
    staged.bag.retain(|i| !removed.contains(&i.uid));
    let Some(mut item) = result else {
        return Some((staged.bag, 0));
    };
    let uid = item.uid;
    item.grid_tab = used[0].grid_tab;
    staged.add_to_bag(item).ok()?;
    // The new item takes the place of the first material when it fits there.
    let _ = staged.move_in_bag(uid, used[0].grid_tab, used[0].grid_x, used[0].grid_y);
    Some((staged.bag, uid))
}

/// `itemdesc <uid>`: the text that the item's own script gives (`GetDesc`), for the tooltip.
pub(crate) fn describe(world: &World, account: &str, uid: Option<&str>) -> String {
    let Some(uid) = uid.and_then(|v| v.parse::<u32>().ok()) else {
        return "fail itemdesc <uid>\n".into();
    };
    let mut view = match player_view(world, account) {
        Ok(view) => view,
        Err(e) => return e,
    };
    let stats = &view.stats;
    let Some(item) = stats.bag.iter().chain(&stats.store_box).find(|i| i.uid == uid).cloned() else {
        return "fail no_item\n".into();
    };
    if !item.is_ore() {
        return "fail itemdesc none\n".into();
    }
    let Some(script) = world.item_catalog.item_script(item.genre, item.detail, item.particular) else {
        return "fail itemdesc none\n".into();
    };
    let root = world.root.lock().expect("root");
    match lua_vm::describe_item(env(world, &root), script, item, &mut view) {
        Ok(text) => format!("itemdesc {uid} {}\n", text.trim_end().replace('\r', "").replace('\n', "<enter>")),
        Err(e) => {
            eprintln!("itemdesc: {e}");
            "fail itemdesc script\n".into()
        }
    }
}

fn env<'a>(world: &'a World, root: &'a jx_data::DataRoot) -> EnchaseEnv<'a> {
    EnchaseEnv {
        root,
        tables: &world.player_tables,
        loaded_worlds: &world.loaded_worlds,
        catalog: &world.item_catalog,
        next_uid: &world.next_uid,
    }
}

fn player_view(world: &World, account: &str) -> Result<ScriptPlayerView, String> {
    let accounts = world.accounts.lock().expect("accounts");
    let Some(role) = accounts.get(account).and_then(|a| a.role.as_ref()) else {
        return Err("fail enter first\n".into());
    };
    if role.stats.is_dead() {
        return Err("fail player_dead\n".into());
    }
    Ok(ScriptPlayerView {
        name: role.name.clone(),
        team: Default::default(),
        world: role.world,
        x: role.x,
        y: role.y,
        stats: role.stats.clone(),
    })
}

#[cfg(test)]
#[path = "enchase_tests.rs"]
mod tests;
