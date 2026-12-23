---
status: done
type: task
priority: 2
parent: 0mwk
deps: []
owner: hukadev
github: 101
---

# [Kỹ năng] Cộng điểm Nội công cho băng sát nội công (mọi phái)

## Bối cảnh

Bản gốc cộng điểm Nội công vào min và max của băng sát, khi skill là nội công và có băng. Server chỉ cộng cho `firedamage_v`. Đã chốt sửa cho **mọi phái** (2026-12-22), vì bản gốc dùng một hàm chung.

## Việc cần làm

Cộng điểm Nội công cho `colddamage_v` của skill nội công, sau phần cộng dồn %.

- Mã: `evaluate_skill_damage_with_passives_and_energy`, nhánh `firedamage_v` ở `bins/gameserver/src/player.rs:765`.
- Gốc: `KNpc::CalcColdAttribDamage` `0x08092810`, `GetEngergyDamage` `0x080bf2a0`.

Địa chỉ hàm là của `re/dump/jx_linux_y`. Bảng giá trị đầy đủ ở epic `0mwk`.

## Hoàn thành khi

- [x] 80, 82, 243, 91, 380, 331 được cộng điểm Nội công, sau phần cộng dồn %.
- [x] Skill ngoại công (85, 88, 328, 385) không được cộng.
- [x] Có test cho một skill băng nội công của phái khác.
- [x] Có test cho các điểm trên, `cargo test -p gameserver` đạt. Riêng `sect_entry_advances_uworld1000_to_260_and_unlocks_long_wu_next_step` trượt trên macOS từ trước task này, vì dữ liệu có hai thư mục `Global/` và `global/`.
- [x] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

Thời gian làm chậm, thuộc `7hc7`.
