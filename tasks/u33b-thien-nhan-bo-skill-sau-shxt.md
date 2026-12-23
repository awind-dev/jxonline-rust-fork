---
status: open
type: task
priority: 2
parent: yveq
deps: []
owner:
---

# [Kỹ năng] Thiên Nhẫn: bỏ skill sau SHXT (715)

## Bối cảnh

Trong `bins/gameserver/src/player.rs`, danh sách kỹ năng môn phái Thiên Nhẫn (`"天忍教" | "tianren" | "thiennhan"`) vẫn còn chứa `715` (kỹ năng cấp 120, ngoài phạm vi SHXT).

## Việc cần làm

- Bỏ `715` khỏi danh sách kỹ năng Thiên Nhẫn tại `bins/gameserver/src/player.rs`.
- Kiểm tra không còn script/lệnh/test nào tự dạy hoặc mở khóa `715` cho người chơi Thiên Nhẫn (bao gồm Thẻ Admin nếu có).
- Thêm test xác nhận danh sách Thiên Nhẫn chỉ gồm kỹ năng đến 9x + Khinh Công `210`.

## Hoàn thành khi

- [ ] Không còn `715` trong danh sách kỹ năng Thiên Nhẫn.
- [ ] Có test xác nhận, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không xóa `715` khỏi bảng dữ liệu gốc `data/`.
