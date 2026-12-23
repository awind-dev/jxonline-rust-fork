---
status: done
type: task
priority: 2
parent: uolr
deps: [oqhc]
owner: huynq55-v3
---

# [KMissle] Chuẩn hóa StartEvent, FlyEvent, CollideEvent, VanishedEvent dùng chung

## Bối cảnh

Nhiều môn phái đều dựa vào sự kiện vòng đời của `KMissle` để tung chiêu con:
- Nga My: `82 → 243`, `328 → 329`, `380 → 331` (`8jtw`).
- Thiên Nhẫn: `148 → 192` (`StartEvent`), `362 → 363` (`VanishedEvent`) (`570r`).
- Thúy Yên, Võ Đang và các phái khác cũng dùng chung cơ chế này.

Cần một khung xử lý duy nhất khớp `re/dump/jx_linux_y` thay vì vá riêng cho từng phái.

## Việc cần làm

- Đối chiếu `KSkill::CastMissles` (`0x081039e0`), `KSkill::CastChildSkill` (`0x08105db0`), `KMissle::DoCollision` (`0x0808c670`) và `KMissle::DoVanish` trong `re/dump/jx_linux_y`.
- Chuẩn hóa `PendingMissleEvent` trong `bins/gameserver/src/listen/combat_tick.rs` cho cả 4 sự kiện:
  - `StartEvent` (ngay khi ra chiêu).
  - `FlyEvent` (theo `SubLoop` / `FlyEventTime`).
  - `CollideEvent` (khi `DoCollision`).
  - `VanishedEvent` (khi hết `LifeTime`, `ColVanish` hoặc `DoVanish`).
- Truyền đúng người đánh, mục tiêu, vị trí xuất phát và cấp skill con (theo `ChildSkillLevel` hoặc cấp skill cha).
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] Cả 4 sự kiện vòng đời hoạt động theo đúng 1 khung chung khớp `re/dump/jx_linux_y`.
- [x] Có unit test cho từng loại sự kiện (`StartEvent`, `FlyEvent`, `CollideEvent`, `VanishedEvent`).
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa riêng phần vẽ phía client (theo dõi ở `ofs4`, `l05g`).
