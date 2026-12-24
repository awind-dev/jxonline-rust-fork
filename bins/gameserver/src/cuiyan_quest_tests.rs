//! Walks the Thúy Yên sect quests with the real scripts, maps and traps.

use crate::quest_walk::{data, QuestMaps, Walk};

const RECRUITER: &str = r"\script\global\各派接引弟子\翠烟接引弟子.lua";
const MASTER: &str = r"\script\西南南区\翠烟门\主房\npc\路人_尹含烟.lua";
const YAN: &str = r"\script\西南南区\翠烟门\守玉厅\npc\路人_嫣晓倩.lua";
const HE: &str = r"\script\西南南区\翠烟门\百花厅\npc\路人_何暮雪.lua";
const CHUNXIANG: &str = r"\script\西南南区\翠烟门\翠烟门\npc\路人_春香婆婆.lua";
const LI: &str = r"\script\西南南区\翠烟门\翠烟门\npc\路人_郦秋水.lua";
const FOX: &str = r"\script\西南南区\翠烟门\翠烟门\npc\战斗_cyl10_红狐.lua";
const FLOWER: &str = r"\script\西南南区\翠烟门\翠烟门\obj\捡拾_cyl20_大曼陀罗花.lua";
const POISON_TIMER: &str = r"\script\西南南区\翠烟门\守玉厅\npc\cy20_ontimer.lua";
const GATE_IN: &str = r"\script\西南南区\翠烟门\翠烟门\npc\路人_翠烟门弟子01.lua";
const GATE_OUT: &str = r"\script\西南南区\翠烟门\翠烟门\npc\路人_翠烟门弟子02.lua";
const GATE_FOE: &str = r"\script\西南南区\翠烟门\翠烟门\npc\战斗_cylen_翠烟门弟子.lua";
const FLORIST: &str = r"\script\西南南区\大理府\大理府\npc\路人_段花农.lua";
const BANDIT: &str = r"\script\西南南区\点苍山\土匪迷宫\npc\战斗_cyl30_土匪.lua";
const BOATMAN: &str = r"\script\西南南区\大理府\大理府\npc\路人_船家.lua";
const BUTTERFLY: &str = r"\script\西南南区\大理府\大理府\obj\捡拾_cyl30_碧裳凤蝶.lua";
const WORM: &str = r"\script\西南南区\大理府\大理府\obj\捡拾_cyl30_红蚯蚓.lua";
const TUNNEL_FOE: &str = r"\script\西南南区\大理府\恶霸家地道\npc\战斗_cyl40_恶霸打手.lua";
const KEY_FOES: [(&str, &str, i32); 3] = [
    (r"\script\西南南区\点苍山\点苍山洞一层\npc\战斗_cyl40_恶霸保镖.lua", "197", 171),
    (r"\script\西南南区\点苍山\点苍山洞二层\npc\战斗_cyl40_恶霸护院.lua", "196", 172),
    (r"\script\西南南区\点苍山\点苍山洞三层\npc\战斗_cyl40_恶霸打手.lua", "198", 173),
];
const CELL_SWITCH: &str = r"\script\西南南区\点苍山\点苍山洞三层\obj\地图_cyl40_机关.lua";
const ABBOT: &str = r"\script\西南南区\大理府\大理府\npc\路人_崇圣寺虚圆方丈.lua";
const THIEVES: [(&str, i32); 3] = [
    (r"\script\西南南区\大理府\千寻塔一层\npc\战斗_cyl50_盗宝贼01.lua", 164),
    (r"\script\西南南区\大理府\千寻塔二层\npc\战斗_cyl50_盗宝贼02.lua", 165),
    (r"\script\西南南区\大理府\千寻塔三层\npc\战斗_cyl50_盗宝贼03.lua", 166),
];
const VALLEY_FOE: &str = r"\script\西南南区\翠烟门\禁地迷宫\npc\战斗_cyl60_草寇.lua";
const OLD_MAN: &str = r"\script\西南南区\翠烟门\禁地迷宫\npc\路人_cyl60_无名老者.lua";
const DUAN: &str = r"\script\西南南区\大理府\大理府\npc\路人_段思成.lua";
const ASSASSIN: &str = r"\script\西南南区\大理府\大理街景\npc\战斗_神秘人.lua";

const SKILLS: [u16; 17] = [99, 102, 95, 97, 269, 105, 113, 100, 109, 108, 114, 111, 336, 337, 713, 1063, 1065];

fn walk(level: i32) -> Option<Walk> {
    Some(Walk::new(data(&[MASTER, BANDIT])?, 154, 2, 1, level))
}

