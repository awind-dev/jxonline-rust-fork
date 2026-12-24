---
status: done
type: task
priority: 1
parent: 7a4k
deps: [u953]
owner: hukadev
---

# [Client, Server] Giao thức đạn mnew và mend, bắt đầu với 339 và 340

## Bối cảnh

Client tự đoán đường bay từ `pcast`, nên hình lệch với server: 339 xuyên trên server nhưng dừng ở mục tiêu trên màn hình. Task này làm đường đầy đủ từ server tới hình cho 339 và 340. Các task sau thêm skill khác. Thiết kế chung ở epic `7a4k`.

## Việc cần làm

```text
mnew <mid> <caster> <skill> <lv> <x> <y> <vx> <vy> <move_kind> <delay> <life>
mend <mid> <x> <y> <hit|expire|gone>
```

- Server gán `mid` duy nhất cho mỗi `ActiveMissile`. `delay` và `life` tính bằng tick 18 FPS, `life` là số tick còn lại.
- Gửi cho mọi người trong map, gồm cả người đánh, ngoài lúc giữ khóa `accounts`.
- Client giữ bảng `mid` và entity, tính vị trí từ `mnew`, và xóa khi có `mend`. Nếu quá `life` 1 giây mà không có `mend`, client tự xóa.
- `hit` hiện hiệu ứng va chạm, `expire` hiện hiệu ứng biến mất nếu có, `gone` không hiện gì.
- Một danh sách skill do server vẽ, chung ý nghĩa ở hai bên. Skill trong danh sách không sinh đạn hay skill con từ `pcast`. Động tác, âm thanh và hiệu ứng ra chiêu vẫn từ `pcast`. Task này đưa 339 và 340 vào danh sách.
- Mỗi lần trúng chỉ hiện một hiệu ứng. Ở máy người đánh, `hit` và `mhit` cùng đến: với skill trong danh sách, chỉ `mhit` hoặc `mend hit` tạo hiệu ứng.
- Đổi map xóa mọi đạn trên client.
- `pcast` có thêm trường cuối `srv` khi server gửi đạn thật cho lần ra chiêu đó. Đòn PK và quái (13 loại dùng 339) không có đạn trên server, nên không có `srv` và giữ hình cũ.

Vị trí: `bins/gameserver/src/listen/combat_tick.rs`, `bins/client/src/main.rs` (đọc giao thức, chỗ xử lý `CombatEvent::Hit`), `bins/client/src/jx_features.rs`.

## Hoàn thành khi

- [x] Test server: mỗi `mnew` có đúng một `mend` với lý do đúng.
- [x] Test client: đọc hai dòng, và vị trí đạn thẳng theo thời gian.
- [x] Trong game: 339 bay qua mục tiêu, và từ cấp 11 hiện 340 tại mỗi quái trúng, ở máy người đánh. Chưa thử bằng máy thứ hai.
- [x] Mỗi lần trúng hiện một hiệu ứng.
- [x] `cargo test -p gameserver` và `cargo test -p client` không có lỗi mới (5 và 3 test đã lỗi sẵn, ghi trong PR).

## Ngoài phạm vi

Gửi lại bẫy cho người vào map sau (`90bg`). Skill của phái khác.
