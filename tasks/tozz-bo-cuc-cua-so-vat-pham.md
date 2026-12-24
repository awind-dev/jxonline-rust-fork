---
status: done
type: task
priority: 3
parent: sh4n
deps: [fyee]
owner: hukadev
---

# [Client] Bố cục hành trang, rương, nhân vật và cửa hàng theo VLOFFLINE

## Bối cảnh

Hành trang, rương và cửa sổ nhân vật đã dựng từ ini của VLOFFLINE. Cửa hàng đang theo ini của SHXT 2006 (`bins/client/src/shop_layout.rs`). Chủ dự án đã chọn VLOFFLINE cho cả bốn cửa sổ.

## Việc cần làm

- So từng mục của `UiItem.ini`, `UiStoreBox.ini` và `UiStatus.ini` với `bag_layout.rs`, `store_box_layout.rs` và `status_ui.rs`. Sửa các chỗ lệch.
- Chuyển cửa hàng sang `UiShop.ini`.
- Bỏ qua các ô trang bị đời sau: mặt nạ, phi phong, ấn, trang sức.

## Hoàn thành khi

- [x] Mỗi cửa sổ có test so vị trí và kích thước với ini.
- [x] Mua, bán và sửa vẫn chạy như trước.

## Ngoài phạm vi

Kỳ Trân Các (`yfwc`). Các cửa sổ không có vật phẩm.

## Kết quả

- Hành trang, rương và nhân vật đã khớp ini. Test đọc trực tiếp các file ini.
- Cửa hàng theo `UiShop.ini`, ô đồ vẽ như hành trang và kéo được bằng chuột (`Moveable=1`).
- Hộp mua theo `UiTradeConfirmWnd.ini`.
