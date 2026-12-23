---
status: open
type: task
priority: 2
parent: yveq
deps: []
owner:
---

# [Kỹ năng] Thiên Nhẫn: bị động 131 Đao pháp và 132 Mâu pháp

## Bối cảnh

Hai kỹ năng bị động cơ bản của Thiên Nhẫn là `131` (Đao pháp, `EqtLimit=-2`) và `132` (Mâu pháp, `EqtLimit=3`). Cần đảm bảo server chỉ áp đúng loại vũ khí, lấy số từ script Lua chứ không viết cứng.

## Việc cần làm

- Đối chiếu `bins/gameserver/src/player.rs` (nơi gom `skill_style == 3`) cho `131` và `132`.
- Đảm bảo `132` (Mâu pháp) chỉ áp dụng khi nhân vật đang cầm mâu (`EqtLimit=3`), không cộng bừa khi cầm vũ khí khác hoặc tay không.
- Bỏ mọi cộng dồn viết cứng (nếu có) ngoài dữ liệu `tianren.lua`.
- Kiểm tra cộng dồn với các chiêu ngoại công `135`, `141`, `142`, `361`.

## Hoàn thành khi

- [ ] `131` và `132` chỉ lấy chỉ số từ script Lua, đúng điều kiện vũ khí.
- [ ] Có test cho `132` khi cầm mâu vs không cầm mâu.
- [ ] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa bị động của các môn phái khác.
