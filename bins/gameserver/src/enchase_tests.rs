//! Numbers here come from the tables of the scripts: `004/itemvalue/ore.txt` (level 1 to 10 =
//! 10 000, 50 000, 225 000, 900 000, 3 300 000, ...), `equip_normal_magic.txt` (50 000 for an item
//! without lines) and `equip_enchasable_socket.txt` (50 000 for one slot, 200 000 for two, ...).

use super::*;
use crate::item::QUALITY_PURPLE;
use crate::listen::tests::world_with_role;

const ACCT: &str = "smith";
const CASH: i32 = 1_000_000;

struct Shop {
    world: World,
}

impl Shop {
    fn open() -> Option<Self> {
        let world = world_with_role(ACCT)?;
        world.root.lock().unwrap().read_text(r"\settings\item\foundryresdemand.ini").ok()?;
        let shop = Self { world };
        shop.with(|s| {
            s.bag.clear();
            s.cash = CASH;
        });
        Some(shop)
    }

    fn with<R>(&self, f: impl FnOnce(&mut CharacterStats) -> R) -> R {
        f(&mut self.world.accounts.lock().unwrap().get_mut(ACCT).unwrap().role.as_mut().unwrap().stats)
    }

    fn uid(&self) -> u32 {
        self.world.next_uid.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    fn put(&self, item: ItemInstance) -> u32 {
        let uid = item.uid;
        self.with(|s| s.add_to_bag(item).expect("room"));
        uid
    }

    fn ore(&self, kind: u16, level: i32, series: u8, attr: i16) -> u32 {
        self.put(self.world.item_catalog.make_ore(1, kind, level, series, attr, self.uid()).unwrap())
    }

    fn plain(&self, detail: u16, series: u8) -> u32 {
        self.put(self.world.item_catalog.make_lua_item(0, detail, 0, 5, series, self.uid()).unwrap())
    }

    fn blank(&self, detail: u8, series: u8) -> u32 {
        self.put(self.world.item_catalog.make_card_purple(detail, series, false, self.uid()).unwrap())
    }

    /// Result code and ID of the new item.
    fn run(&self, kind: EnchaseType, main: &[u32], extra: &[u32], roll: f64) -> (i32, u32) {
        let reply = run(&self.world, ACCT, kind, main, extra, Some(roll));
        let line = reply.lines().find_map(|l| l.strip_prefix("enchase_result ")).unwrap_or_else(|| panic!("{reply}"));
        assert!(reply.ends_with("ok enchase\n"), "{reply}");
        let v: Vec<&str> = line.split(' ').collect();
        assert_eq!(v[0], (kind as u8).to_string());
        (v[1].parse().unwrap(), v[2].parse().unwrap())
    }

    fn item(&self, uid: u32) -> ItemInstance {
        self.with(|s| s.bag.iter().find(|i| i.uid == uid).cloned()).expect("item in the bag")
    }

    fn bag(&self) -> Vec<u32> {
        self.with(|s| s.bag.iter().map(|i| i.uid).collect())
    }

    fn paid(&self) -> i32 {
        CASH - self.with(|s| s.cash)
    }
}

macro_rules! shop {
    () => {
        match Shop::open() {
            Some(s) => s,
            None => return,
        }
    };
}

#[test]
fn upgrade_takes_three_stones_and_loses_one_on_failure() {
    // One stone of level 1 is worth 10 000, level 2 is worth 50 000: 10 000 / (50 000 - 20 000).
    let s = shop!();
    let stones: Vec<u32> = (0..3).map(|_| s.ore(147, 1, 0, 0)).collect();
    assert_eq!(s.run(EnchaseType::UpgradeStone, &stones, &[], 0.334), (1, 0));
    assert_eq!((s.bag(), s.paid()), (stones[1..].to_vec(), 5000));

    let stones = [stones[1], stones[2], s.ore(147, 1, 0, 0)];
    let (code, uid) = s.run(EnchaseType::UpgradeStone, &stones, &[], 0.333);
    assert_eq!((code, s.bag(), s.paid()), (0, vec![uid], 10_000));
    let stone = s.item(uid);
    assert_eq!((stone.particular, stone.level), (147, 2));
}

#[test]
fn upgrade_keeps_the_attribute_and_refuses_wrong_stones() {
    let s = shop!();
    let ores: Vec<u32> = (0..3).map(|_| s.ore(201, 4, 2, 85)).collect();
    let (code, uid) = s.run(EnchaseType::UpgradeOre, &ores, &[], 0.0);
    let ore = s.item(uid);
    assert_eq!((code, ore.particular, ore.level, ore.series, ore.ma_levels[0]), (0, 201, 5, 2, 85));

    let before = (s.bag(), s.paid());
    let refused = |kind, main: &[u32], want: i32| {
        let bag = s.bag();
        assert_eq!(s.run(kind, main, &[], 0.0), (want, 0));
        assert_eq!((s.bag(), s.paid()), (bag, before.1));
    };
    let (a, b, c) = (s.ore(147, 3, 0, 0), s.ore(147, 3, 0, 0), s.ore(147, 4, 0, 0));
    refused(EnchaseType::UpgradeStone, &[a, b], 4);
    refused(EnchaseType::UpgradeStone, &[a, b, c], 5);
    refused(EnchaseType::UpgradeStone, &[a, b, uid], 8);
    let full: Vec<u32> = (0..3).map(|_| s.ore(147, 10, 0, 0)).collect();
    refused(EnchaseType::UpgradeStone, &full, 3);
    let (x, x2) = (s.ore(201, 5, 3, 85), s.ore(201, 5, 3, 85));
    let (y, y2) = (s.ore(201, 5, 2, 86), s.ore(201, 5, 2, 86));
    refused(EnchaseType::UpgradeOre, &[uid, x, x2], 7);
    refused(EnchaseType::UpgradeOre, &[uid, y, y2], 6);
}

#[test]
fn refine_level_follows_the_value_of_the_jewels() {
    // 3 x 50 000 lies between level 2 and level 3. The chances of level 1 to 4 are
    // 2.58 %, 49.02 %, 45.98 % and 2.42 %.
    for (roll, level) in [(0.025, 1), (0.027, 2), (0.515, 2), (0.517, 3), (0.975, 3), (0.977, 4)] {
        let s = shop!();
        let jewels = [s.plain(3, 0), s.plain(4, 1), s.plain(9, 2)];
        let (code, uid) = s.run(EnchaseType::Refine, &jewels, &[], roll);
        assert_eq!((code, s.item(uid).level, s.bag(), s.paid()), (0, level, vec![uid], 1000), "{roll}");
    }
    let s = shop!();
    let (ring, amulet, stone) = (s.plain(3, 0), s.plain(4, 0), s.ore(147, 5, 0, 0));
    assert_eq!(s.run(EnchaseType::Refine, &[ring, amulet, stone], &[], 0.5), (8, 0));
    assert_eq!((s.bag().len(), s.paid()), (3, 0));
}

#[test]
fn forge_gives_a_blank_with_the_base_values_of_the_item() {
    // 225 000 lies between two slots and three slots: 3.62 %, 68.72 %, 26.28 %, 1.38 %.
    for (level, roll, slots) in [(3, 0.03, 1), (3, 0.5, 2), (3, 0.8, 3), (3, 0.99, 4), (5, 0.99, 5)] {
        let s = shop!();
        let armor = s.plain(2, 3);
        let old = s.item(armor);
        let (code, uid) = s.run(EnchaseType::Forge, &[armor, s.ore(147, level, 0, 0)], &[], roll);
        let new = s.item(uid);
        assert_eq!((code, new.quality, new.enchase_slots(), new.magic.len()), (0, QUALITY_PURPLE, slots, 0));
        assert_eq!((new.detail, new.series, new.level, new.defense), (old.detail, old.series, old.level, old.defense));
        assert_eq!((new.grid_tab, new.grid_x, new.grid_y), (old.grid_tab, old.grid_x, old.grid_y));
        assert_eq!((s.bag(), s.paid()), (vec![uid], 10_000));
    }
    // A stone of level 1 is worth less than one slot: both materials are lost.
    let s = shop!();
    assert_eq!(s.run(EnchaseType::Forge, &[s.plain(2, 3), s.ore(147, 1, 0, 0)], &[], 0.0), (1, 0));
    assert_eq!((s.bag(), s.paid()), (vec![], 10_000));

    // Jewels, purple items and Hoàng Kim items are no material.
    let gold = s.world.item_catalog.make_gold_equip_by_id(1, s.uid(), 1);
    let stone = s.ore(147, 5, 0, 0);
    let mut wrong = vec![s.plain(3, 0), s.blank(2, 0)];
    wrong.extend(gold.map(|g| s.put(g)));
    for uid in wrong {
        assert_eq!(s.run(EnchaseType::Forge, &[uid, stone], &[], 0.5), (8, 0));
        s.item(uid);
    }
}

#[test]
fn distill_moves_the_line_of_the_ore_slot() {
    let s = shop!();
    let blue = || (0..50).find_map(|_| s.world.item_catalog.make_card_blue(5, 1, s.uid()).filter(|b| b.magic.len() >= 2));
    let boots = blue().expect("blue boots with two lines");
    let attr = boots.magic[0].attr_id;
    let hidden = boots.magic[1].attr_id;
    let boots = s.put(boots);
    let stone = s.ore(147, 10, 0, 0);
    // Slot 2 is a hidden line, so the ore must have the element of the item.
    assert_eq!(s.run(EnchaseType::Distill, &[boots, stone, s.ore(150, 1, 2, 0)], &[], 0.5), (7, 0));
    let plain = s.plain(5, 1);
    assert_eq!(s.run(EnchaseType::Distill, &[plain, stone, s.ore(149, 1, 1, 0)], &[], 0.5), (6, 0));
    assert_eq!(s.paid(), 0);

    let (code, uid) = s.run(EnchaseType::Distill, &[boots, stone, s.ore(149, 1, 1, 0)], &[], 0.5);
    let ore = s.item(uid);
    assert_eq!((code, ore.particular, ore.level, ore.series, ore.ma_levels[0]), (0, 200, 10, 1, attr as i16));
    assert_eq!(s.paid(), 5000);
    assert!(!s.bag().contains(&boots) && !s.bag().contains(&stone));

    let boots = blue().map(|mut b| {
        b.magic[1].attr_id = hidden;
        s.put(b)
    });
    let (code, uid) =
        s.run(EnchaseType::Distill, &[boots.unwrap(), s.ore(147, 10, 0, 0), s.ore(150, 1, 1, 0)], &[], 0.5);
    assert_eq!((code, s.item(uid).particular, s.item(uid).ma_levels[0]), (0, 201, hidden as i16));
}

#[test]
fn enchase_fills_the_slots_in_order() {
    let s = shop!();
    let catalog = &s.world.item_catalog;
    let ores = catalog.make_card_ores(5, 2, || s.uid());
    assert_eq!(ores.len(), 6);
    let ores: Vec<u32> = ores.into_iter().map(|o| s.put(o)).collect();
    let mut boots = s.blank(5, 2);
    s.with(|st| st.bag.iter_mut().find(|i| i.uid == boots).unwrap().durability = 7);

    // The second ore does not fit the first slot; nothing is lost.
    let stone = s.ore(147, 10, 0, 0);
    assert_eq!(s.run(EnchaseType::Enchase, &[boots, stone, ores[1]], &[], 0.5), (8, 0));
    assert_eq!(s.paid(), 0);

    let mut lines = Vec::new();
    for (slot, ore) in ores.iter().enumerate() {
        let attr = s.item(*ore).ma_levels[0];
        let stone = s.ore(147, 10, 0, 0);
        let (code, uid) = s.run(EnchaseType::Enchase, &[boots, stone, *ore], &[], 0.5);
        assert_eq!(code, 0, "slot {slot}");
        let item = s.item(uid);
        assert_eq!((item.magic.len(), item.enchase_slots(), item.durability), (slot + 1, 6, 7));
        assert_eq!(item.magic[..slot], lines[..], "older lines do not change");
        assert_eq!(item.magic[slot].attr_id as i16, attr);
        let row = &catalog.enchase_rows[item.ma_levels[slot] as usize - 1];
        assert!(row.attr_id as i16 == attr && (row.p1.0..=row.p1.1).contains(&item.magic[slot].val));
        lines = item.magic.clone();
        boots = uid;
    }
    assert_eq!(s.paid(), 60_000);
    // No empty slot is left.
    let ore = s.ore(200, 10, 2, lines[0].attr_id as i16);
    assert_eq!(s.run(EnchaseType::Enchase, &[boots, stone, ore], &[], 0.5), (4, 0));
}

#[test]
fn failed_enchase_keeps_the_blank_only() {
    let s = shop!();
    let ore = s.world.item_catalog.make_card_ores(5, 1, || s.uid()).remove(0);
    let attr = ore.ma_levels[0];
    let boots = s.blank(5, 1);
    let main = [boots, s.ore(147, 1, 0, 0), s.ore(200, 1, 1, attr)];
    // The blank itself is one of the outcomes. Its value is the nearest one below the materials.
    assert_eq!(s.run(EnchaseType::Enchase, &main, &[], 0.5), (1, 0));
    assert_eq!((s.bag(), s.paid()), (vec![boots], 10_000));

    // The same attribute twice on one item.
    let mut item = s.item(boots);
    s.with(|st| st.bag.clear());
    item.ma_levels = [1, 1, -1, -1, -1, -1];
    item.magic = vec![crate::item::MagicLine { attr_id: attr as u16, val: 1, param3: 0 }; 2];
    let main = [s.put(item), s.ore(147, 10, 0, 0), s.ore(202, 10, 1, attr)];
    assert_eq!(s.run(EnchaseType::Enchase, &main, &[], 0.5), (6, 0));
    assert_eq!(s.bag().len(), 3);
}

#[test]
fn extra_items_raise_the_value_and_other_items_are_refused() {
    let s = shop!();
    let extra = s.ore(398, 1, 0, 0);
    let attr = s.world.item_catalog.make_card_ores(5, 1, || s.uid())[0].ma_levels[0];
    let boots = s.blank(5, 1);
    let main = [boots, s.ore(147, 1, 0, 0), s.ore(200, 1, 1, attr)];
    let wrong = s.plain(3, 0);
    assert_eq!(s.run(EnchaseType::Enchase, &main, &[wrong], 0.5), (8, 0));
    s.run(EnchaseType::Enchase, &main, &[extra], 0.5);
    assert!(!s.bag().contains(&extra) && s.bag().contains(&wrong));
}

#[test]
fn no_money_changes_nothing() {
    let s = shop!();
    s.with(|st| st.cash = 9_999);
    let main = [s.plain(2, 3), s.ore(147, 5, 0, 0)];
    assert_eq!(s.run(EnchaseType::Forge, &main, &[], 0.5), (2, 0));
    assert_eq!((s.bag(), s.with(|st| st.cash)), (main.to_vec(), 9_999));
}

#[test]
fn repeated_and_forged_requests_give_nothing() {
    let s = shop!();
    let main = [s.plain(2, 3), s.ore(147, 5, 0, 0)];
    let line = format!("4 {},{}", main[0], main[1]);
    let send = |line: &str| request(&s.world, ACCT, line.split(' '));
    assert!(send(&line).contains("ok enchase"));
    let after = (s.bag(), s.paid());
    assert_eq!(send(&line), "fail no_item\n");
    assert_eq!((s.bag(), s.paid()), after);

    let stone = s.ore(147, 1, 0, 0);
    assert_eq!(send(&format!("1 {stone},{stone},{stone}")), "fail enchase_same_item\n");
    assert!(send("6 1,2,3").starts_with("fail enchase"));
    assert!(send("4 x").starts_with("fail enchase"));
    assert_eq!(send("1 1,2,3,4"), "fail enchase_too_many\n");
}

#[test]
fn two_requests_at_the_same_time_make_one_item() {
    let s = shop!();
    let main = [s.plain(2, 3), s.ore(147, 5, 0, 0)];
    let replies: Vec<String> = std::thread::scope(|t| {
        let jobs: Vec<_> =
            (0..4).map(|_| t.spawn(|| run(&s.world, ACCT, EnchaseType::Forge, &main, &[], None))).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    assert_eq!(replies.iter().filter(|r| r.contains("ok enchase")).count(), 1, "{replies:?}");
    assert_eq!((s.bag().len(), s.paid()), (1, 10_000));
}

#[test]
fn a_changed_material_or_a_full_bag_stops_the_exchange() {
    let s = shop!();
    let stone = s.item(s.ore(147, 5, 0, 0));
    let used = [stone.clone()];
    let mut stats = s.with(|st| st.clone());
    let new = || s.world.item_catalog.make_lua_item(0, 2, 0, 5, 0, s.uid());
    assert!(settle(&stats, &used, &[stone.uid], new()).is_some());
    while stats.add_to_bag(s.world.item_catalog.make_ore(1, 147, 1, 0, 0, s.uid()).unwrap()).is_ok() {}
    assert!(settle(&stats, &used, &[stone.uid], new()).is_none(), "armour has no room");
    stats.bag[0].level = 1;
    assert!(settle(&stats, &used, &[stone.uid], None).is_none());
}

#[test]
fn ores_do_not_stack_and_tell_their_attribute() {
    let s = shop!();
    let (a, b) = (s.ore(200, 3, 1, 126), s.ore(200, 3, 1, 166));
    assert_eq!(s.bag(), [a, b]);
    let text = describe(&s.world, ACCT, Some(&a.to_string()));
    assert!(text.starts_with(&format!("itemdesc {a} ")) && text.lines().count() == 1, "{text}");
    assert!(text.contains("Tăng sát thương vật lý hệ Ngoại công") && text.contains("<color=yellow>3"), "{text}");
    assert_eq!(describe(&s.world, ACCT, Some(&s.plain(2, 0).to_string())), "fail itemdesc none\n");
}

#[test]
fn the_preview_gives_the_chances_of_the_script_and_takes_nothing() {
    let s = shop!();
    s.with(|st| st.cash = 0);
    let show = |kind: EnchaseType, main: &[u32]| {
        let list = main.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(",");
        let before = s.with(|st| (st.bag.clone(), st.cash));
        let reply = preview(&s.world, ACCT, format!("{} {list}", kind as u8).split(' '));
        assert!(s.with(|st| (st.bag.clone(), st.cash)) == before, "{reply}");
        reply
    };
    let stones: Vec<u32> = (0..3).map(|_| s.ore(147, 1, 0, 0)).collect();
    let reply = show(EnchaseType::UpgradeStone, &stones);
    assert!(reply.contains("phí 5000 lượng, thành công 33.33%") && reply.contains("msg Cấp 2: 33.33%"), "{reply}");

    let reply = show(EnchaseType::Refine, &[s.plain(3, 0), s.plain(4, 1), s.plain(9, 2)]);
    for want in ["phí 1000 lượng, thành công 100.00%", "Cấp 1: 2.58%", "Cấp 2: 49.02%", "Cấp 3: 45.98%", "Cấp 4: 2.42%"] {
        assert!(reply.contains(want), "{want}: {reply}");
    }
    let reply = show(EnchaseType::Forge, &[s.plain(2, 3), s.ore(147, 3, 0, 0)]);
    assert!(reply.contains("Số ô khảm 2: 68.72%") && reply.contains("ok enchase_preview"), "{reply}");

    let attr = s.world.item_catalog.make_card_ores(5, 1, || s.uid())[0].ma_levels[0];
    let reply = show(EnchaseType::Enchase, &[s.blank(5, 1), s.ore(147, 10, 0, 0), s.ore(200, 10, 1, attr)]);
    assert!(reply.contains("Dòng thuộc tính cấp 10: "), "{reply}");

    let reply = show(EnchaseType::UpgradeStone, &stones[..2]);
    assert_eq!(reply, "enchase_result 1 4 0\nok enchase_preview\n");
}

#[test]
fn the_blacksmith_opens_the_window() {
    let s = shop!();
    let view = &mut player_view(&s.world, ACCT).unwrap();
    let root = s.world.root.lock().unwrap();
    let smith = "\\script\\中原北区\\汴京\\汴京\\npc\\汴京_铁匠1对话.lua";
    let mut call = |func: &str| lua_vm::run_script(&root, &s.world.player_tables, &s.world.loaded_worlds, smith, func, view);
    let menu = call("onFoundry").unwrap();
    assert!(matches!(&menu.dialog, Some(lua_vm::LuaDialog::Select { options, .. }) if options.iter().any(|o| o.1 == "onFoundryItem")));
    assert!(call("onFoundryItem").unwrap().open_enchase);
}
