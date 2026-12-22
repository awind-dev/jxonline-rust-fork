---
status: open
type: epic
priority: 2
parent:
deps: []
owner:
github: 38
---

# [Lộ trình] Các tính năng của bản gốc còn thiếu

## Bối cảnh

Các tính năng có trong bản gốc mà bản Rust chưa có hoặc mới có một phần. Mỗi tính năng là một epic hoặc một task ghi epic này ở `parent`.

Người dùng: một người chơi trên server của mình, với bot thay cho người chơi khác.

Nguyên tắc:

- Luật chơi theo `re/dump/jx_linux_y`, trong phạm vi SHXT.
- Bot chỉ đóng vai người chơi và không thay đổi luật.
- Hình ảnh và bố cục lấy từ client SHXT 2006.

Lần rà soát ngày 2026-12-18 đối chiếu hàm Lua, giao thức, cửa sổ và các module chính của bản C++ cũ, chưa đối chiếu từng kỹ năng và từng công thức. Bản C++ đó không còn trong repo. Các task con vì vậy phải đối chiếu lại với `jx_linux_y` trước khi sửa.

## Hoàn thành khi

- [ ] Mọi epic và task con đã `done`.

## Ngoài phạm vi

- Bày bán, ghép, khảm và tách đồ, cửa hàng người chơi, casino, phòng chat: chưa xác nhận thuộc SHXT.
- Đồng hành: đời sau SHXT.
- Kỹ năng sống (luyện độc, đào mỏ, bắt thú): bản gốc còn dang dở.
