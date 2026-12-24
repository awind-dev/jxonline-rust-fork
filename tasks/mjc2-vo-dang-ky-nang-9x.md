---
status: open
type: task
priority: 2
parent: 0uix
deps: []
owner: hukadev
---

# [Kỹ năng] Võ Đang: đối chiếu và sửa kỹ năng đến 9x

## Bối cảnh

Giá trị lấy từ client SHXT 2006 (`wudang.lua`, `skills.txt`, `missles.txt`). Logic theo `re/dump/jx_linux_y`. Cần PR #132 rồi PR #133 merge trước, vì task này dùng hệ thống đạn của hai PR đó.

## Giá trị ở cấp 1 / 20

| Skill | Giá trị chính | Mana |
|---|---|---|
| 153 Nộ Lôi Chỉ | Lôi 1-1 / 5-75 | 15 / 20 |
| 155 Thương Hải Minh Nguyệt | Vật lý 5 / 75%, lôi 6-6 / 12-115 | 10 / 15 |
| 151 Võ Đang Kiếm pháp (bị động) | Vật lý 25 / 215%, chính xác 15 / 72%, chí mạng 6 / 25% | - |
| 152 Võ Đang Quyền Pháp (bị động) | Lôi nội công 20 / 915, khiên mana -5 / -25% | - |
| 159 Thất Tinh Trận (vòng sáng) | Chính xác 24 / 450%, né tránh 97 / 800 | - |
| 164 Bác Cấp Nhi Phục | Lôi 5-5 / 8-175, choáng 20 / 55% trong 1 / 20 khung | 60 / 70 |
| 158 Kiếm Phi Kinh Thiên | Vật lý 20 / 115%, lôi 10-10 / 24-225 | 10 / 25 |
| 160 Thế Vân Tung (bị động) | Tốc độ chạy 18 / 60% | - |
| 157 Tọa Vọng Vô Ngã | Khiên mana 25 / 99% trong 120 / 180 giây | 60 / 160 |
| 165 Vô Ngã Vô Kiếm | Lôi 1-5 / 5-752, choáng 5 / 20%, 1 / 8 đạn | 70 / 130 |
| 166 Thái Cực Thần Công (bị động, tối đa cấp 30) | Cấp 30: tốc đánh và xuất chiêu 65, mana tối đa 245%, hồi mana 12, lôi tối thiểu +100% | - |
| 267 Tam Hoàn Thao Nguyệt | Vật lý 20 / 231%, lôi 6-6 / 20-386, chính xác 65 / 345%, hút mana 1 / 5% | 15 / 40 |
| 365 Thiên Địa Vô Cực | Lôi 5-5 / 8-350, choáng 10 / 20%, vùng tồn tại 8 / 20 khung | 60 / 150 |
| 368 Nhân Kiếm Hợp Nhất | Vật lý 8 / 194%, lôi 12-12 / 35-268, chính xác 65 / 345% | 35 / 60 |

368 gọi 371 khi ra chiêu, chỉ từ **cấp 11**, và gọi 162 khi trúng, chỉ từ **cấp 16**. Chiêu con có cấp bằng cấp chiêu cha.

## Quyết định

- Giữ giá trị của client SHXT, không lấy giá trị bản 6.0 khi khác.
- Lỗi ở hàm dùng chung sửa cho mọi phái, vì bản gốc dùng một hàm cho tất cả.

## Việc cần làm

- Skill bị động cộng vào nhân vật: tốc độ, chính xác, mana, tốc đánh, khiên mana. Trước đây chúng chỉ cộng vào sát thương.
- 157 tạo khiên mana. Trước đây nó chỉ hồi máu.
- Lôi sát chỉ làm choáng theo `stun_p`. Trước đây mọi đòn lôi đều làm choáng, ít nhất 22 khung.
- Lôi nội công cộng điểm Nội công. `lightingenhance_p` kéo sát thương tối thiểu lên tối đa.
- Đọc `missle_lifetime_v`, `skill_startevent` và `attackrating_p` theo cấp.
- Client vẽ 365, 368, 371, 162 theo đạn thật của server.
- Thử trong game.

## Hoàn thành khi

- [x] Mỗi mục sửa ở server có test, so với giá trị trong `wudang.lua`.
- [x] `cargo test -p gameserver` và `cargo test -p client` không có lỗi mới.
- [ ] Đã thử mọi chiêu trong bảng trong game.

## Ngoài phạm vi

- Skill sau SHXT (716, 1078, 1079).
- Phạm vi vùng và vòng sáng tính theo ô, thuộc `85l6`.
- Đòn giữa người chơi đi qua hệ thống đạn, thuộc `r48h`. Vì vậy 371 và 162 chưa đánh trúng người chơi.
- `poisonres_p` của bị động 66 (Ngũ Độc).
