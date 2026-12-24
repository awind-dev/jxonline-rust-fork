---
status: open
type: task
priority: 3
parent: oaq6
deps: []
owner:
---

# [Client] Cửa sổ Tách vật phẩm theo client gốc đời sau

## Bối cảnh

Popup Tách vật phẩm (`bins/client/src/p0_ui.rs`) hiện đang vẽ tay với bề rộng `310 px`. Kiểm tra trong client SHXT 2006 không có `UiBreakItem.ini`, nên dùng bố cục `UiBreakItem.ini` (`180×111`) từ bản client đời sau theo chỉ dẫn của epic `oaq6`.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/UiBreakItem.ini` (`180×111`) và các sprite tương ứng (có fallback an toàn nếu thiếu file `.ini`/`.spr` trong bộ dữ liệu).
- Giữ nguyên nhập số lượng tách, phím `Enter`/`Esc` và gửi lệnh tách vật phẩm tới `gameserver`.

## Hoàn thành khi

- [ ] Cửa sổ Tách vật phẩm dùng bố cục `UiBreakItem.ini` (`180×111`) khi có tài nguyên, fallback gọn nếu thiếu.
- [ ] Nhập số lượng, xác nhận (`Enter`) và hủy (`Esc`) hoạt động đúng.
- [ ] `cargo check -p client` và `cargo test -p client` đạt.

## Ngoài phạm vi

- Không sửa logic tách vật phẩm phía `gameserver`.
