---
status: blocked
type: task
priority: 2
parent: 0mwk
deps: [hn78, 7hc7, 85l6]
owner:
github: 106
---

# [Kỹ năng] Nga My: 82, 91, 380 là skill vùng thật

## Bối cảnh

Bị chặn bởi PR #133: PR đó làm vùng đứng yên và skill con chạy qua hệ thống đạn cho mọi phái, nên có thể đã xong một phần việc ở đây. Khi PR #133 merge, kiểm tra lại phần còn thiếu, sửa task này rồi đổi `status` thành `open`.

Ba skill này có missile đứng yên. Trên `main` tại `ab29b3694`, server cho trúng ngay, giảm quái phụ còn 75% và giới hạn 6 con. Bản gốc không có hai giới hạn này.

## Việc cần làm

- 82: vùng tại mục tiêu, sau 5 frame, phạm vi 2.
- 91: vùng quanh **người đánh**, sau 5 frame, phạm vi 4.
- 380: vùng tại mục tiêu, phạm vi 3.
- Trong PK cũng vậy, và giữ hệ số PK 20%.
- Kiểm tra giá trị của 85, 80, 385, 88 với bảng ở epic `0mwk`.

Vị trí trong mã:

- `bins/gameserver/src/listen.rs:2294`, và khoảng `:6728` đến `:6760`
- PK: `pk::splash`, `bins/gameserver/src/pk.rs:435`, hằng số `SPLASH_MAX` và `SPLASH_PCT` ở `:35`

Gốc: `KSkill::CastMissles` `0x081039e0`, `KMissle::ProcessCollision` `0x0808c950`, `KMissle::ProcessDamage` `0x0808c720`.

## Hoàn thành khi

- [ ] Mọi mục tiêu trong vùng nhận 100% sát thương, không giới hạn số lượng.
- [ ] 91 lấy tâm ở người đánh.
- [ ] Vùng cũng tác dụng trong PK.
- [ ] Sát thương, mana, tầm đánh của 85, 80, 385, 82, 88, 91, 380 ở cấp 1, 10, 20 bằng bảng ở epic.
- [ ] Có test cho các điểm trên, `cargo test -p gameserver` đạt.
- [ ] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

Skill con 243, 329, 331, thuộc `8jtw`.
