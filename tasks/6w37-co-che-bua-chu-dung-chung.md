---
status: done
type: task
priority: 2
parent: c3t3
deps: [q32w]
owner: huynq55-v3
---

# [Bùa chú] Hoàn thiện cơ chế bùa chú dùng chung mọi phái

## Bối cảnh

Sau `q32w`, cả `NpcInstance` và `Role` cùng dùng `CombatStatus::apply_curse`, nhưng còn 4 điểm lệch so với `re/dump/jx_linux_y`:

- `def_add` và `walk_speed_p` của bùa chú được gán trong `NpcCurseState` (`bins/gameserver/src/combat.rs`) nhưng chưa có nơi nào đọc để cộng/trừ phòng thủ và tốc độ di chuyển thực tế.
- `CombatStatus::apply_curse` hiện ghi đè bùa cùng `skill_id` mà không xét cấp (bùa cấp thấp có thể đè bùa cấp cao).
- `apply_curse` đang kéo dài `poison_ticks` đang chạy khi áp bùa giảm kháng thời gian độc — cần đối chiếu lại `jx_linux_y` xem bản gốc có kéo dài độc đã dính sẵn hay chỉ áp cho lần trúng độc mới.
- Bùa chú nhóm (`Form=6`, `Child=20`) đang dùng bán kính tối thiểu `170` và tối đa `12` mục tiêu phụ (`bins/gameserver/src/listen/commands.rs`).

## Việc cần làm

- Đối chiếu `re/dump/jx_linux_y` (`KNpc::SetStateSkillEffect`, `KNpc::ProcessState`, `KSkill::Cast` cho `Form=6`, `Child=20`) về:
  - `def_add` (ảnh hưởng phòng thủ/né tránh thực).
  - `walk_speed_p` (ảnh hưởng tốc độ đi/chạy thực ở cả quái lẫn người chơi).
  - Quy tắc ghi đè bùa cùng loại theo cấp độ/thời gian.
  - Việc cộng `poisontimereduce_p` lên độc đang chạy.
  - Bán kính và số mục tiêu tối đa của bùa nhóm (phối hợp với `85l6`).
- Sửa trực tiếp trên `CombatStatus` dùng chung cho cả PvE và PvP.
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] `def_add` và `walk_speed_p` có hiệu lực thực tế trên cả quái và người chơi, có unit test.
- [x] Quy tắc bùa cấp cao/thấp và tương tác với độc đang chạy khớp `re/dump/jx_linux_y`, có unit test.
- [x] Phạm vi và số mục tiêu bùa nhóm khớp `re/dump/jx_linux_y`, có unit test.
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa số liệu riêng từng skill Thiên Nhẫn (`fdtu` lo riêng phần `136, 137, 140, 364, 143, 391`).
