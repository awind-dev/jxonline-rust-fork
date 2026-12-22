---
status: open
type: task
priority: 3
parent: 0uix
deps: []
owner:
github: 68
---

# [UI] Xác nhận khi bán và sửa, và cửa sổ người chơi gần đó

## Bối cảnh

Trên `main` tại `ab29b3694`, cửa hàng đã có hộp chọn số lượng khi mua (`ShopConfirmState`, `bins/client/src/jx_features.rs:1279`). Còn thiếu:

- Hộp xác nhận khi nhấp trái để bán hoặc sửa.
- Cửa sổ danh sách người chơi gần đó. Bảng tổ đội đã có danh sách này, nhưng chỉ để mời vào nhóm (`bins/client/src/team_ui/mod.rs:123`).

## Việc cần làm

- Mở rộng hộp xác nhận hiện có cho bán và sửa. Nhấp trái thì hỏi, nhấp phải thì làm ngay. Kiểm tra hành vi này với client SHXT 2006 trước.
- Thêm cửa sổ người chơi gần đó, mở từ khung chat, dùng lại dữ liệu của lệnh `team_nearby`. Bản C++ cũ có cỡ 433x300.
- Bố cục và hình lấy từ client SHXT 2006. Nếu client đó không có một trong hai cửa sổ, hỏi người dùng trước khi làm.

## Hoàn thành khi

- [ ] Bán và sửa bằng nhấp trái có hộp xác nhận, gồm số lượng với đồ xếp chồng.
- [ ] Mở được cửa sổ người chơi gần đó từ khung chat.
- [ ] `cargo test -p client` đạt, và đã thử trong game.

## Ngoài phạm vi

Vứt tiền xuống đất: client gốc không có chức năng này.
