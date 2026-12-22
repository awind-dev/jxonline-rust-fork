---
status: open
type: task
priority: 3
parent: ayuj
deps: [sqec, cv8v, a7sh, pc78]
owner:
github: 122
---

# [F12] Nga My: chỉ dẫn cho ký danh, xuất sư, trùng phản và nhiệm vụ 90

## Bối cảnh

Phần cấp 10-50 của F12 làm ở `pc78`. Task này thêm bốn nhiệm vụ còn lại. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Thêm các bước của bốn nhiệm vụ vào `bins/gameserver/src/quest_guide.rs`, cùng cách làm với phần cấp 10-50. Các bước nằm trong `sqec`, `cv8v` và `a7sh`.

Hiện nhiệm vụ 90 khi đủ điều kiện. Nếu chỉ thiếu ký danh hoặc chưa hạ sơn, hiện bước còn thiếu đó.

## Hoàn thành khi

- [ ] F12 chỉ đúng bước tiếp theo ở mọi bước của bốn nhiệm vụ.
- [ ] Có test cho từng trường hợp thiếu điều kiện của nhiệm vụ 90.
- [ ] Mỗi bước có một test: nơi, tọa độ, nội dung. `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Phái khác.
