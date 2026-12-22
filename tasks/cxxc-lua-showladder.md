---
status: open
type: task
priority: 3
parent: 0uix
deps: []
owner:
github: 45
---

# [Lua] ShowLadder mở cửa sổ xếp hạng

## Bối cảnh

Danh vọng (`AddRepute`, `GetRepute`) và bảng xếp hạng đã có: lệnh `ladder` trên server (`bins/gameserver/src/listen.rs:5544`) và cửa sổ `bins/client/src/rank_ui.rs`. Còn thiếu hàm Lua `ShowLadder`. 13 file script gọi hàm này.

## Việc cần làm

- Đọc hàm gốc `LuaShowLadder` `0x081236e0` để biết tham số.
- Thêm `ShowLadder` vào bảng hàm trong `bins/gameserver/src/lua_vm.rs`. Hàm mở cửa sổ xếp hạng ở đúng các bảng mà script chọn, dùng lại dữ liệu của lệnh `ladder`.

## Hoàn thành khi

- [ ] Một script gốc gọi `ShowLadder` mở đúng bảng trong game.
- [ ] Có test cho tham số của hàm, `cargo test -p gameserver` đạt.
- [ ] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

Thêm loại bảng xếp hạng mới.
