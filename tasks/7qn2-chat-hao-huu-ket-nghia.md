---
status: open
type: epic
priority: 3
parent: 0uix
deps: []
owner:
github: 47
---

# [Epic] Mật ngữ, hảo hữu và kết nghĩa

## Bối cảnh

Mỗi kênh chat chỉ tới đúng người nhận, và người chơi có danh sách hảo hữu.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Hiện trạng trên `main` tại `ab29b3694`, lệnh `say` (`bins/gameserver/src/listen.rs:8169`):

- Kênh chung, tổ đội và môn phái đã gửi đúng người nhận.
- Kênh mật (`whisper`) và kênh bang (`tong`) trả "Kênh trò chuyện này chưa mở!".
- Chưa có danh sách hảo hữu.

## Việc cần làm

- Chat riêng theo tên, và đăng ký kênh.
- Hảo hữu: mời, đồng ý, xóa, nhóm, trạng thái online, kẻ thù.
- Lua `SwearBrother`, `MakeEnemy` (`0x081153e0`), `SetChatFlag`. Kiểm tra xem hàm nào có trong `re/dump/lua_functions.txt` trước khi làm.
- Kênh bang, sau epic `hyn0`.

Nguồn: `KPlayerChat` `0x081de710` trong `re/dump/jx_linux_y`.

Bot không có hành vi cho hảo hữu và chat riêng. Chat chung hiện có của bot giữ nguyên.

## Hoàn thành khi

- [ ] Tin ở kênh mật chỉ tới đúng người nhận.
- [ ] Danh sách hảo hữu còn nguyên sau khi đăng nhập lại.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Phòng chat.
