---
status: done
type: task
priority: 2
parent: sh4n
deps: [fyee]
owner: hukadev
---

# [Server] Đồ tím và lệnh nhận đồ tím trong thẻ quản trị

## Bối cảnh

Server Rust chưa có đồ tím. Bản gốc tạo đồ tím bằng `KItemGenerator::Gen_EnchasableEquipment` (`0x08073120`, `re/dump/src/KItemGenerator.c`) và đặt `nItemQuality = 2`.

Trong server Rust, `quality = 2` đang là Hoàng Kim (`bins/gameserver/src/item.rs`). Đồ tím cần một giá trị riêng, và mọi chỗ so sánh `quality >= 2` phải được kiểm tra lại. Phía client, `fyee` chọn giá trị `3` cho đồ tím.

## Việc cần làm

- Mỗi món tím có 6 ô dòng ma pháp (`nGeneratorLevel[0..5]`): `-1` là ô trống, `0` là không có ô, số dương là số dòng (tính từ 1) trong `magicattriblevel.txt`.
- Sinh giá trị từng dòng theo khoảng min-max của bảng, bằng seed của món đồ, như `KItem::SetAttrib_MA`.
- Không tạo ngựa tím. `detail = 11` không nhận dòng, theo hàm gốc.
- Lưu và đọc lại được 6 ô khi đăng xuất, cất rương, giao dịch.
- Gửi số ô trống và các dòng xuống client. Bảng gợi ý hiện từng ô, kể cả ô trống.
- Thẻ quản trị (`bins/gameserver/src/admin_card.rs`) thêm hai mục, chọn món giống "Trang bị xanh ngẫu nhiên":
  - "Trang bị tím ngẫu nhiên": 6 dòng khác nhau, hợp với loại trang bị, cấp dòng ngẫu nhiên.
  - "Trang bị tím 6 ô trống".
- `magicattriblevel.txt` lấy từ server 6.0 nếu client SHXT 2006 không có. Ghi nguồn vào `DATA.md`.

## Hoàn thành khi

- [x] Hai mục mới cho ra đúng món, có test cho dòng không trùng và hợp loại trang bị.
- [x] Đồ tím giữ nguyên các dòng và ô trống sau khi đăng nhập lại.
- [x] Đồ tím hiện viền tím và tên tím.

## Ngoài phạm vi

Quái rơi đồ tím. Thao tác khảm (`1r6q`).
