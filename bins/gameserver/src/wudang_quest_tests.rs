//! Runs the Võ Đang quest scripts from the entry to the level 90 reward.
//! `scripts/sync_vo_dang.py` adds the maps and scripts. Without them the tests skip.

use crate::quest_walk::{data, QuestMaps, Walk};

const RECRUITER: &str = r"\script\global\各派接引弟子\武当接引弟子.lua";
const QINGFENG: &str = r"\script\中原南区\武当派\武当派\npc\wdnpc01\wdnpc01.lua";
const MASTER: &str = r"\script\中原南区\武当派\紫霄大殿\npc\wdnpc02\wdnpc02.lua";
const YE: &str = r"\script\中原南区\武当派\武当派\npc\wdnpc03\wdnpc03.lua";
const YAO: &str = r"\script\中原南区\武当派\父母殿\npc\wdnpc04\wdnpc04.lua";
const XU: &str = r"\script\中原南区\武当派\十方殿\npc\wdnpc05\wdnpc05.lua";
const ZHOU: &str = r"\script\中原南区\武当派\武当派\npc\wdnpc06\wdnpc06.lua";
/// Chu Vân Tuyền opens with a menu. This is its only quest option.
const ZHOU_TALK: &str = "#g_DailogBack(1)";
const SHAN: &str = r"\script\中原南区\武当派\龙虎殿\npc\wdnpc08\wdnpc08.lua";
const LI: &str = r"\script\中原南区\武当派\武当派\npc\路人_李天目.lua";
const XU_SON: &str = r"\script\中原南区\武当派\十方殿\npc\路人_徐中原.lua";
/// The way out of the well is an object, not a trap.
const WELL_EXIT: &str = r"\script\中原南区\武当派\井底迷宫\trap\井底迷宫to武当派.lua";
const WELL_FOE: &str = r"\script\中原南区\武当派\井底迷宫\npc\wdenemy01\wdenemy01.lua";
const RED_WOLF: &str = r"\script\中原南区\武当派\火狼洞迷宫\npc\wdenemy02_1\wdenemy02_1.lua";
const WILD_WOLF: &str = r"\script\中原南区\武当派\火狼洞迷宫\npc\wdenemy02_2\wdenemy02_2.lua";
const GROCER: &str = r"\script\中原南区\襄阳\襄阳\npc\襄阳_杂货店老板对话.lua";
const HERB_FOE: &str = r"\script\中原南区\伏牛山\伏牛山东\npc\wdenemy03\wdenemy03.lua";
const HERB_TIMER: &str = r"\script\中原南区\武当派\十方殿\npc\wd_ontime.lua";
const RUNNIANG: &str = r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdnpc07\wdnpc07.lua";
const TIGERS: [&str; 5] = [
    r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdenemy04_1\wdenemy04_1.lua",
    r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdenemy04_2\wdenemy04_2.lua",
    r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdenemy04_3\wdenemy04_3.lua",
    r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdenemy04_4\wdenemy04_4.lua",
    r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdenemy04_5\wdenemy04_5.lua",
];
const CAVE_FOE: &str = r"\script\中原南区\伏牛山\鸡冠洞迷宫\npc\wdenemy04_6\wdenemy04_6.lua";
const BANDIT: &str = r"\script\中原北区\伏牛山\天心洞迷宫\npc\wdenemy05\wdenemy05.lua";
const DENG: &str = r"\script\中原南区\襄阳\襄阳\npc\襄阳_路人8邓家嫂子对话.lua";
const CHESTS: [&str; 3] = [
    r"\script\中原南区\武当派\武当派\obj\wdobj01.lua",
    r"\script\中原南区\武当派\武当派\obj\wdobj02.lua",
    r"\script\中原南区\武当派\武当派\obj\wdobj03.lua",
];
const APOTHECARY: &str = r"\script\中原南区\襄阳\襄阳\npc\襄阳_药店老板对话.lua";
const SMITH: &str = r"\script\中原南区\襄阳\襄阳\npc\襄阳_铁匠对话.lua";
const HERBS: [&str; 5] = [
    r"\script\中原南区\伏牛山\伏牛山东\obj\wdobj04.lua",
    r"\script\中原南区\伏牛山\伏牛山东\obj\wdobj05.lua",
    r"\script\中原南区\伏牛山\伏牛山东\obj\wdobj06.lua",
    r"\script\中原南区\伏牛山\伏牛山东\obj\wdobj07.lua",
    r"\script\中原南区\伏牛山\伏牛山东\obj\wdobj08.lua",
];
const ORES: [&str; 3] = [
    r"\script\中原南区\襄阳\襄阳\obj\wdobj09.lua",
    r"\script\中原南区\襄阳\襄阳\obj\wdobj10.lua",
    r"\script\中原南区\襄阳\襄阳\obj\wdobj11.lua",
];
const GUARDS: [&str; 2] = [
    r"\script\中原南区\襄阳\襄阳\npc\襄阳_衙门卫兵1对话.lua",
    r"\script\中原南区\襄阳\襄阳\npc\襄阳_衙门卫兵2对话.lua",
];
const GENERAL: &str = r"\script\中原南区\襄阳\襄阳城衙门秘道\npc\wdenemy06\wdenemy06.lua";
const CAVE_GATES: [&str; 3] = [
    r"\script\中原北区\伏牛山\伏牛山西\trap\伏牛山西1to天心洞1.lua",
    r"\script\中原北区\伏牛山\伏牛山西\trap\伏牛山西2to天心洞2.lua",
    r"\script\中原北区\伏牛山\伏牛山西\trap\伏牛山西3to天心洞3.lua",
];
const LEI_JUE: &str = r"\script\中原南区\伏牛山\周云泉居所\npc\战斗_雷决.lua";

