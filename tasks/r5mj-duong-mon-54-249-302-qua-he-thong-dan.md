---
status: done
type: task
priority: 2
parent: 7a4k
deps: [afwf]
owner: hukadev
---

# [Kỹ năng] 54, 249, 302 và 301 qua hệ thống đạn

## Bối cảnh

54, 249 và 302 có `MoveKind = 0`, nên server gây sát thương ngay một lần thay vì tạo vùng tại mục tiêu. Vì vậy 302 trên server không có thời gian sống và không gọi 301. Thiết kế chung ở epic `7a4k`.

| Skill | Vùng | Thời gian | Sát thương |
|---|---|---|---|
| 54 | 3 ô | 39 tick | Một lần (`d = 40`) |
| 249 | 2 ô | 1 tick | Một lần |
| 302 | 1 ô | 18-36 tick theo `missle_lifetime_v` | `d = 17` |
| 301 | 8 phi đao tỏa tròn, tốc độ 31, 16 tick | - | Mỗi phi đao một lần |

## Việc cần làm

- Lệnh `attack` với 54, 249 và 302 gọi `spawn_skill_missiles`, như skill có đạn bay. Tâm là vị trí mục tiêu lúc ra chiêu.
- Từ cấp 11, 302 gọi 301 tại vị trí của nó, ở tick đầu và ở tick 30 nếu còn sống.
- Bỏ giới hạn số quái và mức giảm sát thương quái phụ cho ba skill này. Bản gốc không có hai giới hạn đó (`KMissle::ProcessCollision` `0x0808c950`).
- Đưa 54, 249, 302 và 301 vào danh sách skill do server vẽ. 249 không có hình bay, chỉ có hiệu ứng trúng.

Vị trí: `bins/gameserver/src/listen/commands.rs`, `bins/client/src/jx_features.rs`.
- Theo quyết định của chủ dự án, cả năm bẫy nằm cách 2 ô trước mặt người đánh, khác bản gốc (tại chân). Nếu chỗ đó bị chặn thì đặt tại chân.

## Hoàn thành khi

- [x] Test: mỗi skill đúng phạm vi và đúng số lần sát thương như bảng.
- [x] Test: tám quái trong vùng của 54 đều nhận đủ sát thương.
- [x] Trong game: 302 đứng xoay tại mục tiêu đúng thời gian, và 301 tỏa ra 8 hướng từ cấp 11.
- [x] `cargo test -p gameserver` và `cargo test -p client` không có lỗi mới (5 và 3 test đã lỗi sẵn, ghi trong PR).

## Ngoài phạm vi

Skill vùng của phái khác.
