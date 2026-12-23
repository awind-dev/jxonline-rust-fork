---
status: open
type: task
priority: 2
parent: yveq
deps: [570r]
owner:
---

# [Client] Thiên Nhẫn: vẽ skill con 192, 363, tường lửa 138 và vòng lửa 141

## Bối cảnh

Sau khi server hỗ trợ đúng vùng lửa (`o3fl`) và skill con (`570r`), client cần hiển thị đúng vị trí, cấp và thời gian của hiệu ứng cho nhánh Thiên Nhẫn.

## Việc cần làm

- Kiểm tra và sửa hiển thị trên `bins/client/src/` cho:
  - Chiêu con `192` (từ `148` Ma Diệm Thất Sát).
  - Chiêu con `363` Nghiệp Hỏa Phàn Thành (từ `362` Thiên Ngoại Lưu Tinh).
  - Tường lửa `138` Thôi Sơn Điền Hải (10 viên hàng ngang `Form=0`).
  - Vòng lửa `141` Liệt Hỏa Tình Thiên (16 viên tỏa tròn `Form=3`).
- Đảm bảo không lệch tọa độ/offset và không rò rỉ entity/sprite khi hiệu ứng kết thúc.

## Hoàn thành khi

- [ ] Client vẽ đúng `192`, `363`, `138`, `141` theo sự kiện server gửi.
- [ ] `cargo test -p client` đạt.

## Ngoài phạm vi

Không nâng cấp sprite mới (`tools/art`).
