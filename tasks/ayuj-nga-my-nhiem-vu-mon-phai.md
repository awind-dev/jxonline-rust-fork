---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 111
---

# [Nhiệm vụ] Nga My: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật nữ hệ Thủy đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước. Phần kỹ năng ở epic `0mwk`.

## Chuỗi nhiệm vụ

| Nhiệm vụ | Điều kiện | Thưởng |
|---|---|---|
| Nhập môn | Cấp 10, hệ Thủy, chưa có phái | 85, 80 |
| Ký danh đệ tử | Cấp 10, không ở Nga My | Byte 1 của task 36 = 127, danh vọng |
| 10 - Gương đồng | Task 1 = 10*256 | 77, 79 |
| 20 - Phục hổ | Cấp 20 | 93 |
| 30 - Hỏa Hồ | Cấp 30 | 385, 82, 89 |
| 40 - Khúc phổ | Cấp 40 | 86 |
| 50 - Tín Tướng tự | Cấp 50 | 92 |
| Xuất sư | Task 1 = 60*256, cấp 50 | Task 1 = 70*256, phe 4, danh vọng |
| Trùng phản sư môn | Đã xuất sư, cấp 60, 5 vạn lượng | Task 1 = 80*256, 88, 91, 252, 282 |
| 90 - Vô Tự Thiên Thư | Cấp 90, đã ký danh, danh vọng cấp 5, không ở trong phái | 328, 380 cấp 1; 332 cấp 0; danh vọng |

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 712, 1061, 1062, 1114.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Script không có trong dữ liệu hiện tại

Sáu script dưới đây có trong bản 6.0, nên không cần dựng lại. Năm file nằm ở nhánh `chore/dump-emei-scripts-99`, thư mục `re/dump/server_6_0/`. Riêng `emenemy05.lua` không có trên nhánh đó, nên nội dung được ghi ở `55st`. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt.

| Script | Dùng cho |
|---|---|
| `成都/成都/地图Obj/emobj01.lua` | `2ho7` |
| `青城山/神仙洞迷宫/npc/emnpc12/emnpc12.lua` | `znjw` |
| `青城山/神仙洞迷宫/npc/emenemy04/emenemy04.lua` | `znjw` |
| `成都/信相寺后院地道/npc/emenemy05/emenemy05.lua` | `55st` |
| `长江源头/长江源头/npc/emenemy06/emenemy06.lua` | `cv8v` |
| `青城山/神仙洞迷宫/npc/战斗_夜叉.lua` | `a7sh` |

Mọi đường dẫn nằm trong `script/西南北区/`.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game.

## Ngoài phạm vi

Skill 120, 150; chuyển từ Nga My sang Thúy Yên; "đái nghệ đầu sư"; map 10 (Nhạn Thạch Động).
