---
status: blocked
type: task
priority: 2
parent: 0uix
deps: []
owner:
github: 131
---

# [Kỹ năng] Thúy Yên: đối chiếu và sửa kỹ năng đến 9x

## Bối cảnh

Phần lớn đã sửa trong PR #132 và PR #133, chưa merge. **Bị chặn bởi hai PR này** (merge #132 trước). Khi cả hai merge, đổi `status` thành `open` rồi làm phần còn lại ở đây.

Giá trị lấy từ client SHXT 2006 (`cuiyan.lua`, `skills.txt`, `missles.txt`). Logic theo `re/dump/jx_linux_y`.

## Giá trị ở cấp 1 / 10 / 20

| Skill | Giá trị chính | Mana |
|---|---|---|
| 99 Phong Hoa Tuyết Nguyệt | Vật lý 5/42/85%, băng tối đa 5/73/150 | 10 |
| 102 Phong Quyển Tàn Tuyết | Vật lý tối đa 25/190/375 | 20 |
| 95 / 97 (bị động) | Vật lý 45/125/215%, chí mạng 6/13/35% / băng nội công 20/112/215 | - |
| 269 Băng Tâm Trái Ảnh | 130/400/700 sinh lực mỗi 10 khung, trạng thái 8 khung | 21/30/40 |
| 105 Vũ Đả Lê Hoa | Vật lý 10/71/140%, băng tối đa 10/123/250 | 20/24/30 |
| 113 Phù Vân Tán Tuyết | Băng tối đa 40/293/575 | 50 |
| 100 Hộ Thể Hàn Băng | Phản đòn gần và xa 5/12/20%, 120 giây | 40/49/60 |
| 109 Tuyết Ảnh | Tốc đánh và tốc xuất chiêu 12/37/65, chạy 17/35/55% | 40/87/140 |
| 108 Mục Dã Lưu Tinh | Vật lý 30/144/271%, băng tối đa 20/212/426 | 30/34/40 |
| 111 Bích Hải Triều Sinh | Vật lý 20/105/200, băng tối đa 43/597/1214 | 65 |
| 114 Băng Cốt Tuyết Tâm | Băng nội 60/139/227, băng ngoại và vật lý nội 30/106/190, giảm băng 8/30/55% | - |
| 336 Băng Tung Vô Ảnh | Vật lý 15/69/146%, băng tối đa 50/146/276, 1/2/5 đạn | 40/49/60 |
| 337 Băng Tâm Tiên Tử | Vật lý 5/66/358, băng 15/159/581 | 45/59/75 |

336 gọi 382 khi trúng, 337 gọi 338 khi bay. Cả hai chỉ từ **cấp 11**, và chiêu con có cấp bằng cấp chiêu cha.

## Quyết định

- Giữ giá trị của client SHXT. Không lấy giá trị bản 6.0 khi khác (ví dụ 111 có vật lý 500, 109 có thêm `allres_p`).
- Lỗi chung sửa cho mọi phái: `hn78`, `7hc7`, `85l6`.

## Việc cần làm

- `ReqLevel` của 336, 337, 338: 90 thành 80. `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Vật lý của chiêu nội công (111, 337) tính theo kháng vật lý, không theo kháng băng (`KNpc::CalcPhysicsAttribDamage` `0x080925f0`).
- Đòn giữa người chơi đi qua hệ thống đạn.
- Client vẽ đủ 16 viên của 105: lưới 4 x 4, cách nhau 32 px (`KSkill::CastZone` `0x08107340`).
- Thử trong game.

## Hoàn thành khi

- [ ] Bốn mục sửa ở trên đã xong, mỗi mục của server có test.
- [ ] `cargo test -p gameserver` và `cargo test -p client` đạt.
- [ ] Đã thử mọi chiêu trong bảng trong game.

## Ngoài phạm vi

Nhiệm vụ Thúy Yên, thuộc `b7tk`.
