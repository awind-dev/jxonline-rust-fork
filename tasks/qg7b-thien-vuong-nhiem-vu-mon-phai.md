---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Thiên Vương: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Kim đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. Không cần Thẻ Admin, không sửa task bằng tay. F12 chỉ đúng bước tiếp theo ở mọi bước.

`bins/gameserver/src/quest_guide.rs` mới có tên NPC giao nhiệm vụ cho từng cấp 10 đến 60 của Thiên Vương. Chưa có chỉ dẫn cho từng bước, như `active_sect_objective` đã có cho Ngũ Độc.

Epic này chưa có task con. Người nhận đầu tiên lập kế hoạch: đọc script gốc, chia thành các task vừa một PR, và không sửa code game trong PR đó. Epic `ayuj` (Nga My) là mẫu.

## Chuỗi nhiệm vụ

Trạng thái chính ở task 3, dạng `cấp * 256 + bước`. Script môn phái ở `script/两湖区/天王帮/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Nhập môn | Hệ Kim, chưa có phái. Xong: task 3 = 10*256 | 29, 30, 34 |
| 10 | Cấp 10, task 3 = 10*256. Xong: 20*256 | 23, 24, 26 |
| 20 | Cấp 20, task 3 = 20*256. Xong: 30*256 | 33 |
| 30 | Cấp 30, task 3 = 30*256. Xong: 40*256 | 31, 35, 37 |
| 40 | Cấp 40, task 3 = 40*256. Xong: 50*256 | 40 |
| 50 | Cấp 50, task 3 = 50*256. Xong: 60*256 | 42 |
| Xuất sư | Cấp 50, task 3 = 60*256. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 32, 36, 41, 324 |
| Ký danh đệ tử | Byte 1 của task 38. Xong: 127, danh vọng | - |
| 90 | Task 121. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 322, 323, 325 cấp 1 |

- Cột skill lấy từ hàm `add_tw` trong `script/Global/skills_table.lua` và từ script trả thưởng 90. Khi lập kế hoạch, đối chiếu lại với script của từng NPC.
- Nhập môn: `script/Global/各派接引弟子/天王接引弟子.lua`. Chưởng môn: `twnpc10.lua`. Ký danh: `twnpc01.lua`.
- Nhiệm vụ 90 bắt đầu ở Trương Tiểu Tuyền ở Lâm An (`江南区/临安/临安/npc/路人_张小泉.lua`).
- Mọi giá trị của task 121 đều có script đặt nó trong dữ liệu hiện tại. Nhiệm vụ 90 đi qua Thúy Yên (`路人_何暮雪.lua`) và Côn Lôn (`路人_丘英.lua`).

## Script và map còn thiếu

So với server 6.0, không thiếu script nào đọc hoặc ghi task 3 và 121, trừ các script ở `桃花岛`, `南岳镇` và `global/pgaming` nêu ở "Ngoài phạm vi". Vật thể và quái không dùng hai task này vẫn phải kiểm tra khi lập kế hoạch.

Các map có script của task 3 đều có file `.wor` trong `data/server/maps/`. Khi lập kế hoạch, kiểm tra từng map nạp được ở server và client.

## Quy tắc chung

- Script gốc quyết định hành vi. Nếu script gốc khác bảng trên, theo script gốc.
- Mất vật phẩm nhiệm vụ thì lấy lại được ở những bước mà script gốc cho phép. Nếu script gốc làm người chơi kẹt hẳn, ghi vào file task và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 708, 1058, 1059 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Dữ liệu và script ưu tiên lấy từ client SHXT 2006. Khi phải lấy từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Một test chạy liền một nhân vật từ nhập môn đến thưởng 90, không sửa task bằng tay.
- [ ] Đã thử trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛`, `南岳镇` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Thiên Vương.
