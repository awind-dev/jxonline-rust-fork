---
status: open
type: task
priority: 2
parent: 0uix
deps: []
owner: hukadev
---

# [Nhiệm vụ] Võ Đang: chuỗi nhiệm vụ môn phái đến cấp 90 và F12

## Bối cảnh

Một nhân vật hệ Thổ phải đi được từ nhập môn Võ Đang đến thưởng nhiệm vụ 90 chỉ bằng script. F12 phải chỉ đúng bước tiếp theo ở mọi bước.

Trước task này chuỗi bị đứt ở cấp 20. Script ở Tương Dương và Phục Ngưu Sơn là bản đời trước: dùng số bước 24, 32, 62 thay cho `20*256+40`, tên vật phẩm chữ Hán thay cho ID, và `Include` các file không tồn tại. Map 41, 42, 232 chưa có file. Map 81 thiếu Lý Thiên Mục, người giao nhiệm vụ 90.

Cần PR #129 (Thúy Yên) merge trước: task này dùng lại `HaveItem` trả về 0/1, F12 cho vật thể, `JX_SERVER_ROOT` của `pak-export` và các hàm trong `scripts/sync_thuy_yen.py`.

## Chuỗi nhiệm vụ

| Nhiệm vụ | Điều kiện | Đường đi | Thưởng |
|---|---|---|---|
| Nhập môn | Cấp 10, hệ Thổ, chưa có phái | Đệ tử tiếp dẫn | 153, 155 |
| Ký danh đệ tử | Cấp 10, không ở Võ Đang | Thanh Phong, đáy giếng (map 82) | Byte 1 của task 31 = 127, danh vọng |
| 10 | Task 5 = 10*256 | Diệp Tiếp Mỹ, 3 câu hỏi | 152, 151 |
| 20 | Cấp 20 | Hỏa Lang động (83), Chủ Tạp hóa Tương Dương (78) | 159 |
| 30 | Cấp 30 | 5 Họa Mi thảo ở Phục Ngưu Sơn Đông (90), 72 canh giờ (12 giờ thực), timer 2 | 164, 158 |
| 40 | Cấp 40 | 5 Bạch Ngọc Hổ và Nhuận Nương ở Kê Quán động (91) | 160 |
| 50 | Cấp 50 | Thổ phỉ ở Thiên Tâm động (42), Đặng gia tẩu | 157 |
| Xuất sư | Task 5 = 60*256, cấp 50 | 3 Bảo rương, mỗi rương một byte của task 17 | Task 5 = 70*256, phe 4 |
| Trùng phản sư môn | Đã xuất sư, cấp 60, 5 vạn lượng | Đạo Nhất Chân Nhân | Task 5 = 80*256, 165, 166, 267 |
| 90 (task 129) | Cấp 90, đã ký danh, danh vọng cấp 5, không ở trong phái | Lý Thiên Mục, Chu Vân Tuyền, cửa Thiên Tâm động, Lôi Quyết (232) | 365, 368 cấp 1 |

## Việc cần làm

- `scripts/sync_vo_dang.py`: thêm map 41, 42, 232, cập nhật NPC map 81 và 85, thay script Tương Dương và Phục Ngưu Sơn. Chạy lại được.
- Nhập môn chỉ cho 153 và 155. Thưởng 90 cho 365 và 368 cấp 1. Bỏ 716, 1078, 1079 và lựa chọn nhiệm vụ cấp 150.
- F12: `wudang_objective`, `wudang_graduation`, `push_wudang_side_quests` trong `bins/gameserver/src/quest_guide.rs`. Người giao nhiệm vụ 40 là Chu Vân Tuyền, không phải chưởng môn.
- Test chạy liền từ nhập môn đến thưởng 90.

## Hoàn thành khi

- [x] Test đi hết chuỗi bằng script thật, từ nhập môn đến thưởng 90.
- [x] Mọi mục tiêu của F12 có tọa độ, và mọi NPC, quái, vật thể của chuỗi có mặt trên map.
- [x] Chạy script đồng bộ lần hai không đổi gì.
- [ ] Đã đi hết chuỗi nhiệm vụ trong game.

## Ngoài phạm vi

- Kỹ năng Võ Đang: task riêng.
- `SetPropState`, thuộc epic `e1y6`. Vật thể đã nhặt không biến mất, nhưng nhiệm vụ vẫn làm được.
- Map 88 và 89 (雅室1, 雅室2): không có dữ liệu ở nguồn nào.
- Đổi phái sang Côn Lôn, đái nghệ đầu sư.
