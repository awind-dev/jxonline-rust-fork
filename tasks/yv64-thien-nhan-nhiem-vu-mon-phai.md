---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Thiên Nhẫn: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Hỏa đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước.

`bins/gameserver/src/quest_guide.rs` mới có tên NPC giao nhiệm vụ cho từng cấp 10 đến 60 của Thiên Nhẫn. Chưa có chỉ dẫn cho từng bước, như `active_sect_objective` đã có cho Ngũ Độc.

Epic này chưa có task con. Người nhận đầu tiên lập kế hoạch: đọc script gốc, chia thành các task vừa một PR, và không sửa code game trong PR đó. Epic `ayuj` (Nga My) là mẫu.

## Chuỗi nhiệm vụ

Trạng thái chính ở task 4, dạng `cấp * 256 + bước`. Script môn phái ở `script/中原北区/天忍教/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Nhập môn | Hệ Hỏa, chưa có phái. Xong: task 4 = 10*256 | 135, 145 |
| 10 | Cấp 10, task 4 = 10*256. Xong: 20*256 | 131, 132, 136 |
| 20 | Cấp 20, task 4 = 20*256. Xong: 30*256 | 137 |
| 30 | Cấp 30, task 4 = 30*256. Xong: 40*256 | 138, 140, 141 |
| 40 | Cấp 40, task 4 = 40*256. Xong: 50*256 | 364 |
| 50 | Cấp 50, task 4 = 50*256. Xong: 60*256 | 143 |
| Xuất sư | Cấp 50, task 4 = 60*256. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 142, 148, 150 |
| Ký danh đệ tử | Byte 1 của task 30. Xong: 127, danh vọng | - |
| 90 | Task 127. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 361, 362 cấp 1; 391 cấp 0 |

- Cột skill lấy từ hàm `add_tr` trong `script/Global/skills_table.lua` và từ script trả thưởng 90. Khi lập kế hoạch, đối chiếu lại với script của từng NPC.
- Nhập môn: `script/Global/各派接引弟子/天忍接引弟子.lua`. Chưởng môn: `trnpc09.lua`. Ký danh: `trnpc01.lua`.
- Nhiệm vụ 90 bắt đầu ở Lưu viên ngoại ở Biện Kinh (`中原北区/汴京/汴京/npc/汴京_路人15刘员外对话.lua`).
- `trnpc01.lua` có cả lời thoại nhập môn. Phần kỹ năng ở epic `yveq`.

## Script và map còn thiếu

Các script dưới đây có trong server 6.0 (`server1/script/`) nhưng không có trong `data/server/script/`. Nếu không có bản server 6.0, hỏi chủ repo để lấy file, như nhánh `chore/dump-emei-scripts-99` đã làm cho Nga My. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt.

| Script | Dùng cho |
|---|---|
| `西北南区/剑阁西北/锁云洞迷宫/npc/trenemy04_1/trenemy04_1.lua` | Task 4 |
| `西北南区/剑阁西北/锁云洞迷宫/npc/trenemy04_2/trenemy04_2.lua` | Task 4 |
| `西北南区/秦陵/秦始皇陵地下一层/npc/trenemy03_1/trenemy03_1.lua` | Task 4 |
| `西北南区/秦陵/秦始皇陵地下一层/npc/trenemy03_2/trenemy03_2.lua` | Task 4 |
| `西北南区/秦陵/秦始皇陵地下一层/npc/trenemy03_3/trenemy03_3.lua` | Task 4 |
| `西北南区/秦陵/秦陵/npc/trnpc06/trnpc06.lua` | Task 4 |
| `中原北区/汴京/铁塔迷宫1/npc/trenemy05_1/trenemy05_1.lua` | Task 4 |
| `中原北区/汴京/铁塔迷宫2/npc/trenemy05_2/trenemy05_2.lua` | Task 4 |
| `中原北区/汴京/铁塔迷宫3/npc/trenemy05_3/trenemy05_3.lua` | Task 4 |
| `中原北区/汴京/铁塔迷宫1/obj/trobj01.lua` | Task 4 |
| `中原北区/汴京/铁塔迷宫2/obj/trobj02.lua` | Task 4 |
| `中原北区/汴京/铁塔迷宫3/obj/trobj03.lua` | Task 4 |
| `西北南区/剑阁西北/剑阁西北/npc/战斗_uworld127_大雕.lua` | Nhiệm vụ 90: task 127 = 30 |

Các map sau của chuỗi nhiệm vụ không có file `.wor` trong `data/server/maps/`: 3 (`剑阁西北/剑阁西北`), 6 (`剑阁西北/锁云洞迷宫`), 8 (`秦陵/秦始皇陵地下一层`), 38, 39, 40 (`汴京/铁塔迷宫` tầng 1 đến 3). Tìm trong client SHXT 2006 trước.

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 715, 1075 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛`, `南岳镇` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Thiên Nhẫn.
