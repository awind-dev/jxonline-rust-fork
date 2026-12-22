---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 41
---

# [Epic] Tống Kim: chiến trường với bot ở hai phe

## Bối cảnh

Một người chơi tham gia được trận Tống Kim với bot ở cả hai phe, đúng luật của bản gốc. PK, timer và mission mà epic này cần đã có trên `main`.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Hiện trạng, rà soát ngày 2026-12-18:

- Có 3 script mission trong `data/server/script/missions/宋金战场pk战/`, nhưng cả 3 mở đầu bằng `Include("Include("宋金战场头文件.lua");`, là cú pháp sai.
- Thiếu file `宋金战场头文件.lua` (hằng số và hàm chung như `TIMER_1`, `GameOver`).
- Map 44 và các map chiến trường khác có tên trong `maplist.ini` nhưng không có trong `worldset.ini`, và chưa có dữ liệu map 44.
- Lua `SetPunish` là hàm rỗng (`bins/gameserver/src/lua_vm.rs:3211`).

## Việc cần làm

- Tìm dữ liệu map và file đầu còn thiếu. Ưu tiên client SHXT 2006, rồi tới server 6.0. Báo người dùng nếu lấy từ server.
- Báo danh, chia phe, bắt đầu, kết thúc, rời trận.
- Tính thương vong, thông báo định kỳ, kết quả.
- Không phạt khi chết trong chiến trường: `SetPunish` và kiểu chết chiến trường.
- Bot lấp đủ quân số hai phe, tấn công phe địch và tướng địch, hồi sinh ở trại của phe. Bot đánh bot cũng làm ở đây.

Hỏi người dùng khi lập kế hoạch: số bot mỗi phe, cấp của bot, và dùng bộ luật nào nếu dữ liệu có nhiều bản Tống Kim.

Nguồn: `KMission` `0x0810f480`, `KNpc::DeathPunish` `0x08098140` trong `re/dump/jx_linux_y`.

## Hoàn thành khi

- [ ] Một người chơi đi hết một trận với bot ở hai phe: báo danh, vào trận, kết thúc, rời trận.
- [ ] Chết trong trận không bị phạt.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Tống Kim liên server và các tính năng đời sau SHXT.
