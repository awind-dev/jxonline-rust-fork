---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 61
---

# [Epic] DoHurt, kháng, phản đòn, bùa chú và độc

## Bối cảnh

Công thức nhận sát thương, trạng thái bất lợi, phản đòn và bùa chú giống bản gốc, ở cả PvE và PvP.

Epic này đã được tách thành các task con:

- `ly24` (`done`): hiển thị choáng và băng sát.
- `q32w`: thống nhất `CombatStatus` và pipeline xử lý skill PvE/PvP.
- `ecs8` (`deps: [q32w]`): `DoHurt` người chơi, thiêu đốt và đầy đủ icon trạng thái bất lợi.
- `6w37` (`deps: [q32w]`): cơ chế bùa chú dùng chung (`def_add`, `walk_speed_p`, ghi đè theo cấp, độc đang chạy, bùa nhóm).
- `5ufx` (`deps: [q32w]`): giới hạn kháng chung, kháng độc trang bị 1 lần, phản đòn từng kênh, sát thương tối thiểu và điều kiện chết.

Các điểm lệch dưới đây được tìm bằng cách so với bản C++ cũ, không còn trong repo. Mã Rust đã được kiểm tra lại trên `main` tại `ab29b3694`. **Hành vi gốc phải đối chiếu lại với `re/dump/jx_linux_y` trước khi sửa.**

- Người chơi chưa có trạng thái khựng (`DoHurt`). Quái đã có: `try_do_hurt`, `bins/gameserver/src/combat.rs:835`.
- `def_add` và `walk_speed_p` của bùa chú được gán (`combat.rs:687`) nhưng không nơi nào đọc.
- Độc của trang bị bị trừ kháng khi lưu (`apply_equip_elem_effect`, `listen.rs:1941`). Kiểm tra xem mỗi nhịp độc có trừ kháng thêm một lần không.
- Giới hạn kháng sau khi cộng bùa chú là số tự đặt: -100 đến 90 (`listen.rs:1409`, `pk.rs:362`, `aura.rs:477`), và từ -150 với quái (`combat.rs:793`).
- Quái đánh người: phản đòn cận chiến tính một lần trên tổng sát thương (`combat.rs:1549`). Bản cũ tính phần cố định cho từng kênh sát thương khác 0.
- `apply_curse` (`combat.rs:280`, `:670`) kéo dài độc đang chạy, và bùa cấp thấp thay được bùa cấp cao.
- Bùa chú nhóm dùng bán kính tối thiểu 170 và tối đa 12 mục tiêu phụ (`listen.rs:6488`, `:6515`).
- Sát thương tối thiểu bị ép bằng 1. Chưa có trạng thái thiêu đốt.

Đã xong trên `main`: giới hạn kháng nâng bởi trang bị, hệ số Hỏa `125/100`, khiên ngũ hành, khiên nội lực, và cái chết vì độc hoặc hào quang của người chơi khác.

## Việc cần làm

- `DoHurt` cho người chơi.
- Nối `def_add` và `walk_speed_p`.
- Kháng độc của trang bị chỉ trừ một lần.
- Giới hạn kháng theo bản gốc.
- Phản đòn theo từng kênh sát thương.
- Áp lại bùa chú theo cấp, và không kéo dài độc đang chạy.
- Phạm vi và số mục tiêu của bùa chú nhóm. Phần phạm vi phối hợp với `85l6`.
- Đối chiếu sát thương tối thiểu, điều kiện chết và thiêu đốt, rồi sửa nếu lệch.

Hàm gốc: `KNpc::ReceiveDamage` `0x080a1dd0`, `KNpc::CalcDamage` `0x0809e790`, `KNpc::DoHurt` `0x08099270`. Mã giả ở `re/dump/src/KNpc_combat.c`.

## Hoàn thành khi

- [ ] Mỗi điểm lệch được sửa kèm test, hoặc được ghi là đúng bản gốc trong `RE.md`.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Thời gian làm chậm của băng, thuộc `7hc7`.
