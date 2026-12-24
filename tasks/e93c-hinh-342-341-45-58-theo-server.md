---
status: done
type: task
priority: 2
parent: 7a4k
deps: [afwf]
owner: hukadev
---

# [Client] Hình của 342, 341, 45, 58 theo server

## Bối cảnh

Client uốn 5 phi tiêu của 342 và 341 cho tụ lại ở mục tiêu, và vẽ ít nhất 3 phi đao cho 58 dù dữ liệu chỉ có 1. Task `afwf` đã có `mnew` và `mend`. Thiết kế chung ở epic `7a4k`.

## Việc cần làm

- Đưa 342, 341, 45, 58 và 227 vào danh sách skill do server vẽ.
- `move_kind = 100`: đảo chiều ở giữa thời gian bay, giống server.
- `move_kind = 7`: vị trí trên đất thẳng, độ cao theo vòng cung chạm đất ở mục tiêu.
- `move_kind = 5` (58): đuổi theo vị trí của mục tiêu. Server gửi thêm mã mục tiêu ở cuối `mnew`, `0` khi không có.
- Bỏ nhánh `MoveKind == 100` hội tụ trong `spawn_skill_visuals` và chú thích sai về 342 và 341.

Vị trí: `bins/client/src/jx_features.rs`, `bins/gameserver/src/listen/combat_tick.rs`.

## Hoàn thành khi

- [x] Test client: vị trí của đạn quay về và đạn vòng cung ở đầu, giữa và cuối.
- [x] Trong game: 342 tỏa hình quạt, không tụ lại ở mục tiêu, mỗi phi tiêu dừng và hiện hiệu ứng ở quái đầu tiên, phi tiêu không trúng thì bay về.
- [x] Trong game: 341 xuyên và hiện hiệu ứng trên từng quái, cả lượt về.
- [x] Trong game: 45 bay vòng cung, 58 có 1 phi đao và tách thành 3 khi trúng.
- [x] `cargo test -p gameserver` và `cargo test -p client` không có lỗi mới (5 và 3 test đã lỗi sẵn, ghi trong PR).

## Ngoài phạm vi

Hình của 561 và 659 (sau SHXT).
