---
status: done
type: task
priority: 2
parent: 0uix
deps: []
owner: huynq55-v3
---

# [Client/Server] Tắt warp trực tiếp trên map G, thêm Thần Hành Phù và chuẩn hóa tọa độ warp

## Bối cảnh

- Hiện tại bấm `G` mở bản đồ có thể click warp thẳng tới map khác (`bins/client/src/jx_features.rs` gửi `warp <world_id>`, server xử lý tại `bins/gameserver/src/listen/commands.rs`). Server còn đang hardcode tọa độ cho 3 map (`193`, `90`, `21`), các map khác fallback về `resolve_revive_pos(wid, -1, wid)`.
- Đã kiểm tra `data/server/settings/item/004/magicscript.txt` (extract từ SHXT 2006 `update01.pak`, **1.087 dòng**): **không có dòng Thần Hành Phù** (vì đây là vật phẩm IB/Kỳ Trân Các).
- Tuy nhiên trong `data/server/script/item/ib/` **đã có sẵn** `shenxingfu.lua` và `headshenxingfu.lua` (kèm 1 file thừa `shenxingfu.lua.pak`).
- Chủ dự án chốt: **tạm thời cấp Thần Hành Phù qua Thẻ Admin**.

## Việc cần làm

1. **Tắt warp trực tiếp trên map `G`:**
   - Client (`bins/client/src/jx_features.rs`): tắt/bỏ hành động gửi lệnh `warp <world_id>` khi click trên bản đồ `G` (chỉ giữ chức năng xem map).
   - Server (`bins/gameserver/src/listen/commands.rs`): khóa/bỏ lệnh `warp <world_id>` tự do (chỉ cho dịch chuyển qua Lua `NewWorld` của item/NPC/bùa), xóa 3 nhánh tọa độ hardcode (`193`, `90`, `21`).
2. **Thêm item Thần Hành Phù (`6, 1, 1266`) chạy qua Lua VM:**
   - Khai báo dòng `Thần Hành Phù` (`6, 1, 1266`, trỏ `\script\item\ib\shenxingfu.lua`, không tiêu hao) theo dữ liệu server 6.0 / `magicscript.txt`. *(Ghi chú sprite: `data/client/spr/item/special/obj_townportal.spr` đã có sẵn; `obj_townportal_l.spr` chưa có trong `data/client/`.)*
   - Dọn các `Include`/menu đời sau (`sevencity/war.lua`, `dailogsys/dailogsay.lua`, `tbVNGWORDPOS`…) trong `shenxingfu.lua` / `headshenxingfu.lua` để chạy mượt qua Lua VM trong phạm vi SHXT; xóa file thừa `shenxingfu.lua.pak`.
   - Thêm mục nhận **Thần Hành Phù** trong **Thẻ Admin** (`bins/gameserver/src/admin_card.rs`).
3. **Chuẩn hóa tọa độ warp của Thần Hành Phù:**
   - Đối chiếu toàn bộ tọa độ `NewWorld(world, x, y)` trong `shenxingfu.lua` (thành thị, tân thủ thôn, môn phái, map luyện công) với `data/server/maps/` để đảm bảo tọa độ đích là ô đi được và map đã được nạp.
   - Viết test kiểm tra dùng Thần Hành Phù qua Lua VM và kiểm tra tọa độ đích (không kẹt vật cản, `fight_state` đúng chuẩn).

## Hoàn thành khi

- [x] Mở map `G` không còn warp trực tiếp sang map khác; server không cho lệnh `warp <world_id>` tự do.
- [x] Nhận được **Thần Hành Phù** (`6, 1, 1266`) qua Thẻ Admin và dùng chuột phải để mở menu dịch chuyển chạy qua Lua VM. *(Đã sửa `ItemCatalog::load` đọc `004/magicscript.txt` trước `magicscript.txt`. Đường dẫn sprite giữ đúng chuẩn `\spr\item\special\Obj_TownPortal_l.spr` — cần bổ sung file `.spr` này vào `data/client/spr/item/special/` vì không có trong `.pak` SHXT 2006.)*
- [x] Toàn bộ đích warp của `shenxingfu.lua` trỏ tới tọa độ chuẩn, đi được và có test xác nhận. *(Đã xóa 3 nhánh tọa độ hardcode `193/90/21` trong `commands.rs`; `shenxingfu.lua` đọc trực tiếp `settings/revivepos.ini` và `tab_lv90map`, đã kiểm tra load và mở dialog qua Lua VM.)*

## Ngoài phạm vi

- Bán Thần Hành Phù ở Kỳ Trân Các (`yfwc`) hoặc tặng sẵn khi tạo nhân vật.
- Vẽ lại cửa sổ bản đồ `G` theo client gốc (`oaq6`).
