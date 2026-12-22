---
status: open
type: task
priority: 3
parent: 0mwk
deps: []
owner:
github: 110
---

# [Dữ liệu] Nga My: đối chiếu giá trị kỹ năng với bảng 6.0

## Bối cảnh

Các giá trị ở epic `0mwk` lấy từ bảng và Lua đang dùng, chưa đối chiếu với 6.0. Ba file 6.0 nằm trên nhánh `chore/dump-emei-scripts-99`, thư mục `re/dump/server_6_0/`: `settings/skills.txt`, `settings/missles.txt`, `script/skill/emei.lua`.

Việc này không chặn các task sửa code.

Các điểm đã thấy khác với một bản server tham khảo (bản đã bị chỉnh sửa, chỉ dùng để phát hiện số đáng ngờ):

| Skill | Thuộc tính | Mình | Bản tham khảo |
|---|---|---|---|
| 88 | physicsenhance_p | 80 / 224 / 385 | 128 / 358 / 616 |
| 88 | colddamage_v | 10 / 138 / 282 | 16 / 220 / 451 |
| 91 | colddamage_v | 70-80 / 409-651 / 787-1287 | 49-56 / 286-455 / 550-900 |
| 328 | physicsenhance_p | 10 / 67 / 237 | 10 / 70 / 248 |
| 328 | colddamage_v | 10 / 57 / 111 | 10 / 59 / 116 |
| 380 | colddamage_v | 20-30 / 232-267 / 770-1000 | 23-34 / 266-307 / 885-1150 |
| 331 | colddamage_v | 10 / 204 / 420 | 10 / 282 / 585 |
| 86, 89 (và con 206, 207) | thời gian trạng thái | 18 frame | 54 frame |
| 328 | Param1 (khoảng cách kiếm) | 32 px | 22 px |
| 328, 329, 331, 332 | ReqLevel | 90 | 80 |
| 80, 82, 85, 88, 91, 328, 380, 385 | dòng cộng dồn cho 1061, 1062, 1091 | không có | có (skill đời sau, không lấy) |

## Việc cần làm

Chạy script Lua của hai bên ở cấp 1, 10, 20 (và 30 với 252), rồi so sánh từng giá trị ở epic. Ghi kết quả vào file này.

Dữ liệu client SHXT 2006 được ưu tiên hơn server 6.0. Giá trị khác nhau phải được người dùng chốt trước khi sửa.

## Hoàn thành khi

- [ ] Mỗi giá trị ở epic được ghi là đã xác nhận, hoặc khác với 6.0.
- [ ] Danh sách giá trị khác đã được người dùng chốt. Mỗi giá trị cần sửa có task riêng.

## Ngoài phạm vi

Sửa dữ liệu.
