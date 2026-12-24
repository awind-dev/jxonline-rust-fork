---
status: done
type: task
priority: 1
parent: 7a4k
deps: []
owner: hukadev
---

# [KMissle] Sửa MoveKind 7 và 100, góc hình quạt của Đường Môn

## Bối cảnh

Enum `eMissleMoveKind` trong DWARF của `jx_linux_y`: `7` là Parabola, `100` là RollBack, `101` là Toss. `tick_missiles` và `RE.md` Phần 15 đang ghi `7` là RollBack, `6` là Parabola và `100` là nhánh mặc định. Vì vậy 45 quay về giữa đường, còn 341 và 342 không quay về. Thiết kế chung ở epic `7a4k`.

## Việc cần làm

- RollBack (`100`): khi tuổi đạn đạt `start + (life - start) / 2`, đảo vận tốc một lần (`KMissle::PrePareFly` `0x0808d470`, `KMissle::StepFly` `0x0808cbd0`). Đạn xuyên được trúng lại quái ở lượt về.
- Parabola (`7`, `KSkill::CastExtractiveLineMissle` `0x08106c30`): bay thẳng tới mục tiêu. `HeightSpeed = (khoảng cách / Speed - 1) * Zacc / 2`. Mỗi tick `Height += HeightSpeed`, `HeightSpeed -= Zacc`, `Z = Height >> 10`. Chỉ xét va chạm khi `1 <= Z <= 20`. Đạn biến mất khi `Z < 1`. Đọc `Zacc` và `MissleHeight` từ `Missles.txt`.
- Hình quạt (`KSkill::CastSpread` `0x08105f00`), chỉ cho 341 và 342: đạn thứ `i` lệch `(i - ChildSkillNum / 2) * Param1` bước, một vòng 64 bước.
- `RE.md` Phần 15: sửa bảng giá trị `MoveKind`.

Vị trí: `spawn_skill_missiles` và `tick_missiles` trong `bins/gameserver/src/listen/combat_tick.rs`, đọc bảng trong `bins/gameserver/src/player.rs`.

`MoveKind = 7` còn dùng ở 117, 196, 240, 308, 310, 311, 312, 699. `100` còn dùng ở 561, 659. Người dùng đã đồng ý các skill này đổi theo.

## Hoàn thành khi

- [x] Test: 342 có 5 đạn cách nhau 5,625 độ, đảo chiều sau 16 tick bay, và mỗi đạn mất ở lần chạm đầu.
- [x] Test: 341 trúng cùng một quái ở lượt đi và ở lượt về.
- [x] Test: 45 tới mục tiêu ở khoảng cách gần và xa, và không đảo chiều.
- [x] `RE.md` đã sửa, `cargo test -p gameserver` không có lỗi mới (3 test đã lỗi sẵn khi chưa sửa mã game, ghi trong PR).

## Ngoài phạm vi

Hình ở client (`e93c`).
