---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Cái Bang: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Hỏa đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước.

`bins/gameserver/src/quest_guide.rs` mới có tên NPC giao nhiệm vụ cho từng cấp 10 đến 60 của Cái Bang. Chưa có chỉ dẫn cho từng bước, như `active_sect_objective` đã có cho Ngũ Độc.

Epic này chưa có task con. Người nhận đầu tiên lập kế hoạch: đọc script gốc, chia thành các task vừa một PR, và không sửa code game trong PR đó. Epic `ayuj` (Nga My) là mẫu.

## Chuỗi nhiệm vụ

Trạng thái chính ở task 8, dạng `cấp * 256 + bước`. Script môn phái ở `script/中原南区/丐帮/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Nhập môn | Hệ Hỏa, chưa có phái. Xong: task 8 = 10*256 | 119, 122 |
| 10 | Cấp 10, task 8 = 10*256. Xong: 20*256 | 115, 116 |
| 20 | Cấp 20, task 8 = 20*256. Xong: 30*256 | 129 |
| 30 | Cấp 30, task 8 = 30*256. Xong: 40*256 | 124, 274 |
| 40 | Cấp 40, task 8 = 40*256. Xong: 50*256 | 277 |
| 50 | Cấp 50, task 8 = 50*256. Xong: 60*256 | 125, 128 |
| Xuất sư | Cấp 50, task 8 = 60*256. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 130, 360 |
| Ký danh đệ tử | Byte 2 của task 30. Xong: 127, danh vọng | - |
| 90 | Task 128. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 357, 359 cấp 1 |

- Cột skill lấy từ hàm `add_gb` trong `script/Global/skills_table.lua` và từ script trả thưởng 90. Khi lập kế hoạch, đối chiếu lại với script của từng NPC.
- Nhập môn: `script/Global/各派接引弟子/丐帮接引弟子.lua`. Chưởng môn: `路人_何人我.lua`. Ký danh: `路人_佘三丈.lua`.
- Nhiệm vụ 90 bắt đầu ở Giới Vô Tà ở Trường Giang Nguyên Đầu (`西南北区/长江源头/长江源头/npc/路人_界无邪.lua`).
- Map 9 thuộc task `4cl1`, nên task con về nhiệm vụ 90 phải có `4cl1` trong `deps`.

## Script và map còn thiếu

Các script dưới đây có trong server 6.0 (`server1/script/`) nhưng không có trong `data/server/script/`. Nếu không có bản server 6.0, hỏi chủ repo để lấy file, như nhánh `chore/dump-emei-scripts-99` đã làm cho Nga My. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt.

| Script | Dùng cho |
|---|---|
| `中原南区/扬州/npc/扬州_路人_丐帮赵舵主.lua` | Task 8 |
| `中原南区/扬州/npc/扬州_路人_张浚.lua` | Task 8 |
| `中原南区/扬州/npc/扬州_路人_醉半仙.lua` | Task 8 |
| `中原南区/蜀冈山/蜀冈山/npc/战斗_gbl30_金兵.lua` | Nhiệm vụ 30 |
| `江南区/罗霄山/龙宫洞迷宫/npc/战斗_gbl40_金国剌客.lua` | Nhiệm vụ 40 |
| `江南区/临安/御花园/npc/路人_曹公公.lua` | Task 8 |
| `江南区/临安/御花园山洞/npc/路人_曹公公.lua` | Task 8 |
| `江南区/临安/御花园山洞/npc/战斗_皇宫卫士.lua` | Task 8 |
| `西南北区/长江源头/长江源头/npc/路人_界无邪.lua` | Nhiệm vụ 90: task 128 = 10, 20, 50 |
| `西南北区/长江源头/长江源头/npc/战斗_神秘杀手01.lua` đến `战斗_神秘杀手10.lua` | Nhiệm vụ 90: task 128 = 40 |

Các map sau của chuỗi nhiệm vụ không có file `.wor` trong `data/server/maps/`: 9 (`长江源头/长江源头`), 177 (`临安/御花园`), 178 (`临安/御花园山洞`), 180 (`罗霄山/龙宫洞迷宫`). Tìm trong client SHXT 2006 trước.

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 714, 1073, 1074 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛`, `南岳镇` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Cái Bang.
