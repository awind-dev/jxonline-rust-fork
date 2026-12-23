---
status: done
type: task
priority: 1
parent: uolr
deps: []
owner: huynq55-v3
---

# [KMissle] Va chạm, chiều cao Z, DamageInterval và bán kính DmgRange theo bản gốc

## Bối cảnh

Đối chiếu trực tiếp `bins/gameserver/src/listen/combat_tick.rs` với `re/dump/jx_linux_y`:
- Bán kính sát thương ở `combat_tick.rs:802` đang dùng xấp xỉ `missle_dmg_range * 0.5 * 32.0` (nhỏ hơn bản gốc, trùng gốc rễ task `85l6`).
- `CheckCollision` (`0x0808ca60`) chưa kiểm tra chiều cao `m_nCurrentMapZ` (`1..=20`) và `pNpc->m_Height <= 20`, chưa tách nhánh `m_nCollideRange < 2` (`KRegion::FindNpc` / `CheckNearestCollision` theo `m_byNeedReclaim`, `m_nFirstReclaimTime`, `m_nEndReclaimTime`), và chưa xử lý nhánh đặc biệt `m_nDamageRange == 1`.
- `ProcessCollision` (`0x0808c950`) quét ô tròn `KRegionSearcher::GetNextNpcRound`, chặn theo `m_ulDamageInterval` / `m_ulNextCalDamageTime`, dừng ngay khi `MS_DoVanish`.
- `DoCollision` (`0x0808c670`) gọi `KSkill::Collidsion` (khi `CollideEvent != 0`), sau đó nếu `ColVanish != 0` thì gọi `DoVanish(1)`, ngược lại trở về `MS_DoFly`.

## Việc cần làm

- Decompile thêm `KMissle::CheckNearestCollision` (`0x0808bc00`) và `KRegionSearcher::GetNextNpcRound` (nếu cần).
- Cập nhật `ActiveMissile` / `tick_missiles` trong `bins/gameserver/src/listen/combat_tick.rs` để khớp đầy đủ 4 hàm trên.
- Phối hợp với `85l6` để dùng chung một hàm tính bán kính theo ô cho skill vùng.
- Cập nhật `RE.md` với các địa chỉ vừa RE.

## Hoàn thành khi

- [x] `CheckCollision`, `CheckNearestCollision`, `ProcessCollision`, `DoCollision` đã đối chiếu `re/dump/jx_linux_y` và sửa `DmgRange`/`CollidRange` (`nRange * 32.0`), `DamageInterval` (chặn cả tick khi chưa đến hạn), và tâm nổ khi `m_nDamageRange == 1` (`NpcInstance`/`ActiveMissile` hiện chưa mô phỏng trục Z/`m_Height` nên ghi chú trong `RE.md`).
- [x] Có unit test cho tầm `DmgRange` theo ô (`cell_range_to_scene_px_matches_get_next_npc_round_oqhc`).
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa di chuyển `OnFly` (`nf3h`) hay khung sinh skill con (`woee`).
