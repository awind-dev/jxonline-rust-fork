---
status: done
type: task
priority: 2
parent: sh4n
deps: [fyee]
owner: huynq55-v3
---

# [Client] Bỏ vòng sáng Hoàng Kim, ngoại hình và tên đồ rơi theo VLOFFLINE

## Bối cảnh

- Người mặc đồ Hoàng Kim có vòng sáng dưới chân. Vòng này mượn sprite La Hán Trận (`GOLDEN_HALO_SPR`, `bins/client/src/main.rs`). Không tìm thấy tên sprite này trong `CoreClient.dll` của VLOFFLINE.
- VLOFFLINE có bảng riêng `settings/item/GoldEquipRes.txt` cho ngoại hình đồ Hoàng Kim. Client Rust chưa đọc bảng này.
- Màu tên đồ rơi (`drop_label_color`, `bins/client/src/main.rs`) là màu tự chọn.

## Việc cần làm

- Bỏ vòng sáng ở nhân vật mình và người chơi khác. Kỹ năng La Hán Trận và vòng sáng của boss, quái tinh anh giữ nguyên.
- Đọc `GoldEquipRes.txt` (cột: mã trang bị, mã bộ phận, vị trí bộ phận). Lệnh nạp bảng nằm ở `0x1005842e` của `CoreClient.dll`. Nếu giao thức chưa có mã đồ Hoàng Kim của người chơi khác thì bổ sung.
- Dòng không có mã bộ phận: đọc hàm gốc để biết cách xử lý trước khi làm.
- Tìm màu tên đồ rơi trong `CoreClient.dll` rồi mới sửa `drop_label_color`.

## Hoàn thành khi

- [x] Mặc đồ Hoàng Kim không còn vòng sáng, ở cả nhân vật mình và người khác.
- [x] Món có dòng trong `GoldEquipRes.txt` hiện đúng bộ phận của bảng, có test.
- [x] Màu tên đồ rơi có địa chỉ hàm gốc ghi trong `RE.md`.

## Ngoài phạm vi

Ô vật phẩm trong cửa sổ (`fyee`).
