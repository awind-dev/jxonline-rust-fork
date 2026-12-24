---
status: done
type: task
priority: 1
parent: v2d1
deps: []
owner: huynq55-v3
---

# [Skill] Công thức chung: addphysicsmagic_v, skill_cost_v và Zspeed

## Bối cảnh

Thuộc epic `v2d1`. Trên `main` hiện còn 3 điểm lệch chung trong công thức skill/đạn:
1. `bins/gameserver/src/player.rs` (`SkillDef::evaluate_damage`): `addphysicsmagic_v` đang được cộng vô điều kiện cho mọi chiêu nội công, trong khi `KNpc::CalcPhysicsAttribDamage` (`0x080925f0`) chỉ cộng khi chiêu có sát thương vật lý (`physicsdamage_v` có `v1 > 0`).
2. `bins/gameserver/src/listen/commands.rs`: lệnh `cast` đang gọi `d.mana_cost(lv)` thay vì dùng helper `SkillDef::mana_cost_at_level(&root, lv)` đã có sẵn trong `bins/gameserver/src/player.rs` (đọc `skill_cost_v` từ Lua).
3. `SkillDef` / `PlayerTables` chưa giữ `Zspeed` từ `Missles.txt` cho đạn rơi theo chiều cao.

## Việc cần làm

- `bins/gameserver/src/player.rs`:
  - Trong `SkillDef::evaluate_damage`, chỉ cộng `addphysicsmagic_v` khi `attrs.get("physicsdamage_v").is_some_and(|(v1, _, _)| *v1 > 0)`.
  - Thêm `missle_z_speed: i32` vào `SkillDef`, nạp cột `Zspeed` từ `Missles.txt`.
- `bins/gameserver/src/listen/commands.rs`:
  - Đảm bảo `cast` và `attack` đều lấy mana cost qua `skill_cost_v` (dùng chung `SkillDef::mana_cost_at_level` hoặc `attribs.get("skill_cost_v")`), giữ fallback `d.mana_cost(lv)` khi Lua không khai báo.
- Bổ sung unit test cho `addphysicsmagic_v` (chiêu có và không có `physicsdamage_v`) và kiểm tra `missle_z_speed` nạp đúng từ `Missles.txt`.

## Hoàn thành khi

- [x] `addphysicsmagic_v` chỉ được cộng khi `physicsdamage_v > 0` (`0x080925f0`).
- [x] `mana_cost_at_level` / `skill_cost_v` được dùng thống nhất, không lặp logic.
- [x] `missle_z_speed` nạp đúng từ `Missles.txt`.
- [x] `cargo test -p gameserver` pass toàn bộ.

## Ngoài phạm vi

- Không đổi hành vi `MOVE_PARABOLA` đã ổn định của Đường Môn.
- Không mở `exact` / `mnew` / `mend` cho phái khác (làm ở `ue7r` và `nuuh`).
