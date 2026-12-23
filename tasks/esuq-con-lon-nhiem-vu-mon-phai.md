---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Côn Lôn: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Thổ đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước.

`bins/gameserver/src/quest_guide.rs` mới có tên NPC giao nhiệm vụ cho từng cấp 10 đến 60 của Côn Lôn. Chưa có chỉ dẫn cho từng bước, như `active_sect_objective` đã có cho Ngũ Độc.

Epic này chưa có task con. Người nhận đầu tiên lập kế hoạch: đọc script gốc, chia thành các task vừa một PR, và không sửa code game trong PR đó. Epic `ayuj` (Nga My) là mẫu.

## Chuỗi nhiệm vụ

Trạng thái chính ở task 9, dạng `cấp * 256 + bước`. Script môn phái ở `script/西北北区/昆仑派/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Nhập môn | Hệ Thổ, chưa có phái. Xong: task 9 = 10*256 | 169, 179 |
| 10 | Cấp 10, task 9 = 10*256. Xong: 20*256 | 167, 168, 171, 392 |
| 20 | Cấp 20, task 9 = 20*256. Xong: 30*256 | 174 |
| 30 | Cấp 30, task 9 = 30*256. Xong: 40*256 | 172, 173, 178, 393 |
| 40 | Cấp 40, task 9 = 40*256. Xong: 50*256 | 175, 181 |
| 50 | Cấp 50, task 9 = 50*256. Xong: 60*256 | 90, 176 |
| Xuất sư | Cấp 50, task 9 = 60*256. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 182, 275 |
| Ký danh đệ tử | Byte 2 của task 31. Xong: 127, danh vọng | - |
| 90 | Task 130. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 372, 375 cấp 1; 394 cấp 0 |

- Cột skill lấy từ hàm `add_kl` trong `script/Global/skills_table.lua` và từ script trả thưởng 90. Khi lập kế hoạch, đối chiếu lại với script của từng NPC.
- Nhập môn: `script/Global/各派接引弟子/昆仑接引弟子.lua`. Chưởng môn: `路人_璇玑子.lua`. Ký danh: `路人_童夕颜.lua` và `路人_璇玑子.lua`.
- Nhiệm vụ 90 bắt đầu ở Thán Tức Lão Nhân ở Côn Lôn (`西北北区/昆仑派/昆仑派/npc/路人_叹息老人.lua`).
- Mọi giá trị của task 130 đều có script đặt nó trong dữ liệu hiện tại. `add_kl(70)` còn cho skill 630, mà chú thích của script ghi là skill mới của bản mở rộng thứ ba. Chưa xác nhận 630 thuộc SHXT: hỏi chủ repo trước khi cho skill này.

## Script và map còn thiếu

Các script dưới đây có trong server 6.0 (`server1/script/`) nhưng không có trong `data/server/script/`. Nếu không có bản server 6.0, hỏi chủ repo để lấy file, như nhánh `chore/dump-emei-scripts-99` đã làm cho Nga My. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt.

| Script | Dùng cho |
|---|---|
| `西北北区/药王谷/药王谷/npc/战斗_kll10_动物.lua` | Nhiệm vụ 10 |
| `西北北区/药王谷/药王洞一层/npc/战斗_kll20_土匪.lua` | Nhiệm vụ 20 |
| `西北北区/药王谷/雪豹洞一层/npc/战斗_kll30_雪豹.lua` | Nhiệm vụ 30 |
| `西北北区/黄河源头/黄河源头/npc/路人_kll60_老者.lua` | Xuất sư |
| `西北北区/黄河源头/留仙洞一层/` đến `留仙洞六层/` | Xuất sư: 5 script thủ lĩnh sơn tặc (`npc/战斗_kll60_*.lua`, tầng 1-5), các script `trap/` giữa các tầng, và `留仙洞六层/obj/捡拾_kll60_宝箱.lua` |

Các map sau của chuỗi nhiệm vụ không có file `.wor` trong `data/server/maps/`: 122 (`黄河源头/黄河源头`), 125 đến 130 (`黄河源头/留仙洞` tầng 1 đến 6), 140 (`药王谷/药王谷`), 141 (`药王谷/药王洞一层`), 145 (`药王谷/雪豹洞一层`). Tìm trong client SHXT 2006 trước.

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 717, 1080 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛`, `南岳镇` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Côn Lôn.
