---
status: open
type: task
priority: 3
parent: ayuj
deps: [2ho7, cfl6, znjw, 55st]
owner:
github: 121
---

# [F12] Nga My: chỉ dẫn chi tiết cho nhiệm vụ cấp 10-50

## Bối cảnh

`bins/gameserver/src/quest_guide.rs` mới có gợi ý chung cho Nga My. Các bước của từng nhiệm vụ nằm trong bốn task ở `deps`. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Thêm từng bước theo mẫu nhánh `("wudu", 10)` ở dòng 706: nơi có tọa độ, mục tiêu, số lượng hoặc vật phẩm còn thiếu. Tọa độ lấy từ dữ liệu map (`format_script_targets`), không viết cứng.

Hai tên đang sai:

- Dòng 292: NPC cấp 10 ở Tiền Điện là **Diệu Ẩn**, không phải Diệu Như (Diệu Như là NPC cấp 20).
- Dòng 294: NPC cấp 30 là **Mục Vân Từ**, không phải Tô Tịnh.

PR #129 sửa cùng file cho Thúy Yên, nên có thể có xung đột nhỏ khi merge.

## Hoàn thành khi

- [ ] F12 chỉ đúng bước tiếp theo ở mọi bước của nhiệm vụ 10, 20, 30, 40, 50.
- [ ] Hai tên đã sửa.
- [ ] Mỗi bước có một test: nơi, tọa độ, nội dung. `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Ký danh, xuất sư, trùng phản và nhiệm vụ 90, thuộc `ffvr`.
