---
status: open
type: task
priority: 2
parent: 0mwk
deps: []
owner:
github: 109
---

# [Kỹ năng] Nga My: bỏ skill sau SHXT (712, 1061, 1062, 1114)

## Bối cảnh

`add_em(90)` đang thêm 712, 1061, 1062 và 1114. Bốn skill này ra đời sau SHXT.

## Việc cần làm

- Bỏ bốn skill khỏi `add_em` trong `script/global/skills_table.lua`.
- Cùng file có 712 trong danh sách cấp 9 của Nga My. Kiểm tra nơi dùng danh sách, rồi bỏ 712 nếu nó cấp skill cho người chơi.
- Bỏ 712 khỏi danh sách Nga My của Thẻ Admin: `bins/gameserver/src/player.rs:1328`.
- `bins/gameserver/src/admin_card.rs:18` ghi 712 là skill 120 của Nga My, cho một nút riêng. Hỏi người dùng trước khi đổi nút này, vì nó áp dụng cho mọi phái.

`data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.

Không sửa nhân vật đã lưu: ai đã có các skill này thì vẫn giữ.

## Hoàn thành khi

- [ ] `add_em(90)` không cho skill nào trong bốn skill trên, và vẫn cho 328, 380, 332.
- [ ] Danh sách skill Nga My của Thẻ Admin không có 712.
- [ ] Phái khác không đổi.
- [ ] Có test cho các điểm trên, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Skill sau SHXT của phái khác.
