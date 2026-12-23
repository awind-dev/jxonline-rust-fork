---
status: done
type: task
priority: 1
parent: c3t3
deps: []
owner: huynq55-v3
---

# [Kiến trúc] Thống nhất đường xử lý skill (sát thương, hiệu ứng, bùa) giữa PvE và PvP

## Bối cảnh

Trong `re/dump/jx_linux_y`, cả người chơi và quái đều là `KNpc`, nên sát thương, độc, hiệu ứng bất lợi (băng, choáng, đẩy lùi), bùa chú và va chạm đạn đều đi chung một đường (`KMissle::ProcessCollision` `0x0808c950` → `KNpc::ReceiveDamage` `0x080a1dd0` / `KNpc::CalcDamage` `0x0809e790`).

Hiện tại mã nguồn Rust đang tách đôi 2 nhánh PvE và PvP:

- **Sát thương & kháng:**
  - PvE: `compute_npc_hit_damage` (`bins/gameserver/src/listen/combat_tick.rs`) — clamp kháng `(-150, cap)` (`bins/gameserver/src/combat.rs`).
  - PvP: `pk::strike` (`bins/gameserver/src/pk.rs`) — clamp kháng `(-100, 90)` và tự viết lại `mitigate`, `armor`, `mana_shield`, `fatally_strike`, `knockback`, `steal`, `dmg_to_mana`, phản đòn.
- **Độc, băng, choáng, bùa chú:**
  - `Role` đã dùng `CombatStatus` (`bins/gameserver/src/combat.rs`).
  - `NpcInstance` lặp lại toàn bộ field (`slow_until`, `stun_until`, `poison_*`, `curses`) và tự cài `apply_curse` / `apply_skill_element_effect_inner` riêng (`bins/gameserver/src/listen/combat_tick.rs`), với fallback khác nhau (vd. quái `poison_ticks = 4`, `poison_interval = 18`; người `1`, `10`).
- **Bùa chú (curse) và AoE:**
  - PvP xử lý tại `bins/gameserver/src/listen/commands.rs` và `pk::splash` (`bins/gameserver/src/pk.rs`).
  - PvE xử lý riêng tại `bins/gameserver/src/listen/commands.rs` và `tick_missiles`.

Sự phân mảnh này khiến mỗi lần sửa công thức ở epic `c3t3` (`DoHurt`, `def_add`, `walk_speed_p`, giới hạn kháng, phản đòn, bùa cấp cao/thấp) phải sửa 2 nơi và rất dễ lệch giữa PvE và PvP.

## Việc cần làm

1. Nhúng `status: CombatStatus` vào `NpcInstance` (dùng chung với `Role`), bỏ các field và method bị lặp (`slow_until`, `stun_until`, `poison_*`, `curses`, `apply_curse`, `scale_*_time`).
2. Gom phần tính sát thương + kháng theo từng kênh + `seriesdamage_p` + chí mạng (chỉ vật lý) + hiệu ứng hệ (`slow`, `poison` mix, `stun`, `knockback`, `fatally_strike`, `armor`, `mana_shield`, `curse`) vào một pipeline chung tương ứng `KNpc::ReceiveDamage` (`0x080a1dd0`) / `KNpc::CalcDamage` (`0x0809e790`).
   - Giữ các hook đặc thù ở biên: `PKDamageRate`, hao mòn đồ (`abrade_equipped`), `pending_events` cho `Role`; `record_damage`, `death_calc_exp`, drop/EXP cho `NpcInstance`.
3. Thống nhất nhánh áp bùa chú và AoE / va chạm `KMissle` để người chơi và quái đi qua cùng một đường xử lý mục tiêu và lọc quan hệ phe (`camp_relation`).
4. Giữ nguyên hành vi gameplay hiện có (nếu thấy lệch do fallback khác nhau thì ghi chú rõ trong PR và `RE.md` để xử lý dứt điểm ở các task con khác của `c3t3`).

## Hoàn thành khi

- [x] `NpcInstance` và `Role` cùng dùng `status: CombatStatus` duy nhất, không còn field/method độc/bùa/làm chậm/choáng viết lặp giữa `combat.rs`, `combat_tick.rs` và `pk.rs`.
- [x] Pipeline tính sát thương và hiệu ứng skill dùng chung cho cả PvE và PvP.
- [x] Có unit test kiểm tra cùng một đòn đánh / độc / bùa áp vào `NpcInstance` và `Role` cho cùng kết quả lõi (khác duy nhất các hook biên như `PKDamageRate`).
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa công thức cân bằng gameplay mới trong task refactor này (các sửa đổi như `DoHurt` người chơi, `def_add`, `walk_speed_p`, phản đòn từng kênh, giới hạn kháng mới thuộc các task con khác của epic `c3t3`).
