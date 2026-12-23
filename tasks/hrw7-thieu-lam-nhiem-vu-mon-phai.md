---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Thiếu Lâm: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Kim đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước.

`bins/gameserver/src/quest_guide.rs` mới có tên NPC giao nhiệm vụ cho từng cấp 10 đến 60 của Thiếu Lâm. Chưa có chỉ dẫn cho từng bước, như `active_sect_objective` đã có cho Ngũ Độc.

Epic này chưa có task con. Người nhận đầu tiên lập kế hoạch: đọc script gốc, chia thành các task vừa một PR, và không sửa code game trong PR đó. Epic `ayuj` (Nga My) là mẫu.

## Chuỗi nhiệm vụ

Trạng thái chính ở task 7, dạng `cấp * 256 + bước`. Script môn phái ở `script/中原北区/少林派/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Nhập môn | Hệ Kim, chưa có phái. Xong: task 7 = 10*256 | 10, 14 |
| 10 | Cấp 10, task 7 = 10*256. Xong: 20*256 | 4, 6, 8 |
| 20 | Cấp 20, task 7 = 20*256. Xong: 30*256 | 15 |
| 30 | Cấp 30, task 7 = 30*256. Xong: 40*256 | 16 |
| 40 | Cấp 40, task 7 = 40*256. Xong: 50*256 | 20 |
| 50 | Cấp 50, task 7 = 50*256. Xong: 60*256 | 11, 19, 271 |
| Xuất sư | Cấp 50, task 7 = 60*256. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 21, 273 |
| Ký danh đệ tử | Byte 2 của task 38. Xong: 127, danh vọng | - |
| 90 | Task 122. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 318, 319, 321 cấp 1 |

- Cột skill lấy từ hàm `add_sl` trong `script/Global/skills_table.lua` và từ script trả thưởng 90. Khi lập kế hoạch, đối chiếu lại với script của từng NPC.
- Nhập môn: `script/Global/各派接引弟子/少林接引弟子.lua`. Chưởng môn: `路人_方丈玄因.lua`. Ký danh: `路人_知客僧.lua`.
- Nhiệm vụ 90 bắt đầu ở Quý Địch Phong hoặc Thường Bách Lý ở Hoa Sơn (`西北南区/华山/npc/路人_季笛风.lua`, `路人_常百里.lua`).

## Script và map còn thiếu

Các script dưới đây có trong server 6.0 (`server1/script/`) nhưng không có trong `data/server/script/`. Nếu không có bản server 6.0, hỏi chủ repo để lấy file, như nhánh `chore/dump-emei-scripts-99` đã làm cho Nga My. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt.

| Script | Dùng cho |
|---|---|
| `西北南区/剑阁西北/金光洞迷宫/npc/战斗_sll30_盗经人01.lua` | Nhiệm vụ 30 |
| `西北南区/华山/npc/路人_季笛风.lua` | Nhiệm vụ 90: task 122 = 10, 55, 65 |
| `西北南区/华山/npc/路人_常百里.lua` | Nhiệm vụ 90: task 122 = 10, 55, 65 |
| `西北南区/华山/npc/战斗_托尔汉.lua` | Nhiệm vụ 90: task 122 = 60 |

Các map sau của chuỗi nhiệm vụ không có file `.wor` trong `data/server/maps/`: 4 (`剑阁西北/金光洞迷宫`). Tìm trong client SHXT 2006 trước.

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 709, 1055, 1056 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛`, `南岳镇` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Thiếu Lâm.
