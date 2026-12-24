---
status: open
type: epic
priority: 1
parent: 0uix
deps: []
owner:
---

# [Skill/Missile] Chuẩn hóa pipeline skill và đạn chung cho cả 10 phái

## Bối cảnh

Sau khi epic `7a4k` (Đường Môn) hoàn thành toàn bộ các task con (`6qlt`, `u953`, `afwf`, `e93c`, `90bg`, `r5mj`), `main` đã có hệ đồng bộ đạn chuẩn từ server sang client qua `mnew` / `mend` + `bins/client/src/server_missile.rs` và bộ quy tắc `KMissle` sát `jx_linux_y`.

Tuy nhiên, nhiều quy tắc đúng của `jx_linux_y` vẫn đang bị khóa sau danh sách ID Đường Môn (`is_tangmen_missile_skill`, `matches!(skill_id, 341 | 342)`...):
- `CastZone` lưới `N×N` ô (`MisslesForm = 5..=7`).
- `CastSpread` góc theo `1/64` vòng tròn.
- `DmgInterval` chuẩn `now + interval + 1`.
- Đồng bộ đạn `mnew` / `mend` sang client.
- `PvP` chưa đi qua cùng hệ đạn `combat_tick.rs` như `PvE`.

Việc mở riêng lẻ từng skill theo từng PR phái dễ gây trùng lặp, xung đột và làm client/server lệch nhau (ví dụ hai giao thức `msl` và `mnew` chồng chéo ở PR #133 vs #208/#214/#215).

## Thiết kế dùng chung

1. **Server là nguồn sự thật duy nhất (`mnew` / `mend`):** không tạo thêm giao thức song song mới. Mọi đạn cần vẽ khớp vị trí va chạm đều dùng `mnew` / `mend` và `bins/client/src/server_missile.rs`.
2. **Đọc trực tiếp từ `Skills.txt` / `Missles.txt` / Lua:** tiến dần tới gỡ bỏ toàn bộ whitelist theo ID skill/phái sau khi đã có unit test bảo vệ.
3. **Chia thành 4 lát an toàn:**
   - `m9vk` — Lát 1: công thức chung (`addphysicsmagic_v`, `skill_cost_v`, `Zspeed`).
   - `ue7r` — Lát 2: đưa Thúy Yên (`102, 105, 108, 111, 113, 336, 337, 338, 382`) lên hệ `exact` + `mnew` / `mend` (thay phần còn lại của PR #133).
   - `nuuh` — Lát 3: bật `exact` + `mnew` / `mend` cho các phái còn lại và gỡ whitelist `is_tangmen_missile_skill` / `matches!(skill_id, ...)`.
   - `2ky6` — Lát 4: hợp nhất PvP đi qua cùng đường đạn `combat_tick.rs` như PvE.

## Hoàn thành khi

- [ ] Toàn bộ 4 task con (`m9vk`, `ue7r`, `nuuh`, `2ky6`) đều `status: done`.
- [ ] Không còn giao thức đạn trùng lặp ngoài `mnew` / `mend`.
- [ ] Test `gameserver` và `client` pass đầy đủ cho các phái SHXT (tới skill 9x).

## Ngoài phạm vi

- Skill 120 / 150+ và các hệ thống hậu SHXT.
