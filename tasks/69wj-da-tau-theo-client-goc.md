---
status: open
type: task
priority: 3
parent: oaq6
deps: []
owner:
---

# [Client] Cửa sổ Dã Tẩu theo client gốc đời sau

## Bối cảnh

Cửa sổ Dã Tẩu (`bins/client/src/p0_ui.rs`) hiện đang vẽ tay với bề rộng `430 px`. Kiểm tra trong client SHXT 2006 không có `UiDaTau.ini`, nên dùng bố cục `UiDaTau.ini` (`400×400`) từ bản client đời sau theo chỉ dẫn của epic `oaq6`.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/UiDaTau.ini` (`400×400`) và các sprite tương ứng (có fallback an toàn nếu thiếu file `.ini`/`.spr` trong bộ dữ liệu).
- Giữ nguyên toàn bộ luồng nhận/hủy/trả nhiệm vụ Dã Tẩu và hiển thị tiến độ hiện có trong `p0_ui.rs`.

## Hoàn thành khi

- [ ] Cửa sổ Dã Tẩu dùng bố cục `UiDaTau.ini` (`400×400`) khi có tài nguyên, fallback gọn nếu thiếu.
- [ ] Các nút nhận/hủy/trả nhiệm vụ và hiển thị tiến độ hoạt động bình thường.
- [ ] `cargo check -p client` và `cargo test -p client` đạt.

## Ngoài phạm vi

- Không sửa logic chuỗi nhiệm vụ Dã Tẩu phía `gameserver`.
