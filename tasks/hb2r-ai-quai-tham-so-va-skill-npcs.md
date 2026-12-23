---
status: done
type: task
priority: 2
parent: yztn
deps: []
owner: huynq55-v3
---

# [AI quái] Đọc tham số AI và kỹ năng Skill1..4 từ npcs.txt

## Bối cảnh

Trong `bins/gameserver/src/combat.rs`, `NpcTemplate` hiện mới đọc `AIMode`, `WalkSpeed`, `AttackSpeed`, `VisionRadius`, `ActiveRadius` — chưa đọc `AIParam1..4`, danh sách kỹ năng `Skill1..4`, `Level1..4`, `CastSpeed` và `RunSpeed`.

## Việc cần làm

- Đối chiếu cấu trúc cột của `data/server/settings/npcs.txt` (`AIParam*`, `Skill1..4`, `Level1..4`, `CastSpeed`, `RunSpeed`, `AttackRadius`, `AIType`).
- Mở rộng `NpcTemplate` và `NpcInstance` trong `bins/gameserver/src/combat.rs` để lưu đủ tham số AI và mảng kỹ năng của quái.
- Thêm các hàm nền `CommonAction` (`0x080a6210`), `KeepActiveRange` (`0x080a64a0`), và `Flee` (`0x080a6330`) theo `re/dump/jx_linux_y`.
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] `NpcTemplate` nạp đủ `AIMode`, `AIParam*`, `Skill1..4`, `Level1..4`, `CastSpeed`, `RunSpeed`.
- [x] Có unit test kiểm tra nạp từ `npcs.txt` (vd. quái Trường Bạch Sơn có `Skill1 = 153`, `WalkSpeed = 6`, `AttackSpeed = 18`).
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa AI của bot.
