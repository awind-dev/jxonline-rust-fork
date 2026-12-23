---
status: done
type: epic
priority: 1
parent: 0uix
deps: []
owner:
---

# [KMissle] Hoàn thiện logic đạn, vùng, cận chiến và bùa chú theo bản gốc

## Bối cảnh

Trong `re/dump/jx_linux_y`, `KSkill::Cast` (`0x08105b70`) đưa gần như toàn bộ kỹ năng `SkillStyle = 0` (`SKILL_SS_Missles`) qua `KMissle` — gồm đạn bay xa, **cận chiến** (`142`, `361`...), **skill vùng đứng yên** (`82`, `91`, `380`, `148`, `362`...), **tường lửa** (`138`...), và **bùa chú** (`Child=20`). Chỉ buff chủ động/vòng sáng (`Style=2`), bị động (`Style=3`), triệu hồi (`Style=4`) và `InstantMissle` là không dùng `KMissle`.

Audit nhanh `bins/gameserver/src/listen/combat_tick.rs` đối chiếu với `re/dump/jx_linux_y` cho thấy `ActiveMissile` đã có khung cơ bản (`MoveKind` `0, 1, 3, 5, 7`, đọc `StartSkillId`/`FlySkillId`/`VanishedSkillId`), nhưng còn thiếu nhiều hành vi cốt lõi của bản gốc.

## Thiết kế chung

Các hàm gốc trong `re/dump/jx_linux_y`:
- `KMissle::OnFly()` `0x0808d8e0`
- `KMissle::CheckBeyondRegion(int, int)` `0x0808c1d0`
- `KMissle::CheckCollision()` `0x0808ca60`
- `KMissle::CheckNearestCollision()` `0x0808bc00`
- `KMissle::ProcessCollision()` `0x0808ca10` / `ProcessCollision(int,int,int,int,int,int)` `0x0808c950`
- `KMissle::DoCollision()` `0x0808c670`
- `KSkill::Cast` `0x08105b70` / `KSkill::CastMissles` `0x081039e0`

## Hoàn thành khi

- [x] Mọi task con (`oqhc`, `nf3h`, `woee`) đã `done`.
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa buff chủ động, bị động hoặc kỹ năng sau SHXT. Phần bán kính vòng sáng (`IsAura`) theo dõi riêng ở `85l6`.
