---
status: open
type: task
priority: 2
parent: yveq
deps: []
owner:
---

# [Kỹ năng] Thiên Nhẫn: skill vùng và tường lửa (138, 148, 362)

## Bối cảnh

Nhánh Ma Nhẫn có ba kỹ năng vùng/đạn đặc biệt:
- `138` Thôi Sơn Điền Hải (`Form=0`, `Child=55`, `Num=10`, `Rad=400`) — tường lửa 10 viên.
- `148` Ma Diệm Thất Sát (`Form=6`, `Child=58`, `Rad=570`, `StartEvent=1:192`).
- `362` Thiên Ngoại Lưu Tinh (`Form=6`, `Child=171`, `Rad=420`, `VanishedEvent=1:363`).

## Việc cần làm

- Đối chiếu `KSkills` / `KMissle` trong `re/dump/jx_linux_y` cho cách đặt và thời gian tồn tại của:
  - `138` (10 viên hàng ngang / tường lửa).
  - `148` (vùng lửa tại mục tiêu).
  - `362` (vùng rơi xuống tại mục tiêu trước khi nổ ra `363`).
- Đảm bảo phạm vi trúng đòn tính đúng theo ô (`KMissle` `DmgRange`) và không tự thay bằng splash giả.
- Cập nhật `RE.md` với hàm gốc vừa RE.

## Hoàn thành khi

- [ ] `138`, `148`, `362` tạo vùng trúng và số đạn đúng bản gốc trên server.
- [ ] Có unit test, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Kích hoạt chiêu con `192` và `363` thuộc task `570r`. Vẽ phía client thuộc task `l05g`.
