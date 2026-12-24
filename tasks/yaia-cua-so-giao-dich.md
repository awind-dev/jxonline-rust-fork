---
status: done
type: task
priority: 3
parent: sh4n
deps: [fyee]
owner: hukadev
---

# [Client] Cửa sổ giao dịch theo VLOFFLINE

## Bối cảnh

Giao dịch hiện chỉ có lệnh chat `/dua`, `/tien`, `/khoa`, `/huy` (`bins/client/src/chat_ui.rs`). Server đã có quy trình hai bước. Việc này chuyển từ epic `oaq6` sang.

## Việc cần làm

- Dựng cửa sổ theo `UiTrade.ini` (428x376).
- Có ô đồ và tiền của hai bên, nút khóa, xác nhận và hủy.
- Kéo thả đồ từ hành trang vào ô giao dịch.
- Ô vật phẩm dùng chung cách vẽ của `fyee`.
- Đóng cửa sổ là hủy giao dịch.

## Hoàn thành khi

- [x] Hai người chơi giao dịch đồ và tiền chỉ bằng cửa sổ.
- [x] Đổi đồ hoặc tiền sau khi khóa thì xử lý đúng luật server hiện có.
- [x] Vị trí các ô và nút khớp ini, có test.

## Ngoài phạm vi

Luật khóa, xác nhận và chuyển đồ trên server.

## Kết quả

- Mở bằng mục "Giao dịch" trong menu người chơi. Bên kia nhận hộp mời.
- Khung đồ của mỗi bên là 8x4 ô như bản gốc. Server giữ ô mà người chơi đặt đồ vào.
- Đổi đồ hoặc tiền thì server bỏ khóa của cả hai bên.
- Esc hoặc nút Hủy bỏ hủy giao dịch, đồ trở về hành trang.
- `UiTradeConfirmWnd.ini` là hộp mua bán của cửa hàng, đã dùng ở `tozz`.
- Đã thử bằng hai client: mời, kéo đồ, nhập tiền, giữ nút thêm tiền, khóa, xác nhận, hủy.
- Lệnh chat cũ vẫn dùng được.
