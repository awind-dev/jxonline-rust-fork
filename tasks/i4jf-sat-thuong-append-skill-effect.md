---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 75
---

# [Epic] Công thức sát thương kỹ năng theo AppendSkillEffect

## Bối cảnh

Sát thương của kỹ năng được ghép từ vũ khí, chỉ số và dữ liệu kỹ năng như bản gốc, không dùng số tự đặt.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Các điểm lệch dưới đây được tìm bằng cách so với bản C++ cũ, không còn trong repo. Mã Rust đã được kiểm tra lại trên `main` tại `ab29b3694`. **Hành vi gốc phải đối chiếu lại với `re/dump/jx_linux_y` trước khi sửa.**

Mọi dòng dưới đây ở `bins/gameserver/src/player.rs`, trừ khi ghi khác:

- `physicsdamage_v` và `physicsenhance_p` được cộng cả hai (`:700-712`). Bản cũ dùng chung một ô, nên chỉ một trong hai có tác dụng.
- Phần trăm sát thương của trang bị áp dụng cho mọi vũ khí. Bản cũ tính theo loại vũ khí đang cầm.
- `attackrating_p` của kỹ năng không được đọc, dù 66 kỹ năng có thuộc tính này.
- `coldenhance_p` và `lightingenhance_p` chỉ được đọc từ trang bị (`:2113`, `:2115`), chưa từ kỹ năng.
- Độc ngoại công cộng thêm sát thương tức thời `v1 * số nhịp / 4` (`:784`).
- Giá trị mặc định tự đặt khi dữ liệu không có: choáng 22 khung (`listen.rs:2089`), độc `15 + cấp * 3` (`listen.rs:2056`).
- Bảng hệ viết cứng theo mã kỹ năng (`element_effect`, `:884`) được dùng khi dữ liệu không có thuộc tính hệ.

Đã xong trên `main`: trúng hoặc trượt chỉ theo `IsUseAR`, và `addphysicsdamage_p` cộng sau phần cộng dồn.

## Việc cần làm

- Ghép sát thương vật lý theo `AppendSkillEffect`, với phần trăm theo loại vũ khí.
- `physicsdamage_v` và `physicsenhance_p` theo đúng quy tắc của 6.0.
- Đọc `attackrating_p` và `lightingenhance_p` của kỹ năng.
- Sửa sát thương tức thời của độc ngoại công.
- Bỏ các giá trị mặc định tự đặt và bảng `element_effect`.

Hàm gốc: `KNpc::AppendSkillEffect` `0x08092d30`, `KNpc::CalcPhysicsAttribDamage` `0x080925f0`, `KNpc::CalcColdAttribDamage` `0x08092810`, `KPlayer::SetNpcPhysicsDamage` `0x080c38a0`.

## Hoàn thành khi

- [ ] Mỗi điểm lệch được sửa kèm test, hoặc được ghi là đúng bản gốc trong `RE.md`.
- [ ] Kỹ năng không có `stun_p` không làm quái choáng.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

- `coldenhance_p` và thời gian làm chậm, thuộc `7hc7`.
- `addskilldamage*` và sát thương nội công của trang bị (mã 168-172): giữ nguyên.
