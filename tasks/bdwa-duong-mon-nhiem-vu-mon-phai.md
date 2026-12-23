---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Đường Môn: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Mộc đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước.

`bins/gameserver/src/quest_guide.rs` mới có tên NPC giao nhiệm vụ cho từng cấp 10 đến 60 của Đường Môn. Chưa có chỉ dẫn cho từng bước, như `active_sect_objective` đã có cho Ngũ Độc.

Epic này chưa có task con. Người nhận đầu tiên lập kế hoạch: đọc script gốc, chia thành các task vừa một PR, và không sửa code game trong PR đó. Epic `ayuj` (Nga My) là mẫu.

## Chuỗi nhiệm vụ

Trạng thái chính ở task 2, dạng `cấp * 256 + bước`. Script môn phái ở `script/西南北区/唐门/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Nhập môn | Hệ Mộc, chưa có phái. Xong: task 2 = 10*256 | 45 |
| 10 | Cấp 10, task 2 = 10*256. Xong: 20*256 | 43, 347 |
| 20 | Cấp 20, task 2 = 20*256. Xong: 30*256 | 303 |
| 30 | Cấp 30, task 2 = 30*256. Xong: 40*256 | 47, 50, 54, 343 |
| 40 | Cấp 40, task 2 = 40*256. Xong: 50*256 | 345 |
| 50 | Cấp 50, task 2 = 50*256. Xong: 60*256 | 349 |
| Xuất sư | Cấp 50, task 2 = 60*256. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 48, 58, 249, 341 |
| Ký danh đệ tử | Byte 1 của task 37. Xong: 127, danh vọng | - |
| 90 | Task 123. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 302, 339, 342 cấp 1; 351 cấp 0 |

- Cột skill lấy từ hàm `add_tm` trong `script/Global/skills_table.lua` và từ script trả thưởng 90. Khi lập kế hoạch, đối chiếu lại với script của từng NPC.
- Nhập môn: `script/Global/各派接引弟子/唐门接引弟子.lua`. Chưởng môn: `tmnpc07.lua`. Ký danh: `tmnpc01.lua` đến `tmnpc04.lua`.
- Nhiệm vụ 90 bắt đầu ở `tmnpc13` ở Giang Tân thôn (`西南北区/江津村/职能npc/tmnpc13/tmnpc13.lua`).
- Mọi giá trị của task 123 đều có script đặt nó trong dữ liệu hiện tại. Skill 90 do `天忍教/天忍教室内3/npc/trnpc08/trnpc08.lua` của Thiên Nhẫn cho, không phải do NPC Đường Môn.

## Script và map còn thiếu

Các script dưới đây có trong server 6.0 (`server1/script/`) nhưng không có trong `data/server/script/`. Nếu không có bản server 6.0, hỏi chủ repo để lấy file, như nhánh `chore/dump-emei-scripts-99` đã làm cho Nga My. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt.

| Script | Dùng cho |
|---|---|
| `西南北区/青城山/白云洞迷宫/npc/tmenemy06_1/tmenemy06_1.lua` | Task 2 |
| `西南北区/青城山/白云洞迷宫/npc/tmenemy06_2/tmenemy06_2.lua` | Task 2 |
| `西南北区/青城山/白云洞迷宫/obj/tmobj02.lua` | Task 2 |
| `西南北区/青城山/响水洞迷宫/npc/tmenemy08_1/tmenemy08_1.lua` | Task 2 |
| `西南北区/青城山/响水洞迷宫/npc/tmenemy08_2/tmenemy08_2.lua` | Task 2 |
| `西南北区/青城山/响水洞迷宫/npc/tmenemy08_3/tmenemy08_3.lua` | Task 2 |

Các map sau của chuỗi nhiệm vụ không có file `.wor` trong `data/server/maps/`: 22 (`青城山/白云洞迷宫`), 24 (`青城山/响水洞迷宫`). Tìm trong client SHXT 2006 trước.

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 710, 1069 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛`, `南岳镇` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Đường Môn.
