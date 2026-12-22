---
status: blocked
type: task
priority: 2
parent: 0mwk
deps: [0q76]
owner:
github: 107
---

# [Kỹ năng] Nga My: server tung skill con 243, 329, 331

## Bối cảnh

Bị chặn bởi PR #133: PR đó làm vùng đứng yên và skill con chạy qua hệ thống đạn cho mọi phái, nên có thể đã xong một phần việc ở đây. Khi PR #133 merge, kiểm tra lại phần còn thiếu, sửa task này rồi đổi `status` thành `open`.

Trên `main` tại `ab29b3694`, server đọc `start_event` và `start_skill_id` nhưng không dùng.

## Việc cần làm

Đọc `skill_startevent` theo cấp trong `resolved_at_level` (`bins/gameserver/src/player.rs:408`), rồi tung skill con **ngay sau skill cha**, cùng người đánh và cùng mục tiêu, không đợi trúng đòn. Skill con tính sát thương riêng và phải đi qua `resolved_at_level` ở cấp của nó.

- 82 luôn kèm 243, và 243 **luôn ở cấp 1**: 4 viên quanh mục tiêu, bán kính 90 px.
- 328 kèm 329 **từ cấp 11**, cùng cấp với 328: vùng quanh người đánh, sau 3 frame, phạm vi 3.
- 380 kèm 331 **từ cấp 11**, cùng cấp với 380: xuất phát quanh người đánh (bán kính 34 px) và đuổi mục tiêu. Cấp 1-14: 1 viên, 15-19: 2, cấp 20: 3.

Dữ liệu, sửa ở `settings/skills.txt` của cả server và client:

- `ReqLevel` của 328, 329, 331, 332: 90 thành 80.
- Tên của 93: "Từ Hàng Phổ D" thành "Từ Hàng Phổ Độ".

`data/` không nằm trong git. Thay đổi dữ liệu phải đi kèm script đồng bộ chạy lại được trong `scripts/`, và test tự bỏ qua khi thiếu dữ liệu. PR #129 (`scripts/sync_thuy_yen.py`) là mẫu.

Gốc: `KSkill::OnStartEvent` `0x08107780`, `KSkill::CastMissles` `0x081039e0`.

## Hoàn thành khi

- [ ] 328 và 380 cấp 10 không tung skill con, cấp 11 và 20 có tung.
- [ ] 243 luôn dùng giá trị cấp 1.
- [ ] Số viên của 331 là 1 / 2 / 3 ở cấp 11 / 15 / 20.
- [ ] Script đồng bộ đặt `ReqLevel` và tên của 93 giống nhau ở server và client.
- [ ] Có test cho các điểm trên, `cargo test -p gameserver` đạt.
- [ ] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

Client vẽ skill con, thuộc `ofs4`.
