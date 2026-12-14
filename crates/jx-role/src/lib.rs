pub mod client;
pub mod protocol;
pub mod schema;

pub use client::{ClientError, GoddessClient};
pub use protocol::{Request, Response};
pub use schema::{
    crc32, role_crc32, AccountRecord, ItemData, MagicLineData, RoleData, RoleSummary, SkillData,
    EQUIP_SLOTS, MAX_ROLES_PER_ACCOUNT, SCHEMA_VERSION,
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
            detail: 2,
            particular: 0,
            series: 0,
            level: 1,
            req_level: 1,
            req_sex: None,
            quality: 1,
            price: 400,
            icon: r"\spr\item\equip\armor\obj-ma-cloth13-1.spr".into(),
            obj_idx: 23,
            min_dmg: 0,
            max_dmg: 0,
            defense: 90,
            magic: vec![
                MagicLineData { attr_id: 85, val: 20 },
                MagicLineData { attr_id: 101, val: 15 },
            ],
        });
        let mut tasks = BTreeMap::new();
        tasks.insert(33, 10);
        let mut task_temps = BTreeMap::new();
        task_temps.insert(30, 50);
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
            camp: 3,
            cur_camp: 3,
            rank: 0,
            cash: 150,
            fight_state: 1,
            skills: vec![
                SkillData { id: 53, level: 1 },
                SkillData { id: 210, level: 1 },
            ],
            tasks,
            task_temps,
            event_items,
            equipped,
            bag: vec![],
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
        assert_eq!(back.max_item_uid(), 42);

        role.cash += 1;
        assert_ne!(role_crc32(&role), expected_crc);
    }
}
