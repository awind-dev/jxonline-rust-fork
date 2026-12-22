---
status: open
type: epic
priority: 3
parent: 0uix
deps: []
owner:
github: 48
---

# [Epic] Tương tác với người chơi khác: xem trang bị, đi theo, trạng thái mở

## Bối cảnh

Menu người chơi (Ctrl + chuột phải) có đủ các mục của bản gốc.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Hiện trạng trên `main` tại `ab29b3694`: menu có "Mời vào nhóm" và "Cừu sát" (`bins/client/src/team_ui/mod.rs:83`). Chưa có xem trang bị, đi theo, xin vào nhóm, hoặc trạng thái mở nhóm và mở giao dịch trên đầu nhân vật.

## Việc cần làm

- Xem trang bị của người khác.
- Đi theo.
- Mở nhóm, xin vào nhóm, duyệt đơn, gồm cờ mở và đóng tuyển thành viên.
- Trạng thái mở giao dịch và lời rao.
- Mục chat và hảo hữu nối với epic `7qn2`.
- Xem được trang bị của bot và đi theo được bot.

Các mục menu của bản C++ cũ: xem trang bị, đi theo, vào nhóm, giao dịch, chat, kết bạn, danh sách đen. Đối chiếu lại với client SHXT 2006.

## Hoàn thành khi

- [ ] Mỗi mục trong menu chạy được với người chơi và bot.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Luật của hảo hữu và mật ngữ.
