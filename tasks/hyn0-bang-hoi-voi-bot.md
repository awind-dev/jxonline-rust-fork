---
status: open
type: epic
priority: 3
parent: 0uix
deps: []
owner:
github: 46
---

# [Epic] Bang hội với thành viên bot

## Bối cảnh

Người chơi lập bang, quản lý thành viên và chức vụ. Bot gia nhập để bang không trống.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Hiện trạng trên `main` tại `ab29b3694`: chưa có bang hội. `GetTong` và `GetTongName` trong Lua luôn trả bang rỗng (`bins/gameserver/src/lua_vm.rs:72`, `:153`). Thống lĩnh đã có từ tính năng tổ đội.

## Việc cần làm

- Lưu bang hội trên `goddess`.
- Lập bang, xin vào, duyệt, rời, đuổi, phong chức, chuyển bang chủ. Điều kiện lập bang ở `settings/tong/tongset.ini`: cấp 50 và thống lĩnh 20.
- Phe của bang và ảnh hưởng tới phe của thành viên.
- Lua `OpenTong` và `GetTong`.
- Cửa sổ bang hội theo client SHXT 2006.
- Bot nhận lời mời vào bang và giữ chức vụ được giao. Bot không tự lập bang.

Nguồn: `KPlayerTong` `0x080e6b40`, `LuaGetTong` `0x0812ae20` trong `re/dump/jx_linux_y`.

## Hoàn thành khi

- [ ] Lập bang, mời bot, phong chức, đuổi và rời bang chạy được trong game.
- [ ] Bang còn nguyên sau khi khởi động lại server.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Tính năng bang hội đời sau SHXT: tác phường, công thành, nhiệm vụ tuần.
