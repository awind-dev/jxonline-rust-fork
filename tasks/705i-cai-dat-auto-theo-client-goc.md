---
status: open
type: task
priority: 3
parent: oaq6
deps: []
owner:
---

# [Client] Cửa sổ Cài đặt Auto theo client gốc đời sau

## Bối cảnh

Cửa sổ Cài đặt Auto (`bins/client/src/p0_ui.rs`) hiện đang vẽ tay với bề rộng `370 px`. Kiểm tra trong client SHXT 2006 không có `UiAutoPlay.ini`, nên dùng bố cục `UiAutoPlay.ini` (`320×444`) từ bản client đời sau theo chỉ dẫn của epic `oaq6`.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/UiAutoPlay.ini` (`320×444`) và các sprite tương ứng (có fallback an toàn nếu thiếu file `.ini`/`.spr` trong bộ dữ liệu).
- Giữ nguyên các tùy chọn Auto đánh quái, nhặt đồ, tự bơm máu/mana và tự buff hiện có trong `p0_ui.rs`.

## Hoàn thành khi

- [ ] Cửa sổ Cài đặt Auto dùng bố cục `UiAutoPlay.ini` (`320×444`) khi có tài nguyên, fallback gọn nếu thiếu.
- [ ] Toàn bộ nút bật/tắt và lưu cấu hình Auto hoạt động bình thường.
- [ ] `cargo check -p client` và `cargo test -p client` đạt.

## Ngoài phạm vi

- Không thêm tính năng Auto mới ngoài phạm vi hiện có.
