---
status: open
type: task
priority: 3
parent: sh4n
deps: [fyee]
owner:
---

# [Client] Cửa sổ giao dịch theo VLOFFLINE

## Bối cảnh

Giao dịch hiện chỉ có lệnh chat `/dua`, `/tien`, `/khoa`, `/huy` (`bins/client/src/chat_ui.rs`). Server đã có quy trình hai bước. Việc này chuyển từ epic `oaq6` sang.

## Việc cần làm

- Dựng cửa sổ theo `UiTrade.ini` (428x376) và hộp xác nhận theo `UiTradeConfirmWnd.ini`.
- Có ô đồ và tiền của hai bên, nút khóa, xác nhận và hủy.
- Kéo thả đồ từ hành trang vào ô giao dịch.
- Ô vật phẩm dùng chung cách vẽ của `fyee`.
- Đóng cửa sổ là hủy giao dịch.

## Hoàn thành khi

- [ ] Hai người chơi giao dịch đồ và tiền chỉ bằng cửa sổ.
- [ ] Đổi đồ hoặc tiền sau khi khóa thì xử lý đúng luật server hiện có.
- [ ] Vị trí các ô và nút khớp ini, có test.

## Ngoài phạm vi

Luật giao dịch trên server.
