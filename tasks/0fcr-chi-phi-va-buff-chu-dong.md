---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 60
---

# [Epic] Chi phí kỹ năng, buff chủ động và điều kiện thi triển

## Bối cảnh

Chi phí thi triển, kỹ năng buff và hồi phục, và điều kiện mục tiêu chạy theo đúng dữ liệu.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Các điểm lệch dưới đây được tìm bằng cách so với bản C++ cũ, không còn trong repo. Mã Rust đã được kiểm tra lại trên `main` tại `ab29b3694`. **Hành vi gốc phải đối chiếu lại với `re/dump/jx_linux_y` trước khi sửa.**

- Lệnh `cast` (`bins/gameserver/src/listen.rs:6025`) dùng `mana_cost` viết cứng (`player.rs:389`), không dùng `mana_cost_at_level` đọc `skill_cost_v` (`player.rs:459`). PR #132 đang sửa phần này cho buff.
- `cast` viết cứng phần hồi của 93, 269, 332, 712 và 89 (`listen.rs:6174`). Phần của 93, 89, 332 thuộc `g1p9`. PR #132 sửa 269.
- `cast` không kiểm tra nhịp thi triển và kỹ năng bị động, trừ kỹ năng vòng tròn gây sát thương. Người chơi có thể gửi `cast` liên tục.
- `TimePerCast` được nạp (`player.rs:1114`) nhưng không dùng. 275 kỹ năng có giá trị khác 0, tối đa 54.
- `apply_skill_state` (`player.rs:2328`) đổi cả cấp và thời gian khi thi triển lại ở cấp cao hơn. Bản cũ chỉ đổi giá trị thuộc tính.
- Chưa nạp và kiểm tra `TargetOnly`, `TargetObj`.
- Hào quang có nhịp phát thêm ngoài chu kỳ 10 khung (`npc_missing_poison`, `aura.rs:283`).

## Việc cần làm

- Áp dụng `SkillCostType`, `CostValue` và `skill_cost_v` cho mọi kỹ năng. 18 kỹ năng có loại chi phí 2, và kỹ năng 210 có loại 1.
- Thực thi buff bằng thuộc tính từ Lua, với kiểm tra mục tiêu: đồng minh, kẻ địch, bản thân.
- `cast` chỉ nhận kỹ năng chủ động, có kiểm tra nhịp. Chặn thi triển lại theo `TimePerCast`.
- Sửa quy tắc thi triển lại trạng thái.
- Kiểm tra vũ khí của kỹ năng vật lý, `TargetOnly`, `TargetObj`.
- Bỏ nhịp phát thêm của hào quang.

Hàm gốc: `KSkill::CanCastSkill` `0x08101010`, `KSkill::CastInitiativeSkill` `0x08107a10`, `KSkillList::SetNextCastTime` `0x080fc780`, `KNpc::SetStateSkillEffect` `0x080a11b0`. Mã giả ở `re/dump/src/KSkill.c` và `KSkillList.c`.

## Hoàn thành khi

- [ ] Gửi `cast` liên tục không vượt được nhịp của bản gốc.
- [ ] Không còn chi phí và phần hồi viết cứng theo mã kỹ năng.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Sát thương của kỹ năng, thuộc epic `i4jf`.
