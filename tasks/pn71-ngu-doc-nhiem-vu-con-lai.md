---
status: open
type: task
priority: 2
parent: 0uix
deps: []
owner:
---

# [Nhiệm vụ] Ngũ Độc: ký danh, xuất sư, trùng phản, nhiệm vụ 90 và F12

## Bối cảnh

Ngũ Độc đã có chỉ dẫn F12 từng bước cho nhiệm vụ 10 đến 50 trong `active_sect_objective` (`bins/gameserver/src/quest_guide.rs`), và test Lua cho nhiệm vụ 10 và 20 (`bins/gameserver/src/lua_vm/tests.rs`). Phần còn lại của chuỗi chưa có chỉ dẫn từng bước và chưa có test.

Mục tiêu: một nhân vật hệ Mộc đi được từ nhập môn đến thưởng nhiệm vụ 90 chỉ bằng script. F12 chỉ đúng bước tiếp theo ở mọi bước.

## Việc cần làm

Trạng thái chính ở task 10, dạng `cấp * 256 + bước`. Script môn phái ở `script/江南区/五毒教/`.

| Nhiệm vụ | Trạng thái | Skill |
|---|---|---|
| Ký danh đệ tử | Byte 2 của task 37: 10 khi nhận, 127 khi xong, danh vọng | - |
| Xuất sư | Cấp 50, task 10 = 60*256. Nhận: 60*256+10. Trả: 60*256+20 và có item 222. Xong: 70*256, phe 4 | - |
| Trùng phản sư môn | Đã xuất sư, phe 4, cấp 60, 5 vạn lượng. Xong: 80*256 | 71, 74, 75 |
| 90 | Cấp 90, đã ký danh, danh vọng cấp 5, không ở Ngũ Độc. Task 124. Xong: 255 khi được skill, 245 khi chỉ được danh vọng | 353, 355 cấp 1; 390 cấp 0 |

1. **Ký danh:** `五毒教/npc/路人_五毒弟子1.lua` và `入门迷宫/npc/路人_五毒弟子2.lua`.
2. **Xuất sư và trùng phản:** Giáo Chủ Hắc Diện Lang Quân, `总寨/npc/路人_教主黑面郎君.lua`. Nhiệm vụ dừng ở 60*256+10 vì thiếu hai script quái và map 196 (`雁荡山/羊角洞迷宫`):
   - `江南区/雁荡山/羊角洞迷宫/npc/战斗_wul60_雁荡派1代弟子.lua`
   - `江南区/雁荡山/羊角洞迷宫/npc/战斗_wul60_雁荡派掌门.lua`
3. **Nhiệm vụ 90:** mọi giá trị của task 124 đều có script đặt nó trong dữ liệu hiện tại.
   - Thích Doãn Chân ở Long Tuyền Thôn, `江南区/龙泉村/npc/路人_戚允真.lua` (10).
   - Vân Bất Tà, `金蛇寨/npc/路人_云不邪.lua`, item 385 (20).
   - Y Dược Phòng Đường Môn, `西南北区/唐门/医药房/npc/tmnpc10/tmnpc10.lua` (25, 30), item 386.
   - Vân Bất Tà (35), rồi đánh Vân Bất Tà ở map 234, `战斗金蛇寨/npc/战斗_云不邪.lua` (40), item 387.
   - Trả item 387 cho Thích Doãn Chân.
4. **F12:** thêm chỉ dẫn từng bước cho bốn phần trên, theo cách của nhiệm vụ 10 đến 50.
5. **Kiểm tra lại nhiệm vụ 30, 40, 50** bằng test chạy script thật, vì hiện chưa có test Lua.

Hai script còn thiếu có trong server 6.0 (`server1/script/`). Nếu không có bản server 6.0, hỏi chủ repo để lấy file. Khi lấy: đổi sang UTF-8, và dịch hoặc sửa lỗi font thành tiếng Việt. Map 196 không có file `.wor` trong `data/server/maps/`: tìm trong client SHXT 2006 trước.

Quy tắc chung:

- Script gốc quyết định hành vi. Nếu script gốc khác mô tả trên, theo script gốc.
- Nếu script gốc làm người chơi kẹt hẳn, ghi vào file này và hỏi người dùng trước khi sửa.
- Không hiện lựa chọn skill 120, 150 trong hộp thoại. Không cấp 711, 1066 hay skill 120, 150 nào khác.
- `data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.
- Khi phải lấy dữ liệu từ server 6.0, báo người dùng và ghi rõ tên file trong PR.

## Hoàn thành khi

- [ ] Đi hết bốn phần: byte 2 của task 37 = 127, trùng phản đặt task 10 = 80*256, và nhiệm vụ 90 đặt task 124 = 255.
- [ ] Người không đủ điều kiện nhận skill trong script gốc chỉ nhận danh vọng.
- [ ] Mất item 222, 385, 386 hoặc 387 thì lấy lại được ở các bước mà script gốc cho phép.
- [ ] F12 chỉ đúng bước tiếp theo ở mọi bước, có test.
- [ ] Test chạy từ nhập môn đến thưởng 90 bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.
- [ ] Đã thử trong game.

## Ngoài phạm vi

Skill 120, 150; chuyển sang phái khác và "đái nghệ đầu sư"; script ở `桃花岛` và `global/pgaming` của server 6.0; đối chiếu công thức kỹ năng Ngũ Độc.