const SKILLS: [u16; 17] =
    [153, 155, 152, 151, 159, 164, 158, 160, 157, 165, 166, 267, 365, 368, 716, 1078, 1079];

fn walk(level: i32) -> Option<Walk> {
    Some(Walk::new(data(&[MASTER, BANDIT, LEI_JUE])?, 81, 4, 0, level))
}

fn disciple(level: i32, step: i32) -> Option<Walk> {
    let mut w = walk(level)?;
    w.pv.stats.faction = "wudang".into();
    w.pv.stats.camp = 1;
    w.pv.stats.cur_camp = 1;
    w.pv.stats.tasks.insert(5, step);
    Some(w)
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn joining_gives_only_the_two_entry_skills_at_each_level() {
    for level in [10, 60, 90] {
        let Some(mut w) = walk(level) else { return };
        w.call(RECRUITER, "go");
        assert_eq!(w.pv.stats.faction, "wudang");
        assert_eq!(w.task(5), 10 * 256);
        assert_eq!(w.owned(&SKILLS), [153, 155], "level {level}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn sect_quests_run_from_the_entry_to_the_level_90_reward() {
    let Some(mut w) = walk(10) else { return };

    // Registered disciple: the bucket in the well.
    w.talk(QINGFENG, &["uworld31_get_yes"]);
    w.hunt(WELL_FOE, |w| w.item("65") == 1);
    w.talk(QINGFENG, &[]);
    assert_eq!(w.task(31) & 0xff, 127);
    assert!(w.pv.stats.repute() > 0);
    w.call(RECRUITER, "go");

    // Level 10: the Dao De Jing.
    w.talk(MASTER, &["common_talk"]);
    w.talk(YE, &[]);
    assert_eq!(w.task(5), 10 * 256 + 50);
    w.talk(MASTER, &["common_talk", "L10_Q2", "L10_Q3", "L10_prise"]);
    assert_eq!(w.task(5), 20 * 256);
    assert_eq!(w.owned(&SKILLS), [153, 155, 152, 151]);

    // Level 20: the robe.
    w.pv.stats.level = 20;
    w.talk(YAO, &["L20_get_yes"]);
    w.hunt(RED_WOLF, |w| w.item("66") == 1);
    w.talk(YAO, &[]);
    w.talk(GROCER, &[]);
    assert_eq!((w.task(5), w.item("66")), (20 * 256 + 50, 0));
    w.hunt(WILD_WOLF, |w| w.item("67") == 1);
    w.talk(GROCER, &[]);
    assert_eq!((w.task(5), w.item("67"), w.item("68")), (20 * 256 + 80, 0, 1));
    w.talk(YAO, &[]);
    assert_eq!(w.task(5), 30 * 256);
    assert!(w.owned(&SKILLS).contains(&159));

    // Level 30: five herbs before the timer ends.
    w.pv.stats.level = 30;
    w.talk(XU, &["L30_get_yes"]);
    assert_eq!((w.task(5), w.pv.stats.timer_task_id), (30 * 256 + 20, 2));
    assert_eq!(w.pv.stats.timer_rest_frames, 72 * 600 * 18);
    w.hunt(HERB_FOE, |w| w.item("133") >= 5);
    w.talk(XU, &["L30_finish_yes"]);
    assert_eq!((w.task(5), w.item("133"), w.pv.stats.timer_task_id), (40 * 256, 0, 0));
    assert!(w.owned(&SKILLS).contains(&164) && w.owned(&SKILLS).contains(&158));

    // Level 40: a letter, five tigers, the reply.
    w.pv.stats.level = 40;
    w.talk(ZHOU, &[ZHOU_TALK, "L40_get_yes"]);
    w.talk(RUNNIANG, &[]);
    for tiger in TIGERS {
        assert_eq!(w.task(5), 40 * 256 + 20);
        w.call(tiger, "OnDeath");
    }
    assert_eq!(w.task(5), 40 * 256 + 40);
    w.talk(RUNNIANG, &[]);
    assert_eq!((w.task(5), w.item("163")), (40 * 256 + 60, 0));
    w.hunt(CAVE_FOE, |w| w.item("164") == 1);
    w.talk(ZHOU, &[ZHOU_TALK]);
    assert_eq!(w.task(5), 40 * 256 + 80);
    w.talk(MASTER, &["common_talk"]);
    assert_eq!((w.task(5), w.item("164")), (50 * 256, 0));
    assert!(w.owned(&SKILLS).contains(&160));

    // Level 50: the bandit's money goes to the poor.
    w.pv.stats.level = 50;
    w.pv.stats.cash = 0;
    w.talk(SHAN, &["L50_get_yes"]);
    w.hunt(BANDIT, |w| w.task(5) == 50 * 256 + 50);
    assert_eq!(w.pv.stats.cash, 10_000);
    w.talk(DENG, &[]);
    assert_eq!((w.task(5), w.pv.stats.cash), (50 * 256 + 80, 0));
    w.talk(SHAN, &[]);
    assert_eq!(w.task(5), 60 * 256);
    assert!(w.owned(&SKILLS).contains(&157));

    // Graduation: three chests, each with its own errand.
    w.talk(MASTER, &["common_talk", "L60_get_yes"]);
    for chest in CHESTS {
        w.talk(chest, &[]);
    }
    w.talk(APOTHECARY, &[]);
    // Herbs and ores can be taken more than once.
    for obj in HERBS.iter().chain(&HERBS).chain(&ORES).chain(&ORES) {
        w.call(obj, "main");
    }
    w.talk(APOTHECARY, &[]);
    w.talk(SMITH, &[]);
    w.talk(SMITH, &[]);
    for guard in GUARDS {
        w.talk(guard, &[]);
    }
    w.call(GENERAL, "OnDeath");
    assert_eq!(w.task(17), 8 + (8 << 8) + (5 << 16));
    for chest in CHESTS {
        w.talk(chest, &[]);
    }
    assert_eq!([w.item("69"), w.item("70"), w.item("71")], [1, 1, 1]);
    w.talk(MASTER, &["common_talk"]);
    assert_eq!((w.task(5), w.pv.stats.camp), (70 * 256, 4));
    assert_eq!(w.pv.stats.faction, "");

    // Return for 50,000.
    w.pv.stats.level = 60;
    w.pv.stats.cash = 50_000;
    w.talk(MASTER, &["common_talk", "return_yes"]);
    w.talk(MASTER, &["common_talk", "return_complete"]);
    assert_eq!((w.task(5), w.pv.stats.cash), (80 * 256, 0));
    assert!([165, 166, 267].iter().all(|id| w.owned(&SKILLS).contains(id)));

    // Leave again. The level 90 quest is not for a present disciple.
    w.talk(MASTER, &["common_talk", "goff_yes"]);
    w.pv.stats.level = 90;
    w.pv.stats.add_repute(240);
    w.talk(LI, &[]);
    assert_eq!(w.task(129), 10);
    w.talk(ZHOU, &[ZHOU_TALK]);
    w.talk(LI, &[]);
    w.talk(ZHOU, &[ZHOU_TALK]);
    w.talk(LI, &[]);
    assert_eq!(w.task(129), 50);
    for gate in CAVE_GATES {
        w.pv.stats.tasks.insert(129, 50);
        w.talk(gate, &["U129_50"]);
        assert_eq!((w.task(129), w.pv.world), (55, 232));
    }
    w.call(LEI_JUE, "OnDeath");
    assert_eq!((w.task(129), w.pv.world), (60, 41));
    w.talk(LI, &[]);
    assert_eq!(w.task(129), 255);
    assert_eq!(w.pv.stats.have_magic(365), 1);
    assert_eq!(w.pv.stats.have_magic(368), 1);
    assert_eq!(w.owned(&SKILLS), SKILLS[..14]);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn level_90_grant_has_no_skill_after_shxt() {
    let Some(mut w) = walk(90) else { return };
    w.call_with(r"\script\global\skills_table.lua", "add_wd", 90);
    assert_eq!(w.owned(&SKILLS), SKILLS[..14]);
    assert_eq!((w.pv.stats.have_magic(365), w.pv.stats.have_magic(368)), (1, 1));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn herb_quest_fails_when_the_timer_ends_and_can_start_again() {
    let Some(mut w) = disciple(30, 30 * 256) else { return };
    w.talk(XU, &["L30_get_yes"]);
    w.hunt(HERB_FOE, |w| w.item("133") >= 3);
    w.call(HERB_TIMER, "OnTimer");
    assert_eq!((w.task(5), w.pv.stats.timer_task_id), (30 * 256 + 50, 0));
    w.talk(XU, &[]);
    assert_eq!((w.task(5), w.item("133")), (30 * 256, 0));
    w.talk(XU, &["L30_get_yes"]);
    assert_eq!(w.task(5), 30 * 256 + 20);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn lost_quest_items_can_be_found_again() {
    for (step, item, npc, picks) in [
        (20 * 256 + 40, "66", YAO, &[][..]),
        (20 * 256 + 80, "68", GROCER, &[]),
        (40 * 256 + 20, "163", ZHOU, &[ZHOU_TALK]),
        (40 * 256 + 80, "164", ZHOU, &[ZHOU_TALK]),
    ] {
        let Some(mut w) = disciple(50, step) else { return };
        w.talk(npc, picks);
        assert_eq!(w.item(item), 1, "item {item}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn quest_maps_place_each_target_and_connect_both_ways() {
    let Some(root) = data(&[MASTER, BANDIT, LEI_JUE]) else { return };
    let maps = QuestMaps::load(root, &[37, 41, 42, 78, 79, 81, 82, 83, 84, 85, 86, 87, 90, 91, 232]);

    let mut targets = vec![
        (QINGFENG, 81), (MASTER, 84), (YE, 81), (YAO, 86), (XU, 85), (ZHOU, 81), (SHAN, 87), (LI, 81), (XU_SON, 85),
        (WELL_FOE, 82), (WELL_EXIT, 82), (RED_WOLF, 83), (WILD_WOLF, 83), (GROCER, 78), (HERB_FOE, 90), (RUNNIANG, 91),
        (CAVE_FOE, 91), (BANDIT, 42), (DENG, 78), (APOTHECARY, 78), (SMITH, 78), (GENERAL, 79), (LEI_JUE, 232),
    ];
    targets.extend(TIGERS.map(|s| (s, 91)));
    targets.extend(CHESTS.map(|s| (s, 81)));
    targets.extend(HERBS.map(|s| (s, 90)));
    targets.extend(ORES.map(|s| (s, 78)));
    targets.extend(GUARDS.map(|s| (s, 78)));
    for (script, world) in targets {
        maps.assert_placed(script, world);
    }

    for (a, b) in [
        (81, 83), (81, 84), (81, 85), (81, 86), (81, 87), (81, 78), (78, 79), (78, 90), (90, 91),
        (91, 42), (42, 41), (41, 37),
    ] {
        maps.assert_two_way(a, b);
    }
    assert!(maps.exits(81).contains(&82));
    assert!(maps.exits(232).contains(&41));
}
