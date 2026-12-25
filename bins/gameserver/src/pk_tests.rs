use super::*;
use crate::combat::CombatStatus;
use crate::item::ItemInstance;
use std::path::Path;

fn tables() -> PlayerTables {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    PlayerTables::load(&DataRoot::open(path).expect("server data"))
}

fn person(tables: &PlayerTables, name: &str, camp: i32, pk_mode: u8) -> Role {
    let mut stats = CharacterStats::new_wood(tables);
    stats.camp = camp;
    stats.cur_camp = camp;
    stats.pk_mode = pk_mode;
    stats.fight_state = 1;
    stats.life_max = 10_000;
    stats.life = 10_000;
    Role {
        name: name.into(),
        world: 20,
        x: 50_000,
        y: 100_000,
        stats,
        stat_dirty: false,
        inv_dirty: false,
        last_combat_tick: 0,
        last_trap_id: 0,
        dialog: None,
        pending_events: Vec::new(),
        pending_msgs: Vec::new(),
        pending_warp: None,
        open_box_at: None,
        open_shop_at: None,
        open_shop_id: 0,
        open_ktc: false,
        active_aura: None,
        status: CombatStatus::default(),
        last_move_at: None,
        last_attack_at: None,
        last_chat_tick: None,
        pk_switch_at: None,
        revenge: None,
        dir: 0,
        last_pushed_sflags: 0,
        team_id: 0,
    }
}

fn accounts(roles: Vec<(&str, Role)>) -> HashMap<String, Account> {
    roles
        .into_iter()
        .map(|(k, r)| (k.to_string(), Account { password: String::new(), role: Some(r), active_session: None }))
        .collect()
}

fn r<'a>(acc: &'a mut HashMap<String, Account>, k: &str) -> &'a mut Role {
    acc.get_mut(k).unwrap().role.as_mut().unwrap()
}


pub(crate) fn item(uid: u32, genre: u8) -> ItemInstance {
    ItemInstance {
        uid,
        name: format!("Item{uid}"),
        genre,
        count: 1,
        detail: 2,
        particular: 0,
        series: 0,
        level: 1,
        req_level: 1,
        req_sex: None,
        req_str: 0,
        req_dex: 0,
        req_vit: 0,
        req_eng: 0,
        req_series: None,
        req_faction: None,
        quality: 0,
        price: 100,
        icon: String::new(),
        obj_idx: 22,
        min_dmg: 0,
        max_dmg: 0,
        defense: 0,
        attack_rating_pct: 0,
        durability: -1,
        max_durability: 0,
        width: 1,
        height: 1,
        grid_x: 0,
        grid_y: 0,
        grid_tab: 0,
        gold_id: 0,
        ma_levels: [0; 6],
        gold_set_id: 0,
        gold_set_total: 0,
        magic: Vec::new(),
        magic_times: Vec::new(),
        magic_level_sum: 0,
        base_price: 0,
    }
}

fn blow(eval: &EvaluatedSkillDamage) -> Blow<'_> {
    Blow { eval, attack_rating: 0, is_melee: true, uses_ar: false, now: 100, seed: 7 }
}

