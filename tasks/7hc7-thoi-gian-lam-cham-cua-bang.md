---
status: done
type: task
priority: 2
parent: 0mwk
deps: []
owner: huynq55-v3
github: 102
---

# [Kỹ năng] Thời gian làm chậm của băng theo bản gốc (mọi phái)

## Bối cảnh

Trong bản gốc, thời gian 0 trong `colddamage_v` nghĩa là không làm chậm. Server thay 0 bằng 54 frame trên quái, còn trong PK thì không làm chậm. Đã chốt sửa cho **mọi phái** (2026-12-22).

`main` đã cộng `coldenhance_p` của trang bị, nhưng chỉ khi skill có sẵn thời gian lớn hơn 0.

## Việc cần làm

- Nội công: thời gian = giá trị thứ hai của `colddamage_v` + `coldenhance_p`.
- Ngoại công: lấy số lớn hơn giữa số trên và (thời gian của `addcolddamage_v` + `coldenhance_p`). Thời gian của `addcolddamage_v` là `(v / 10) * 4 + 10`, tối đa 54 frame.
- `coldenhance_p` gồm phần của trang bị và phần của skill bị động, ví dụ 252 của Nga My và 114 của Thúy Yên.
- Chỉ đặt trạng thái khi mục tiêu chưa bị chậm. Vẫn trừ theo chỉ số giảm thời gian làm chậm.

Vị trí trong mã:

- Quái: `bins/gameserver/src/listen.rs:2045`
- PK: `bins/gameserver/src/pk.rs:387`
- `cold_enhance` từ trang bị: `bins/gameserver/src/player.rs:2199`

Gốc: `KNpc::CalcColdAttribDamage` `0x08092810`, `KNpcAttribModify::ColdEnhanceP` `0x080adbc0`, `KNpcAttribModify::AddColdDamageV` `0x080ae930`, `KNpc::ReceiveDamage` `0x080a1dd0`.

Địa chỉ hàm là của `re/dump/jx_linux_y`. Bảng giá trị đầy đủ ở epic `0mwk`.

## Hoàn thành khi

- [x] Skill Nga My không làm chậm khi chưa học 252 và không có đồ băng.
- [x] Khi có 252, số frame đúng ở cấp 1, 10, 20, 30, giống nhau trên quái và trong PK.
- [x] Đòn tiếp theo không gia hạn khi mục tiêu đang bị chậm.
- [x] Có test cho các điểm trên, `cargo test -p gameserver` đạt.
- [x] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

Điểm Nội công cho băng sát, thuộc `hn78`.
