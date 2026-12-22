---
status: open
type: task
priority: 2
parent: 0mwk
deps: []
owner:
github: 103
---

# [Kỹ năng] Phạm vi skill vùng và vòng sáng tính theo ô (mọi phái)

## Bối cảnh

Bản gốc dùng phạm vi R làm nửa cạnh của hình vuông theo ô 32 px, với điều kiện `|dx| < R` và `|dy| < R`. Vậy phạm vi 4 là 7x7 ô. Server của mình dùng hình tròn bán kính R x 16 px, tức 64 px cho phạm vi 4, nên vùng trúng nhỏ hơn bản gốc.

Vòng sáng dùng cột `AttackRadius` (180 px) thay vì phạm vi của missile con.

Bản gốc dùng một hàm cho mọi phái, nên đã chốt sửa cho **mọi phái** (2026-12-22).

## Việc cần làm

- Đổi vùng trúng của skill vùng và vòng sáng sang hình vuông theo ô như trên.
- `CollidRange` nhỏ hơn 2 chỉ xét ô hiện tại của missile.
- `DmgRange` bằng 1 chỉ xét ô của mục tiêu vừa chạm.
- Vòng sáng lấy phạm vi từ missile con.

Vị trí trong mã:

- `SkillDef::aoe_radius`, `bins/gameserver/src/player.rs:289`. Chú thích ở đây ghi `nRangeX = DmgRange / 2`, khác với mô tả trên. Đối chiếu với `ProcessCollision` trước khi sửa.
- `collid_radius` và `dmg_radius` trong `spawn_skill_missiles`, `bins/gameserver/src/listen.rs:2351`
- Nơi dùng `aoe_radius`: `bins/gameserver/src/listen.rs:2231`, `:5096`, `:6409`, `:6747`
- `resolve_aura_spec`, `bins/gameserver/src/aura.rs:61`

Hàm gốc trong `re/dump/jx_linux_y`:

- `KRegionSearcher` `0x08108340`, `GetNextNpc` `0x08109fe0`
- `KMissle::GetNpcSearcher` `0x0808bb00`, `KMissle::CheckCollision` `0x0808ca60`, `KMissle::ProcessCollision` `0x0808c950`

## Hoàn thành khi

- [ ] Phạm vi 2, 3, 4 trúng 3x3, 5x5, 7x7 ô. Test có mục tiêu ở ô ngoài cùng và ở ngay ngoài vùng.
- [ ] Vòng sáng 86, 89, 92, 282 dùng phạm vi 10, và 332 dùng phạm vi 14.
- [ ] Có test cho một skill vùng của phái khác.
- [ ] `cargo test -p gameserver` đạt.
- [ ] `RE.md` có các hàm gốc vừa dùng, nếu chưa có.

## Ngoài phạm vi

Giới hạn 6 mục tiêu và mức giảm còn 75% sát thương của 82, 91, 380.
