pub mod bishop;
pub mod client;
pub mod net;
pub mod protocol;
pub mod schema;

pub use bishop::{
    BishopToGs, GsToBishop, DEFAULT_BISHOP_CLIENT_PORT, DEFAULT_BISHOP_GS_PORT,
};
pub use client::{ClientError, GoddessClient};
pub use protocol::{LadderEntry, Request, Response, LADDER_COUNT};
pub use schema::{
    crc32, faction_id_from_str, normalize_series_sex, role_crc32, series_starter_stats, starter_quick_potions,
    starter_role_data, AccountRecord, ItemData, MagicLineData, QuickPotionRef, QuickPotions, RoleData,
    RoleSummary, SkillData, SkillStateData, EQUIP_SLOTS, MAX_ROLES_PER_ACCOUNT, QUICK_SLOTS, SCHEMA_VERSION,
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn sample_role() -> RoleData {
        let mut equipped = [const { None }; EQUIP_SLOTS];
        equipped[3] = Some(ItemData {
            uid: 42,
            name: "锁子甲".into(),
            genre: 0,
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
            quality: 1,
            price: 400,
            icon: r"\spr\item\equip\armor\obj-ma-cloth13-1.spr".into(),
            obj_idx: 23,
            min_dmg: 0,
            max_dmg: 0,
            defense: 90,
            attack_rating_pct: 0,
            durability: 20,
            max_durability: 20,
            width: 2,
            height: 3,
            grid_x: u8::MAX,
            grid_y: u8::MAX,
            grid_tab: 0,
            gold_id: 0,
            ma_levels: [0; 6],
            gold_set_id: 0,
            gold_set_total: 0,
            magic_level_sum: 0,
            base_price: 0,
            magic: vec![
                MagicLineData { attr_id: 85, val: 20, param3: 0 },
                MagicLineData { attr_id: 101, val: 15, param3: 0 },
            ],
        });
        let mut tasks = BTreeMap::new();
        tasks.insert(33, 10);
        let mut event_items = BTreeMap::new();
        event_items.insert("key_a".into(), 2);

        RoleData {
            version: SCHEMA_VERSION,
            name: "Huy".into(),
            account: "huy".into(),
            world: 53,
            x: 51456,
            y: 100480,
            rev_pos: (53, 0),
            series: 1,
            sex: 0,
            level: 10,
            exp: 250,
            next_exp: 2000,
            life: 120,
            life_max: 120,
            mana: 80,
            mana_max: 80,
            stamina: 110,
            stamina_max: 110,
            strength: 25,
            dexterity: 40,
            vitality: 22,
            energy: 25,
            attr_points: 5,
            skill_points: 1,
            faction: "唐门".into(),
            last_faction: 2,
            camp: 3,
            cur_camp: 3,
            rank: 0,
            cash: 150,
            fight_state: 1,
            pk_mode: 0,
            pk_value: 0,
            horse: false,
            skills: vec![
                SkillData { id: 53, level: 1, exp: 0 },
                SkillData { id: 210, level: 1, exp: 0 },
            ],
            tasks,
            event_items,
            notes: vec![],
            equipped,
            bag: vec![ItemData {
                uid: 43,
                name: "金创药（小）".into(),
                genre: 1,
                count: 5,
                detail: 0,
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
                price: 50,
                icon: r"\spr\item\medecine\obj-potion01.spr".into(),
                obj_idx: 18,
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
            magic_level_sum: 0,
            base_price: 0,
                magic: vec![MagicLineData { attr_id: 153, val: 10, param3: 0 }],
            }],
            store_box: Vec::new(),
            store_cash: 0,
            portals: 5,
            quick_potions: starter_quick_potions(),
            lead_level: 1,
            lead_exp: 0,
            skill_states: Vec::new(),
            stations: Vec::new(),
            waypoints: Vec::new(),
            timer_task_id: 0,
            timer_rest_frames: 0,
            world_stat: 0,
            saved_at_unix: 1700000000,
        }
    }

    #[test]
    fn role_json_round_trip_and_crc_stability() {
        let mut role = sample_role();
        let expected_crc = role_crc32(&role);
        let req = Request::SaveRole {
            role: Box::new(role.clone()),
            crc32: expected_crc,
            lock_owner: "gs-1".into(),
            unlock: false,
        };
        let encoded = serde_json::to_string(&req).unwrap();
        let decoded: Request = serde_json::from_str(&encoded).unwrap();
        let Request::SaveRole { role: back, crc32: got_crc, .. } = decoded else {
            panic!("unexpected decoded request");
        };
        assert_eq!(*back, role);
        assert_eq!(got_crc, role_crc32(&back));
        assert_eq!(back.max_item_uid(), 43);
        assert_eq!(back.bag[0].genre, 1);
        assert_eq!(back.bag[0].count, 5);
        assert_eq!(back.quick_potions[2], Some(QuickPotionRef { genre: 1, detail: 2, particular: 0, level: 1 }));

        // Backwards-compatibility: legacy JSON without genre/count/quick_potions still loads cleanly.
        let mut legacy_val: serde_json::Value = serde_json::to_value(&role).unwrap();
        let obj = legacy_val.as_object_mut().unwrap();
        obj.remove("quick_potions");
        for it in obj.get_mut("bag").unwrap().as_array_mut().unwrap() {
            let io = it.as_object_mut().unwrap();
            io.remove("genre");
            io.remove("count");
        }
        let legacy: RoleData = serde_json::from_value(legacy_val).unwrap();
        assert_eq!(legacy.quick_potions, [None; QUICK_SLOTS]);
        assert_eq!(legacy.bag[0].genre, 0);
        assert_eq!(legacy.bag[0].count, 1);

        role.cash += 1;
        assert_ne!(role_crc32(&role), expected_crc);
    }

    #[test]
    fn quick_slots_load_from_three_or_nine_and_reject_more() {
        let mut role = sample_role();
        role.quick_potions[8] = Some(QuickPotionRef { genre: 5, detail: 0, particular: 0, level: 1 });
        let mut json = serde_json::to_value(&role).unwrap();
        assert_eq!(json["quick_potions"].as_array().unwrap().len(), QUICK_SLOTS);
        assert_eq!(serde_json::from_value::<RoleData>(json.clone()).unwrap(), role);

        json["quick_potions"].as_array_mut().unwrap().truncate(3);
        let old: RoleData = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(old.quick_potions, starter_quick_potions());

        json["quick_potions"] = serde_json::json!(vec![(); QUICK_SLOTS + 1]);
        assert!(serde_json::from_value::<RoleData>(json).is_err());
    }

    #[test]
    fn quick_potion_ref_loads_legacy_without_particular_or_genre_and_round_trips_magicscript() {
        let mut role = sample_role();
        role.quick_potions[4] = Some(QuickPotionRef { genre: 6, detail: 1, particular: 22, level: 1 });
        let mut json = serde_json::to_value(&role).unwrap();
        assert_eq!(serde_json::from_value::<RoleData>(json.clone()).unwrap(), role);

        // Simulate legacy RoleData entries saved before `particular` (and even `genre`) existed.
        let arr = json["quick_potions"].as_array_mut().unwrap();
        arr[0] = serde_json::json!({ "detail": 0, "level": 3 });
        arr[1] = serde_json::json!({ "genre": 5, "detail": 0, "level": 1 });
        arr[2] = serde_json::json!({ "genre": 1, "detail": 2, "level": 5 });
        let legacy: RoleData = serde_json::from_value(json).unwrap();
        assert_eq!(legacy.quick_potions[0], Some(QuickPotionRef { genre: 1, detail: 0, particular: 0, level: 3 }));
        assert_eq!(legacy.quick_potions[1], Some(QuickPotionRef { genre: 5, detail: 0, particular: 0, level: 1 }));
        assert_eq!(legacy.quick_potions[2], Some(QuickPotionRef { genre: 1, detail: 2, particular: 0, level: 5 }));
        assert_eq!(legacy.quick_potions[4], Some(QuickPotionRef { genre: 6, detail: 1, particular: 22, level: 1 }));
    }

    #[test]
    fn a_role_saved_before_the_horse_slot_keeps_its_gear() {
        let mut role = sample_role();
        role.equipped[9] = Some(role.bag[0].clone());
        let mut json = serde_json::to_value(&role).unwrap();
        json["equipped"].as_array_mut().unwrap().truncate(10);
        assert_eq!(serde_json::from_value::<RoleData>(json.clone()).unwrap(), role);

        json["equipped"] = serde_json::json!(vec![(); EQUIP_SLOTS + 1]);
        assert!(serde_json::from_value::<RoleData>(json).is_err());
    }

    #[test]
    fn leadership_fields_round_trip_and_default_for_legacy_json() {
        let mut role = sample_role();
        role.lead_level = 6;
        role.lead_exp = 18_500;
        let back: RoleData = serde_json::from_str(&serde_json::to_string(&role).unwrap()).unwrap();
        assert_eq!((back.lead_level, back.lead_exp), (6, 18_500));

        let mut legacy_val: serde_json::Value = serde_json::to_value(&role).unwrap();
        let obj = legacy_val.as_object_mut().unwrap();
        obj.remove("lead_level");
        obj.remove("lead_exp");
        let legacy: RoleData = serde_json::from_value(legacy_val).unwrap();
        assert_eq!((legacy.lead_level, legacy.lead_exp), (1, 0));

        let starter = starter_role_data("acc", "Name", 1, 0, 53);
        assert_eq!((starter.lead_level, starter.lead_exp), (1, 0));
    }

    #[test]
    fn a_role_saved_before_the_world_ranking_loads_as_not_ranked() {
        let mut json = serde_json::to_value(sample_role()).unwrap();
        json.as_object_mut().unwrap().remove("world_stat");
        assert_eq!(serde_json::from_value::<RoleData>(json).unwrap().world_stat, 0);
    }

    #[test]
    fn task_temps_are_omitted_on_save_and_ignored_on_legacy_load() {
        let role = sample_role();
        let mut json = serde_json::to_value(&role).unwrap();
        let obj = json.as_object_mut().unwrap();
        assert!(obj.get("task_temps").is_none(), "saved RoleData must not contain task_temps");

        // Legacy role JSON carrying non-zero task_temps must still deserialize cleanly.
        obj.insert("task_temps".into(), serde_json::json!({ "30": 50, "255": 9 }));
        let legacy: RoleData = serde_json::from_value(json).unwrap();
        assert_eq!(legacy.tasks.get(&33).copied(), Some(10));
        let reencoded = serde_json::to_value(&legacy).unwrap();
        assert!(reencoded.get("task_temps").is_none(), "re-saved legacy RoleData must drop task_temps");
    }

    #[test]
    fn last_faction_round_trips_and_defaults_to_minus_one_for_legacy_json() {
        let mut role = sample_role();
        role.faction.clear();
        role.last_faction = 2;
        let back: RoleData = serde_json::from_str(&serde_json::to_string(&role).unwrap()).unwrap();
        assert_eq!(back.last_faction, 2);

        let mut legacy_val: serde_json::Value = serde_json::to_value(&role).unwrap();
        legacy_val.as_object_mut().unwrap().remove("last_faction");
        let legacy: RoleData = serde_json::from_value(legacy_val).unwrap();
        assert_eq!(legacy.last_faction, -1);
    }

    #[test]
    fn skill_states_round_trip_and_default_for_legacy_json() {
        let mut role = sample_role();
        role.skill_states = vec![SkillStateData {
            skill_id: 441,
            level: 1,
            remaining_frames: 64800,
        }];
        let back: RoleData = serde_json::from_str(&serde_json::to_string(&role).unwrap()).unwrap();
        assert_eq!(back.skill_states, role.skill_states);

        let mut legacy_val: serde_json::Value = serde_json::to_value(&role).unwrap();
        legacy_val.as_object_mut().unwrap().remove("skill_states");
        let legacy: RoleData = serde_json::from_value(legacy_val).unwrap();
        assert!(legacy.skill_states.is_empty());
    }

    #[test]
    fn starter_role_and_bishop_messages_round_trip() {
        assert_eq!(normalize_series_sex(0, 1), (0, 0)); // Kim -> Nam only
        assert_eq!(normalize_series_sex(2, 0), (2, 1)); // Thủy -> Nữ only
        assert_eq!(normalize_series_sex(1, 1), (1, 1));
        assert_eq!(normalize_series_sex(3, 0), (3, 0));
        assert_eq!(normalize_series_sex(9, 1), (4, 1));

        for series in 0..=4u8 {
            let r1 = starter_role_data("Huy", "KiemKhach", series, 1, 53);
            let r2 = starter_role_data("huy", "KiemKhach", series, 1, 53);
            assert_eq!(r1, r2);
            assert_eq!(r1.account, "huy");
            assert_eq!(r1.series, series);
            assert_eq!(r1.sex, if series == 0 { 0 } else { 1 });
            assert_eq!(r1.world, 53);
            assert_eq!(r1.level, 1);
            assert_eq!(r1.life, r1.life_max);
            assert_eq!(r1.mana, r1.mana_max);
            assert_eq!(role_crc32(&r1), role_crc32(&r2));
            assert_eq!(r1.skills.len(), 3);
        }

        let reg = GsToBishop::Register {
            server_id: "gs-1".into(),
            public_host: "127.0.0.1".into(),
            public_port: 6666,
            maps: vec![53, 54],
            capacity: 500,
            auth: "test-token".into(),
        };
        let reg_json = serde_json::to_string(&reg).unwrap();
        assert_eq!(serde_json::from_str::<GsToBishop>(&reg_json).unwrap(), reg);

        let permit = BishopToGs::PermitPlayerLogin {
            token: "abc123".into(),
            account: "huy".into(),
            role: "Huy".into(),
            world: 53,
        };
        let permit_json = serde_json::to_string(&permit).unwrap();
        assert_eq!(serde_json::from_str::<BishopToGs>(&permit_json).unwrap(), permit);
    }
}
