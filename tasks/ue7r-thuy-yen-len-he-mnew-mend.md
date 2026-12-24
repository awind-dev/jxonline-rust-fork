---
status: done
type: task
priority: 1
parent: v2d1
deps: [m9vk]
owner: huynq55-v3
---

# [Thúy Yên] Đưa skill đạn và chiêu con lên hệ mnew/mend

## Bối cảnh

Thuộc epic `v2d1`. PR #132 đã merge (`8d1b04e`) xử lý buff/hồi máu Thúy Yên (`100`, `109`, `269`). PR #133 đã đóng vì dùng giao thức `msl` cũ trùng với hệ `mnew` / `mend` (`#208`, `#213`, `#214`, `#215`).

Các phần còn thiếu của Thúy Yên cần được triển khai thẳng trên hệ `exact` + `mnew` / `mend` hiện có trên `main`.

## Việc cần làm

- Đưa các skill Thúy Yên (`102`, `105`, `108`, `111`, `113`, `336`, `337`, `338`, `382`) vào nhóm dùng quy tắc `KMissle` chuẩn (`exact`) và đồng bộ `mnew` / `mend` sang `bins/client/src/server_missile.rs`:
  - `105` (Vũ Đả Lê Hoa): `CastZone` lưới `4×4` (16 viên).
  - `336` (Băng Tung Vô Ảnh): `CastSpread` góc `1/64` vòng tròn (`11.25°`), gọi `382` khi trúng từ cấp 11.
  - `337` (Băng Tâm Tiên Tử): bay xuyên (`ColVanish = 0`), gọi `338` khi bay từ cấp 11.
  - `102`, `382`: `DmgInterval` chuẩn `now + interval + 1` (chung cho cả viên đạn).
- Viết unit test phía server (`listen/tests.rs`) kiểm tra `mnew` / `mend`, số lượng viên, nhịp sát thương và chiêu con cho Thúy Yên.
- Viết test client kiểm tra `server_missile.rs` đọc/vẽ đúng đạn `336, 337, 338, 382`.

## Hoàn thành khi

- [x] `336, 337, 338, 382` được server gửi bằng `mnew` / `mend` và client vẽ bằng `server_missile.rs`.
- [x] `105` tạo lưới 16 viên, `336` tỏa `11.25°`, `102` / `382` đúng nhịp `DmgInterval + 1`.
- [x] `cargo test -p gameserver` và `cargo test -p client` pass toàn bộ.

## Ngoài phạm vi

- Không sửa PvP đường đạn (làm ở `2ky6`).
- Không gỡ whitelist cho các phái chưa kiểm thử (làm ở `nuuh`).
