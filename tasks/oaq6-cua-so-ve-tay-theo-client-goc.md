---
status: open
type: epic
priority: 3
parent: 0uix
deps: []
owner:
github: 78
---

# [Epic] Cửa sổ giao dịch và các cửa sổ vẽ tay theo client gốc

## Bối cảnh

Các cửa sổ đang vẽ tay trong client Rust dùng đúng hình ảnh và bố cục của client gốc.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Nguồn bố cục là client SHXT 2006. Các tên file và kích thước dưới đây được ghi từ một bản client đời sau, nên phải kiểm tra lại với SHXT 2006. Nếu SHXT 2006 không có một cửa sổ, hỏi người dùng.

| Cửa sổ | Bản Rust (`bins/client/src/`) | Bản client đời sau |
|---|---|---|
| Giao dịch | chỉ có lệnh chat `/dua`, `/tien`, `/khoa`, `/huy` (`chat_ui.rs:456`) | `UiTrade.ini`, 428x376 |
| Bản đồ nhỏ | khung vẽ tay (`minimap.rs:391`) | `UiMiniMapSmall.ini`, 130x145 |
| Bản đồ lớn | khung vẽ tay ở giữa màn hình | `UiMiniMapBig.ini`, 372x315, góc trên bên phải |
| Bản đồ thế giới | ô chữ vẽ tay, 960x560 (`jx_features.rs:39`) | `UiWorldMap.ini`, 754x578, hình `剑侠大地图2.spr` |
| Nhiệm vụ | khung vẽ tay, rộng 540 (`quest_ui.rs:84`) | `UiTaskNote.ini`, 433x440, ba thẻ |
| Dã Tẩu | khung vẽ tay, rộng 430 (`p0_ui.rs:621`) | `UiDaTau.ini`, 400x400 |
| Cài đặt Auto | khung vẽ tay, rộng 370 (`p0_ui.rs:549`) | `UiAutoPlay.ini`, 320x444 |
| Tách vật phẩm | khung vẽ tay, rộng 310 (`p0_ui.rs:721`) | `UiBreakItem.ini`, 180x111 |

## Việc cần làm

Tạo một task con cho mỗi cửa sổ. Cửa sổ giao dịch làm trước, gồm nút khóa, xác nhận và hủy; server đã có quy trình hai bước. Bản đồ thế giới giữ chức năng nhấp vào địa danh để dịch chuyển, và có mũi tên vị trí.

## Hoàn thành khi

- [ ] Giao dịch dùng được bằng cửa sổ, không cần gõ lệnh.
- [ ] Mỗi cửa sổ trong bảng dùng bố cục gốc, hoặc có ghi lý do giữ nguyên.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Luật giao dịch trên server.
