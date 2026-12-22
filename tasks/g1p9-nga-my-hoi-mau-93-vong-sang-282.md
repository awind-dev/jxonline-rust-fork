---
status: open
type: task
priority: 2
parent: 0mwk
deps: [85l6]
owner:
github: 105
---

# [Kỹ năng] Nga My: hồi máu 93 theo Lua và vòng sáng 282 đủ thuộc tính

## Bối cảnh

- 93 Từ Hàng Phổ Độ hồi ngay một phần trăm máu tối đa viết cứng, và chỉ cho bản thân. Bản gốc hồi theo `lifereplenish_v`, nhiều nhịp, cho cả đồng minh.
- 282 Thanh Âm Phạn Xướng thiếu `fatallystrikeres_p`.

Phụ thuộc `85l6`, vì vùng hồi máu của 93 dùng cách tính phạm vi theo ô. Bảng giá trị đầy đủ ở epic `0mwk`.

## Việc cần làm

**93:** bỏ công thức phần trăm máu tối đa. Dùng `lifereplenish_v`: trạng thái 36 frame, mỗi 10 frame hồi 275 / 500 / 750 máu (cấp 1 / 10 / 20). Tác dụng cho bản thân và đồng minh quanh mục tiêu, phạm vi 5. Mana là 100, lấy từ Lua.

**89, 332:** bỏ nhánh viết cứng ở cùng chỗ. Hai skill này là vòng sáng, nên đường vòng sáng đã xử lý.

**282:** thêm `fatallystrikeres_p` vào buff có thời hạn. Thuộc tính này giảm đòn trọng kích (trừ 1/4 máu hiện tại), không giảm chí mạng. PK đang truyền kháng bằng 0 vào `apply_fatally_strike`. Truyền kháng của mục tiêu vào đó.

PR #132 làm phần hồi máu theo nhịp cho 269 của Thúy Yên (`bins/gameserver/src/replenish.rs`), lấy mana của buff từ `skill_cost_v`, và sửa cùng nhánh code. Nếu PR đó đã merge, dùng lại cơ chế này cho 93, không viết cơ chế thứ hai.

Vị trí trong mã:

- Nhánh `93 | 269 | 332 | 712` và nhánh `89`: `bins/gameserver/src/listen.rs:6174`
- `mana_cost_at_level`: `bins/gameserver/src/player.rs:459`. Hàm này đọc `skill_cost_v` từ Lua trước, rồi mới dùng `mana_cost` viết cứng. Kiểm tra xem đường hồi máu của 93 có gọi nó không.
- `extract_timed_bonus_from_attrs`: `bins/gameserver/src/aura.rs:202`
- Lời gọi `apply_fatally_strike` trong PK: `bins/gameserver/src/pk.rs:401`

Hàm gốc trong `re/dump/jx_linux_y`:

- `KNpc::ProcessState` `0x0809f6f0` (nhịp 10 frame), `KNpc::ReceiveDamage` `0x080a1dd0`
- `KNpcAttribModify::LifeReplenishV` `0x080ae390`, `KNpcAttribModify::FatallyStrikeResP` `0x080ad840`

## Hoàn thành khi

- [ ] 93 hồi đúng lượng, đúng nhịp, đúng thời gian, và tốn 100 mana.
- [ ] 93 hồi cho đồng minh trong vùng, không hồi cho người ngoài vùng.
- [ ] Mỗi thuộc tính của 282 và 332 có tác dụng.
- [ ] Có test cho các điểm trên, `cargo test -p gameserver` đạt.
- [ ] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

- 269 và 712 nằm cùng nhánh code nhưng không thuộc task này. Giữ nguyên hành vi của chúng.
- Phần cộng tự thêm của 77, 79, 86, 92 và 252.