/// A disciple at the start of the quest that `step` names.
fn disciple(level: i32, step: i32) -> Option<Walk> {
    let mut w = walk(level)?;
    w.pv.stats.faction = "cuiyan".into();
    w.pv.stats.camp = 3;
    w.pv.stats.cur_camp = 3;
    w.pv.stats.tasks.insert(6, step);
    Some(w)
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn joining_gives_only_the_two_entry_skills_at_each_level() {
    for level in [10, 60, 90] {
        let Some(mut w) = walk(level) else { return };
        w.call(RECRUITER, "go");
        assert_eq!(w.pv.stats.faction, "cuiyan");
        assert_eq!(w.task(6), 10 * 256);
        assert_eq!(w.owned(&SKILLS), [99, 102], "level {level}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn registered_disciple_brings_one_or_more_flowers() {
    let Some(mut w) = walk(10) else { return };
    w.talk(GATE_IN, &["enroll_yes"]);
    assert_eq!((w.task(36) >> 8) & 0xff, 10);
    // The maze keeps giving flowers, and `HaveItem(106) == 1` must still accept them.
    w.hunt(GATE_FOE, |w| w.item("106") >= 2);
    w.talk(GATE_OUT, &[]);
    assert_eq!((w.task(36) >> 8) & 0xff, 127);
    assert!(w.pv.stats.repute() > 0);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn sect_quests_run_from_the_entry_to_the_level_90_reward() {
    let Some(mut w) = walk(10) else { return };
    w.talk(GATE_IN, &["enroll_yes"]);
    w.hunt(GATE_FOE, |w| w.item("106") == 1);
    w.talk(GATE_OUT, &[]);
    w.call(RECRUITER, "go");

    // Level 10: the hairpin.
    w.talk(MASTER, &["common_talk", "L10_get_yes"]);
    w.hunt(FOX, |w| w.item("0") == 1);
    w.talk(MASTER, &["common_talk"]);
    assert_eq!(w.task(6), 20 * 256);
    assert_eq!(w.owned(&SKILLS), [99, 102, 95, 97]);

    // Level 20: ten poisonous flowers.
    w.pv.stats.level = 20;
    w.talk(YAN, &["L20_get_yes"]);
    for _ in 0..10 {
        w.call(FLOWER, "main");
    }
    assert_eq!(w.pv.stats.timer_task_id, 8);
    w.talk(YAN, &[]);
    assert_eq!((w.task(6), w.item("1"), w.pv.stats.timer_task_id), (30 * 256, 0, 0));
    assert!(w.owned(&SKILLS).contains(&269));

    // Level 30: the florist's granddaughter, then three things for the flower.
    w.pv.stats.level = 30;
    w.pv.stats.cash = 100_000;
    w.talk(HE, &["L30_get_yes"]);
    w.talk(FLORIST, &[]);
    w.hunt(BANDIT, |w| w.task(6) == 30 * 256 + 30);
    w.talk(FLORIST, &[]);
    w.talk(BOATMAN, &[]);
    assert_eq!(w.pv.stats.cash, 99_000);
    for obj in [BUTTERFLY, BUTTERFLY, WORM, WORM] {
        w.call(obj, "main");
    }
    w.talk(HE, &[]);
    assert_eq!(w.task(6), 40 * 256);
    assert!(w.owned(&SKILLS).contains(&105) && w.owned(&SKILLS).contains(&113));

    // Level 40: the tunnel, three keys, the switch.
    w.pv.stats.level = 40;
    w.talk(YAN, &["L40_get_yes"]);
    w.hunt(TUNNEL_FOE, |w| w.task(6) == 40 * 256 + 20);
    w.call(CELL_SWITCH, "main");
    assert_eq!(w.task(6), 40 * 256 + 20, "the switch needs the keys");
    for (foe, key, _) in KEY_FOES {
        w.hunt(foe, |w| w.item(key) == 1);
    }
    w.call(CELL_SWITCH, "main");
    assert_eq!(w.task(6), 40 * 256 + 30);
    w.talk(YAN, &[]);
    assert_eq!(w.task(6), 50 * 256);
    assert!(w.owned(&SKILLS).contains(&100));

    // Level 50: one thief on each floor of the tower.
    w.pv.stats.level = 50;
    w.talk(MASTER, &["common_talk", "L50_get_yes"]);
    w.talk(ABBOT, &[]);
    for (thief, _) in THIEVES {
        assert_eq!(w.item("5"), 0);
        w.call(thief, "OnDeath");
    }
    assert_eq!(w.item("5"), 1);
    w.talk(ABBOT, &[]);
    w.talk(MASTER, &["common_talk"]);
    assert_eq!(w.task(6), 60 * 256);
    assert!(w.owned(&SKILLS).contains(&109));

    // Graduation.
    w.talk(CHUNXIANG, &["L60_get_yes"]);
    w.hunt(VALLEY_FOE, |w| w.item("237") == 1);
    w.talk(OLD_MAN, &[]);
    assert_eq!((w.task(6), w.item("235")), (60 * 256 + 20, 1));
    w.talk(CHUNXIANG, &[]);
    w.talk(MASTER, &["common_talk"]);
    assert_eq!((w.task(6), w.pv.stats.camp), (70 * 256, 4));
    assert_eq!(w.pv.stats.faction, "");

    // Return for 50,000.
    w.pv.stats.level = 60;
    w.pv.stats.cash = 50_000;
    w.talk(MASTER, &["common_talk", "return_yes"]);
    w.talk(MASTER, &["common_talk", "return_complete"]);
    assert_eq!((w.task(6), w.pv.stats.cash), (80 * 256, 0));
    assert!([108, 111, 114].iter().all(|id| w.owned(&SKILLS).contains(id)));

    // Leave again. The level 90 quest is not for a present disciple.
    w.talk(MASTER, &["common_talk", "goff_yes"]);
    w.pv.stats.level = 90;
    w.pv.stats.add_repute(240);
    w.talk(DUAN, &["Uworld126_yes"]);
    w.talk(LI, &["tasknpc_nity"]);
    assert_eq!(w.task(126), 20);
    w.talk(MASTER, &["common_talk"]);
    w.talk(LI, &["tasknpc_nity"]);
    w.talk(DUAN, &[]);
    assert_eq!((w.task(126), w.pv.world), (45, 230));
    w.call(ASSASSIN, "OnDeath");
    w.call(ASSASSIN, "Uworld126_kill");
    assert_eq!((w.task(126), w.pv.world), (50, 162));
    w.talk(DUAN, &[]);
    w.talk(LI, &["tasknpc_nity"]);
    w.talk(DUAN, &[]);
    assert_eq!(w.task(126), 80);
    w.talk(MASTER, &["common_talk"]);
    assert_eq!(w.task(126), 255);
    assert_eq!(w.pv.stats.have_magic(336), 1);
    assert_eq!(w.pv.stats.have_magic(337), 1);
    assert!([713, 1063, 1065].iter().all(|id| !w.owned(&SKILLS).contains(id)));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn level_90_grant_has_no_skill_after_shxt() {
    let Some(mut w) = walk(90) else { return };
    let script = r"\script\global\skills_table.lua";
    w.call_with(script, "add_cy", 90);
    assert_eq!(w.owned(&SKILLS).len(), 14);
    assert_eq!(w.pv.stats.have_magic(336), 1);
    assert_eq!(w.pv.stats.have_magic(337), 1);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn lost_quest_items_can_be_found_again() {
    let Some(mut w) = disciple(60, 60 * 256 + 20) else { return };
    w.talk(OLD_MAN, &[]);
    assert_eq!(w.item("235"), 1);

    let Some(mut w) = walk(90) else { return };
    w.pv.stats.tasks.insert(126, 10);
    w.talk(DUAN, &[]);
    assert_eq!(w.item("391"), 1);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn flower_poison_kills_after_four_stages() {
    let Some(mut w) = disciple(20, 20 * 256 + 10) else { return };
    w.call(FLOWER, "main");
    for stage in [30, 40, 50] {
        w.call(POISON_TIMER, "OnTimer");
        assert_eq!(w.task(6), 20 * 256 + stage);
    }
    w.call(POISON_TIMER, "OnTimer");
    assert_eq!((w.task(6), w.item("1")), (20 * 256 + 10, 0));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn quest_maps_place_each_target_and_connect_both_ways() {
    let Some(root) = data(&[MASTER, BANDIT]) else { return };
    let ids: Vec<i32> = [154, 155, 158, 230].into_iter().chain(160..=173).collect();
    let maps = QuestMaps::load(root, &ids);

    let mut targets = vec![
        (MASTER, 161), (YAN, 160), (HE, 155), (CHUNXIANG, 154), (LI, 154), (FOX, 154), (FLOWER, 154),
        (GATE_IN, 154), (GATE_OUT, 154), (GATE_FOE, 154), (FLORIST, 162), (BANDIT, 170), (BOATMAN, 162),
        (BUTTERFLY, 162), (WORM, 162), (TUNNEL_FOE, 163), (CELL_SWITCH, 173), (ABBOT, 162),
        (VALLEY_FOE, 158), (OLD_MAN, 158), (DUAN, 162), (ASSASSIN, 230),
    ];
    targets.extend(KEY_FOES.map(|(s, _, w)| (s, w)));
    targets.extend(THIEVES);
    for (script, world) in targets {
        maps.assert_placed(script, world);
    }

    for (a, b) in [
        (154, 155), (154, 158), (154, 160), (154, 161), (154, 162), (162, 163), (162, 164), (164, 165),
        (165, 166), (162, 167), (167, 170), (167, 171), (171, 172), (172, 173),
    ] {
        maps.assert_two_way(a, b);
    }
    assert!(maps.exits(230).contains(&162));
}
