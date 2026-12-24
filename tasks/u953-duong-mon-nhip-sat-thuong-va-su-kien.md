---
status: done
type: task
priority: 1
parent: 7a4k
deps: [6qlt]
owner: hukadev
---

# [KMissle] Nhịp sát thương, sự kiện và lưới vùng cho skill Đường Môn

## Bối cảnh

Một số quy tắc của `KMissle` trên server lệch với bản gốc. V1 chỉ sửa cho skill Đường Môn: 45, 54, 58, 227, 249, 301, 302, 303, 304, 339, 340, 341, 342, 345 đến 352. Skill khác giữ nguyên. Thiết kế chung ở epic `7a4k`.

## Việc cần làm

- Một hàm duy nhất cho biết skill có thuộc danh sách trên không. Các task sau dùng lại hàm này.
- `DamageInterval = d`: lần tiếp theo ở tick `t + d + 1` (`KMissle::ProcessCollision` `0x0808c950`).
- `FlyEvent`: chạy khi `(tuổi - start) % FlyEventTime == 0`, gồm cả tick đầu tiên sau `start` (`KMissle::Activate` `0x0808de30`).
- `CollideEvent`: một lần cho mỗi bước va chạm (`KMissle::DoCollision` `0x0808c670`). Hai quái ở hai ô khác nhau là hai lần, kể cả trong cùng một tick.
- `MisslesForm = 6` với `ChildSkillNum = n`: lưới `n x n` cách nhau 32 px, góc đầu lùi `n * 32 / 2` px (`KSkill::CastZone` `0x08107340`). Bốn đạn thành 16 đạn. Xác nhận nhánh gọi từ missile trong `KSkill::CastMissles` (`0x081039e0`).
- `resolved_at_level` đọc thêm `missle_lifetime_v`.
- Đạn biến mất và không gọi sự kiện khi người đánh thoát, đổi map, đổi phe hoặc đổi chế độ PK (`KMissle::Activate`).

Vị trí: `bins/gameserver/src/listen/combat_tick.rs`, `bins/gameserver/src/player.rs`.

## Hoàn thành khi

- [x] Test: 339 đi qua ba quái ở ba ô tạo ba lần 340 ở cấp 11, và không tạo 340 ở cấp 10. Hàm `Link` trong `tangmen.lua` lấy đoạn đầu tiên khớp, nên `{10,0},{10,1}` cho 0 ở cấp 10.
- [x] Test: 340 gây sát thương hai lần cho quái đứng yên (`d = 8`, 16 tick).
- [x] Test: 302 sống 18 tick ở cấp 1 và 36 tick ở cấp 20. Ở cấp 11, 301 xuất hiện ở tick đầu.
- [x] Test: 352 có 16 đạn trong lưới 4 x 4.
- [x] Test: đạn mất, không có sự kiện, khi người đánh đổi map.
- [x] Test: một skill ngoài danh sách giữ nhịp sát thương cũ.
- [x] `RE.md` có các hàm vừa dùng, `cargo test -p gameserver` không có lỗi mới (5 test đã lỗi sẵn, ghi trong PR).

## Ngoài phạm vi

Lệnh đặt bẫy (`90bg`), đưa 54, 249 và 302 vào hệ thống đạn (`r5mj`).
