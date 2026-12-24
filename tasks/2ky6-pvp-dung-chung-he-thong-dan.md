---
status: open
type: task
priority: 2
parent: v2d1
deps: [nuuh]
owner:
---

# [PvP/Skill] Hợp nhất PvP đi qua cùng hệ thống đạn combat_tick.rs

## Bối cảnh

Thuộc epic `v2d1`. Task `q32w` đã thống nhất phần trạng thái bất lợi và giảm sát thương giữa PvE và PvP. Tuy nhiên, phần **đạn và va chạm** khi người chơi đánh người chơi vẫn đi đường tính sát thương tức thì thay vì bay qua `combat_tick.rs` và đồng bộ `mnew` / `mend` như PvE.

## Việc cần làm

- Cho phép `ActiveMissile` trong `bins/gameserver/src/listen/combat_tick.rs` xét va chạm cả mục tiêu là người chơi theo đúng quan hệ PK (`pk::can_attack`).
- Tái dùng công thức tính sát thương / né / phản đòn / trạng thái đã thống nhất ở `q32w`.
- Đảm bảo khi đạn trúng người chơi cũng gửi `mend` (nếu `ColVanish = 1`), kích hoạt `CollideEvent` và không gây sát thương hai lần trong cùng một `DmgInterval`.
- Viết unit test PvP cho đạn thẳng, đạn xuyên và đạn vùng.

## Hoàn thành khi

- [ ] Đánh người chơi bằng skill đạn đi qua `combat_tick.rs` có delay và va chạm khớp hình vẽ client (`mnew` / `mend`).
- [ ] Tái dùng logic mitigation/status của `q32w`, không nhân đôi công thức.
- [ ] `cargo test -p gameserver` và `cargo test -p client` pass toàn bộ.

## Ngoài phạm vi

- Không thêm chế độ PK mới hay tính năng liên server.
