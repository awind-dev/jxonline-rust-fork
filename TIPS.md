# TIPS — Quy trình chuẩn cho dự án VLTK 1 (jxonline-rust)

Tài liệu này tổng hợp các quy trình đã kiểm chứng thực tế để AI/dev thực hiện nhanh, đúng chuẩn và tránh các lỗi thường gặp.

---

## 1. Quy trình mở map mới

### Nguồn dữ liệu gốc
- **Server data:** `/home/serenity/server1/` (`maps/`, `script/`, `settings/maplist.ini`, ...)
- **Client `.pak`:** `/home/serenity/Downloads/SHXT 2006/` (đọc thứ tự ưu tiên từ `package.ini` -> `[Package]`, lấy `.pak` trong thư mục `data/`)

### Các bước thực hiện

1. **Tra cứu thông tin map**
   - Tìm `<map_id>` và đường dẫn thư mục `<rel_path>` trong `data/server/settings/MapList.ini` (file dùng encoding **UTF-8 BOM**, ví dụ `179=江南区\罗霄山\罗霄山`).
   - Tra tọa độ trên bản đồ thế giới `<map_id>_MapPos=x,y` trong `/home/serenity/server1/settings/maplist.ini` (lưu ý: đôi khi cần tinh chỉnh vài pixel cho khớp với ảnh `剑侠大地图2.spr`).
   - Kiểm tra `<map_id>` đã được bật trong `data/server/maps/WorldSet.ini` (nếu chưa, thêm `World<N>=<map_id>` và tăng `Count`).

2. **Copy dữ liệu Server (`Region_S` + `.wor`)**
   - Copy file `.wor`: từ `/home/serenity/server1/maps/<parent>/<map_name>.wor` sang `data/server/maps/<parent>/<map_name>.wor`.
     - **Quan trọng:** Thiếu file `.wor` ở server sẽ khiến `load_worlds` bỏ qua map và client báo `fail map_not_loaded` khi `warp`.
   - Copy toàn bộ `*_region_s.dat` từ `/home/serenity/server1/maps/<rel_path>/` sang `data/server/maps/<rel_path>/` (giữ nguyên cấu trúc thư mục `v_XXX/`).
   - Port các script Lua liên quan của map (NPC, trap, quái nhiệm vụ) từ `/home/serenity/server1/script/` sang `data/server/script/` nếu thiếu.

3. **Trích xuất dữ liệu Client (`Region_C` + `.wor` + Minimap `*24.jpg`)**
   - Đọc khung `rect=left,top,right,bottom` trong `[MAIN]` của file `<map_name>.wor`.
   - **QUAN TRỌNG — Tránh lỗi ô đen `512x512` trên map:**
     - Khi extract `*_Region_C.dat` từ các file `.pak` theo thứ tự ưu tiên trong `package.ini`, **luôn quét trọn bounding box `ry in top..=bottom`, `rx in left..=right` của `.wor`** (`\maps\<rel_path>\v_{ry:03}\{rx:03}_Region_C.dat`).
     - **KHÔNG** duyệt theo danh sách `*_region_s.dat` của server! Những ô đất trống (0 vật cản, 0 NPC, 0 trap) server không có `Region_S`, nhưng client vẫn có `Region_C` trong `maps.pak` để vẽ nền đất.
   - Lưu toàn bộ `*_Region_C.dat` vào `data/client/maps/<rel_path>/v_XXX/`.
   - Copy file `<map_name>.wor` sang **`data/client/maps/<parent>/<map_name>.wor`** (client cần `.wor` để tính biên minimap).
   - Extract/kiểm tra ảnh minimap `<map_name>24.jpg` tại `data/client/maps/<parent>/<map_name>24.jpg` (tìm theo `\maps\<parent>\<map_name>24.jpg` trong `.pak` theo `package.ini`).
   - (Nếu map dùng sprite nền thiếu trong `.pak` như `\system\spr\RegionTileDefault.spr`, `bins/client/src/world.rs` đã có sẵn cơ chế fallback lấy ô nền từ region lân cận).

4. **Đăng ký tên & điểm dịch chuyển trên UI**
   - **Bản đồ thế giới (`G`):** Thêm `WorldMapNode { world_id: <map_id>, name: "<Tên tiếng Việt>", x: <MapPos.x>, y: <MapPos.y>, kind: WorldMapKind::<City|Town|Sect|Field> }` vào `WORLD_MAP_NODES` trong `bins/client/src/jx_features.rs` (lấy thẳng `<map_id>_MapPos=x,y` từ `/home/serenity/server1/settings/maplist.ini`, layout tự chiếu lên canvas và tách chống đè hộp).
   - **Tên trên Minimap:** Thêm `"<Tên chữ Hán>" => "<Tên tiếng Việt>".to_string(),` vào `display_map_name_str` trong `bins/client/src/minimap.rs`.
   - **Từ điển tiếng Việt (`vi_dict.tsv`):** Thêm các dòng map vào **cả hai** file `data/server/settings/vi_dict.tsv` và `data/client/settings/vi_dict.tsv`:
     ```tsv
     map	<map_id>	<Tên tiếng Việt>
     map	id:<map_id>	<Tên tiếng Việt>
     map	<Tên chữ Hán>	<Tên tiếng Việt>
     ```
   - (Tùy chọn) Cập nhật tên map trong `bins/gameserver/src/quest_guide.rs` nếu có nhiệm vụ dẫn đường tới map này.

