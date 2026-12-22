---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 67
---

# [Epic] Biến task tạm, GetName, lịch sử môn phái, điểm hồi sinh và thông báo toàn server

## Bối cảnh

Trạng thái nhân vật, môn phái và thông báo toàn server chạy đúng như script gốc cần.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Các điểm lệch dưới đây được tìm bằng cách so với bản C++ cũ, không còn trong repo. Mã Rust đã được kiểm tra lại trên `main` tại `ab29b3694`. **Hành vi gốc phải đối chiếu lại với `re/dump/jx_linux_y` trước khi sửa.**

Mọi dòng dưới đây ở `bins/gameserver/src/lua_vm.rs`, trừ khi ghi khác:

- `GetName` luôn trả "Thiếu hiệp" (`:2656`). 111 file script gọi hàm này.
- `Msg2SubWorld`, `AddGlobalNews` và `AddGlobalCountNews` đều trỏ tới `cb_msg2player` (`:3222`), nên chỉ người chạy script nhận được.
- `SetFaction` (`:1672`) không đổi phe khi vào và rời phái.
- `GetLastFactionNumber` (`:2638`) trả môn phái hiện tại, và `SetLastFactionNumber` là hàm rỗng (`:3302`). Người đã rời phái nhận -1. 31 file script gọi hàm này. Hai hàm này có trong 6.0: `0x08121ff0` và `0x08121f70`.
- Biến task tạm được lưu xuống DB (`task_temps`, `crates/jx-role/src/schema.rs:211`). Bản cũ không lưu.
- Chỉ có một `rev_pos` (`crates/jx-role/src/schema.rs:174`) cho cả điểm đăng nhập và điểm hồi sinh khi chết. Thiếu `SetTempRevPos`; 4 file script gọi hàm này. Hàm này không có tên trong `re/dump/lua_functions.txt`.

## Việc cần làm

- `GetName` trả tên nhân vật.
- Gửi ba hàm thông báo cho mọi người chơi, và thông báo khi boss xuất hiện hoặc bị hạ nếu script không tự gửi.
- Đổi phe trong `SetFaction`. Lưu môn phái gần nhất cho hai hàm `LastFactionNumber`, an toàn với role cũ. `8qvh` chỉ xử lý riêng Nga My.
- Không lưu `task_temps` qua phiên.
- Tách điểm đăng nhập và điểm hồi sinh khi chết, nếu bản gốc cũng tách.

Hàm gốc: `KPlayer::AddFaction` `0x080c30b0`, `KPlayer::LeaveCurFaction` `0x080c3050`, `LuaAddGlobalNews` `0x081325c0`, `LuaMsgToSubWorld` `0x0811bd10`.

## Hoàn thành khi

- [ ] Mỗi hàm Lua ở trên có tác dụng của bản gốc, có test.
- [ ] Role cũ vẫn nạp được.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

- Khung hiển thị tin chạy, thuộc epic `e1y6`.
- Cờ tuyển thành viên tổ đội, thuộc epic `kx6x`.