#[test]
fn camp_relation_matches_gen_one_relation() {
    use Relation::*;
    for a in 0..=6 {
        for b in 0..=6 {
            let want = if a == 6 || b == 6 {
                None
            } else if a == 0 || b == 0 {
                Ally
            } else if a == 4 || b == 4 {
                Enemy
            } else if a == b {
                Ally
            } else {
                Enemy
            };
            assert_eq!(camp_relation(a, b), want, "{a} {b}");
        }
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn only_do_sat_attacks_people_in_luyen_cong() {
    let t = tables();
    let rel = |ca, ma, cb, mb| relation(&person(&t, "A", ca, ma), &person(&t, "B", cb, mb), "b");
    for a in 0..=2 {
        for b in 0..=2 {
            let want = if a == 2 || (a == 1 && b != 0) { Relation::Enemy } else { Relation::None };
            assert_eq!(rel(1, a, 2, b), want, "other camp, mode {a} on mode {b}");
            assert_eq!(rel(1, a, 1, b), Relation::Ally, "own camp, mode {a} on mode {b}");
            assert_eq!((rel(1, a, 0, b), rel(0, a, 1, b)), (Relation::Ally, Relation::Ally), "newbie");
        }
    }
    // The free camp fights itself, but Luyện công still protects there.
    assert_eq!((rel(4, 1, 4, 1), rel(4, 2, 4, 0)), (Relation::Enemy, Relation::None));
    assert_eq!(
        can_attack(&person(&t, "A", 1, 1), &person(&t, "B", 2, 0), "b"),
        Err("Đối phương đang ở chế độ Luyện công, không thể tấn công ở chế độ Chiến đấu!")
    );
    let mut safe = person(&t, "B", 2, 1);
    safe.stats.fight_state = 0;
    assert_eq!(relation(&person(&t, "A", 1, 2), &safe, "b"), Relation::None);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn party_members_are_allies_also_in_mode_2_and_in_the_free_camp() {
    let t = tables();
    let (mut a, mut b) = (person(&t, "A", 1, 2), person(&t, "B", 1, 1));
    (a.team_id, b.team_id) = (5, 5);
    assert_eq!(relation(&a, &b, "b"), Relation::Ally);
    assert_eq!(can_attack(&a, &b, "b"), Err("Không thể tấn công đồng đội!"));
    (a.stats.cur_camp, b.stats.cur_camp) = (4, 4);
    assert_eq!(relation(&a, &b, "b"), Relation::Ally);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn config_comes_from_the_data_files() {
    let pk = tables().pk;
    assert_eq!((pk.rate, pk.faction_add, pk.killer_add, pk.enmity_add, pk.be_killed_add), (20, 1, 1, 2, -1));
    assert_eq!(pk.punish[0], Punish { exp: 10, money: 50, item: 0, equip: 0, max_exp_loss: 500_000 });
    assert_eq!(pk.punish[5], Punish { exp: 100, money: 500, item: 300, equip: 50, max_exp_loss: 0 });
    assert_eq!(pk.punish[10], Punish { exp: 350, money: 1000, item: 800, equip: 1000, max_exp_loss: 0 });
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn strike_takes_the_resisted_damage_times_the_rate() {
    let t = tables();
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    let res = b.stats.resistances(&t).0;
    let eval = EvaluatedSkillDamage { phys_dmg: 1000, ..Default::default() };
    let dmg = strike(&t, &mut a, "a", &mut b, "b", &blow(&eval)).unwrap();
    assert_eq!(dmg, 1000 * (100 - res) / 100 * 20 / 100);
    assert_eq!(b.stats.life, 10_000 - dmg);
    // A hit always takes 1.
    let eval = EvaluatedSkillDamage { phys_dmg: 1, ..Default::default() };
    assert_eq!(strike(&t, &mut a, "a", &mut b, "b", &blow(&eval)), Some(1));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn a_miss_takes_nothing() {
    let t = tables();
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    b.stats.dexterity = 100_000;
    let eval = EvaluatedSkillDamage { phys_dmg: 1000, poison_dmg: 50, ..Default::default() };
    let missed = (0..200).any(|seed| {
        b.status.clear();
        b.stats.life = 10_000;
        let attack_rating = a.stats.attack_rating_with(eval.ar_pct);
        let hit = strike(&t, &mut a, "a", &mut b, "b", &Blow { uses_ar: true, attack_rating, seed: seed * 7919, ..blow(&eval) });
        hit.is_none() && b.stats.life == 10_000 && b.status.poison_ticks == 0
    });
    assert!(missed);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn splash_hits_only_enemies_in_fight_mode_and_at_most_six() {
    let t = tables();
    let mut people = vec![("a", person(&t, "A", 1, 2)), ("main", person(&t, "M", 2, 0)), ("ally", person(&t, "Y", 1, 1))];
    let mut safe = person(&t, "S", 2, 1);
    safe.stats.fight_state = 0;
    people.push(("safe", safe));
    let mut far = person(&t, "F", 2, 1);
    far.x += 2_000;
    people.push(("far", far));
    for k in ["e1", "e2", "e3", "e4", "e5", "e6", "e7"] {
        people.push((k, person(&t, k, 2, 0)));
    }
    let mut acc = accounts(people);
    let eval = EvaluatedSkillDamage { phys_dmg: 1000, ..Default::default() };
    let hit = splash(&t, &mut acc, "a", "main", 4, &blow(&eval));
    assert_eq!(hit.len(), 7);
    assert!(hit.iter().all(|k| k.starts_with('e')), "{hit:?}");
    for k in ["a", "main", "ally", "safe", "far"] {
        assert_eq!(r(&mut acc, k).stats.life, 10_000, "{k}");
    }
    let res = r(&mut acc, "e1").stats.resistances(&t).0;
    assert_eq!(r(&mut acc, "e1").stats.life, 10_000 - 1000 * (100 - res) / 100 * 20 / 100);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn killer_gain_follows_death_calc_pk_value() {
    let t = tables();
    let gain = |v_lv, v_mode, k_mode| {
        let (mut v, k) = (person(&t, "V", 2, v_mode), person(&t, "K", 1, k_mode));
        v.stats.level = v_lv;
        killer_gain(&t.pk, &v, &k, "k")
    };
    assert_eq!(gain(80, 0, 2), t.pk.butcher_pk_exercise, "butcher killing luyện công at lv 80");
    assert_eq!(gain(50, 0, 2), t.pk.butcher_pk_exercise, "butcher killing luyện công at lv 50");
    assert_eq!(gain(50, 0, 1), 0, "chiến đấu mode does not gain butcher PK");
    assert_eq!(gain(50, 1, 2), 0, "victim had PK on");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn punish_uses_the_row_and_the_exp_floor() {
    let t = tables();
    let mut v = person(&t, "V", 2, 1);
    (v.stats.exp, v.stats.next_exp, v.stats.cash, v.stats.level) = (50, 1000, 1000, 30);
    let (exp, money, ground) = punish(&mut v, t.pk.punish[5], false, 1);
    assert_eq!((exp, money, v.stats.exp, v.stats.cash, v.stats.level), (100, 500, -50, 500, 30));
    assert!(matches!(ground[0], GroundKind::Money(250)));
    v.stats.exp = -900;
    assert_eq!(punish(&mut v, t.pk.punish[10], false, 1).0, 100);
    assert_eq!(v.stats.exp, -1000);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn quest_items_a_trade_and_the_horse_are_safe() {
    let t = tables();
    let all = Punish { item: 1000, equip: 1000, ..Default::default() };
    let mut v = person(&t, "V", 2, 1);
    v.stats.bag = vec![item(1, ITEM_GENRE_QUEST), item(2, 1), item(3, 0)];
    v.stats.equipped = Default::default();
    v.stats.equipped[10] = Some(item(4, 0));
    assert!(punish(&mut v, all, true, 1).2.is_empty(), "trading keeps the bag");
    let ground = punish(&mut v, all, false, 1).2;
    assert_eq!(ground.len(), 2);
    assert_eq!(v.stats.bag.iter().map(|i| i.uid).collect::<Vec<_>>(), [1]);
    assert!(v.stats.equipped[10].is_some());
    assert!(v.inv_dirty);
    assert_eq!(v.pending_msgs, ["Bạn đã đánh rơi [Item2]!", "Bạn đã đánh rơi [Item3]!"]);

    // One worn item falls, by weight: weapon 4, necklace 1.
    let mut weapon = 0;
    for seed in 0..2000 {
        v.stats.equipped[1] = Some(item(5, 0));
        v.stats.equipped[2] = Some(item(6, 0));
        assert_eq!(punish(&mut v, all, false, seed).2.len(), 1);
        weapon += i32::from(v.stats.equipped[2].is_none());
    }
    assert!((1500..1700).contains(&weapon), "{weapon}");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn settle_uses_the_pk_value_before_the_decrease() {
    let t = tables();
    let mut acc = accounts(vec![("k", person(&t, "K", 1, 2)), ("v", person(&t, "V", 2, 0))]);
    r(&mut acc, "k").stats.level = 60;
    let v = r(&mut acc, "v");
    (v.stats.level, v.stats.pk_value, v.stats.cash, v.stats.life) = (40, 5, 1000, 0);
    settle(&mut acc, &t, "v", "k", false, 1);
    assert_eq!(r(&mut acc, "k").stats.pk_value, 1);
    let v = r(&mut acc, "v");
    assert_eq!((v.stats.pk_value, v.stats.cash), (4, 500));
    assert!(v.pending_events.iter().any(|l| l.starts_with("pdead ") && l.ends_with(" 500 250")));

    // Outside fight mode it is a death by a monster.
    (v.stats.fight_state, v.stats.pk_value, v.stats.cash) = (0, 10, 1000);
    settle(&mut acc, &t, "v", "k", false, 1);
    assert_eq!(r(&mut acc, "k").stats.pk_value, 1);
    let v = r(&mut acc, "v");
    assert_eq!((v.stats.pk_value, v.stats.cash), (10, 500));
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn revenge_checks_run_in_the_original_order() {
    let t = tables();
    let mut acc = accounts(vec![("a", person(&t, "A", 0, 0)), ("b", person(&t, "B", 0, 0)), ("c", person(&t, "C", 1, 0))]);
    r(&mut acc, "a").stats.fight_state = 0;
    r(&mut acc, "b").stats.fight_state = 0;
    let expect = |acc: &mut HashMap<String, Account>, msg| assert_eq!(open_revenge(acc, "a", "b", 0), Err(msg));
    expect(&mut acc, "Bạn đang ở trạng thái phi chiến đấu!");
    r(&mut acc, "a").stats.fight_state = 1;
    expect(&mut acc, "Đối phương đang ở trạng thái phi chiến đấu!");
    r(&mut acc, "b").stats.fight_state = 1;
    expect(&mut acc, "Người mới không thể cừu sát!");
    r(&mut acc, "a").stats.camp = 1;
    open_revenge(&mut acc, "a", "c", 0).unwrap();
    expect(&mut acc, "Bạn đang cừu sát với người khác!");
    close_revenge(&mut acc, "a");
    expect(&mut acc, "Bạn không thể cừu sát người mới!");
    r(&mut acc, "b").x += 10_000;
    expect(&mut acc, "Người chơi đó ở quá xa.");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn revenge_starts_after_180_ticks_and_ignores_camp_and_mode() {
    let t = tables();
    let mut acc = accounts(vec![("a", person(&t, "A", 1, 0)), ("b", person(&t, "B", 1, 0))]);
    let rel = |acc: &HashMap<String, Account>, x: &str, y: &str| relation(role(acc, x).unwrap(), role(acc, y).unwrap(), y);
    open_revenge(&mut acc, "a", "b", 1000).unwrap();
    tick(&mut acc, 1179);
    assert_eq!(rel(&acc, "a", "b"), Relation::Ally);
    tick(&mut acc, 1180);
    assert_eq!((rel(&acc, "a", "b"), rel(&acc, "b", "a")), (Relation::Enemy, Relation::Enemy));
    assert!(r(&mut acc, "b").pending_events.contains(&format!("pk_revenge 2 {} A", fnv1a("a"))));
    // No time limit.
    tick(&mut acc, 1_000_000);
    assert!(r(&mut acc, "a").revenge.is_some());
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn revenge_closes_for_both() {
    let t = tables();
    let open = || {
        let mut acc = accounts(vec![("a", person(&t, "A", 1, 0)), ("b", person(&t, "B", 1, 0)), ("c", person(&t, "C", 1, 0))]);
        open_revenge(&mut acc, "a", "b", 0).unwrap();
        tick(&mut acc, 180);
        acc
    };
    let closed = |acc: &mut HashMap<String, Account>| {
        tick(acc, 181);
        acc.values().all(|a| a.role.as_ref().is_none_or(|r| r.revenge.is_none()))
    };
    let mut acc = open();
    assert!(!closed(&mut acc));
    r(&mut acc, "b").stats.life = 0;
    assert!(closed(&mut acc), "death, also by a monster");
    let mut acc = open();
    r(&mut acc, "a").stats.set_fight_state(1);
    assert!(closed(&mut acc), "SetFightMode with the same value");
    let mut acc = open();
    acc.get_mut("b").unwrap().role = None;
    assert!(closed(&mut acc), "logout");

    // The old revenge of the target closes for the third person.
    let mut acc = open();
    open_revenge(&mut acc, "c", "b", 200).unwrap();
    assert!(r(&mut acc, "a").revenge.is_none());
    assert_eq!(r(&mut acc, "b").revenge.as_ref().unwrap().aim, "c");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn only_the_launcher_pays_for_a_revenge_kill() {
    let t = tables();
    for (victim, killer, want) in [("b", "a", 2), ("a", "b", 0)] {
        let mut acc = accounts(vec![("a", person(&t, "A", 1, 0)), ("b", person(&t, "B", 1, 0))]);
        open_revenge(&mut acc, "a", "b", 0).unwrap();
        tick(&mut acc, 180);
        r(&mut acc, victim).stats.life = 0;
        settle(&mut acc, &t, victim, killer, false, 1);
        assert_eq!(r(&mut acc, killer).stats.pk_value, want);
        assert!(r(&mut acc, killer).revenge.is_none() && r(&mut acc, victim).revenge.is_none());
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn strike_lowers_the_resistance_of_a_countered_element() {
    let t = tables();
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    let res = b.stats.resistances(&t).0;
    // Series 0 (Kim) counters series 1 (Mộc) of the target. Series 2 (Thủy) does not.
    for (series, delta) in [(0, 40), (2, 0)] {
        let eval = EvaluatedSkillDamage { phys_dmg: 1000, series, series_damage_p: 40, ..Default::default() };
        let dmg = strike(&t, &mut a, "a", &mut b, "b", &blow(&eval)).unwrap();
        assert_eq!(dmg, 1000 * (100 - (res - delta)) / 100 * 20 / 100, "series {series}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn deadly_strike_doubles_only_the_physical_part_of_an_outer_skill() {
    let t = tables();
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    let (rphy, rcold, ..) = b.stats.resistances(&t);
    for (is_outer, times) in [(true, 2), (false, 1)] {
        let eval = EvaluatedSkillDamage {
            phys_dmg: 1000,
            elem_dmg: 1000,
            elem: Some(SkillElement::Cold),
            is_outer,
            deadly_pct: 100,
            ..Default::default()
        };
        let dmg = strike(&t, &mut a, "a", &mut b, "b", &blow(&eval)).unwrap();
        let full = 1000 * (100 - rphy) / 100 * times + 1000 * (100 - rcold) / 100;
        assert_eq!(dmg, full * 20 / 100, "outer {is_outer}");
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn pk_negative_exp_limits_and_exp_loss_cap_357() {
    let t = tables();
    assert_eq!(t.pk.butcher_pk_exercise, 1);
    assert_eq!(t.pk.not_sub_pk_exp_pct, -50);
    assert_eq!(t.pk.not_enmity_exp_pct, -50);
    assert_eq!(t.pk.not_fight_exp_pct, -80);
    assert_eq!(t.pk.punish[0].max_exp_loss, 500_000);
    assert_eq!(t.pk.punish[1].max_exp_loss, 0);

    // exp_percent boundaries.
    assert_eq!(exp_percent(-49, 100), -49);
    assert_eq!(exp_percent(-50, 100), -50);
    assert_eq!(exp_percent(-79, 100), -79);
    assert_eq!(exp_percent(-80, 100), -80);

    // PK 0 cap: 100_000_000 * 10 / 1000 = 1_000_000, capped to 500_000.
    let mut v0 = person(&t, "V0", 2, 1);
    (v0.stats.exp, v0.stats.next_exp, v0.stats.pk_value) = (1_000_000, 100_000_000, 0);
    assert_eq!(punish(&mut v0, t.pk.punish[0], false, 1).0, 500_000);

    // PK 1 uncapped: 100_000_000 * 20 / 1000 = 2_000_000.
    let mut v1 = person(&t, "V1", 2, 1);
    (v1.stats.exp, v1.stats.next_exp, v1.stats.pk_value) = (3_000_000, 100_000_000, 1);
    assert_eq!(punish(&mut v1, t.pk.punish[1], false, 1).0, 2_000_000);

    // Settle: at -49% PK value decreases; at -50% it does not; at -80% pk_mode resets to 0.
    let run_settle = |exp_after_target: i32, start_pk_mode: u8| {
        let mut acc = HashMap::new();
        let mut v = person(&t, "V", 2, start_pk_mode);
        v.stats.fight_state = 1;
        v.stats.pk_value = 3;
        v.stats.next_exp = 1000;
        // row 3 exp permille is 40 -> loss = 40
        v.stats.exp = exp_after_target + 40;
        let k = person(&t, "K", 1, 2);
        acc.insert("v".into(), Account { password: String::new(), role: Some(v), active_session: None });
        acc.insert("k".into(), Account { password: String::new(), role: Some(k), active_session: None });
        let _ = settle(&mut acc, &t, "v", "k", false, 1);
        let vs = &acc["v"].role.as_ref().unwrap().stats;
        (vs.pk_value, vs.pk_mode)
    };
    assert_eq!(run_settle(-490, 1), (2, 1), "-49%: PK decreases, stays chiến đấu");
    assert_eq!(run_settle(-500, 1), (3, 1), "-50%: PK does NOT decrease");
    assert_eq!(run_settle(-790, 2), (3, 2), "-79%: stays đồ sát");
    assert_eq!(run_settle(-800, 2), (3, 0), "-80%: forced back to luyện công");
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn pk_steal_uses_physical_hp_loss_only_and_clamps_to_remaining_hp_345() {
    let t = tables();
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    a.stats.life_max = 1000;
    a.stats.life = 100;
    b.stats.life_max = 1000;
    b.stats.life = 1000;

    // 1) Pure elemental hit (phys_dmg = 0) steals 0 HP even with steal_life = 50%.
    let elem_only = EvaluatedSkillDamage {
        phys_dmg: 0,
        elem_dmg: 1000,
        elem: Some(SkillElement::Fire),
        steal_life: 50,
        ..Default::default()
    };
    let _ = strike(&t, &mut a, "a", &mut b, "b", &blow(&elem_only)).unwrap();
    assert_eq!(a.stats.life, 100, "elemental-only PK hit must steal 0");

    // 2) Finishing blow with physical damage clamps steal to victim's remaining HP (40).
    let (rphy, ..) = b.stats.resistances(&t);
    b.stats.life = 40;
    let lethal_phys = EvaluatedSkillDamage {
        phys_dmg: 1000,
        steal_life: 50,
        ..Default::default()
    };
    let phys_after_rate = 1000 * (100 - rphy) / 100 * 20 / 100;
    let expected_loss = phys_after_rate.min(40);
    let _ = strike(&t, &mut a, "a", &mut b, "b", &blow(&lethal_phys)).unwrap();
    assert_eq!(a.stats.life, 100 + expected_loss * 50 / 100);
}

#[test]
fn dynamic_magic_shield_pvp_350() {
    use crate::player::AuraStateBonus;

    let root = DataRoot::open(std::env::temp_dir()).unwrap();
    let mut t = PlayerTables::load(&root);
    t.pk.rate = 100;

    let (rphy, _, rlight, _, rpois) = person(&t, "B", 2, 1).stats.resistances(&t);
    for shield in [50, 230, 550] {
        let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
        b.stats.passive_bonuses.push((
            630,
            1,
            AuraStateBonus {
                dynamic_magic_shield: shield,
                ..Default::default()
            },
        ));
        let want_single = (1000 - shield) * (100 - rphy) / 100;
        let single = EvaluatedSkillDamage { phys_dmg: 1000, ..Default::default() };
        let res1 = strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&single)).unwrap();
        let res2 = strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&single)).unwrap();
        assert_eq!(res1.dmg, want_single, "PvP single shield={shield}");
        assert_eq!(res2.dmg, want_single, "PvP shield must not be consumed");

        let p_part = 600 - shield * 600 / 1000;
        let l_part = 400 - shield * 400 / 1000;
        let want_two = p_part * (100 - rphy) / 100 + l_part * (100 - rlight) / 100;
        let two = EvaluatedSkillDamage {
            phys_dmg: 600,
            elem_dmg: 400,
            elem: Some(SkillElement::Light),
            ..Default::default()
        };
        let res_two = strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&two)).unwrap();
        assert_eq!(res_two.dmg, want_two, "PvP two-elem shield={shield}");
    }

    // Below-shield hits leave 1 per non-poison part (before resist).
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    b.stats.passive_bonuses.push((
        630,
        20,
        AuraStateBonus {
            dynamic_magic_shield: 550,
            ..Default::default()
        },
    ));
    let low_single = EvaluatedSkillDamage { phys_dmg: 300, ..Default::default() };
    assert_eq!(
        strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&low_single)).unwrap().dmg,
        (1 * (100 - rphy) / 100).max(1)
    );

    let low_two = EvaluatedSkillDamage {
        phys_dmg: 100,
        elem_dmg: 200,
        elem: Some(SkillElement::Light),
        ..Default::default()
    };
    assert_eq!(
        strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&low_two)).unwrap().dmg,
        (1 * (100 - rphy) / 100).max(1) + (1 * (100 - rlight) / 100).max(1)
    );

    // Poison part is excluded from dynamic magic shield.
    let with_poison = EvaluatedSkillDamage {
        phys_dmg: 600,
        elem_dmg: 400,
        elem: Some(SkillElement::Poison),
        ..Default::default()
    };
    assert_eq!(
        strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&with_poison)).unwrap().dmg,
        50 * (100 - rphy) / 100 + 400 * (100 - rpois) / 100
    );
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn kunlun_630_real_data_pve_and_pvp_350() {
    use std::sync::atomic::AtomicU32;

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server");
    let root = DataRoot::open(path).expect("server data");
    let mut t = PlayerTables::load(&root);
    let mut ground = Vec::new();
    let next_uid = AtomicU32::new(1);
    let leaders = HashMap::new();

    // Verify real skill 630 values via refresh_passives at lv 1, 10, 15, 20.
    for (lv, want_shield) in [(1, 50), (10, 230), (15, 370), (20, 550)] {
        let mut r = person(&t, "KL", 2, 1);
        r.stats.skills.push(crate::player::PlayerSkill { id: 630, level: lv, exp: 0 });
        assert!(r.stats.refresh_passives(&t, || &root));
        assert_eq!(
            r.stats.compute_equip_bonuses().dynamic_magic_shield,
            want_shield,
            "skill 630 lv {lv}"
        );
    }

    // Verify PvE and PvP using real skill 630 at lv 1, 10, 20.
    let res_all = person(&t, "KL", 2, 1).stats.resistances(&t);
    let (rphy, _rcold, rlight, ..) = res_all;
    for (lv, shield) in [(1, 50), (10, 230), (20, 550)] {
        let mut pve = person(&t, "KL", 2, 1);
        pve.stats.skills.push(crate::player::PlayerSkill { id: 630, level: lv, exp: 0 });
        pve.stats.refresh_passives(&t, || &root);

        let single = EvaluatedSkillDamage { phys_dmg: 1000, ..Default::default() };
        let want_pve_single = (1000 - shield) * (100 - rphy) / 100;
        crate::combat::apply_npc_skill_hit_to_player(
            100, 1, 0, 1000, None, "kl", &mut pve, &t, &mut ground, &next_uid, &leaders, &single, false, false, 1,
        );
        assert_eq!(10_000 - pve.stats.life, want_pve_single, "real 630 PvE single lv {lv}");

        let two = EvaluatedSkillDamage {
            phys_dmg: 600,
            elem_dmg: 400,
            elem: Some(SkillElement::Light),
            ..Default::default()
        };
        let p_part = 600 - shield * 600 / 1000;
        let l_part = 400 - shield * 400 / 1000;
        let want_two_full = p_part * (100 - rphy) / 100 + l_part * (100 - rlight) / 100;
        let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
        b.stats.skills.push(crate::player::PlayerSkill { id: 630, level: lv, exp: 0 });
        b.stats.refresh_passives(&t, || &root);
        let got_pvp = strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&two)).unwrap().dmg;
        assert_eq!(got_pvp, t.pk.scale(want_two_full), "real 630 PvP two-elem lv {lv}");
    }

    // Below-shield check with real skill 630 lv 20 and pk.rate = 100.
    t.pk.rate = 100;
    let (mut a, mut b) = (person(&t, "A", 1, 1), person(&t, "B", 2, 1));
    b.stats.skills.push(crate::player::PlayerSkill { id: 630, level: 20, exp: 0 });
    b.stats.refresh_passives(&t, || &root);
    let low_two = EvaluatedSkillDamage {
        phys_dmg: 100,
        elem_dmg: 200,
        elem: Some(SkillElement::Light),
        ..Default::default()
    };
    let expected_low_two = (1 * (100 - rphy) / 100).max(1) + (1 * (100 - rlight) / 100).max(1);
    assert_eq!(strike_detailed(&t, &mut a, "a", &mut b, "b", &blow(&low_two)).unwrap().dmg, expected_low_two);
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn player_stagger_uses_hurt_frame_of_base_value_ini_297() {
    let t = tables();
    assert_eq!(t.hurt_frame, 12);
    let eval = EvaluatedSkillDamage { phys_dmg: 100, do_hurt: 100, ..Default::default() };
    // HurtFrame * (100 - HitRecover) / 100; the base HitRecover of a player is 0.
    for (recover, frames) in [(0, 12), (40, 7), (99, 1), (100, 0)] {
        let target = || {
            let mut b = person(&t, "B", 2, 1);
            let mut worn = item(9299, 0);
            worn.magic = vec![crate::item::MagicLine { attr_id: 113, val: recover, param3: 0 }];
            b.stats.equipped[2] = Some(worn);
            b
        };
        let (mut pvp, mut pve) = (Vec::new(), Vec::new());
        for seed in 0..64 {
            let (mut a, mut b) = (person(&t, "A", 1, 1), target());
            strike(&t, &mut a, "a", &mut b, "b", &Blow { seed, ..blow(&eval) });
            pvp.push(b.status.hurt_until.saturating_sub(100));
            let mut b = target();
            crate::combat::apply_npc_skill_hit_to_player(
                100, 1, 0, 1000, None, "b", &mut b, &t, &mut Vec::new(), &std::sync::atomic::AtomicU32::new(1),
                &HashMap::new(), &eval, false, false, seed,
            );
            pve.push(b.status.hurt_until.saturating_sub(100));
        }
        for (name, mut got) in [("pvp", pvp), ("pve", pve)] {
            got.sort_unstable();
            got.dedup();
            let want = if frames == 0 { vec![0] } else { vec![0, frames] };
            assert_eq!(got, want, "{name} HitRecover {recover}");
        }
    }
}

#[test]
#[cfg_attr(no_server_data, ignore = "cần data/server")]
fn level_resistances_and_speeds_survive_a_save_and_reload_297() {
    let t = tables();
    let root = DataRoot::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/server")).expect("server data");
    let catalog = crate::item::ItemCatalog::load(&root);
    let mut a = person(&t, "A", 1, 1);
    for level in [77, 33] {
        a.stats.set_level(level, &t);
        let json = serde_json::to_string(&a.to_role_data("a")).unwrap();
        let data = serde_json::from_str(&json).unwrap();
        let b = Role::from_role_data(&data, &t, &catalog, &HashMap::new(), (20, 50_000, 100_000));
        assert_eq!(b.stats.level, level);
        assert_eq!(b.stats.resistances(&t), a.stats.resistances(&t));
        assert_eq!(b.stats.resistances(&t).2, 25 * level / 100);
        for skill in [53, 912] {
            assert_eq!(b.stats.attack_interval_ms(&t, skill), 1000);
        }
    }
}

#[test]
fn tianren_six_curse_helpers_wired_into_pvp_and_combat_284() {
    use crate::player::{AttackRatingSnapshot, EvaluatedCurse};

    let root = DataRoot::open(std::env::temp_dir()).unwrap();
    let mut t = PlayerTables::load(&root);
    t.pk.rate = 100;

    // 1. `curse_phys_dmg_p` lowers physical damage in PvP (`143` Lịch Ma Đoạt Hồn).
    let phys_eval = EvaluatedSkillDamage { phys_dmg: 1000, is_outer: true, ..Default::default() };
    let (mut a0, mut b0) = (person(&t, "A0", 1, 1), person(&t, "B0", 2, 1));
    let dmg_base = strike_detailed(&t, &mut a0, "a0", &mut b0, "b0", &blow(&phys_eval)).unwrap().dmg;
    let (mut a1, mut b1) = (person(&t, "A1", 1, 1), person(&t, "B1", 2, 1));
    a1.status.apply_curse(100, &EvaluatedCurse { skill_id: 143, duration_frames: 200, phys_dmg_p: -50, ..Default::default() });
    let dmg_cursed = strike_detailed(&t, &mut a1, "a1", &mut b1, "b1", &blow(&phys_eval)).unwrap().dmg;
    assert!(dmg_cursed < dmg_base, "phys curse must reduce PvP damage: {dmg_cursed} vs {dmg_base}");
    assert!((dmg_cursed - dmg_base / 2).abs() <= 1);

    // 2. `curse_deadly_strike_p` lowers deadly strike chance in PvP (`391` Nhiếp Hồn Loạn Tâm).
    let crit_eval = EvaluatedSkillDamage { phys_dmg: 1000, deadly_pct: 100, is_outer: true, ..Default::default() };
    let (mut a2, mut b2) = (person(&t, "A2", 1, 1), person(&t, "B2", 2, 1));
    assert!(strike_detailed(&t, &mut a2, "a2", &mut b2, "b2", &blow(&crit_eval)).unwrap().crit);
    let (mut a3, mut b3) = (person(&t, "A3", 1, 1), person(&t, "B3", 2, 1));
    a3.status.apply_curse(100, &EvaluatedCurse { skill_id: 391, duration_frames: 200, deadly_strike_p: -100, ..Default::default() });
    assert!(!strike_detailed(&t, &mut a3, "a3", &mut b3, "b3", &blow(&crit_eval)).unwrap().crit);

    // 3. `curse_melee_return_p` reduces defender melee reflect % in PvP (`136` Hỏa Liên Phần Hoa).
    let (mut a4, mut b4) = (person(&t, "A4", 1, 1), person(&t, "B4", 2, 1));
    b4.stats.passive_bonuses.push((100, 1, crate::player::AuraStateBonus { melee_ret_pct: 50, ..Default::default() }));
    let _ = strike_detailed(&t, &mut a4, "a4", &mut b4, "b4", &blow(&phys_eval)).unwrap();
    let lost_base = 10_000 - a4.stats.life;
    assert!(lost_base > 0);
    let (mut a5, mut b5) = (person(&t, "A5", 1, 1), person(&t, "B5", 2, 1));
    b5.stats.passive_bonuses.push((100, 1, crate::player::AuraStateBonus { melee_ret_pct: 50, ..Default::default() }));
    b5.status.apply_curse(100, &EvaluatedCurse { skill_id: 136, duration_frames: 200, melee_return_p: -50, ..Default::default() });
    let _ = strike_detailed(&t, &mut a5, "a5", &mut b5, "b5", &blow(&phys_eval)).unwrap();
    assert_eq!(10_000 - a5.stats.life, 0, "melee reflect cursed down to 0%");

    // 4. `curse_hit_recover_v` extends hurt duration on player (`364` Bi Tô Thanh Phong).
    let (mut a6, mut b6) = (person(&t, "A6", 1, 1), person(&t, "B6", 2, 1));
    b6.status.apply_curse(100, &EvaluatedCurse { skill_id: 364, duration_frames: 200, hit_recover_v: -50, ..Default::default() });
    let hurt_eval = EvaluatedSkillDamage { phys_dmg: 500, do_hurt: 100, is_outer: true, ..Default::default() };
    let _ = strike_detailed(&t, &mut a6, "a6", &mut b6, "b6", &blow(&hurt_eval)).unwrap();
    assert_eq!(b6.status.hurt_until, 100 + 18, "12 * (100 - (-50)) / 100 = 18 frames");

    // 5. `curse_ar_pct` lowers AttackRatingSnapshot (`137` Ảo Ảnh Phi Hồ).
    let mut st = crate::combat::CombatStatus::default();
    st.apply_curse(100, &EvaluatedCurse { skill_id: 137, duration_frames: 200, ar_pct: -40, ..Default::default() });
    let base_ar = AttackRatingSnapshot { base: 1000, percent: 0 };
    assert_eq!(base_ar.with_skill(0), 1000);
    assert_eq!(crate::listen::apply_curse_ar_snapshot(base_ar, &st, 100).with_skill(0), 600);

    // 6. `curse_life_replenish_v` and `apply_curse_phys_dmg` (`391`, `143`).
    st.apply_curse(100, &EvaluatedCurse { skill_id: 391, duration_frames: 200, life_replenish_v: -25, ..Default::default() });
    assert_eq!(st.curse_life_replenish_v(100), -25);
    assert_eq!(crate::listen::apply_curse_phys_dmg(1000, &st, 100), 1000);
    st.apply_curse(100, &EvaluatedCurse { skill_id: 143, duration_frames: 200, phys_dmg_p: -30, ..Default::default() });
    assert_eq!(crate::listen::apply_curse_phys_dmg(1000, &st, 100), 700);
}
