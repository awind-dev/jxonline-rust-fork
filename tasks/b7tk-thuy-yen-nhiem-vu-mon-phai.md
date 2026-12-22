---
status: blocked
type: task
priority: 2
parent: 0uix
deps: []
owner:
github: 128
---

# [Nhiệm vụ] Thúy Yên: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Phần code nằm trong PR #129, chưa merge. **Bị chặn bởi PR #129.** Khi PR đó merge, đổi `status` thành `open` rồi làm phần còn lại ở đây.

Mục tiêu: một nhân vật nữ hệ Thủy đi được từ nhập môn Thúy Yên đến thưởng nhiệm vụ 90 chỉ bằng script. F12 chỉ đúng bước tiếp theo ở mọi bước.

PR #129 có: script đồng bộ map 160, 161, 163-173, 230 và script khu vực; `HaveItem` trả về 0/1; nhập môn chỉ cho 99 và 102; bỏ 713, 1063, 1065; F12; test chạy liền từ nhập môn đến thưởng 90.

## Chuỗi nhiệm vụ

| Nhiệm vụ | Điều kiện | Thưởng |
|---|---|---|
| Nhập môn | Cấp 10, hệ Thủy, chưa có phái | 99, 102 |
| Ký danh đệ tử | Không ở Thúy Yên | Byte 2 của task 36 = 127, danh vọng |
| 10 | Task 6 = 10*256 | 95, 97 |
| 20 | Cấp 20 | 269 |
| 30 | Cấp 30 | 105, 113 |
| 40 | Cấp 40 | 100 |
| 50 | Cấp 50 | 109 |
| Xuất sư | Task 6 = 60*256, cấp 50 | Task 6 = 70*256, phe 4 |
| Trùng phản sư môn | Đã xuất sư, cấp 60, 5 vạn lượng | Task 6 = 80*256, 108, 111, 114 |
| 90 | Cấp 90, đã ký danh, danh vọng cấp 5, không ở trong phái | 336, 337 cấp 1 |

## Việc cần làm

- Kiểm tra lại các mục của PR #129 sau khi merge, với dữ liệu do script đồng bộ tạo ra.
- Thử chuỗi nhiệm vụ trong game và sửa lỗi tìm thấy.

## Hoàn thành khi

- [ ] Chạy script đồng bộ trên máy mới thì mọi map trên nạp được ở server và client.
- [ ] Đã đi hết chuỗi nhiệm vụ trong game, và F12 đúng ở mọi bước.

## Ngoài phạm vi

- Kỹ năng Thúy Yên, thuộc `r48h`.
- `SetPropState`, thuộc epic `e1y6`. Vật thể đã nhặt không biến mất, nhưng nhiệm vụ vẫn làm được.
- Map 159 (门楼): không có dữ liệu ở nguồn nào.
