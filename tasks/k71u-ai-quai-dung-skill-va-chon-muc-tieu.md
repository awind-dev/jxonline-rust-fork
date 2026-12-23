---
status: done
type: task
priority: 2
parent: yztn
deps: [hb2r]
owner: huynq55-v3
---

# [AI quái] Quái dùng Skill1..4, tầm xa và chọn mục tiêu theo phe

## Bối cảnh

Hiện tại quái chỉ đánh cận chiến cố định tầm `112px` theo nhịp `AttackSpeed`, không sử dụng `Skill1..4` (nên các quái map 8x/9x như Trường Bạch Sơn có `Skill1 = 153` chỉ đi bộ đánh thường) và chưa chọn mục tiêu theo quan hệ phe (như bot).

## Việc cần làm

- Đối chiếu `KNpcAI::KeepAttackRange` (`0x080a7020`), `KNpcAI::FollowAttack` (`0x080a72c0`) và `KNpcAI::CheckAttackTarget` (`0x080a3640`).
- Cho phép quái chọn và thi triển `Skill1..4` qua hệ thống `KMissle` (tái dùng `ActiveMissile` hoặc đường phát đạn NPC tương ứng), gồm cả kỹ năng tầm xa.
- Gửi sự kiện cast/đạn về client để vẽ đúng chiêu quái đánh.
- Chọn mục tiêu theo quan hệ phe (người chơi và bot thù địch).
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] Quái có kỹ năng tầm xa (vd. Trường Bạch Sơn `Skill1 = 153`) tung chiêu từ xa đúng tầm.
- [x] Có unit test cho chọn kỹ năng, tầm xa và chọn mục tiêu theo phe.
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Phần vẽ chiêu quái trên client theo dõi ở `qn6m`.
