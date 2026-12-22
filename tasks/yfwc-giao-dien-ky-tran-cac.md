---
status: open
type: task
priority: 3
parent: 0uix
deps: []
owner:
github: 69
---

# [UI] Giao diện riêng cho Kỳ Trân Các

## Bối cảnh

Các phần khác của việc này đã xong: viền và chữ Hoàng Kim, thanh máu kẻ địch, hào quang mặc định, cửa hàng. Kỳ Trân Các (`shop_id = 0`) vẫn dùng chung cửa sổ với cửa hàng, chỉ ẩn nút Bán và Sửa (`bins/client/src/jx_features.rs:1856`).

Phần server đã có: `bins/gameserver/src/item.rs:1331`.

## Việc cần làm

- Tìm bố cục và hình của Kỳ Trân Các trong client SHXT 2006, rồi làm cửa sổ riêng. Một bản client đời sau dùng `UiSuperShop.ini`, cỡ 579x524.
- Đối chiếu hình và vị trí của nút mở trên thanh dưới.
- Nếu client SHXT 2006 không có cửa sổ này, hỏi người dùng trước khi dùng hình của bản khác.

## Hoàn thành khi

- [ ] Kỳ Trân Các mở cửa sổ riêng, mua được hàng, và cửa hàng thường không đổi.
- [ ] `cargo test -p client` đạt, và đã thử trong game.

## Ngoài phạm vi

Đổi danh sách hàng hoặc giá.
