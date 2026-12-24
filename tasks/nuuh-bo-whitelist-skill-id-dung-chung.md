---
status: open
type: task
priority: 2
parent: v2d1
deps: [ue7r]
owner:
---

# [Skill/Missile] Bỏ whitelist skill ID, dùng chung pipeline cho 10 phái

## Bối cảnh

Thuộc epic `v2d1`. Sau khi Đường Môn (`7a4k`) và Thúy Yên (`ue7r`) đã chạy ổn định trên hệ `exact` + `mnew` / `mend`, cần mở rộng lần lượt cho 8 phái còn lại (Nga Mi, Ngũ Độc, Thiên Nhẫn, Cái Bang, Võ Đang, Côn Lôn, Thiếu Lâm, Thiên Vương) và gỡ bỏ các nhánh whitelist hardcoded theo ID skill.

## Việc cần làm

- Rà soát và kiểm thử từng phái trên hệ `exact` + `mnew` / `mend` (ưu tiên skill 9x và các skill có `StartEvent` / `FlyEvent` / `CollideEvent` / `VanishEvent`, `CastZone`, `CastSpread`, `DmgInterval`).
- Gỡ bỏ `is_tangmen_missile_skill` và các `matches!(skill_id, ...)` trong:
  - `bins/gameserver/src/player.rs`
  - `bins/gameserver/src/listen/combat_tick.rs`
  - `bins/gameserver/src/listen/commands.rs`
- Đảm bảo `spawn_skill_missiles` và `tick_missiles` áp dụng một bộ quy tắc `KMissle` duy nhất đọc trực tiếp từ `Skills.txt` / `Missles.txt` / Lua.

## Hoàn thành khi

- [ ] Không còn whitelist cứng `is_tangmen_missile_skill` cho logic `CastZone`, `CastSpread`, `DmgInterval`, `StartEvent`, `mnew` / `mend`.
- [ ] Có unit test đại diện cho các dạng đạn chính của 10 phái.
- [ ] `cargo test -p gameserver` và `cargo test -p client` pass toàn bộ.

## Ngoài phạm vi

- Không hợp nhất PvP đường đạn (làm ở `2ky6`).
- Không thay đổi cân bằng ngoài `jx_linux_y`.