5. **Kiểm tra & xác nhận**
   - Chạy `cargo check -p gameserver -p client` và `cargo test -p client minimap`.
   - Khởi động lại `gameserver` (để nạp `loaded_worlds` mới) và `client`.
   - Vào game bấm `G`, kiểm tra chấm/mũi tên vị trí đúng biểu tượng map, click `warp <map_id>`, xác nhận:
     - Vào map thành công (không báo `fail map_not_loaded`).
     - Minimap hiện ảnh + tên tiếng Việt đúng.
     - Đi lại quanh map không bị hổng ô đen `512x512`.

---

## 2. Quy trình dịch 1 NPC ra tiếng Việt

### Các bước thực hiện

1. **Xác định file script & tên gốc của NPC**
   - Tìm script Lua tương ứng của NPC trong `data/server/script/` (nếu chưa có, lấy bản gốc từ `/home/serenity/server1/script/`).
   - Ghi nhận chính xác tên gốc chữ Hán của NPC (tên trong `Region_S`, `NpcS.txt`, tên quái nhiệm vụ liên quan, tên vật phẩm nhiệm vụ nếu có).

2. **Dịch file script Lua (`data/server/script/.../*.lua`)**
   - **Encoding bắt buộc:** Lưu file ở định dạng **UTF-8 with BOM** (`utf-8-sig`), line ending `\n`.
   - Dịch tự nhiên, đúng văn phong kiếm hiệp VLTK 1 cho tất cả chuỗi hiển thị tới người chơi:
     - `Talk(...)`, `Say(...)`, `tbDailog.szTitleMsg`, `AddOptEntry(...)`
     - `Msg2Player(...)`, `AddNote(...)`
     - Các dòng comment mô tả đầu file/nhánh nhiệm vụ (tùy chọn, giúp dễ bảo trì).
   - **Tuyệt đối giữ nguyên logic & định danh hệ thống:**
     - Không đổi tên hàm callback sau dấu `/` trong `Say("... /CallbackFn")` hoặc tham số callback của `Talk(n, "CallbackFn", ...)`.
     - Không đổi ID task (`GetTask`, `SetTask`), ID item (`GetItemCount`, `HaveItem`, `DelItem`, `AddEventItem`), ID skill (`AddMagic`, `add_wu`, ...), `GetFaction()`, `GetSeries()`, `SetRank()`, `NewWorld(...)`, `Include(...)`.
     - Giữ nguyên các thẻ định dạng của game như `<npc>`, `<color=...>`, `<enter>`.
   - Nếu trong `G_TASK:OnMessage("<Tên phái>", ...)` cần giữ tên phái đồng bộ với hệ thống task hiện tại, đối chiếu với các NPC cùng môn phái đã dịch trong repo.

3. **Cập nhật từ điển `vi_dict.tsv` (đồng bộ cả Server & Client)**
   - Mở và cập nhật **đồng thời** cả 2 file (đều là **UTF-8 with BOM**, phân tách bằng ký tự `TAB`, không thêm dòng trùng lặp):
     - `data/server/settings/vi_dict.tsv`
     - `data/client/settings/vi_dict.tsv`
   - Bổ sung tên NPC, danh hiệu, quái nhiệm vụ hoặc địa danh liên quan theo đúng category (`npc`, `map`, `item`, `skill`):
     ```tsv
     npc	<Tên gốc chữ Hán>	<Tên tiếng Việt>
     ```
   - Đảm bảo số dòng và nội dung các mục mới khớp nhau giữa server và client (giúp đồng bộ tên NPC trên đầu, hộp thoại, và thông báo `Đánh bại ...`).

4. **Kiểm tra & xác nhận**
   - Kiểm tra cú pháp Lua & không có lỗi thiếu file/ký tự hỏng khi đọc `vi_dict.tsv`.
   - Chạy `cargo check -p gameserver -p client` (và test liên quan nếu có, ví dụ `cargo test -p client vi::tests`).
   - Khởi động lại server/client (hoặc tương tác trực tiếp với NPC trong game) để xác nhận:
     - Tên NPC trên đầu và tiêu đề hộp thoại hiển thị tiếng Việt chuẩn, không bị lỗi font/dấu.
     - Toàn bộ nhánh thoại, nhận/trả nhiệm vụ, thông báo `Msg2Player` và ghi chú nhiệm vụ (`AddNote`) hoạt động đúng.

