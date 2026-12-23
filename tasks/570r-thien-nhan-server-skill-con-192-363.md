---
status: open
type: task
priority: 2
parent: yveq
deps: [o3fl]
owner:
---

# [Kỹ năng] Thiên Nhẫn: server tung skill con 192 và 363

## Bối cảnh

Theo `skills.txt`:
- `148` Ma Diệm Thất Sát có `StartEvent=1:192` (tung chiêu con `192` ngay khi ra chiêu).
- `362` Thiên Ngoại Lưu Tinh có `VanishedEvent=1:363` (tung chiêu con `363` Nghiệp Hỏa Phàn Thành khi hết thời gian/biến mất).

## Việc cần làm

- Đối chiếu `KSkills` / `KMissle` trong `re/dump/jx_linux_y` cho `StartEvent` của `148` → `192` và `VanishedEvent` của `362` → `363`.
- Đảm bảo server tự tung `192` (cùng người đánh và mục tiêu) khi thi triển `148`, và tung `363` tại vị trí đạn `171` kết thúc của `362`.
- Sát thương và cấp của skill con tính riêng đúng theo bản gốc.
- Cập nhật `RE.md` nếu có hàm gốc mới.

## Hoàn thành khi

- [ ] Thi triển `148` luôn kích hoạt `192` đúng vị trí và cấp.
- [ ] Đạn của `362` khi biến mất luôn kích hoạt `363` Nghiệp Hỏa Phàn Thành đúng vị trí và cấp.
- [ ] Có unit test, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Phần vẽ hiệu ứng phía client thuộc task `l05g`.
