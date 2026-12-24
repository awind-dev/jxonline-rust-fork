---
status: done
type: task
priority: 3
parent: 0uix
deps: []
owner: hukadev
github: 69
---

# [UI] Giao diện riêng cho Kỳ Trân Các

## Bối cảnh

Các phần khác của việc này đã xong: viền và chữ Hoàng Kim, thanh máu kẻ địch, hào quang mặc định, cửa hàng. Kỳ Trân Các (`shop_id = 0`) vẫn dùng chung cửa sổ với cửa hàng, chỉ ẩn nút Bán và Sửa (`bins/client/src/jx_features.rs:1856`).

Phần server đã có: `bins/gameserver/src/item.rs:1331`.

## Việc cần làm

- Client SHXT 2006 không có cửa sổ này. Chủ dự án chọn bố cục VLOFFLINE: `UiSuperShop.ini` (579x524) và hộp mua `UiShopPing.ini` (366x508).
- Đối chiếu hình và vị trí của nút mở trên thanh dưới.

## Hoàn thành khi

- [x] Kỳ Trân Các mở cửa sổ riêng, mua được hàng, và cửa hàng thường không đổi.
- [x] `cargo test -p client` đạt, và đã thử trong game.

## Ngoài phạm vi

Đổi danh sách hàng hoặc giá.

## Kết quả

- Cửa sổ mới ở `bins/client/src/ktc_ui.rs`: 3 thẻ, mỗi trang 15 món, nút Trước và Kế, Giỏ hàng, Đóng. Kéo di chuyển được.
- Nút Mua mở hộp mua: gõ hoặc bấm nút để đổi số lượng, xem số tiền còn lại, Xoá bỏ, Xác nhận. Enter là xác nhận, Esc đóng hộp. Hộp chỉ giữ một món như bản gốc.
- Danh sách hàng và giá không đổi. Hàng được chia thẻ như VLOFFLINE: Bảo thạch (4 món), Thư tịch (28 món), còn lại ở Thường. Thẻ không có hàng thì không hiện.
- Đơn vị tiền ghi là "lượng", vì server trừ lượng. Trước đây client ghi "Xu".
- Giá gốc bằng giá thực, không có hình giảm giá và hàng mới, vì dữ liệu SHXT 2006 không có.
- Bỏ nút Nạp thẻ, vì chưa có chức năng nạp.
- Nút mở trên thanh dưới giữ nguyên. Client SHXT 2006 không có nút này, còn VLOFFLINE đặt nó trên thanh đã sửa riêng.
- Đã thử trong client: đổi thẻ, đổi trang, đổi số lượng, mua 3 viên bảo thạch, kéo hộp mua, Esc, mở cửa hàng thường và hộp mua của nó.
- `cargo test -p client` đạt, trừ `wudu_skill_tooltips_show_current_and_next_level_stats` đã lỗi từ trước.