---

## 3. Quy trình convert file data sang UTF-8

Cây `data/` hiện đọc text theo hướng **UTF-8 trước, fallback GBK**. File mới copy từ server gốc / `.pak` thường còn GBK, TCVN3, hoặc lẫn hai bảng mã. Convert **nội dung** sang UTF-8 BOM trước khi đưa vào game.

### Phạm vi

- Convert file text: `.txt`, `.ini`, `.lua`, `.wor`, `.tsv`, `.json`, `.csv`, `.cfg`, `.lst`, `.htm`, `.html`, `.xml`, `.md`.
- Bỏ qua binary: `.dat`, `.spr`, `.jpg`, `.pak`, `.mp3`, `.wav`, `.flt`, font, ...
- Map: `.wor` là text, cần convert. `*_Region_C.dat` / `*_Region_S.dat` và `*24.jpg` giữ binary. Tên NPC/object bên trong `.dat` vẫn là byte GBK.
- **Không đổi tên file/thư mục.** Hash unpack vẫn tính từ đường dẫn ảo encode GBK (`jx_data::encode_gbk` rồi `file_name_to_id`). Đổi tên hoặc đổi chữ Hán trong path sẽ làm lệch hash.
- Không convert `original-jxonline-minhphung/`.

### Lệnh chạy

Trong thư mục repo:

```bash
python3 scripts/convert_data_utf8.py --inventory
python3 scripts/convert_data_utf8.py --dry-run
python3 scripts/convert_data_utf8.py --convert
```

Chỉ convert thư mục/file mới copy vào:

```bash
python3 scripts/convert_data_utf8.py --root data/server/script --dry-run
python3 scripts/convert_data_utf8.py --root data/server/script --convert
```

- `--inventory`: đếm encoding hiện tại (`ascii`, `utf8`, `utf8_bom`, `gbk`, `tcvn3`, `mixed`, ...).
- `--dry-run`: xem file sẽ đổi, chưa ghi đĩa.
- `--convert`: ghi UTF-8 BOM. File đã UTF-8/ASCII được bỏ qua, chạy lại không convert trùng.

### Khi mở map hoặc thêm data mới

1. Copy file vào đúng path hiện có, giữ nguyên tên GBK/ASCII/Unicode trên đĩa.
2. Chạy `--inventory` rồi `--dry-run` trên thư mục vừa thêm.
3. Chạy `--convert`.
4. Kiểm tra nhanh:
   - File text đọc UTF-8, không còn `U+FFFD`.
   - `MapList.ini` path map vẫn mở được thư mục `data/client/maps/<khu>/<tên>`.
   - `NpcS.txt` giữ nguyên `NpcResType`; client vẫn tìm thấy bảng `settings/npcres/*.txt`.
   - Tên file chữ Hán không đổi, unpack `.pak` vẫn ra đúng id.

### Lưu ý

- Không bulk-decode cả file mixed bằng một bảng mã. Script đổi theo từng ô TAB / từng dòng `key=value`.
- Không convert file đã có `U+FFFD`; phải lấy lại bản gốc rồi convert.
- Loader vẫn fallback GBK cho file sót và field nhị phân trong `.dat`. Sau khi convert xong một lô file mới, chạy lại `--inventory` để chắc không còn `gbk` / `tcvn3` / `mixed`.

---

## 4. Font bitmap `.fnt` của giao diện

Giao diện gốc vẽ chữ bằng font `.fnt` trong `data/client/Font/`. Client đọc chúng trong `bins/client/src/bitmap_font.rs`.

### Định dạng (số nguyên little-endian)

| Vị trí | Kiểu | Nội dung |
|---|---|---|
| 0 | 4 byte | `ASF\0` |
| 4 | `u32` | kích thước vùng dữ liệu |
| 8 | `u32` | số glyph (512) |
| 12 | `u16`, `u16` | rộng, cao của một ô chữ |
| 16 | `u32` × số glyph | offset từng glyph, tính từ đầu vùng dữ liệu; `0` là ô trống |
| tiếp theo | byte | dữ liệu nén chạy dài |

- Mỗi byte dữ liệu: độ dài = `b & 31`, mức = `b >> 5`. Chạy liên tục qua các dòng tới khi đủ `rộng × cao` điểm.
- Mức `0` trong suốt, `4` là viền, `7` là thân chữ. Thân và viền tô hai màu riêng.
- Chỉ mục glyph là **byte TCVN3**, không phải Unicode. Ô 256–511 là bản sao, không dùng.
- Mỗi ký tự tiến nửa bề rộng ô.

### Lưu ý

- Chỉ cần một ký tự không có trong TCVN3 (chữ Hán, chữ hoa có dấu thanh, dấu `·`), **cả dòng** chuyển sang font Noto. Tránh các ký tự này trong chữ ngắn của giao diện.
- Font là file nhị phân, không chạy qua `convert_data_utf8.py`.
