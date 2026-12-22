---
status: open
type: epic
priority: 4
parent: 0uix
deps: []
owner:
github: 50
---

# [Epic] Thời tiết, vật thể bản đồ, kỹ năng trộm, tùy chọn và tin hệ thống

## Bối cảnh

Các phần nhỏ còn lại của bản gốc.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Hiện trạng trên `main` tại `ab29b3694`:

- Server chỉ liệt kê `Weather.ini` khi khởi động (`bins/gameserver/src/boot.rs:50`), chưa xử lý thời tiết.
- `SetPropState` là hàm rỗng (`bins/gameserver/src/lua_vm.rs:3298`); khoảng 20 file script gọi hàm này. Vật thể nhiệm vụ đã nhặt vì vậy không biến mất.
- Chưa có kỹ năng trộm.
- Cửa sổ tùy chọn (`bins/client/src/options_ui.rs`) có nhạc, âm thanh, toàn màn hình và cỡ cửa sổ. Độ sáng và bộ phím tắt còn mờ.
- Nút Trợ giúp và Ủy thác trong menu Esc chưa làm gì (`bins/client/src/esc_menu.rs:214`).

## Việc cần làm

- Thời tiết theo map.
- Trạng thái vật thể: ẩn, hiện, hồi lại.
- Kỹ năng trộm: trộm tiền, xem máu, nội lực và tiền của người khác.
- Cửa sổ tùy chọn: âm lượng, thời tiết, phím tắt.
- Tin hệ thống, khung tin chạy, nhạc và âm thanh từ script, kết nối lại.

Nguồn: `KWeatherMgr` `0x08114e40`, `KThiefSkill` `0x08113ab0` trong `re/dump/jx_linux_y`.

## Hoàn thành khi

- [ ] Mỗi phần chạy đúng hàm gốc của nó.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Tính năng đời sau SHXT.
